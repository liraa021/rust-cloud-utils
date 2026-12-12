//! CLI definitions for config-validator

use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "config-validator", version, about = "Validate Terraform, Kubernetes, Helm, and JSON Schema configs")]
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
            Commands::Validate(args) => args.run().await,
            Commands::ListSchemas => {
                println!("Available schemas:");
                for s in schema::available_schemas() {
                    println!("  - {}", s);
                }
                Ok(())
            }
            Commands::GenerateSchema(args) => args.run().await,
        }
    }
}

#[derive(Subcommand)]
pub enum Commands {
    /// Validate configuration files
    Validate(ValidateArgs),

    /// List available schemas
    ListSchemas,

    /// Generate JSON Schema from config
    GenerateSchema(GenerateSchemaArgs),
}

#[derive(Parser)]
pub struct ValidateArgs {
    /// Input file or directory
    #[arg(short, long, value_name = "PATH")]
    pub input: PathBuf,

    /// Schema type
    #[arg(short, long, value_enum, default_value = "kubernetes")]
    pub schema: SchemaType,

    /// Custom schema file
    #[arg(long, value_name = "FILE")]
    pub schema_file: Option<PathBuf>,

    /// Policy directory
    #[arg(long, value_name = "DIR")]
    pub policy_dir: Option<PathBuf>,

    /// Output format
    #[arg(short, long, value_enum, default_value = "table")]
    pub output: OutputFormat,

    /// Output file
    #[arg(short, long, value_name = "FILE")]
    pub output_file: Option<PathBuf>,

    /// Strict mode (fail on warnings)
    #[arg(long)]
    pub strict: bool,

    /// Skip policies
    #[arg(long)]
    pub no_policy: bool,

    /// Recurse into directories
    #[arg(long)]
    pub recursive: bool,

    /// File pattern (glob)
    #[arg(long, default_value = "**/*")]
    pub pattern: String,
}

#[derive(Parser)]
pub struct GenerateSchemaArgs {
    /// Input config file
    #[arg(value_name = "FILE")]
    pub input: PathBuf,

    /// Output file
    #[arg(short, long, value_name = "FILE")]
    pub output: Option<PathBuf>,
}

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum)]
pub enum SchemaType {
    Kubernetes,
    Terraform,
    Helm,
    JsonSchema,
    Custom,
}

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    Table,
    Json,
    Sarif,
    Summary,
}