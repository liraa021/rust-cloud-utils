//! Schema definitions and validation

use anyhow::Result;
use serde_json::Value;
use std::path::PathBuf;

pub fn available_schemas() -> Vec<&'static str> {
    vec![
        "kubernetes",
        "terraform",
        "helm",
        "json-schema",
        "custom",
    ]
}

pub async fn validate_kubernetes(input: &Value, strict: bool) -> Result<Vec<ValidationIssue>> {
    // TODO: Implement Kubernetes schema validation
    // Use k8s-openapi for schema
    Ok(vec![])
}

pub async fn validate_terraform(input: &Value, strict: bool) -> Result<Vec<ValidationIssue>> {
    // TODO: Implement Terraform validation
    // Use hcl and terraform-config-inspect
    Ok(vec![])
}

pub async fn validate_helm(input: &Value, strict: bool) -> Result<Vec<ValidationIssue>> {
    // TODO: Implement Helm values validation
    Ok(vec![])
}

pub async fn validate_json_schema(input: &Value, schema: &Value) -> Result<Vec<ValidationIssue>> {
    // TODO: Implement JSON Schema validation
    // Use jsonschema crate
    Ok(vec![])
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationIssue {
    pub rule: String,
    pub message: String,
    pub severity: Severity,
    pub location: Option<Location>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub path: Option<String>, // JSON path
}