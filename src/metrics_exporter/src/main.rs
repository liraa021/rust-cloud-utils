//! metrics-exporter - High-performance metrics collector and exporter
//! 
//! Collects system, process, docker, kubernetes, and cloud metrics;
//! exports to Prometheus, OpenTelemetry, StatsD, or custom endpoints.

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::{EnvFilter, fmt};

mod cli;
mod collectors;
mod exporters;
mod config;

use cli::Cli;

#[tokio::main]
async fn main() -> Result<()> {
    fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true)
        .init();

    let cli = Cli::parse();
    cli.run().await?;

    Ok(())
}