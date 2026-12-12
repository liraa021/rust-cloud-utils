//! CLI definitions for metrics-exporter

use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "metrics-exporter", version, about = "High-performance metrics collector and exporter")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Enable debug logging
    #[arg(short, long, global = true)]
    pub debug: bool,

    /// Config file path
    #[arg(short, long, global = true, value_name = "FILE")]
    pub config: Option<PathBuf>,
}

impl Cli {
    pub async fn run(self) -> anyhow::Result<()> {
        match self.command {
            Commands::Serve(args) => args.run().await,
            Commands::Collect(args) => args.run().await,
            Commands::ListCollectors => {
                println!("Available collectors:");
                for c in collectors::available_collectors() {
                    println!("  - {}", c);
                }
                Ok(())
            }
        }
    }
}

#[derive(Subcommand)]
pub enum Commands {
    /// Serve metrics on HTTP endpoint
    Serve(ServeArgs),

    /// One-shot collection and output
    Collect(CollectArgs),

    /// List available collectors
    ListCollectors,
}

#[derive(Parser)]
pub struct ServeArgs {
    /// HTTP port
    #[arg(short, long, default_value = "9090")]
    pub port: u16,

    /// Collection interval
    #[arg(short, long, default_value = "30s")]
    pub interval: humantime::Duration,

    /// Collectors to enable
    #[arg(short, long, value_delimiter = ',', value_name = "COLLECTORS")]
    pub collectors: Option<Vec<String>>,

    /// Prometheus endpoint path
    #[arg(long, default_value = "/metrics")]
    pub metrics_path: String,

    /// OpenTelemetry endpoint
    #[arg(long, value_name = "URL")]
    pub otlp_endpoint: Option<String>,

    /// OpenTelemetry insecure (no TLS)
    #[arg(long)]
    pub otlp_insecure: bool,

    /// StatsD host:port
    #[arg(long, value_name = "HOST:PORT")]
    pub statsd: Option<String>,

    /// StatsD prefix
    #[arg(long, default_value = "cloud")]
    pub statsd_prefix: String,

    /// Health check endpoint path
    #[arg(long, default_value = "/health")]
    pub health_path: String,

    /// Enable pprof endpoints
    #[arg(long)]
    pub pprof: bool,
}

#[derive(Parser)]
pub struct CollectArgs {
    /// Collectors to run
    #[arg(short, long, value_delimiter = ',', value_name = "COLLECTORS")]
    pub collectors: Option<Vec<String>>,

    /// Output format
    #[arg(short, long, value_enum, default_value = "prometheus")]
    pub format: OutputFormat,

    /// Output file (stdout if not specified)
    #[arg(short, long, value_name = "FILE")]
    pub output: Option<PathBuf>,
}

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    Prometheus,
    Json,
    Otlp,
    Statsd,
}