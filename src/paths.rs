use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

pub fn config_dir() -> Result<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return Ok(PathBuf::from(xdg).join("omen"));
        }
    }

    let home = std::env::var("HOME")
        .map_err(|_| anyhow::anyhow!("HOME is not set; cannot resolve ~/.config/omen"))?;
    Ok(PathBuf::from(home).join(".config").join("omen"))
}

pub fn config_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("omen.yaml"))
}

pub fn themes_dir() -> Result<PathBuf> {
    Ok(config_dir()?.join("themes"))
}

pub fn local_db_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("omen.db"))
}

pub fn sqlite_storage_db_path(config: &crate::config::Config) -> Result<PathBuf> {
    let db_path = match &config.storage.sqlite.path {
        Some(p) => {
            let p = PathBuf::from(p);
            if p.is_absolute() {
                p
            } else {
                config_dir()?.join(p)
            }
        }
        None => local_db_file()?,
    };

    // Migrate `omen.db` from CWD if local DB doesn't exist yet.
    if !db_path.exists() {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let cwd_db = cwd.join("omen.db");
        if cwd_db.exists() {
            let _ = std::fs::copy(&cwd_db, &db_path);
        }
    }

    Ok(db_path)
}

pub fn docs_db_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("docs.db"))
}

pub fn projects_dir() -> Result<PathBuf> {
    Ok(config_dir()?.join("projects"))
}

fn fnv1a64_hex(s: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", hash)
}

pub fn project_id_for_cwd() -> Result<String> {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let canonical = cwd.canonicalize().unwrap_or(cwd);
    Ok(fnv1a64_hex(&canonical.to_string_lossy()))
}

pub fn project_dir_for_cwd() -> Result<PathBuf> {
    Ok(projects_dir()?.join(project_id_for_cwd()?))
}

pub fn project_docs_db_file_for_cwd() -> Result<PathBuf> {
    Ok(project_dir_for_cwd()?.join("docs.db"))
}

pub fn memory_db_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("memory.db"))
}

pub fn project_memory_db_file_for_cwd() -> Result<PathBuf> {
    Ok(project_dir_for_cwd()?.join("memory.db"))
}

pub fn ensure_dir(path: &Path) -> Result<()> {
    fs::create_dir_all(path)?;
    Ok(())
}

pub fn system_prompt_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("system_prompt.md"))
}

pub fn plugins_dir() -> Result<PathBuf> {
    Ok(config_dir()?.join("plugins"))
}

pub fn snippets_dir() -> Result<PathBuf> {
    Ok(config_dir()?.join("snippets"))
}

pub fn logs_dir() -> Result<PathBuf> {
    Ok(config_dir()?.join("logs"))
}

pub fn health_logs_dir() -> Result<PathBuf> {
    Ok(config_dir()?.join("health"))
}

pub fn ensure_base_dirs() -> Result<()> {
    ensure_dir(&config_dir()?)?;
    ensure_dir(&themes_dir()?)?;
    ensure_dir(&plugins_dir()?)?;
    ensure_dir(&snippets_dir()?)?;
    ensure_dir(&health_logs_dir()?)?;
    Ok(())
}

/// Try to discover a `themes/` directory to seed the user's config themes dir.
/// Priority:
/// 1) `./themes` relative to current working directory
/// 2) `<exe_dir>/themes` next to the binary
pub fn discover_theme_source_dir() -> Result<Option<PathBuf>> {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let cwd_themes = cwd.join("themes");
    if cwd_themes.is_dir() {
        return Ok(Some(cwd_themes));
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let exe_themes = dir.join("themes");
            if exe_themes.is_dir() {
                return Ok(Some(exe_themes));
            }
        }
    }

    Ok(None)
}
