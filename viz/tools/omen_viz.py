#!/usr/bin/env python3
"""
OMEN AUX 0002 life visualization.

Builds a sci-fi dashboard as a static HTML snapshot or serves it live over HTTP.
The graph view follows `omen.yaml` for the configured graph backend, while the
runtime heartbeat reads OMEN's local SQLite session store so the dashboard can
show activity while the TUI is running.

Usage:
    source vizvenv/bin/activate
    python viz/tools/omen_viz.py [--output viz/omen_viz.html]
    python viz/tools/omen_viz.py --serve --host 127.0.0.1 --port 8765
"""

from __future__ import annotations

import argparse
import datetime as dt
import http.server
import json
import math
import os
import pathlib
import re
import shutil
import sqlite3
import subprocess
import sys
from dataclasses import dataclass
from typing import Any
from urllib.parse import parse_qs, unquote, urlparse

import yaml

REPO = pathlib.Path(__file__).resolve().parents[2]
DEFAULT_OUTPUT = REPO / "viz" / "omen_viz.html"
DEFAULT_HOST = "127.0.0.1"
DEFAULT_PORT = 8765
DEFAULT_REFRESH_MS = 3000
SCHEMA_RE = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*$")

LAYER_ORDER = [
    "src/app_core",
    "src/agent/tools",
    "src/ui",
    "src/graphstore",
    "src/indexer",
    "src/llm",
    "src/storage",
    "src/agent",
]

LAYER_COLORS = {
    "src/app_core": "#ffb54d",
    "src/agent/tools": "#3df6ff",
    "src/ui": "#ff63b8",
    "src/graphstore": "#58ff84",
    "src/indexer": "#6ea8ff",
    "src/llm": "#ff7d3a",
    "src/storage": "#ff4d6d",
    "src/agent": "#78f0ff",
}

LAYER_LABELS = {
    "src/app_core": "sovereign core",
    "src/agent/tools": "tool surface",
    "src/ui": "terminal shell",
    "src/graphstore": "graph memory",
    "src/indexer": "indexer",
    "src/llm": "llm bridge",
    "src/storage": "storage",
    "src/agent": "agent plane",
}

DEFAULT_COLOR = "#8da4bc"
DEFAULT_LAYER_KEY = "other"
DEFAULT_LAYER_LABEL = "other"


@dataclass
class ResolvedConfig:
    config_path: pathlib.Path
    config_dir: pathlib.Path
    raw: dict[str, Any]
    backend: str
    sqlite_path: pathlib.Path
    postgres_url: str | None
    postgres_schema: str
    connect_timeout_ms: int


def isoformat_or_none(value: dt.datetime | None) -> str | None:
    if value is None:
        return None
    if value.tzinfo is None:
        value = value.replace(tzinfo=dt.timezone.utc)
    return value.astimezone(dt.timezone.utc).isoformat()


def parse_timestamp(value: Any) -> dt.datetime | None:
    if value is None:
        return None
    if isinstance(value, dt.datetime):
        if value.tzinfo is None:
            return value.replace(tzinfo=dt.timezone.utc)
        return value.astimezone(dt.timezone.utc)
    if isinstance(value, (int, float)):
        return dt.datetime.fromtimestamp(float(value), tz=dt.timezone.utc)

    text = str(value).strip()
    if not text:
        return None
    candidates = [
        text,
        text.replace("Z", "+00:00"),
        text.replace(" ", "T"),
    ]
    for candidate in candidates:
        try:
            parsed = dt.datetime.fromisoformat(candidate)
            if parsed.tzinfo is None:
                parsed = parsed.replace(tzinfo=dt.timezone.utc)
            return parsed.astimezone(dt.timezone.utc)
        except ValueError:
            continue

    patterns = [
        "%Y-%m-%d %H:%M:%S.%f%z",
        "%Y-%m-%d %H:%M:%S%z",
        "%Y-%m-%dT%H:%M:%S.%f%z",
        "%Y-%m-%dT%H:%M:%S%z",
    ]
    for pattern in patterns:
        try:
            parsed = dt.datetime.strptime(text, pattern)
            return parsed.astimezone(dt.timezone.utc)
        except ValueError:
            continue
    return None


def omen_config_dir() -> pathlib.Path:
    xdg = os.environ.get("XDG_CONFIG_HOME", "").strip()
    if xdg:
        return pathlib.Path(xdg).expanduser() / "omen"

    home = os.environ.get("HOME", "").strip()
    if not home:
        raise RuntimeError("HOME is not set; cannot resolve OMEN config directory")
    return pathlib.Path(home).expanduser() / ".config" / "omen"


def default_config_path() -> pathlib.Path:
    return omen_config_dir() / "omen.yaml"


def discover_config_path(explicit: str | None) -> pathlib.Path:
    if explicit:
        return pathlib.Path(explicit).expanduser()

    default_path = default_config_path()
    if default_path.exists():
        return default_path

    cwd_cfg = REPO / "omen.yaml"
    if cwd_cfg.exists():
        return cwd_cfg

    return default_path


def as_mapping(value: Any) -> dict[str, Any]:
    return value if isinstance(value, dict) else {}


def load_config_file(path: pathlib.Path, warnings: list[str]) -> dict[str, Any]:
    if not path.exists():
        warnings.append(f"Config file not found at {path}; using OMEN defaults.")
        return {}

    try:
        raw = yaml.safe_load(path.read_text(encoding="utf-8")) or {}
    except Exception as exc:
        warnings.append(f"Failed to parse {path}: {exc}")
        return {}

    if not isinstance(raw, dict):
        warnings.append(f"Config at {path} is not a mapping; using OMEN defaults.")
        return {}
    return raw


def resolve_config(explicit: str | None, warnings: list[str]) -> ResolvedConfig:
    config_path = discover_config_path(explicit)
    raw = load_config_file(config_path, warnings)
    config_dir = config_path.parent

    storage = as_mapping(raw.get("storage"))
    backend = str(storage.get("backend", "sqlite")).strip().lower() or "sqlite"
    if backend not in {"sqlite", "postgres"}:
        warnings.append(f"Unknown storage.backend '{backend}', falling back to sqlite semantics.")
        backend = "sqlite"

    sqlite_cfg = as_mapping(storage.get("sqlite"))
    sqlite_raw = sqlite_cfg.get("path")
    if sqlite_raw:
        sqlite_path = pathlib.Path(str(sqlite_raw)).expanduser()
        if not sqlite_path.is_absolute():
            sqlite_path = config_dir / sqlite_path
    else:
        sqlite_path = config_dir / "omen.db"

    pg_cfg = as_mapping(storage.get("postgres"))
    postgres_url = pg_cfg.get("url")
    postgres_url = str(postgres_url).strip() if postgres_url else None
    postgres_schema = str(pg_cfg.get("schema", "omen")).strip() or "omen"

    timeout_raw = pg_cfg.get("connect_timeout_ms", 1500)
    try:
        connect_timeout_ms = max(100, int(timeout_raw))
    except (TypeError, ValueError):
        warnings.append(f"Invalid connect timeout '{timeout_raw}', using 1500ms.")
        connect_timeout_ms = 1500

    return ResolvedConfig(
        config_path=config_path,
        config_dir=config_dir,
        raw=raw,
        backend=backend,
        sqlite_path=sqlite_path,
        postgres_url=postgres_url,
        postgres_schema=postgres_schema,
        connect_timeout_ms=connect_timeout_ms,
    )


def validate_schema(schema: str) -> str:
    if not SCHEMA_RE.fullmatch(schema):
        raise ValueError(
            f"Invalid schema '{schema}'; only [A-Za-z0-9_] identifiers are allowed."
        )
    return schema


def pg_table(schema: str, table: str) -> str:
    return f'"{validate_schema(schema)}".{table}'


class PostgresRunner:
    def __init__(self, url: str, timeout_ms: int):
        self.url = url
        self.timeout_ms = timeout_ms
        self.mode = ""
        self._conn = None

    def __enter__(self) -> "PostgresRunner":
        try:
            import psycopg2  # type: ignore

            timeout_seconds = max(1, math.ceil(self.timeout_ms / 1000))
            self._conn = psycopg2.connect(self.url, connect_timeout=timeout_seconds)
            self.mode = "psycopg2"
            return self
        except ModuleNotFoundError:
            if not shutil.which("psql"):
                raise RuntimeError("Neither psycopg2 nor psql is available for Postgres access.")
            self.mode = "psql"
            return self

    def __exit__(self, exc_type, exc, tb) -> None:
        if self._conn is not None:
            self._conn.close()
            self._conn = None

    def fetchall(self, sql: str) -> list[tuple[Any, ...]]:
        if self.mode == "psycopg2":
            assert self._conn is not None
            cur = self._conn.cursor()
            cur.execute(sql)
            rows = cur.fetchall()
            cur.close()
            return rows
        if self.mode == "psql":
            return self._fetchall_psql(sql)
        raise RuntimeError("Postgres runner is not initialized.")

    def fetch_value(self, sql: str, default: Any = None) -> Any:
        rows = self.fetchall(sql)
        if not rows:
            return default
        row = rows[0]
        if not row:
            return default
        return row[0]

    def _fetchall_psql(self, sql: str) -> list[tuple[Any, ...]]:
        parts = urlparse(self.url)
        if parts.scheme not in {"postgres", "postgresql"}:
            raise RuntimeError("Unsupported Postgres URL format for psql fallback.")

        username = unquote(parts.username or os.environ.get("USER", ""))
        password = unquote(parts.password or "") if parts.password else None
        host = parts.hostname or "localhost"
        port = str(parts.port or 5432)
        database = unquote(parts.path.lstrip("/") or username or "postgres")
        query = parse_qs(parts.query)

        cmd = ["psql", "-X", "-A", "-F", "\t", "-q", "-t"]
        if host:
            cmd.extend(["-h", host])
        if port:
            cmd.extend(["-p", port])
        if username:
            cmd.extend(["-U", username])
        if database:
            cmd.extend(["-d", database])
        cmd.extend(["-c", sql])

        env = os.environ.copy()
        env["PGCONNECT_TIMEOUT"] = str(max(1, math.ceil(self.timeout_ms / 1000)))
        if password is not None:
            env["PGPASSWORD"] = password
        if query.get("sslmode"):
            env["PGSSLMODE"] = query["sslmode"][-1]

        completed = subprocess.run(
            cmd,
            check=False,
            capture_output=True,
            text=True,
            env=env,
        )
        if completed.returncode != 0:
            stderr = completed.stderr.strip()
            stdout = completed.stdout.strip()
            raise RuntimeError(stderr or stdout or "psql query failed")

        rows: list[tuple[Any, ...]] = []
        for raw_line in completed.stdout.splitlines():
            line = raw_line.rstrip("\n")
            if not line:
                continue
            rows.append(tuple(part if part != "" else None for part in line.split("\t")))
        return rows


def table_exists_sqlite(conn: sqlite3.Connection, table_name: str) -> bool:
    row = conn.execute(
        "SELECT 1 FROM sqlite_master WHERE type='table' AND name=? LIMIT 1",
        (table_name,),
    ).fetchone()
    return row is not None


def scalar_sqlite(conn: sqlite3.Connection, sql: str, default: int = 0) -> int:
    row = conn.execute(sql).fetchone()
    if row is None or row[0] is None:
        return default
    return int(row[0])


def fallback_filesystem() -> tuple[list[tuple[str, str]], dict[str, int], list[tuple[str, str]]]:
    import re as filesystem_re

    files: list[tuple[str, str]] = []
    loc_map: dict[str, int] = {}

    for path in sorted(REPO.glob("src/**/*.rs")):
        rel = str(path.relative_to(REPO))
        line_count = len(path.read_text(encoding="utf-8", errors="replace").splitlines())
        files.append((rel, "rust"))
        loc_map[rel] = line_count

    raw_edges: set[tuple[str, str]] = set()
    for path in sorted(REPO.glob("src/**/*.rs")):
        rel = str(path.relative_to(REPO))
        content = path.read_text(encoding="utf-8", errors="replace")
        for match in filesystem_re.finditer(r"use crate::([a-zA-Z0-9_:]+)", content):
            parts = match.group(1).split("::")
            candidate = "src/" + "/".join(parts[:2]) + ".rs"
            if (REPO / candidate).exists() and candidate != rel:
                raw_edges.add((rel, candidate))

    return files, loc_map, sorted(raw_edges)


def query_graph_postgres(
    resolved: ResolvedConfig, warnings: list[str]
) -> tuple[list[tuple[str, str]], dict[str, int], list[tuple[str, str]], str]:
    if not resolved.postgres_url:
        warnings.append(
            "storage.backend=postgres but storage.postgres.url is missing; using filesystem graph fallback."
        )
        return [], {}, [], "postgres-unconfigured"

    schema = validate_schema(resolved.postgres_schema)
    try:
        with PostgresRunner(resolved.postgres_url, resolved.connect_timeout_ms) as pg:
            files = [
                (str(path), str(lang))
                for path, lang in pg.fetchall(
                    f"SELECT path, lang FROM {pg_table(schema, 'graph_files')}"
                )
            ]
            loc_rows = pg.fetchall(
                f"SELECT file_path, MAX(end_line) FROM {pg_table(schema, 'graph_symbols')} GROUP BY file_path"
            )
            edge_rows = pg.fetchall(
                f"SELECT DISTINCT src_file, dst_file FROM {pg_table(schema, 'graph_edges')} "
                "WHERE src_file != dst_file"
            )
    except Exception as exc:
        warnings.append(f"Postgres graph query failed; using filesystem graph fallback: {exc}")
        return [], {}, [], "postgres-failed"

    loc_map = {str(file_path): int(end_line or 0) for file_path, end_line in loc_rows}
    raw_edges = [(str(src), str(dst)) for src, dst in edge_rows]
    return files, loc_map, raw_edges, "postgres"


def query_graph_sqlite(
    db_path: pathlib.Path, warnings: list[str]
) -> tuple[list[tuple[str, str]], dict[str, int], list[tuple[str, str]], str]:
    if not db_path.exists():
        warnings.append(f"SQLite graph DB not found at {db_path}; using filesystem graph fallback.")
        return [], {}, [], "sqlite-missing"

    try:
        conn = sqlite3.connect(str(db_path))
        try:
            if not table_exists_sqlite(conn, "graph_files"):
                warnings.append(f"SQLite graph tables are missing in {db_path}; using filesystem graph fallback.")
                return [], {}, [], "sqlite-no-graph"

            files = [
                (str(path), str(lang))
                for path, lang in conn.execute("SELECT path, lang FROM graph_files").fetchall()
            ]
            loc_rows = conn.execute(
                "SELECT file_path, MAX(end_line) FROM graph_symbols GROUP BY file_path"
            ).fetchall()
            edge_rows = conn.execute(
                "SELECT DISTINCT src_file, dst_file FROM graph_edges WHERE src_file != dst_file"
            ).fetchall()
        finally:
            conn.close()
    except Exception as exc:
        warnings.append(f"SQLite graph query failed; using filesystem graph fallback: {exc}")
        return [], {}, [], "sqlite-failed"

    loc_map = {str(file_path): int(end_line or 0) for file_path, end_line in loc_rows}
    raw_edges = [(str(src), str(dst)) for src, dst in edge_rows]
    return files, loc_map, raw_edges, "sqlite"


def build_activity_buckets(
    timestamps: list[dt.datetime], now: dt.datetime, bucket_minutes: int = 5, total_minutes: int = 180
) -> list[dict[str, Any]]:
    bucket_count = max(1, total_minutes // bucket_minutes)
    bucket_span = dt.timedelta(minutes=bucket_minutes)
    start = now - dt.timedelta(minutes=total_minutes)
    counts = [0 for _ in range(bucket_count)]

    for stamp in timestamps:
        if stamp is None or stamp < start or stamp > now:
            continue
        index = int((stamp - start).total_seconds() // bucket_span.total_seconds())
        index = max(0, min(bucket_count - 1, index))
        counts[index] += 1

    buckets = []
    for index, count in enumerate(counts):
        bucket_start = start + index * bucket_span
        buckets.append(
            {
                "at": isoformat_or_none(bucket_start),
                "label": bucket_start.strftime("%H:%M"),
                "count": count,
            }
        )
    return buckets


def empty_runtime(source: str, location: str | None) -> dict[str, Any]:
    return {
        "source": source,
        "location": location,
        "available": False,
        "session_count": 0,
        "active_session_count": 0,
        "message_count": 0,
        "messages_last_5m": 0,
        "messages_last_hour": 0,
        "last_message_at": None,
        "recent_sessions": [],
        "activity_buckets": [],
    }


def build_runtime_snapshot(
    source: str,
    location: str | None,
    session_count: Any,
    message_count: Any,
    message_rows: list[tuple[Any, ...]],
    session_rows: list[tuple[Any, ...]],
) -> dict[str, Any]:
    runtime = empty_runtime(source, location)
    runtime["available"] = True
    runtime["session_count"] = int(session_count or 0)
    runtime["message_count"] = int(message_count or 0)

    timestamps = [stamp for stamp in (parse_timestamp(row[0]) for row in message_rows) if stamp]
    now = dt.datetime.now(dt.timezone.utc)
    runtime["last_message_at"] = isoformat_or_none(max(timestamps) if timestamps else None)
    runtime["messages_last_5m"] = sum(
        1 for stamp in timestamps if stamp >= now - dt.timedelta(minutes=5)
    )
    runtime["messages_last_hour"] = sum(
        1 for stamp in timestamps if stamp >= now - dt.timedelta(hours=1)
    )
    runtime["activity_buckets"] = build_activity_buckets(timestamps, now)

    session_entries = []
    for session_id, name, model, session_message_count, last_activity in session_rows:
        parsed_last = parse_timestamp(last_activity)
        session_entries.append(
            {
                "id": str(session_id),
                "name": str(name),
                "model": str(model or ""),
                "message_count": int(session_message_count or 0),
                "last_activity_at": isoformat_or_none(parsed_last),
                "_last_activity": parsed_last or dt.datetime.fromtimestamp(0, tz=dt.timezone.utc),
            }
        )

    session_entries.sort(key=lambda entry: entry["_last_activity"], reverse=True)
    runtime["recent_sessions"] = [
        {
            "id": entry["id"],
            "name": entry["name"],
            "model": entry["model"],
            "message_count": entry["message_count"],
            "last_activity_at": entry["last_activity_at"],
        }
        for entry in session_entries[:6]
    ]
    runtime["active_session_count"] = sum(
        1
        for entry in session_entries
        if entry["_last_activity"] >= now - dt.timedelta(minutes=30)
    )

    return runtime


def query_runtime_sqlite(db_path: pathlib.Path, warnings: list[str]) -> dict[str, Any]:
    runtime = empty_runtime("sqlite", str(db_path))

    if not db_path.exists():
        warnings.append(f"Runtime DB not found at {db_path}; session heartbeat is unavailable.")
        return runtime

    try:
        conn = sqlite3.connect(str(db_path))
        try:
            if not table_exists_sqlite(conn, "sessions") or not table_exists_sqlite(conn, "messages"):
                warnings.append(f"Runtime tables are missing in {db_path}; session heartbeat is unavailable.")
                return runtime

            session_count = scalar_sqlite(conn, "SELECT COUNT(*) FROM sessions")
            message_count = scalar_sqlite(conn, "SELECT COUNT(*) FROM messages")

            message_rows = conn.execute(
                "SELECT timestamp FROM messages ORDER BY timestamp DESC LIMIT 2000"
            ).fetchall()
            session_rows = conn.execute(
                """
                SELECT
                    s.id,
                    s.name,
                    COALESCE(s.model, ''),
                    COUNT(m.id) AS message_count,
                    COALESCE(MAX(m.timestamp), s.created_at) AS last_activity
                FROM sessions s
                LEFT JOIN messages m ON m.session_id = s.id
                GROUP BY s.id, s.name, s.model, s.created_at
                """
            ).fetchall()
            runtime = build_runtime_snapshot(
                source="sqlite",
                location=str(db_path),
                session_count=session_count,
                message_count=message_count,
                message_rows=message_rows,
                session_rows=session_rows,
            )
        finally:
            conn.close()
    except Exception as exc:
        warnings.append(f"Runtime SQLite query failed at {db_path}: {exc}")

    return runtime


def query_runtime_postgres(resolved: ResolvedConfig, warnings: list[str]) -> dict[str, Any]:
    runtime = empty_runtime("postgres", resolved.postgres_schema)
    if not resolved.postgres_url:
        warnings.append("Postgres runtime probe skipped because storage.postgres.url is missing.")
        return runtime

    schema = validate_schema(resolved.postgres_schema)
    try:
        with PostgresRunner(resolved.postgres_url, resolved.connect_timeout_ms) as pg:
            session_count = pg.fetch_value(
                f"SELECT COUNT(*) FROM {pg_table(schema, 'sessions')}",
                default=0,
            )
            message_count = pg.fetch_value(
                f"SELECT COUNT(*) FROM {pg_table(schema, 'messages')}",
                default=0,
            )
            message_rows = pg.fetchall(
                f"SELECT timestamp FROM {pg_table(schema, 'messages')} ORDER BY timestamp DESC LIMIT 2000"
            )
            session_rows = pg.fetchall(
                f"""
                SELECT
                    s.id,
                    s.name,
                    COALESCE(s.model, ''),
                    COUNT(m.id) AS message_count,
                    COALESCE(MAX(m.timestamp), s.created_at) AS last_activity
                FROM {pg_table(schema, 'sessions')} s
                LEFT JOIN {pg_table(schema, 'messages')} m ON m.session_id = s.id
                GROUP BY s.id, s.name, s.model, s.created_at
                """
            )
            runtime = build_runtime_snapshot(
                source="postgres",
                location=f"{schema}@postgres",
                session_count=session_count,
                message_count=message_count,
                message_rows=message_rows,
                session_rows=session_rows,
            )
    except Exception as exc:
        warnings.append(f"Postgres runtime probe failed; falling back to fresher local data if available: {exc}")

    return runtime


def runtime_score(runtime: dict[str, Any], preferred_source: str) -> tuple[int, int, float, int, int]:
    last_message = parse_timestamp(runtime.get("last_message_at"))
    freshness = last_message.timestamp() if last_message else -1.0
    return (
        1 if runtime.get("available") else 0,
        1 if freshness >= 0 else 0,
        freshness,
        int(runtime.get("message_count", 0)),
        int(runtime.get("session_count", 0)) + (1 if runtime.get("source") == preferred_source else 0),
    )


def choose_runtime_stream(resolved: ResolvedConfig, warnings: list[str]) -> dict[str, Any]:
    candidates = [query_runtime_sqlite(resolved.sqlite_path, warnings)]
    if resolved.backend == "postgres" and resolved.postgres_url:
        candidates.append(query_runtime_postgres(resolved, warnings))
    return max(candidates, key=lambda candidate: runtime_score(candidate, resolved.backend))


def layer_key_for(path: str) -> str:
    for prefix in LAYER_ORDER:
        if path.startswith(prefix):
            return prefix
    return DEFAULT_LAYER_KEY


def color_for(path: str) -> str:
    layer_key = layer_key_for(path)
    return LAYER_COLORS.get(layer_key, DEFAULT_COLOR)


def label_for(layer_key: str) -> str:
    return LAYER_LABELS.get(layer_key, DEFAULT_LAYER_LABEL)


def infer_structural_links(
    node_ids: set[str],
    degree_map: dict[str, int],
) -> list[dict[str, str]]:
    by_dir: dict[str, list[str]] = {}
    for node_id in sorted(node_ids):
        parent = str(pathlib.PurePosixPath(node_id).parent)
        by_dir.setdefault(parent, []).append(node_id)

    root_hub = next(
        (candidate for candidate in ("src/main.rs", "src/lib.rs", "src/mod.rs") if candidate in node_ids),
        None,
    )
    inferred: set[tuple[str, str, str]] = set()

    def add(src: str, dst: str, reason: str) -> None:
        if src == dst or src not in node_ids or dst not in node_ids:
            return
        if degree_map.get(src, 0) > 0 and degree_map.get(dst, 0) > 0:
            return
        inferred.add((src, dst, reason))

    for node_id in sorted(node_ids):
        pure = pathlib.PurePosixPath(node_id)
        name = pure.name
        parent = str(pure.parent)
        mod_peer = str(pure.parent / "mod.rs")

        if name == "mod.rs":
            for sibling in by_dir.get(parent, []):
                if sibling != node_id:
                    add(node_id, sibling, "module")

            parent_file = str(pure.parent.parent / f"{pure.parent.name}.rs")
            add(parent_file, node_id, "module")
            if degree_map.get(node_id, 0) == 0 and root_hub and node_id != root_hub:
                add(root_hub, node_id, "root")
        else:
            if mod_peer in node_ids:
                add(mod_peer, node_id, "module")
                add(node_id, mod_peer, "module")

        module_dir_prefix = str(pure.with_suffix(""))
        child_prefix = module_dir_prefix + "/"
        for candidate in node_ids:
            if candidate.startswith(child_prefix):
                add(node_id, candidate, "module")

        if name.endswith("_tests.rs"):
            base_file = str(pure.with_name(name[:-9] + ".rs"))
            add(node_id, base_file, "tests")
            add(base_file, node_id, "tests")

        if pure.parent.name.endswith("_tests"):
            base_name = pure.parent.name[:-6]
            base_file = str(pure.parent.parent / f"{base_name}.rs")
            add(node_id, base_file, "tests")
            add(base_file, node_id, "tests")

        if degree_map.get(node_id, 0) == 0 and root_hub and node_id != root_hub and parent == "src":
            add(root_hub, node_id, "root")

    return [
        {"source": src, "target": dst, "kind": "structural", "reason": reason}
        for src, dst, reason in sorted(inferred)
    ]


def build_graph(
    files: list[tuple[str, str]],
    loc_map: dict[str, int],
    raw_edges: list[tuple[str, str]],
) -> tuple[dict[str, Any], list[dict[str, Any]], list[dict[str, Any]]]:
    nodes_by_id: dict[str, dict[str, Any]] = {}
    layer_stats: dict[str, dict[str, Any]] = {
        layer_key: {
            "key": layer_key,
            "label": label_for(layer_key),
            "color": LAYER_COLORS[layer_key],
            "node_count": 0,
            "loc_total": 0,
        }
        for layer_key in LAYER_ORDER
    }
    layer_stats[DEFAULT_LAYER_KEY] = {
        "key": DEFAULT_LAYER_KEY,
        "label": DEFAULT_LAYER_LABEL,
        "color": DEFAULT_COLOR,
        "node_count": 0,
        "loc_total": 0,
    }

    for path, _lang in files:
        path = str(path)
        if not path.startswith("src/"):
            continue
        loc = int(loc_map.get(path, 50) or 50)
        layer_key = layer_key_for(path)
        node = {
            "id": path,
            "path": path,
            "name": path.replace("src/", "", 1),
            "layer_key": layer_key,
            "layer_label": label_for(layer_key),
            "color": color_for(path),
            "loc": loc,
            "degree": 0,
            "inbound": 0,
            "outbound": 0,
            "val": 4.0,
        }
        nodes_by_id[path] = node
        layer_stats[layer_key]["node_count"] += 1
        layer_stats[layer_key]["loc_total"] += loc

    link_set: set[tuple[str, str]] = set()
    links: list[dict[str, str]] = []
    for src, dst in raw_edges:
        src = str(src)
        dst = str(dst)
        if src == dst or src not in nodes_by_id or dst not in nodes_by_id:
            continue
        key = (src, dst)
        if key in link_set:
            continue
        link_set.add(key)
        links.append({"source": src, "target": dst, "kind": "semantic", "reason": "graph"})
        nodes_by_id[src]["outbound"] += 1
        nodes_by_id[dst]["inbound"] += 1

    inferred_links = infer_structural_links(
        set(nodes_by_id.keys()),
        {node_id: node["inbound"] + node["outbound"] for node_id, node in nodes_by_id.items()},
    )
    for link in inferred_links:
        src = link["source"]
        dst = link["target"]
        key = (src, dst)
        if key in link_set:
            continue
        link_set.add(key)
        links.append(link)
        nodes_by_id[src]["outbound"] += 1
        nodes_by_id[dst]["inbound"] += 1

    for node in nodes_by_id.values():
        node["degree"] = node["inbound"] + node["outbound"]
    max_loc = max((node["loc"] for node in nodes_by_id.values()), default=1)
    max_degree = max((node["degree"] for node in nodes_by_id.values()), default=1)
    loc_scale = math.log1p(max_loc) or 1.0
    degree_scale = math.log1p(max_degree) or 1.0

    for node in nodes_by_id.values():
        loc_score = math.log1p(node["loc"]) / loc_scale
        degree_score = math.log1p(node["degree"]) / degree_scale if max_degree > 0 else 0.0
        size_score = 0.55 * loc_score + 0.45 * degree_score
        node["size_loc_score"] = round(loc_score, 4)
        node["size_degree_score"] = round(degree_score, 4)
        node["size_score"] = round(size_score, 4)
        node["val"] = round(4.0 + size_score * 8.0, 2)

    nodes = sorted(nodes_by_id.values(), key=lambda node: (node["layer_key"], node["path"]))
    layers = [
        layer_stats[layer_key]
        for layer_key in [*LAYER_ORDER, DEFAULT_LAYER_KEY]
        if layer_stats[layer_key]["node_count"] > 0
    ]
    leaders = sorted(
        nodes,
        key=lambda node: (node["degree"], node["loc"], node["path"]),
        reverse=True,
    )[:8]
    leaders = [
        {
            "id": node["id"],
            "name": node["name"],
            "loc": node["loc"],
            "degree": node["degree"],
            "layer_key": node["layer_key"],
            "layer_label": node["layer_label"],
            "color": node["color"],
        }
        for node in leaders
    ]

    graph = {
        "nodes": nodes,
        "links": links,
        "node_count": len(nodes),
        "link_count": len(links),
    }
    return graph, layers, leaders


def heartbeat_state(runtime: dict[str, Any]) -> str:
    if runtime["messages_last_5m"] > 0:
        return "hot"
    last_message = parse_timestamp(runtime["last_message_at"])
    if last_message and last_message >= dt.datetime.now(dt.timezone.utc) - dt.timedelta(minutes=30):
        return "warm"
    if runtime["message_count"] > 0:
        return "idle"
    return "cold"


def build_state(config_override: str | None, refresh_ms: int) -> dict[str, Any]:
    warnings: list[str] = []
    resolved = resolve_config(config_override, warnings)

    if resolved.backend == "postgres":
        files, loc_map, raw_edges, graph_source = query_graph_postgres(resolved, warnings)
    else:
        files, loc_map, raw_edges, graph_source = query_graph_sqlite(resolved.sqlite_path, warnings)

    if not files:
        files, loc_map, raw_edges = fallback_filesystem()
        graph_source = "filesystem"

    graph, layers, leaders = build_graph(files, loc_map, raw_edges)
    runtime = choose_runtime_stream(resolved, warnings)

    note = "graph follows storage.backend; runtime heartbeat follows the freshest available session stream"
    if resolved.backend == "sqlite":
        note = "graph and runtime heartbeat both use the local sqlite store"

    return {
        "meta": {
            "title": "OMEN AUX 0002 // LIFE VIZ",
            "generated_at": isoformat_or_none(dt.datetime.now(dt.timezone.utc)),
            "config_path": str(resolved.config_path),
            "config_backend": resolved.backend,
            "graph_source": graph_source,
            "runtime_source": runtime["source"],
            "refresh_ms": refresh_ms,
            "note": note,
            "repo_path": str(REPO),
            "heartbeat": heartbeat_state(runtime),
            "warnings": warnings[:6],
        },
        "graph": graph,
        "layers": layers,
        "leaders": leaders,
        "runtime": runtime,
    }


def json_for_html(data: Any) -> str:
    return json.dumps(data, separators=(",", ":"), ensure_ascii=True).replace("</", "<\\/")


HTML_TEMPLATE = r"""<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>OMEN AUX 0002 // Life Viz</title>
  <style>
    :root {
      --bg-0: #040814;
      --bg-1: #0a1021;
      --panel: rgba(8, 15, 32, 0.72);
      --panel-strong: rgba(8, 15, 32, 0.88);
      --border: rgba(109, 238, 255, 0.22);
      --text: #e8fbff;
      --muted: #8aa9bc;
      --accent: #4af7ff;
      --accent-warm: #ffb74d;
      --danger: #ff5a78;
      --shadow: 0 22px 60px rgba(0, 0, 0, 0.35);
    }

    * { box-sizing: border-box; }

    html, body {
      width: 100%;
      height: 100%;
      margin: 0;
      overflow: hidden;
      color: var(--text);
      background:
        radial-gradient(circle at top, rgba(74, 247, 255, 0.09), transparent 30%),
        radial-gradient(circle at 20% 80%, rgba(255, 93, 172, 0.08), transparent 28%),
        radial-gradient(circle at 80% 20%, rgba(255, 183, 77, 0.08), transparent 25%),
        linear-gradient(180deg, var(--bg-1), var(--bg-0));
      font-family: "Space Mono", "IBM Plex Mono", "JetBrains Mono", ui-monospace, monospace;
      letter-spacing: 0.01em;
    }

    body::before {
      content: "";
      position: fixed;
      inset: 0;
      pointer-events: none;
      background:
        linear-gradient(rgba(255, 255, 255, 0.02) 1px, transparent 1px),
        linear-gradient(90deg, rgba(255, 255, 255, 0.018) 1px, transparent 1px);
      background-size: 56px 56px;
      opacity: 0.18;
      mix-blend-mode: screen;
    }

    #scene {
      position: fixed;
      inset: 0;
      width: 100vw;
      height: 100vh;
      display: block;
      cursor: crosshair;
    }

    .scanlines {
      position: fixed;
      inset: 0;
      pointer-events: none;
      background: repeating-linear-gradient(
        to bottom,
        rgba(255, 255, 255, 0.022),
        rgba(255, 255, 255, 0.022) 1px,
        transparent 1px,
        transparent 4px
      );
      opacity: 0.12;
      mix-blend-mode: screen;
    }

    .vignette {
      position: fixed;
      inset: 0;
      pointer-events: none;
      background:
        radial-gradient(circle at center, transparent 45%, rgba(0, 0, 0, 0.22) 100%),
        radial-gradient(circle at center, rgba(0, 0, 0, 0) 55%, rgba(0, 0, 0, 0.45) 100%);
    }

    .hud {
      position: fixed;
      background: var(--panel);
      border: 1px solid var(--border);
      border-radius: 20px;
      backdrop-filter: blur(18px);
      box-shadow: var(--shadow);
      overflow: hidden;
      transition: opacity 160ms ease, transform 160ms ease;
    }

    .hud::before {
      content: "";
      position: absolute;
      inset: 0;
      border-radius: inherit;
      padding: 1px;
      background: linear-gradient(135deg, rgba(74, 247, 255, 0.22), rgba(255, 183, 77, 0.18), transparent 60%);
      -webkit-mask:
        linear-gradient(#fff 0 0) content-box,
        linear-gradient(#fff 0 0);
      -webkit-mask-composite: xor;
      mask-composite: exclude;
      pointer-events: none;
    }

    .panel-inner {
      position: relative;
      padding: 18px 20px;
    }

    .hero {
      top: 22px;
      left: 22px;
      width: min(420px, calc(100vw - 44px));
      min-height: 190px;
    }

    .layers {
      top: 22px;
      right: 22px;
      width: min(360px, calc(100vw - 44px));
      max-height: calc(100vh - 44px);
    }

    .pulse {
      left: 22px;
      bottom: 22px;
      width: min(540px, calc(100vw - 44px));
      min-height: 240px;
    }

    .focus {
      right: 22px;
      bottom: 22px;
      width: min(380px, calc(100vw - 44px));
      min-height: 240px;
    }

    .eyebrow {
      font-size: 11px;
      letter-spacing: 0.18em;
      color: var(--accent);
      opacity: 0.95;
      text-transform: uppercase;
    }

    h1 {
      margin: 10px 0 8px;
      font-size: clamp(28px, 4vw, 38px);
      line-height: 1;
      letter-spacing: 0.06em;
      text-transform: uppercase;
    }

    .subline {
      color: var(--muted);
      font-size: 12px;
      line-height: 1.6;
      max-width: 52ch;
    }

    .chips {
      display: flex;
      flex-wrap: wrap;
      gap: 8px;
      margin-top: 14px;
    }

    .chip {
      display: inline-flex;
      align-items: center;
      gap: 8px;
      border: 1px solid rgba(255, 255, 255, 0.09);
      border-radius: 999px;
      padding: 7px 12px;
      font-size: 11px;
      color: var(--text);
      background: rgba(255, 255, 255, 0.04);
      text-transform: uppercase;
      letter-spacing: 0.08em;
    }

    .chip::before {
      content: "";
      width: 7px;
      height: 7px;
      border-radius: 50%;
      background: var(--accent);
      box-shadow: 0 0 16px currentColor;
    }

    .stats-grid {
      display: grid;
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 10px;
      margin-top: 18px;
    }

    .stat {
      padding: 12px 14px;
      border-radius: 16px;
      background: rgba(255, 255, 255, 0.03);
      border: 1px solid rgba(255, 255, 255, 0.05);
    }

    .stat-label {
      font-size: 10px;
      text-transform: uppercase;
      letter-spacing: 0.12em;
      color: var(--muted);
    }

    .stat-value {
      margin-top: 7px;
      font-size: 22px;
      font-weight: 700;
      letter-spacing: 0.03em;
    }

    .section-title {
      display: flex;
      align-items: center;
      justify-content: space-between;
      margin-bottom: 12px;
      font-size: 11px;
      color: var(--muted);
      letter-spacing: 0.16em;
      text-transform: uppercase;
    }

    .rows {
      display: grid;
      gap: 10px;
    }

    .row {
      display: grid;
      grid-template-columns: auto 1fr auto;
      align-items: center;
      gap: 10px;
      padding: 10px 12px;
      border-radius: 14px;
      background: rgba(255, 255, 255, 0.028);
      border: 1px solid rgba(255, 255, 255, 0.05);
    }

    .row-dot {
      width: 10px;
      height: 10px;
      border-radius: 50%;
      box-shadow: 0 0 14px currentColor;
    }

    .row-main {
      min-width: 0;
    }

    .row-title {
      font-size: 12px;
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
    }

    .row-sub {
      margin-top: 4px;
      font-size: 10px;
      color: var(--muted);
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
    }

    .row-sub.wrap {
      white-space: normal;
      overflow: visible;
      text-overflow: clip;
      word-break: break-word;
      line-height: 1.45;
    }

    .row-value {
      font-size: 13px;
      color: var(--accent-warm);
      text-align: right;
      white-space: nowrap;
    }

    .warning-stack {
      display: grid;
      gap: 8px;
      margin-top: 14px;
    }

    .warning {
      padding: 9px 12px;
      border-radius: 12px;
      border: 1px solid rgba(255, 90, 120, 0.18);
      background: rgba(255, 90, 120, 0.08);
      color: #ffd4dc;
      font-size: 11px;
      line-height: 1.5;
    }

    #sparkline {
      width: 100%;
      height: 92px;
      margin: 8px 0 12px;
    }

    .focus-block {
      display: grid;
      gap: 10px;
    }

    .focus-title {
      font-size: 18px;
      line-height: 1.2;
      word-break: break-word;
    }

    .focus-meta {
      display: flex;
      flex-wrap: wrap;
      gap: 8px;
    }

    .focus-chip {
      padding: 7px 10px;
      border-radius: 999px;
      font-size: 10px;
      color: var(--muted);
      background: rgba(255, 255, 255, 0.04);
      border: 1px solid rgba(255, 255, 255, 0.05);
      text-transform: uppercase;
      letter-spacing: 0.08em;
    }

    .footer-note {
      position: fixed;
      left: 50%;
      bottom: 18px;
      transform: translateX(-50%);
      padding: 8px 14px;
      border-radius: 999px;
      background: rgba(4, 9, 20, 0.65);
      border: 1px solid rgba(74, 247, 255, 0.12);
      color: var(--muted);
      font-size: 11px;
      letter-spacing: 0.08em;
      backdrop-filter: blur(10px);
      pointer-events: none;
      text-transform: uppercase;
      white-space: nowrap;
      transition: opacity 160ms ease, transform 160ms ease;
    }

    .mono {
      font-family: "Space Mono", "IBM Plex Mono", "JetBrains Mono", ui-monospace, monospace;
    }

    .control-bar {
      position: fixed;
      top: 22px;
      left: 50%;
      transform: translateX(-50%);
      display: flex;
      gap: 10px;
      z-index: 20;
      padding: 10px;
      border-radius: 999px;
      background: rgba(4, 9, 20, 0.62);
      border: 1px solid rgba(74, 247, 255, 0.14);
      backdrop-filter: blur(12px);
      box-shadow: var(--shadow);
    }

    .control-btn {
      appearance: none;
      border: 1px solid rgba(255, 255, 255, 0.08);
      background: rgba(255, 255, 255, 0.045);
      color: var(--text);
      border-radius: 999px;
      padding: 8px 12px;
      font: inherit;
      font-size: 11px;
      letter-spacing: 0.08em;
      text-transform: uppercase;
      cursor: pointer;
      transition: background 140ms ease, border-color 140ms ease, color 140ms ease;
    }

    .control-btn:hover,
    .control-btn:focus-visible {
      background: rgba(74, 247, 255, 0.12);
      border-color: rgba(74, 247, 255, 0.28);
      outline: none;
    }

    .panel-min-btn {
      position: absolute;
      top: 10px;
      right: 10px;
      z-index: 3;
      appearance: none;
      border: 1px solid rgba(255, 255, 255, 0.08);
      background: rgba(255, 255, 255, 0.045);
      color: var(--text);
      border-radius: 999px;
      padding: 6px 10px;
      font: inherit;
      font-size: 10px;
      letter-spacing: 0.08em;
      text-transform: uppercase;
      cursor: pointer;
    }

    .panel-min-btn:hover,
    .panel-min-btn:focus-visible {
      background: rgba(74, 247, 255, 0.12);
      border-color: rgba(74, 247, 255, 0.28);
      outline: none;
    }

    .hud.minimized {
      width: auto !important;
      min-height: 0 !important;
      max-height: none !important;
    }

    .hud.minimized .panel-inner {
      display: none;
    }

    .hud.minimized .panel-min-btn {
      position: static;
      margin: 10px 12px;
      display: inline-flex;
      align-items: center;
      justify-content: center;
    }

    body.hud-hidden .hud,
    body.hud-hidden .footer-note {
      opacity: 0;
      transform: translateY(8px);
      pointer-events: none;
    }

    #hoverTag {
      position: fixed;
      display: none;
      pointer-events: none;
      z-index: 25;
      padding: 8px 10px;
      border-radius: 12px;
      background: rgba(5, 11, 23, 0.94);
      border: 1px solid rgba(74, 247, 255, 0.18);
      box-shadow: var(--shadow);
      color: var(--text);
      font-size: 11px;
      line-height: 1.35;
      max-width: 280px;
    }

    #hoverTag .path {
      margin-top: 3px;
      color: var(--muted);
      font-size: 10px;
      word-break: break-word;
    }

    #hoverTag .detail {
      margin-top: 6px;
      color: var(--text);
      font-size: 10px;
      line-height: 1.45;
      opacity: 0.9;
    }

    @media (max-width: 1080px) {
      .hero, .layers, .pulse, .focus {
        width: calc(100vw - 24px);
        left: 12px;
        right: 12px;
      }

      .hero { top: 12px; }
      .layers { top: 236px; max-height: 34vh; }
      .pulse { bottom: 12px; min-height: 214px; }
      .focus {
        display: none;
      }

      .footer-note {
        bottom: 10px;
        max-width: calc(100vw - 24px);
        white-space: normal;
        text-align: center;
      }

      .control-bar {
        top: auto;
        bottom: 56px;
        width: calc(100vw - 24px);
        justify-content: center;
        flex-wrap: wrap;
      }
    }
  </style>
</head>
<body>
  <canvas id="scene"></canvas>
  <div class="scanlines"></div>
  <div class="vignette"></div>
  <div id="hoverTag"></div>
  <div class="control-bar">
    <button class="control-btn" id="toggleHudBtn" type="button">Hide Panels [H]</button>
    <button class="control-btn" id="frameBtn" type="button">Fit View [F]</button>
    <button class="control-btn" id="clearFocusBtn" type="button">Clear Focus [Esc]</button>
  </div>

  <section class="hud hero" data-panel-id="hero" data-panel-title="Life Viz">
    <button class="panel-min-btn" type="button" data-panel-toggle>_</button>
    <div class="panel-inner">
      <div class="eyebrow">ADR AUX 0002</div>
      <h1>Life Viz</h1>
      <div class="subline" id="note"></div>
      <div class="chips" id="chips"></div>
      <div class="stats-grid" id="stats"></div>
      <div class="warning-stack" id="warnings"></div>
    </div>
  </section>

  <section class="hud layers" data-panel-id="layers" data-panel-title="Layer Matrix">
    <button class="panel-min-btn" type="button" data-panel-toggle>_</button>
    <div class="panel-inner">
      <div class="section-title">
        <span>Layer Matrix</span>
        <span id="layerSummary"></span>
      </div>
      <div class="rows" id="layerRows"></div>
      <div class="section-title" style="margin-top: 16px;">
        <span>Graph Hotspots</span>
        <span id="leaderSummary"></span>
      </div>
      <div class="rows" id="leaderRows"></div>
    </div>
  </section>

  <section class="hud pulse" data-panel-id="pulse" data-panel-title="Pulse Stream">
    <button class="panel-min-btn" type="button" data-panel-toggle>_</button>
    <div class="panel-inner">
      <div class="section-title">
        <span>Pulse Stream</span>
        <span id="pulseSummary"></span>
      </div>
      <svg id="sparkline" viewBox="0 0 520 92" preserveAspectRatio="none"></svg>
      <div class="section-title">
        <span>Lane Probe</span>
        <span id="probeSummary"></span>
      </div>
      <div class="rows" id="pulseRows"></div>
      <div class="section-title">
        <span>Recent Sessions</span>
        <span id="sessionSummary"></span>
      </div>
      <div class="rows" id="sessionRows"></div>
    </div>
  </section>

  <section class="hud focus" data-panel-id="focus" data-panel-title="Focus">
    <button class="panel-min-btn" type="button" data-panel-toggle>_</button>
    <div class="panel-inner">
      <div class="section-title">
        <span>Node Focus</span>
        <span id="focusSummary"></span>
      </div>
      <div class="focus-block" id="focusPanel"></div>
    </div>
  </section>

  <div class="footer-note">drag to orbit · ctrl+drag pans · wheel zooms · wasd pans · hover labels · click locks</div>

  <script>
    const INITIAL_STATE = __INITIAL_STATE__;
    const LIVE_ENABLED = __LIVE_ENABLED__;
    const REFRESH_MS = __REFRESH_MS__;

    const canvas = document.getElementById("scene");
    const ctx = canvas.getContext("2d");
    const noteEl = document.getElementById("note");
    const chipsEl = document.getElementById("chips");
    const statsEl = document.getElementById("stats");
    const warningsEl = document.getElementById("warnings");
    const layerSummaryEl = document.getElementById("layerSummary");
    const layerRowsEl = document.getElementById("layerRows");
    const leaderSummaryEl = document.getElementById("leaderSummary");
    const leaderRowsEl = document.getElementById("leaderRows");
    const pulseSummaryEl = document.getElementById("pulseSummary");
    const probeSummaryEl = document.getElementById("probeSummary");
    const pulseRowsEl = document.getElementById("pulseRows");
    const sessionSummaryEl = document.getElementById("sessionSummary");
    const sessionRowsEl = document.getElementById("sessionRows");
    const sparklineEl = document.getElementById("sparkline");
    const focusSummaryEl = document.getElementById("focusSummary");
    const focusPanelEl = document.getElementById("focusPanel");
    const toggleHudBtn = document.getElementById("toggleHudBtn");
    const frameBtn = document.getElementById("frameBtn");
    const clearFocusBtn = document.getElementById("clearFocusBtn");
    const hoverTagEl = document.getElementById("hoverTag");
    const panelEls = Array.from(document.querySelectorAll(".hud"));
    const panelToggleEls = Array.from(document.querySelectorAll("[data-panel-toggle]"));

    const sim = {
      nodes: [],
      links: [],
      pulses: [],
      stars: [],
      pointer: { x: 0, y: 0, inside: false },
      dragging: false,
      dragMode: null,
      dragStart: null,
      yaw: 0.44,
      pitch: -0.28,
      zoom: 1.0,
      panX: 0,
      panY: 0,
      hoverId: null,
      hoverPulseKey: null,
      lockedId: null,
      selectedPulseKey: null,
      hudVisible: true,
      userAdjustedView: false,
      panelMinimized: {},
      lastFrame: performance.now(),
      lastHud: 0,
      liveStatus: LIVE_ENABLED ? "live" : "snapshot",
      lastFetchAt: null,
      lastError: ""
    };

    let currentState = null;

    function clamp(value, min, max) {
      return Math.max(min, Math.min(max, value));
    }

    function lerp(start, end, amount) {
      return start + (end - start) * amount;
    }

    function hashString(text) {
      let hash = 2166136261;
      for (let index = 0; index < text.length; index += 1) {
        hash ^= text.charCodeAt(index);
        hash = Math.imul(hash, 16777619);
      }
      return hash >>> 0;
    }

    function unitFloat(text, salt = "") {
      return (hashString(text + "|" + salt) % 1000000) / 1000000;
    }

    function formatNumber(value) {
      return new Intl.NumberFormat().format(value || 0);
    }

    function escapeHtml(text) {
      return String(text || "")
        .replace(/&/g, "&amp;")
        .replace(/</g, "&lt;")
        .replace(/>/g, "&gt;")
        .replace(/"/g, "&quot;");
    }

    function hexToRgba(hex, alpha) {
      const raw = hex.replace("#", "");
      const normalized = raw.length === 3
        ? raw.split("").map((char) => char + char).join("")
        : raw;
      const red = parseInt(normalized.slice(0, 2), 16);
      const green = parseInt(normalized.slice(2, 4), 16);
      const blue = parseInt(normalized.slice(4, 6), 16);
      return "rgba(" + red + "," + green + "," + blue + "," + alpha + ")";
    }

    function relativeTime(isoText) {
      if (!isoText) {
        return "never";
      }
      const timestamp = Date.parse(isoText);
      if (Number.isNaN(timestamp)) {
        return "unknown";
      }
      const deltaSeconds = Math.max(0, Math.round((Date.now() - timestamp) / 1000));
      if (deltaSeconds < 60) {
        return deltaSeconds + "s ago";
      }
      const minutes = Math.round(deltaSeconds / 60);
      if (minutes < 60) {
        return minutes + "m ago";
      }
      const hours = Math.round(minutes / 60);
      if (hours < 48) {
        return hours + "h ago";
      }
      return Math.round(hours / 24) + "d ago";
    }

    function heartbeatLabel() {
      const state = currentState?.meta?.heartbeat || "cold";
      if (state === "hot") return "pulse hot";
      if (state === "warm") return "pulse warm";
      if (state === "idle") return "pulse idle";
      return "pulse cold";
    }

    function createStars(count) {
      const stars = [];
      for (let index = 0; index < count; index += 1) {
        stars.push({
          x: Math.random(),
          y: Math.random(),
          size: 0.3 + Math.random() * 1.8,
          depth: 0.2 + Math.random() * 1.2
        });
      }
      return stars;
    }

    function resizeCanvas() {
      const ratio = Math.min(window.devicePixelRatio || 1, 2);
      canvas.width = Math.floor(window.innerWidth * ratio);
      canvas.height = Math.floor(window.innerHeight * ratio);
      canvas.style.width = window.innerWidth + "px";
      canvas.style.height = window.innerHeight + "px";
      ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
    }

    function rotatePoint(x, y, z, yaw, pitch) {
      const cosYaw = Math.cos(yaw);
      const sinYaw = Math.sin(yaw);
      const x1 = x * cosYaw - z * sinYaw;
      const z1 = x * sinYaw + z * cosYaw;
      const cosPitch = Math.cos(pitch);
      const sinPitch = Math.sin(pitch);
      const y1 = y * cosPitch - z1 * sinPitch;
      const z2 = y * sinPitch + z1 * cosPitch;
      return { x: x1, y: y1, z: z2 };
    }

    function projectVector(x, y, z, zoomFactor) {
      const rotated = rotatePoint(x, y, z, sim.yaw, sim.pitch);
      const perspective = 980;
      const depth = 900 + rotated.z;
      const scale = clamp((perspective / Math.max(260, depth)) * zoomFactor, 0.015, 18);
      const screenX = window.innerWidth * 0.5 + sim.panX + rotated.x * scale;
      const screenY = window.innerHeight * 0.52 + sim.panY + rotated.y * scale;
      return { x: screenX, y: screenY, z: rotated.z, scale };
    }

    function projectNode(node) {
      return projectVector(node.x, node.y, node.z, sim.zoom);
    }

    function pulseSpeedFactor() {
      if (!currentState) {
        return 1;
      }
      const runtime = currentState.runtime;
      return 0.6 + Math.min(3.6, (runtime.messages_last_5m || 0) * 0.18 + (runtime.messages_last_hour || 0) * 0.02);
    }

    function computeLayoutTargets(state) {
      const grouped = new Map();
      for (const node of state.graph.nodes) {
        if (!grouped.has(node.layer_key)) {
          grouped.set(node.layer_key, []);
        }
        grouped.get(node.layer_key).push(node);
      }

      const layoutOrder = state.layers.map((layer) => layer.key);
      const targets = new Map();
      const layerCount = Math.max(1, layoutOrder.length);

      for (let layerIndex = 0; layerIndex < layoutOrder.length; layerIndex += 1) {
        const layerKey = layoutOrder[layerIndex];
        const group = (grouped.get(layerKey) || []).slice().sort((left, right) => {
          if (right.degree !== left.degree) return right.degree - left.degree;
          if (right.loc !== left.loc) return right.loc - left.loc;
          return left.name.localeCompare(right.name);
        });
        const count = Math.max(1, group.length);
        const radialBase = 140 + layerIndex * 94 + Math.min(120, count * 3.4);
        const phase = layerIndex * 0.58;
        const depthOffset = (layerIndex - (layerCount - 1) / 2) * 24;

        for (let index = 0; index < group.length; index += 1) {
          const node = group[index];
          const fraction = count === 1 ? 0 : index / count;
          const angle = fraction * Math.PI * 2 + phase + (unitFloat(node.id, "phase") - 0.5) * 0.18;
          const ripple = (unitFloat(node.id, "ripple") - 0.5) * 24;
          const radial = radialBase + ripple + Math.min(48, node.degree * 1.8);
          const x = Math.cos(angle) * radial;
          const y = Math.sin(angle) * (radial * 0.56 + ripple * 0.2);
          const z = depthOffset + ((index % 7) - 3) * 16 + (unitFloat(node.id, "z") - 0.5) * 12;
          targets.set(node.id, { x, y, z });
        }
      }

      return targets;
    }

    function fitGraphToView() {
      if (!sim.nodes.length) {
        return;
      }
      sim.panX = 0;
      sim.panY = 0;
      let maxDx = 1;
      let maxDy = 1;
      for (const node of sim.nodes) {
        const projected = projectVector(node.targetX, node.targetY, node.targetZ, 1);
        maxDx = Math.max(maxDx, Math.abs(projected.x - window.innerWidth * 0.5) + 12);
        maxDy = Math.max(maxDy, Math.abs(projected.y - window.innerHeight * 0.52) + 12);
      }

      const widthBudget = window.innerWidth * (sim.hudVisible ? 0.72 : 0.92);
      const heightBudget = window.innerHeight * (sim.hudVisible ? 0.62 : 0.86);
      const zoomX = widthBudget / Math.max(60, maxDx * 2);
      const zoomY = heightBudget / Math.max(60, maxDy * 2);
      sim.zoom = Math.max(0.02, Math.min(12, Math.min(zoomX, zoomY)));
    }

    function setHudVisible(visible) {
      sim.hudVisible = visible;
      document.body.classList.toggle("hud-hidden", !visible);
      toggleHudBtn.textContent = visible ? "Hide Panels [H]" : "Show Panels [H]";
    }

    function applyPanelButtonState(panelEl) {
      const button = panelEl.querySelector("[data-panel-toggle]");
      if (!button) {
        return;
      }
      const title = panelEl.dataset.panelTitle || "Panel";
      const minimized = panelEl.classList.contains("minimized");
      button.textContent = minimized ? title + " +" : "_";
      button.setAttribute("aria-expanded", minimized ? "false" : "true");
    }

    function togglePanel(panelId) {
      const panelEl = panelEls.find((element) => element.dataset.panelId === panelId);
      if (!panelEl) {
        return;
      }
      panelEl.classList.toggle("minimized");
      sim.panelMinimized[panelId] = panelEl.classList.contains("minimized");
      applyPanelButtonState(panelEl);
      if (!sim.userAdjustedView) {
        fitGraphToView();
      }
      refreshHud();
    }

    function pulseLabel(link) {
      const reason = link.reason && link.reason !== "graph" ? " · " + link.reason : "";
      return (link.kind === "structural" ? "structural pulse" : "link pulse") + reason;
    }

    function pulsePurpose(link) {
      if (link.kind === "structural") {
        if (link.reason === "module") {
          return "Inferred module relationship. Keeps Rust module files and adjacent satellites attached to the same structure.";
        }
        if (link.reason === "tests") {
          return "Inferred test relationship. Connects test files to the implementation they exercise.";
        }
        if (link.reason === "root") {
          return "Inferred root anchor. Attaches otherwise isolated files back to the main entry structure.";
        }
        return "Inferred structural relationship in the codebase.";
      }
      return "Semantic code-graph relationship. The pulse is synthetic: its motion scales with overall OMEN activity, not with captured per-message telemetry on this exact edge.";
    }

    function selectedPulse() {
      if (!sim.selectedPulseKey) {
        return null;
      }
      return sim.links.find((link) => link.key === sim.selectedPulseKey) || null;
    }

    function hoveredPulse() {
      if (!sim.hoverPulseKey) {
        return null;
      }
      return sim.links.find((link) => link.key === sim.hoverPulseKey) || null;
    }

    function distanceToSegment(px, py, ax, ay, bx, by) {
      const dx = bx - ax;
      const dy = by - ay;
      if (dx === 0 && dy === 0) {
        return Math.hypot(px - ax, py - ay);
      }
      const projection = ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy);
      const t = clamp(projection, 0, 1);
      const sx = ax + dx * t;
      const sy = ay + dy * t;
      return Math.hypot(px - sx, py - sy);
    }

    function rawPulseProgress(link, now, activity) {
      return (now * 0.00012 * activity + link.seed) % 1;
    }

    function pulseProgress(link, now, activity, hold) {
      const moving = rawPulseProgress(link, now, activity);
      if (hold) {
        if (typeof link.holdPulse !== "number") {
          link.holdPulse = moving;
        }
        return link.holdPulse;
      }
      link.holdPulse = null;
      return moving;
    }

    function pulseAt(x, y) {
      let best = null;
      let bestDistanceSq = Number.POSITIVE_INFINITY;
      for (const pulse of sim.pulses) {
        const dx = pulse.x - x;
        const dy = pulse.y - y;
        const distanceSq = dx * dx + dy * dy;
        if (distanceSq <= pulse.r * pulse.r && distanceSq < bestDistanceSq) {
          bestDistanceSq = distanceSq;
          best = pulse;
        }
      }
      return best;
    }

    function laneAt(x, y, now, activity) {
      let bestLink = null;
      let bestScore = Number.POSITIVE_INFINITY;
      for (const link of sim.links) {
        const source = link.source.screen;
        const target = link.target.screen;
        if (!source || !target) {
          continue;
        }
        const laneDistance = distanceToSegment(x, y, source.x, source.y, target.x, target.y);
        const laneThreshold = clamp(10 + Math.min(source.scale, target.scale) * 8, 10, 22);
        if (laneDistance > laneThreshold) {
          continue;
        }
        const progress = typeof link.holdPulse === "number" ? link.holdPulse : rawPulseProgress(link, now, activity);
        const pulseX = lerp(source.x, target.x, progress);
        const pulseY = lerp(source.y, target.y, progress);
        const pulseDistance = Math.hypot(x - pulseX, y - pulseY);
        const pulseThreshold = laneThreshold + 3;
        const score = pulseDistance <= pulseThreshold
          ? pulseDistance * 0.45
          : laneDistance + 6;
        if (score < bestScore) {
          bestScore = score;
          bestLink = link;
        }
      }
      return bestLink;
    }

    function updateHoverTag() {
      const hovered = sim.hoverId
        ? sim.nodes.find((node) => node.id === sim.hoverId) || null
        : null;
      const hoveredFlow = hovered ? null : hoveredPulse();
      if ((!hovered && !hoveredFlow) || sim.dragging) {
        hoverTagEl.style.display = "none";
        return;
      }
      if (hovered) {
        const fileName = hovered.path.split("/").pop();
        hoverTagEl.innerHTML = `
          <div>${escapeHtml(fileName)}</div>
          <div class="path">${escapeHtml(hovered.path)}</div>
        `;
      } else if (hoveredFlow) {
        hoverTagEl.innerHTML = `
          <div>${escapeHtml(pulseLabel(hoveredFlow))}</div>
          <div class="path">${escapeHtml(hoveredFlow.source.path)} → ${escapeHtml(hoveredFlow.target.path)}</div>
          <div class="detail">${escapeHtml(pulsePurpose(hoveredFlow))}</div>
        `;
      }
      hoverTagEl.style.display = "block";
      hoverTagEl.style.left = Math.min(window.innerWidth - 292, sim.pointer.x + 14) + "px";
      hoverTagEl.style.top = Math.min(window.innerHeight - 120, sim.pointer.y + 14) + "px";
    }

    function applyState(state) {
      currentState = state;
      const previous = new Map(sim.nodes.map((node) => [node.id, node]));
      const layerIndexMap = new Map(state.layers.map((layer, index) => [layer.key, index]));
      const previousLinks = new Set(sim.links.map((link) => link.source.id + "->" + link.target.id));
      const targets = computeLayoutTargets(state);
      const nodes = [];
      const nodeById = new Map();

      for (const node of state.graph.nodes) {
        const prior = previous.get(node.id);
        const layerIndex = layerIndexMap.has(node.layer_key)
          ? layerIndexMap.get(node.layer_key)
          : state.layers.length;
        const target = targets.get(node.id) || { x: 0, y: 0, z: 0 };
        const startX = prior ? prior.x : target.x;
        const startY = prior ? prior.y : target.y;
        const startZ = prior ? prior.z : target.z;
        const delta = Math.hypot(
          (prior?.targetX ?? startX) - target.x,
          (prior?.targetY ?? startY) - target.y,
          (prior?.targetZ ?? startZ) - target.z
        );
        const item = {
          ...node,
          layerIndex,
          x: startX,
          y: startY,
          z: startZ,
          targetX: target.x,
          targetY: target.y,
          targetZ: target.z,
          activation: prior ? (delta > 1 ? 1 : Math.max(0, prior.activation * 0.6)) : 0.85,
          screen: null
        };
        nodes.push(item);
        nodeById.set(item.id, item);
      }

      sim.nodes = nodes;
      sim.links = state.graph.links
        .map((link) => {
          const source = nodeById.get(link.source);
          const target = nodeById.get(link.target);
          if (!source || !target) {
            return null;
          }
          const key = link.source + "->" + link.target;
          return {
            key,
            source,
            target,
            seed: unitFloat(link.source + "->" + link.target, "pulse"),
            activation: previousLinks.has(key) ? 0.2 : 1,
            kind: link.kind || "semantic",
            reason: link.reason || "graph",
          };
        })
        .filter(Boolean);

      if (sim.lockedId && !nodeById.has(sim.lockedId)) {
        sim.lockedId = null;
      }
      if (sim.selectedPulseKey && !sim.links.some((link) => link.key === sim.selectedPulseKey)) {
        sim.selectedPulseKey = null;
      }
      if (sim.hoverPulseKey && !sim.links.some((link) => link.key === sim.hoverPulseKey)) {
        sim.hoverPulseKey = null;
      }

      noteEl.textContent = state.meta.note;
      if (!sim.userAdjustedView) {
        fitGraphToView();
      }
      refreshHud();
    }

    function simulationStep(delta) {
      const dt = delta / 16.6667;
      const settle = 1 - Math.pow(0.72, dt);
      for (const node of sim.nodes) {
        node.x = lerp(node.x, node.targetX, settle);
        node.y = lerp(node.y, node.targetY, settle);
        node.z = lerp(node.z, node.targetZ, settle);
        if (Math.abs(node.x - node.targetX) < 0.08) node.x = node.targetX;
        if (Math.abs(node.y - node.targetY) < 0.08) node.y = node.targetY;
        if (Math.abs(node.z - node.targetZ) < 0.08) node.z = node.targetZ;
        node.activation = Math.max(0, node.activation - 0.024 * dt);
      }
      for (const link of sim.links) {
        link.activation = Math.max(0.14, link.activation - 0.012 * dt);
      }
    }

    function updateHover() {
      if (!sim.pointer.inside) {
        sim.hoverId = null;
        return;
      }

      let bestNode = null;
      let bestDistanceSq = Number.POSITIVE_INFINITY;
      for (const node of sim.nodes) {
        if (!node.screen) {
          continue;
        }
        const dx = node.screen.x - sim.pointer.x;
        const dy = node.screen.y - sim.pointer.y;
        const radius = Math.max(10, node.screen.radius + 6);
        const distanceSq = dx * dx + dy * dy;
        if (distanceSq <= radius * radius && distanceSq < bestDistanceSq) {
          bestDistanceSq = distanceSq;
          bestNode = node;
        }
      }
      sim.hoverId = bestNode ? bestNode.id : null;
    }

    function updateHoverPulse(now, activity) {
      if (!sim.pointer.inside || sim.dragging || sim.hoverId) {
        sim.hoverPulseKey = null;
        return;
      }
      const pulse = pulseAt(sim.pointer.x, sim.pointer.y);
      if (pulse) {
        sim.hoverPulseKey = pulse.key;
        return;
      }
      const lane = laneAt(sim.pointer.x, sim.pointer.y, now, activity);
      sim.hoverPulseKey = lane ? lane.key : null;
    }

    function drawBackdrop(now) {
      const width = window.innerWidth;
      const height = window.innerHeight;
      const gradient = ctx.createRadialGradient(width * 0.52, height * 0.45, 80, width * 0.52, height * 0.45, height * 0.8);
      gradient.addColorStop(0, "rgba(22, 42, 71, 0.28)");
      gradient.addColorStop(0.45, "rgba(8, 16, 33, 0.14)");
      gradient.addColorStop(1, "rgba(3, 6, 15, 0)");
      ctx.fillStyle = gradient;
      ctx.fillRect(0, 0, width, height);

      for (const star of sim.stars) {
        const px = star.x * width;
        const py = star.y * height;
        const alpha = 0.12 + star.depth * 0.1;
        ctx.fillStyle = "rgba(178, 242, 255," + alpha + ")";
        ctx.beginPath();
        ctx.arc(px, py, star.size, 0, Math.PI * 2);
        ctx.fill();
      }
    }

    function drawGraph(now) {
      const nodes = sim.nodes;
      for (const node of nodes) {
        const screen = projectNode(node);
        const locScore = typeof node.size_loc_score === "number" ? node.size_loc_score : 0.5;
        const degreeScore = typeof node.size_degree_score === "number" ? node.size_degree_score : 0;
        const sizeScore = typeof node.size_score === "number" ? node.size_score : (0.55 * locScore + 0.45 * degreeScore);
        const radius = clamp(3.4 + sizeScore * 7.2 + degreeScore * 1.2, 3.6, 12.2) * screen.scale;
        node.screen = { ...screen, radius };
      }

      updateHover();

      const hoverId = sim.hoverId;
      const lockedId = sim.lockedId;
      const activity = pulseSpeedFactor();
      updateHoverPulse(now, activity);
      const hoverPulseKey = sim.hoverPulseKey;
      sim.pulses = [];

      const links = sim.links.slice().sort((left, right) => {
        const leftDepth = (left.source.screen?.z || 0) + (left.target.screen?.z || 0);
        const rightDepth = (right.source.screen?.z || 0) + (right.target.screen?.z || 0);
        return leftDepth - rightDepth;
      });

      for (const link of links) {
        const source = link.source.screen;
        const target = link.target.screen;
        if (!source || !target) {
          continue;
        }
        const touchesLocked = lockedId && (link.source.id === lockedId || link.target.id === lockedId);
        const touchesHover = hoverId && (link.source.id === hoverId || link.target.id === hoverId);
        const touchesHoverPulse = hoverPulseKey === link.key;
        const touchesSelectedPulse = sim.selectedPulseKey === link.key;
        const frozenPulse = touchesHoverPulse || touchesSelectedPulse;
        const alpha = touchesLocked
          ? 0.58
          : touchesHover
            ? 0.36
            : touchesHoverPulse
              ? 0.38
            : touchesSelectedPulse
              ? 0.34
              : clamp(
                  (link.kind === "structural" ? 0.02 : 0.04)
                  + (source.scale + target.scale) * 0.03
                  + link.activation * 0.04,
                  0.025,
                  link.kind === "structural" ? 0.1 : 0.16
                );
        ctx.strokeStyle = touchesLocked
          ? "rgba(255, 245, 214," + alpha + ")"
          : touchesHover
            ? "rgba(74, 247, 255," + alpha + ")"
            : touchesHoverPulse
              ? "rgba(255, 183, 77," + alpha + ")"
            : touchesSelectedPulse
              ? "rgba(255, 183, 77," + alpha + ")"
              : link.kind === "structural"
                ? "rgba(141, 164, 188," + alpha + ")"
                : "rgba(92, 191, 255," + alpha + ")";
        ctx.lineWidth = touchesLocked
          ? 1.55
          : touchesHover
            ? 1.05
            : touchesHoverPulse
              ? 1.18
            : touchesSelectedPulse
              ? 1.15
              : 0.6 + Math.min(source.scale, target.scale) * 0.42;
        ctx.beginPath();
        ctx.moveTo(source.x, source.y);
        ctx.lineTo(target.x, target.y);
        ctx.stroke();

        const pulse = pulseProgress(link, now, activity, frozenPulse);
        const pulseX = lerp(source.x, target.x, pulse);
        const pulseY = lerp(source.y, target.y, pulse);
        ctx.fillStyle = touchesLocked
          ? "rgba(255, 244, 196, 0.92)"
          : touchesHoverPulse
            ? "rgba(255, 183, 77, 0.96)"
          : touchesSelectedPulse
            ? "rgba(255, 183, 77, 0.9)"
            : link.kind === "structural"
              ? "rgba(141, 164, 188, 0.45)"
              : "rgba(74, 247, 255, 0.52)";
        ctx.beginPath();
        ctx.arc(pulseX, pulseY, touchesLocked ? 2.1 : touchesHoverPulse ? 2.8 : touchesSelectedPulse ? 2.5 : 1.35, 0, Math.PI * 2);
        ctx.fill();
        sim.pulses.push({ x: pulseX, y: pulseY, r: touchesLocked ? 9 : touchesHoverPulse ? 12 : touchesSelectedPulse ? 11 : 8, key: link.key, link });
      }
      updateHoverTag();

      const drawNodes = nodes.slice().sort((left, right) => (left.screen?.z || 0) - (right.screen?.z || 0));
      for (const node of drawNodes) {
        if (!node.screen) {
          continue;
        }
        const locked = lockedId === node.id;
        const hovered = hoverId === node.id;
        const neighbor = (lockedId || hoverId) && sim.links.some((link) =>
          ((link.source.id === (lockedId || hoverId)) && link.target.id === node.id) ||
          ((link.target.id === (lockedId || hoverId)) && link.source.id === node.id)
        );
        const alpha = locked ? 1 : hovered ? 0.96 : neighbor ? 0.82 : 0.72;
        const radius = node.screen.radius;
        ctx.save();
        ctx.shadowColor = node.color;
        ctx.shadowBlur = locked ? 28 : hovered ? 22 : 12 + radius * 0.9 + node.activation * 8;
        ctx.fillStyle = hexToRgba(node.color, alpha);
        ctx.beginPath();
        ctx.arc(node.screen.x, node.screen.y, radius, 0, Math.PI * 2);
        ctx.fill();
        ctx.shadowBlur = 0;
        ctx.fillStyle = locked ? "rgba(255,255,255,0.96)" : hovered ? "rgba(210, 253, 255, 0.92)" : "rgba(255,255,255,0.74)";
        ctx.beginPath();
        ctx.arc(node.screen.x, node.screen.y, Math.max(1.2, radius * 0.34), 0, Math.PI * 2);
        ctx.fill();
        if (hovered) {
          ctx.strokeStyle = "rgba(74, 247, 255, 0.98)";
          ctx.lineWidth = 1.15;
          ctx.beginPath();
          ctx.arc(node.screen.x, node.screen.y, radius + 4, 0, Math.PI * 2);
          ctx.stroke();
        }
        if (locked) {
          ctx.strokeStyle = "rgba(255, 244, 196, 0.96)";
          ctx.lineWidth = 1.35;
          ctx.beginPath();
          ctx.arc(node.screen.x, node.screen.y, radius + 8, 0, Math.PI * 2);
          ctx.stroke();
        }
        ctx.restore();
      }
    }

    function selectedNode() {
      const selectedId = sim.lockedId || sim.hoverId;
      if (selectedId) {
        return sim.nodes.find((node) => node.id === selectedId) || null;
      }
      if (currentState && currentState.leaders.length > 0) {
        const leaderId = currentState.leaders[0].id;
        return sim.nodes.find((node) => node.id === leaderId) || null;
      }
      return null;
    }

    function sparklineSvg(buckets) {
      const counts = buckets.map((bucket) => bucket.count);
      const maxCount = Math.max(1, ...counts);
      const width = 520;
      const height = 92;
      const points = counts.map((count, index) => {
        const x = counts.length === 1 ? width / 2 : (index / (counts.length - 1)) * width;
        const y = height - 10 - ((count / maxCount) * (height - 22));
        return x.toFixed(1) + "," + y.toFixed(1);
      });
      const areaPoints = ["0," + (height - 6), ...points, width + "," + (height - 6)].join(" ");
      return `
        <defs>
          <linearGradient id="pulseFill" x1="0%" x2="100%" y1="0%" y2="0%">
            <stop offset="0%" stop-color="rgba(74,247,255,0.04)"></stop>
            <stop offset="50%" stop-color="rgba(74,247,255,0.22)"></stop>
            <stop offset="100%" stop-color="rgba(255,183,77,0.18)"></stop>
          </linearGradient>
          <linearGradient id="pulseLine" x1="0%" x2="100%" y1="0%" y2="0%">
            <stop offset="0%" stop-color="#3df6ff"></stop>
            <stop offset="100%" stop-color="#ffb74d"></stop>
          </linearGradient>
        </defs>
        <rect x="0" y="0" width="${width}" height="${height}" rx="14" fill="rgba(255,255,255,0.02)"></rect>
        <polygon points="${areaPoints}" fill="url(#pulseFill)"></polygon>
        <polyline points="${points.join(" ")}" fill="none" stroke="url(#pulseLine)" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"></polyline>
      `;
    }

    function refreshHud() {
      if (!currentState) {
        return;
      }

      const runtime = currentState.runtime;
      const graph = currentState.graph;
      const focused = selectedNode();
      const selectedFlow = selectedPulse();
      const hoveredFlow = hoveredPulse();
      const inspectedFlow = selectedFlow || hoveredFlow;

      const chips = [
        heartbeatLabel(),
        "graph " + currentState.meta.graph_source,
        "runtime " + currentState.meta.runtime_source,
        (sim.liveStatus === "live" ? "live refresh" : sim.liveStatus)
      ];
      chipsEl.innerHTML = chips.map((label) => `<span class="chip">${escapeHtml(label)}</span>`).join("");

      statsEl.innerHTML = [
        ["nodes", formatNumber(graph.node_count)],
        ["links", formatNumber(graph.link_count)],
        ["messages", formatNumber(runtime.message_count)],
        ["active sessions", formatNumber(runtime.active_session_count)]
      ].map(([label, value]) => `
        <div class="stat">
          <div class="stat-label">${escapeHtml(label)}</div>
          <div class="stat-value">${escapeHtml(value)}</div>
        </div>
      `).join("");

      warningsEl.innerHTML = (currentState.meta.warnings || []).map((warning) => `
        <div class="warning">${escapeHtml(warning)}</div>
      `).join("");

      layerSummaryEl.textContent = formatNumber(graph.node_count) + " files";
      layerRowsEl.innerHTML = currentState.layers.map((layer) => `
        <div class="row">
          <div class="row-dot" style="color:${escapeHtml(layer.color)}; background:${escapeHtml(layer.color)};"></div>
          <div class="row-main">
            <div class="row-title">${escapeHtml(layer.label)}</div>
            <div class="row-sub">${escapeHtml(layer.key)}</div>
          </div>
          <div class="row-value">${formatNumber(layer.node_count)} nodes</div>
        </div>
      `).join("");

      leaderSummaryEl.textContent = formatNumber(currentState.leaders.length) + " tracked";
      leaderRowsEl.innerHTML = currentState.leaders.map((leader) => `
        <div class="row">
          <div class="row-dot" style="color:${escapeHtml(leader.color)}; background:${escapeHtml(leader.color)};"></div>
          <div class="row-main">
            <div class="row-title">${escapeHtml(leader.name)}</div>
            <div class="row-sub">${escapeHtml(leader.layer_label)} · ${formatNumber(leader.loc)} lines</div>
          </div>
          <div class="row-value">${formatNumber(leader.degree)} links</div>
        </div>
      `).join("");

      pulseSummaryEl.textContent = formatNumber(runtime.messages_last_hour) + " msgs / hour";
      probeSummaryEl.textContent = inspectedFlow
        ? (selectedFlow ? "locked lane" : "hover lane")
        : "cursor probe";
      sessionSummaryEl.textContent = formatNumber(runtime.session_count) + " total";
      sparklineEl.innerHTML = sparklineSvg(runtime.activity_buckets || []);
      pulseRowsEl.innerHTML = inspectedFlow
        ? `
          <div class="row">
            <div class="row-dot" style="color:${escapeHtml(inspectedFlow.kind === "structural" ? "#8da4bc" : "#ffb74d")}; background:${escapeHtml(inspectedFlow.kind === "structural" ? "#8da4bc" : "#ffb74d")};"></div>
            <div class="row-main">
              <div class="row-title">${escapeHtml(pulseLabel(inspectedFlow))}</div>
              <div class="row-sub wrap mono">${escapeHtml(inspectedFlow.source.path)} → ${escapeHtml(inspectedFlow.target.path)}</div>
              <div class="row-sub wrap">${escapeHtml(pulsePurpose(inspectedFlow))}</div>
            </div>
            <div class="row-value">${escapeHtml(selectedFlow ? "locked" : "hover")}</div>
          </div>
        `
        : `
          <div class="row">
            <div class="row-dot" style="color:#3df6ff; background:#3df6ff;"></div>
            <div class="row-main">
              <div class="row-title">Lane probe idle</div>
              <div class="row-sub wrap">Hover near a lane or pulse to inspect it. Click a highlighted lane to lock it in place for reading.</div>
            </div>
            <div class="row-value">ready</div>
          </div>
        `;

      sessionRowsEl.innerHTML = (runtime.recent_sessions || []).map((session) => `
        <div class="row">
          <div class="row-dot" style="color:#3df6ff; background:#3df6ff;"></div>
          <div class="row-main">
            <div class="row-title">${escapeHtml(session.name || session.id)}</div>
            <div class="row-sub">${escapeHtml(session.model || "model n/a")} · ${relativeTime(session.last_activity_at)}</div>
          </div>
          <div class="row-value">${formatNumber(session.message_count)} msgs</div>
        </div>
      `).join("");

      focusSummaryEl.textContent = selectedFlow ? "flow pulse" : focused ? "tracking" : "standby";
      focusPanelEl.innerHTML = selectedFlow
        ? `
          <div class="focus-title">${escapeHtml(pulseLabel(selectedFlow))}</div>
          <div class="focus-meta">
            <span class="focus-chip">${escapeHtml(selectedFlow.source.name)}</span>
            <span class="focus-chip">to</span>
            <span class="focus-chip">${escapeHtml(selectedFlow.target.name)}</span>
            <span class="focus-chip">${escapeHtml(selectedFlow.kind)}</span>
          </div>
          <div class="row">
            <div class="row-dot" style="color:#ffb74d; background:#ffb74d;"></div>
            <div class="row-main">
              <div class="row-title mono">${escapeHtml(selectedFlow.source.path)}</div>
              <div class="row-sub">${escapeHtml(selectedFlow.target.path)}</div>
            </div>
            <div class="row-value">${escapeHtml(selectedFlow.reason || "graph")}</div>
          </div>
        `
        : focused
        ? `
          <div class="focus-title">${escapeHtml(focused.name)}</div>
          <div class="focus-meta">
            <span class="focus-chip">${escapeHtml(focused.layer_label)}</span>
            <span class="focus-chip">${formatNumber(focused.loc)} lines</span>
            <span class="focus-chip">${formatNumber(focused.degree)} graph links</span>
            <span class="focus-chip">${sim.lockedId === focused.id ? "locked" : "hover"}</span>
          </div>
          <div class="row">
            <div class="row-dot" style="color:${escapeHtml(focused.color)}; background:${escapeHtml(focused.color)};"></div>
            <div class="row-main">
              <div class="row-title mono">${escapeHtml(focused.path)}</div>
              <div class="row-sub">inbound ${formatNumber(focused.inbound)} · outbound ${formatNumber(focused.outbound)}</div>
            </div>
            <div class="row-value">${escapeHtml(relativeTime(currentState.runtime.last_message_at))}</div>
          </div>
        `
        : `<div class="row"><div class="row-main"><div class="row-title">No node in focus</div><div class="row-sub">Hover the constellation or click a node to lock focus.</div></div></div>`;
    }

    function renderFrame(now) {
      const delta = clamp(now - sim.lastFrame, 8, 32);
      sim.lastFrame = now;

      ctx.clearRect(0, 0, window.innerWidth, window.innerHeight);
      drawBackdrop(now);
      simulationStep(delta);
      drawGraph(now);

      if (now - sim.lastHud > 220) {
        refreshHud();
        sim.lastHud = now;
      }

      requestAnimationFrame(renderFrame);
    }

    async function refreshLiveState() {
      if (!LIVE_ENABLED) {
        return;
      }

      try {
        const response = await fetch("/api/state?ts=" + Date.now(), { cache: "no-store" });
        if (!response.ok) {
          throw new Error("HTTP " + response.status);
        }
        const nextState = await response.json();
        applyState(nextState);
        sim.liveStatus = "live";
        sim.lastFetchAt = Date.now();
        sim.lastError = "";
      } catch (error) {
        sim.liveStatus = sim.lastFetchAt ? "stale" : "snapshot";
        sim.lastError = String(error);
      } finally {
        window.setTimeout(refreshLiveState, REFRESH_MS);
      }
    }

    canvas.addEventListener("mousemove", (event) => {
      sim.pointer.x = event.clientX;
      sim.pointer.y = event.clientY;
      sim.pointer.inside = true;

      if (sim.dragging && sim.dragStart) {
        const dx = event.clientX - sim.dragStart.x;
        const dy = event.clientY - sim.dragStart.y;
        if (sim.dragMode === "pan") {
          sim.panX = sim.dragStart.panX + dx;
          sim.panY = sim.dragStart.panY + dy;
        } else {
          sim.yaw = sim.dragStart.yaw + dx * 0.0055;
          sim.pitch = clamp(sim.dragStart.pitch + dy * 0.0045, -1.0, 0.65);
        }
        sim.userAdjustedView = true;
      }
    });

    canvas.addEventListener("mouseleave", () => {
      sim.pointer.inside = false;
      sim.hoverId = null;
      sim.hoverPulseKey = null;
      hoverTagEl.style.display = "none";
    });

    canvas.addEventListener("mousedown", (event) => {
      sim.dragging = true;
      sim.dragMode = event.ctrlKey ? "pan" : "orbit";
      sim.dragStart = {
        x: event.clientX,
        y: event.clientY,
        yaw: sim.yaw,
        pitch: sim.pitch,
        panX: sim.panX,
        panY: sim.panY,
      };
    });

    window.addEventListener("mouseup", (event) => {
      if (sim.dragging && sim.dragStart) {
        const moved = Math.hypot(event.clientX - sim.dragStart.x, event.clientY - sim.dragStart.y);
        if (moved < 6 && sim.dragMode !== "pan") {
          const pulse = hoveredPulse();
          if (sim.hoverId) {
            sim.lockedId = sim.lockedId === sim.hoverId ? null : sim.hoverId;
            sim.selectedPulseKey = null;
          } else if (pulse) {
            sim.selectedPulseKey = sim.selectedPulseKey === pulse.key ? null : pulse.key;
            sim.lockedId = null;
          }
          refreshHud();
        }
      }
      sim.dragging = false;
      sim.dragMode = null;
      sim.dragStart = null;
    });

    canvas.addEventListener("wheel", (event) => {
      event.preventDefault();
      sim.zoom = clamp(sim.zoom * (event.deltaY > 0 ? 0.88 : 1.12), 0.02, 12);
      sim.userAdjustedView = true;
    }, { passive: false });

    toggleHudBtn.addEventListener("click", () => {
      setHudVisible(!sim.hudVisible);
      if (!sim.userAdjustedView) {
        fitGraphToView();
      }
      refreshHud();
    });

    frameBtn.addEventListener("click", () => {
      fitGraphToView();
      sim.userAdjustedView = false;
      refreshHud();
    });

    clearFocusBtn.addEventListener("click", () => {
      sim.lockedId = null;
      sim.selectedPulseKey = null;
      refreshHud();
    });

    panelToggleEls.forEach((button) => {
      const panelEl = button.closest(".hud");
      applyPanelButtonState(panelEl);
      button.addEventListener("click", () => togglePanel(panelEl.dataset.panelId));
    });

    window.addEventListener("keydown", (event) => {
      const tag = event.target && event.target.tagName ? event.target.tagName.toLowerCase() : "";
      if (tag === "input" || tag === "textarea") {
        return;
      }
      if (event.key === "h" || event.key === "H") {
        setHudVisible(!sim.hudVisible);
        if (!sim.userAdjustedView) {
          fitGraphToView();
        }
        refreshHud();
      } else if (event.key === "f" || event.key === "F") {
        fitGraphToView();
        sim.userAdjustedView = false;
        refreshHud();
      } else if (event.key === "Escape") {
        sim.lockedId = null;
        sim.selectedPulseKey = null;
        refreshHud();
      } else if (event.key === "a" || event.key === "A") {
        sim.panX += 42;
        sim.userAdjustedView = true;
        refreshHud();
      } else if (event.key === "d" || event.key === "D") {
        sim.panX -= 42;
        sim.userAdjustedView = true;
        refreshHud();
      } else if (event.key === "w" || event.key === "W") {
        sim.panY += 42;
        sim.userAdjustedView = true;
        refreshHud();
      } else if (event.key === "s" || event.key === "S") {
        sim.panY -= 42;
        sim.userAdjustedView = true;
        refreshHud();
      }
    });

    window.addEventListener("resize", () => {
      resizeCanvas();
      if (!sim.userAdjustedView) {
        fitGraphToView();
      }
    });

    sim.stars = createStars(220);
    resizeCanvas();
    setHudVisible(true);
    applyState(INITIAL_STATE);
    requestAnimationFrame(renderFrame);
    refreshLiveState();
  </script>
</body>
</html>
"""


def render_html(state: dict[str, Any], live_enabled: bool, refresh_ms: int) -> str:
    return (
        HTML_TEMPLATE.replace("__INITIAL_STATE__", json_for_html(state))
        .replace("__LIVE_ENABLED__", "true" if live_enabled else "false")
        .replace("__REFRESH_MS__", str(refresh_ms))
    )


class LiveVizServer(http.server.ThreadingHTTPServer):
    def __init__(
        self,
        server_address: tuple[str, int],
        handler_class: type[http.server.BaseHTTPRequestHandler],
        config_override: str | None,
        refresh_ms: int,
    ) -> None:
        super().__init__(server_address, handler_class)
        self.config_override = config_override
        self.refresh_ms = refresh_ms


class LiveVizHandler(http.server.BaseHTTPRequestHandler):
    server_version = "OMENViz/2.0"

    def do_GET(self) -> None:
        route = self.path.split("?", 1)[0]
        if route == "/favicon.ico":
            self._send_bytes(204, "image/x-icon", b"")
            return

        if route in {"/", "/index.html", "/omen_viz.html"}:
            state = build_state(self.server.config_override, self.server.refresh_ms)  # type: ignore[attr-defined]
            body = render_html(state, live_enabled=True, refresh_ms=self.server.refresh_ms).encode("utf-8")  # type: ignore[attr-defined]
            self._send_bytes(200, "text/html; charset=utf-8", body)
            return

        if route == "/api/state":
            state = build_state(self.server.config_override, self.server.refresh_ms)  # type: ignore[attr-defined]
            body = json.dumps(state, separators=(",", ":"), ensure_ascii=True).encode("utf-8")
            self._send_bytes(200, "application/json; charset=utf-8", body)
            return

        self.send_error(404, "Not found")

    def log_message(self, fmt: str, *args: Any) -> None:
        if self.path.startswith("/api/state"):
            return
        sys.stderr.write("%s - %s\n" % (self.log_date_time_string(), fmt % args))

    def _send_bytes(self, code: int, content_type: str, body: bytes) -> None:
        try:
            self.send_response(code)
            self.send_header("Content-Type", content_type)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(body)
        except (BrokenPipeError, ConnectionResetError):
            return


def write_snapshot(output_path: pathlib.Path, config_override: str | None, refresh_ms: int) -> pathlib.Path:
    state = build_state(config_override, refresh_ms)
    html = render_html(state, live_enabled=False, refresh_ms=refresh_ms)
    output_path.parent.mkdir(parents=True, exist_ok=True)
    output_path.write_text(html, encoding="utf-8")
    return output_path


def serve_live(host: str, port: int, config_override: str | None, refresh_ms: int) -> None:
    server = LiveVizServer((host, port), LiveVizHandler, config_override, refresh_ms)
    print(f"Serving OMEN Life Viz at http://{host}:{port}", file=sys.stderr)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="OMEN sci-fi life visualization")
    parser.add_argument("--output", default=str(DEFAULT_OUTPUT), help="Output HTML path")
    parser.add_argument("--config", help="Explicit omen.yaml path")
    parser.add_argument("--serve", action="store_true", help="Serve a live dashboard over HTTP")
    parser.add_argument("--host", default=DEFAULT_HOST, help="HTTP bind host for --serve")
    parser.add_argument("--port", type=int, default=DEFAULT_PORT, help="HTTP bind port for --serve")
    parser.add_argument(
        "--refresh-ms",
        type=int,
        default=DEFAULT_REFRESH_MS,
        help="Client refresh cadence for live mode",
    )
    return parser


def main() -> None:
    parser = build_parser()
    args = parser.parse_args()
    refresh_ms = max(1000, int(args.refresh_ms))

    if args.serve:
        serve_live(args.host, args.port, args.config, refresh_ms)
        return

    output_path = write_snapshot(pathlib.Path(args.output), args.config, refresh_ms)
    print(str(output_path))


if __name__ == "__main__":
    main()
