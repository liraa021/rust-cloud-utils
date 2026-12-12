//! Configuration for config-validator

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub validator: ValidatorConfig,
    pub schemas: SchemasConfig,
    pub policies: PoliciesConfig,
    pub output: OutputConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatorConfig {
    pub default_schema: String,
    pub strict_mode: bool,
    pub recursive: bool,
    pub pattern: String,
    pub max_file_size: String, // e.g., "10MB"
    pub timeout: Duration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemasConfig {
    pub kubernetes: SchemaConfig,
    pub terraform: SchemaConfig,
    pub helm: SchemaConfig,
    pub custom: std::collections::HashMap<String, SchemaConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaConfig {
    pub enabled: bool,
    pub schema_path: Option<PathBuf>,
    pub version: Option<String>,
    pub strict: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoliciesConfig {
    pub enabled: bool,
    pub policy_dir: PathBuf,
    pub opa: OpaPolicyConfig,
    pub cue: CuePolicyConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpaPolicyConfig {
    pub enabled: bool,
    pub data_dir: Option<PathBuf>,
    pub bundles: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CuePolicyConfig {
    pub enabled: bool,
    pub module_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    pub default_format: String,
    pub sarif_version: String,
    pub include_passed: bool,
    pub max_issues: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            validator: ValidatorConfig {
                default_schema: "kubernetes".to_string(),
                strict_mode: false,
                recursive: true,
                pattern: "**/*".to_string(),
                max_file_size: "10MB".to_string(),
                timeout: Duration::from_secs(30),
            },
            schemas: SchemasConfig {
                kubernetes: SchemaConfig { enabled: true, schema_path: None, version: Some("1.28".to_string()), strict: false },
                terraform: SchemaConfig { enabled: true, schema_path: None, version: Some("1.6".to_string()), strict: false },
                helm: SchemaConfig { enabled: true, schema_path: None, version: Some("3.13".to_string()), strict: false },
                custom: std::collections::HashMap::new(),
            },
            policies: PoliciesConfig {
                enabled: true,
                policy_dir: PathBuf::from("/etc/rust-cloud-utils/policies"),
                opa: OpaPolicyConfig { enabled: true, data_dir: None, bundles: vec![] },
                cue: CuePolicyConfig { enabled: false, module_dir: None },
            },
            output: OutputConfig {
                default_format: "table".to_string(),
                sarif_version: "2.1.0".to_string(),
                include_passed: false,
                max_issues: 1000,
            },
        }
    }
}