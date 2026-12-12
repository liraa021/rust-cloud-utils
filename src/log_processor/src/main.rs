//! log-processor - High-performance log parser, filter, and shipper
//! 
//! Parses JSON, regex, syslog formats; filters by level/field; enriches with geoip;
//! outputs to Loki, Elasticsearch, stdout, file, or custom HTTP endpoints.

use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing_subscriber::{EnvFilter, fmt};

mod cli;
mod parser;
mod filter;
mod enrich;
mod output;
mod config;

use cli::{Cli, Commands};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true)
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Parse(args) => parser::run(args).await?,
        Commands::Tail(args) => parser::tail(args).await?,
        Commands::Validate(args) => parser::validate(args).await?,
    }

    Ok(())
}