use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

use crate::config::Config;

#[derive(Debug, Parser)]
#[command(name = "omen")]
#[command(about = "OMEN terminal agent", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Docs {
        #[command(subcommand)]
        command: DocsCommand,
    },
    Eval {
        #[command(subcommand)]
        command: EvalCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum DocsCommand {
    /// Ingest a directory (or single file) of documentation into OMEN docs DB, optionally embedding into Qdrant.
    IngestDirectory {
        /// Directory (recursive) or file to ingest.
        #[arg(long)]
        root: PathBuf,
        /// Crate label / namespace to store under (e.g. 'fpc', 'lazarus', or 'module_summaries').
        #[arg(long = "crate")]
        krate: Option<String>,
        /// Target scope: 'global' or 'project' (default 'global').
        #[arg(long, default_value = "global")]
        scope: String,
        /// Input format: 'auto', 'html', 'markdown', or 'text' (default 'auto').
        #[arg(long, default_value = "auto")]
        format: String,
        /// Ingestion corpus: 'default' or 'module_summaries'.
        #[arg(long, default_value = "default")]
        corpus: String,
        /// If set, also embed into Qdrant docs collection.
        #[arg(long, default_value_t = false)]
        embed: bool,
        /// Optional cap on number of files ingested (useful for testing).
        #[arg(long)]
        max_files: Option<usize>,
    },
}

#[derive(Debug, Subcommand)]
pub enum EvalCommand {
    /// List available eval IDs.
    List,
    /// List available eval suite IDs.
    SuiteList,
    /// Run an eval by ID (non-blocking by default).
    Run {
        /// Eval ID (e.g. EXP_001_menu_toggle).
        eval_id: String,
        /// If set, exit with non-zero on failure (use for CI/release gating).
        #[arg(long, default_value_t = false)]
        strict: bool,
        /// If set, also produce an analysis.json artifact.
        #[arg(long, default_value_t = false)]
        analyze: bool,
        /// Optional freeform notes (recorded into result.json).
        #[arg(long)]
        notes: Option<String>,
    },
    /// Analyze a previously-run eval (reads result.json and writes analysis.json).
    Analyze {
        /// Eval ID (e.g. EXP_001_menu_toggle).
        eval_id: String,
        /// Run ID (directory name under ./.omen/evals/<eval_id>/).
        run_id: String,
    },
    /// Run a bounded variant search by applying config overrides and scoring via evals.
    Search {
        /// Eval ID (e.g. EXP_001_menu_toggle).
        eval_id: String,
        /// YAML/JSON file containing a list of variants (each is a mapping of dot-path overrides).
        variants_file: std::path::PathBuf,
        /// Max trials per invocation (default 8).
        #[arg(long, default_value_t = 8)]
        max_trials: usize,
        /// Concurrency (currently capped at 1 for determinism; default 1).
        #[arg(long, default_value_t = 1)]
        concurrency: usize,
        /// Stop early when a passing trial reaches this score (default 1.0).
        #[arg(long, default_value_t = 1.0)]
        target_score: f64,
    },
    /// Operate on eval suites.
    Suite {
        #[command(subcommand)]
        command: EvalSuiteCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum EvalSuiteCommand {
    /// Run a suite by ID.
    Run {
        suite_id: String,
        #[arg(long, default_value_t = false)]
        strict: bool,
        #[arg(long, default_value_t = false)]
        analyze: bool,
        #[arg(long)]
        notes: Option<String>,
    },
    /// Run bounded variant search against a suite.
    Search {
        suite_id: String,
        variants_file: std::path::PathBuf,
        #[arg(long, default_value_t = 8)]
        max_trials: usize,
        #[arg(long, default_value_t = 1)]
        concurrency: usize,
        #[arg(long, default_value_t = 1.0)]
        target_score: f64,
    },
}

pub async fn run_cli_if_requested(config: &Config) -> Result<bool> {
    let cli = Cli::parse();
    let Some(cmd) = cli.command else {
        return Ok(false);
    };

    match cmd {
        Command::Docs { command } => match command {
            DocsCommand::IngestDirectory {
                root,
                krate,
                scope,
                format,
                corpus,
                embed,
                max_files,
            } => {
                let root = root.canonicalize().unwrap_or(root);
                let corpus = crate::docs::ingest_directory::IngestCorpus::from_str(&corpus);
                let krate = krate
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(ToOwned::to_owned)
                    .or_else(|| corpus.default_krate().map(ToOwned::to_owned))
                    .ok_or_else(|| {
                        anyhow::anyhow!(
                            "--crate is required unless --corpus module_summaries is used"
                        )
                    })?;
                let opts = crate::docs::ingest_directory::IngestDirectoryOptions {
                    root,
                    scope: crate::docs::ingest_directory::IngestScope::from_str(&scope),
                    krate,
                    format: crate::docs::ingest_directory::IngestFormat::from_str(&format),
                    corpus,
                    embed,
                    max_files,
                    max_bytes_per_file: 2_000_000,
                    progress_tx: None,
                };

                let report = crate::docs::ingest_directory::ingest_directory(config, opts).await?;
                println!(
                    "Ingested docs: files_seen={}, files_ingested={}, docs_items={}, skipped_too_large={}",
                    report.files_seen, report.files_ingested, report.docs_items_upserted, report.skipped_too_large
                );
                if embed {
                    println!(
                        "Embedding: enabled={} qdrant_healthy={:?} attempted={} ok={} err={} skipped_short={}",
                        report.embed_enabled,
                        report.qdrant_healthy,
                        report.embedded_chunks_attempted,
                        report.embedded_chunks_succeeded,
                        report.embedded_chunks_failed,
                        report.embedded_chunks_skipped_short
                    );
                    if let Some(reason) = report.embed_skipped_reason.as_deref() {
                        eprintln!("Embedding note: {}", reason);
                    }
                    if let Some(err) = report.first_embed_error.as_deref() {
                        eprintln!("First embedding error: {}", err);
                    }
                }

                Ok(true)
            }
        },
        Command::Eval { command } => match command {
            EvalCommand::List => {
                for id in crate::evals::EvalId::ALL {
                    println!("{}", id.as_str());
                }
                Ok(true)
            }
            EvalCommand::SuiteList => {
                for id in crate::evals::SuiteId::ALL {
                    println!("{}", id.as_str());
                }
                Ok(true)
            }
            EvalCommand::Run {
                eval_id,
                strict,
                analyze,
                notes,
            } => {
                let Some(id) = crate::evals::EvalId::parse(&eval_id) else {
                    anyhow::bail!("Unknown eval_id '{}'. Try: `omen eval list`.", eval_id);
                };
                let opts = crate::evals::RunEvalOptions {
                    strict,
                    analyze,
                    notes,
                    variant: None,
                    update_latest_pointer: true,
                };
                let (_result, _analysis, ok) = crate::evals::run_eval(id, config, opts).await?;
                if !ok && strict {
                    std::process::exit(1);
                }
                Ok(true)
            }
            EvalCommand::Analyze { eval_id, run_id } => {
                let Some(id) = crate::evals::EvalId::parse(&eval_id) else {
                    anyhow::bail!("Unknown eval_id '{}'. Try: `omen eval list`.", eval_id);
                };
                crate::evals::analyze_eval_run(id, &run_id).await?;
                Ok(true)
            }
            EvalCommand::Search {
                eval_id,
                variants_file,
                max_trials,
                concurrency,
                target_score,
            } => {
                let Some(id) = crate::evals::EvalId::parse(&eval_id) else {
                    anyhow::bail!("Unknown eval_id '{}'. Try: `omen eval list`.", eval_id);
                };
                let summary = crate::evals::run_variant_search(
                    id,
                    config,
                    &variants_file,
                    max_trials,
                    concurrency,
                    target_score,
                )
                .await?;
                println!(
                    "search {} eval={} trials={} winner={}",
                    summary.run_id,
                    summary.eval_id,
                    summary.trials.len(),
                    summary.winner_run_id.as_deref().unwrap_or("(none)")
                );
                Ok(true)
            }
            EvalCommand::Suite { command } => match command {
                EvalSuiteCommand::Run {
                    suite_id,
                    strict,
                    analyze,
                    notes,
                } => {
                    let Some(id) = crate::evals::SuiteId::parse(&suite_id) else {
                        anyhow::bail!(
                            "Unknown suite_id '{}'. Try: `omen eval suite-list`.",
                            suite_id
                        );
                    };
                    let summary = crate::evals::run_eval_suite(
                        id,
                        config,
                        crate::evals::RunSuiteOptions {
                            strict,
                            analyze,
                            notes,
                        },
                    )
                    .await?;
                    println!(
                        "suite {} run={} passed={} score={:.3}",
                        summary.suite_id, summary.run_id, summary.passed, summary.score
                    );
                    if strict && !summary.passed {
                        std::process::exit(1);
                    }
                    Ok(true)
                }
                EvalSuiteCommand::Search {
                    suite_id,
                    variants_file,
                    max_trials,
                    concurrency,
                    target_score,
                } => {
                    let Some(id) = crate::evals::SuiteId::parse(&suite_id) else {
                        anyhow::bail!(
                            "Unknown suite_id '{}'. Try: `omen eval suite-list`.",
                            suite_id
                        );
                    };
                    let summary = crate::evals::run_suite_search(
                        id,
                        config,
                        &variants_file,
                        max_trials,
                        concurrency,
                        target_score,
                    )
                    .await?;
                    println!(
                        "suite search {} suite={} trials={} winner={}",
                        summary.run_id,
                        summary.suite_id,
                        summary.trials.len(),
                        summary.winner_run_id.as_deref().unwrap_or("(none)")
                    );
                    Ok(true)
                }
            },
        },
    }
}
