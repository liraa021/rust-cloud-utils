//! config-validator - Validate Terraform, Kubernetes, Helm, and JSON Schema configs
//! 
//! Validates IaC configs with Policy-as-Code (OPA, Cue, JSON Schema);
//! outputs SARIF, JSON, or human-readable format for CI/CD integration.

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::{EnvFilter, fmt};

mod cli;
mod validator;
mod policy;
mod schema;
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