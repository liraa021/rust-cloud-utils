//! CLI definitions for log-processor

use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "log-processor", version, about = "High-performance log parser, filter, and shipper")]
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

#[derive(Subcommand)]
pub enum Commands {
    /// Parse log files and ship to output
    Parse(ParseArgs),

    /// Tail log files in real-time
    Tail(TailArgs),

    /// Validate log format without processing
    Validate(ValidateArgs),
}

#[derive(Parser)]
pub struct ParseArgs {
    /// Input file or directory (supports glob patterns)
    #[arg(short, long, value_name = "PATH")]
    pub input: PathBuf,

    /// Log format
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: LogFormat,

    /// Regex pattern (required for regex format)
    #[arg(long, value_name = "PATTERN")]
    pub pattern: Option<String>,

    /// Filter expression (e.g., "level=error,warn", "service=api")
    #[arg(short, long, value_name = "FILTER")]
    pub filter: Option<String>,

    /// Output target
    #[arg(short, long, value_enum, default_value = "stdout")]
    pub output: OutputTarget,

    /// Loki URL (for loki output)
    #[arg(long, value_name = "URL")]
    pub loki_url: Option<String>,

    /// Elasticsearch URL (for elasticsearch output)
    #[arg(long, value_name = "URL")]
    pub es_url: Option<String>,

    /// Elasticsearch index
    #[arg(long, default_value = "logs-%Y.%m.%d")]
    pub es_index: String,

    /// Batch size for output
    #[arg(long, default_value = "1000")]
    pub batch_size: usize,

    /// Flush interval
    #[arg(long, default_value = "5s")]
    pub flush_interval: humantime::Duration,

    /// Enable geoip enrichment
    #[arg(long)]
    pub geoip: bool,

    /// GeoIP database path
    #[arg(long, value_name = "PATH")]
    pub geoip_db: Option<PathBuf>,
}

#[derive(Parser)]
pub struct TailArgs {
    /// Input file paths (supports glob)
    #[arg(short, long, value_name = "PATHS")]
    pub paths: Vec<PathBuf>,

    /// Log format
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: LogFormat,

    /// Regex pattern (required for regex format)
    #[arg(long, value_name = "PATTERN")]
    pub pattern: Option<String>,

    /// Output target
    #[arg(short, long, value_enum, default_value = "stdout")]
    pub output: OutputTarget,

    /// Follow file rotations
    #[arg(long)]
    pub follow: bool,

    /// Poll interval for file changes
    #[arg(long, default_value = "1s")]
    pub poll_interval: humantime::Duration,
}

#[derive(Parser)]
pub struct ValidateArgs {
    /// Input file to validate
    #[arg(value_name = "FILE")]
    pub input: PathBuf,

    /// Log format
    #[arg(short, long, value_enum, default_value = "json")]
    pub format: LogFormat,

    /// Regex pattern (required for regex format)
    #[arg(long, value_name = "PATTERN")]
    pub pattern: Option<String>,
}

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum)]
pub enum LogFormat {
    Json,
    Regex,
    Syslog,
    Nginx,
    Apache,
    Custom,
}

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum)]
pub enum OutputTarget {
    Stdout,
    File,
    Loki,
    Elasticsearch,
    Http,
    Kafka,
}