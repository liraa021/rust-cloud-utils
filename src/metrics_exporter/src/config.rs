//! Configuration for metrics-exporter

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub collectors: CollectorsConfig,
    pub exporters: ExportersConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub port: u16,
    pub metrics_path: String,
    pub health_path: String,
    pub pprof_enabled: bool,
    pub interval: Duration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectorsConfig {
    pub enabled: Vec<String>,
    pub system: SystemCollectorConfig,
    pub process: ProcessCollectorConfig,
    pub docker: DockerCollectorConfig,
    pub kubernetes: KubernetesCollectorConfig,
    pub aws: AwsCollectorConfig,
    pub azure: AzureCollectorConfig,
    pub gcp: GcpCollectorConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemCollectorConfig {
    pub enabled: bool,
    pub interval: Duration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessCollectorConfig {
    pub enabled: bool,
    pub interval: Duration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerCollectorConfig {
    pub enabled: bool,
    pub interval: Duration,
    pub socket: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KubernetesCollectorConfig {
    pub enabled: bool,
    pub interval: Duration,
    pub kubeconfig: Option<String>,
    pub namespace: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AwsCollectorConfig {
    pub enabled: bool,
    pub interval: Duration,
    pub region: Option<String>,
    pub namespaces: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AzureCollectorConfig {
    pub enabled: bool,
    pub interval: Duration,
    pub subscription_id: Option<String>,
    pub resource_groups: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GcpCollectorConfig {
    pub enabled: bool,
    pub interval: Duration,
    pub project_id: Option<String>,
    pub metrics: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportersConfig {
    pub prometheus: PrometheusExporterConfig,
    pub otlp: OtlpExporterConfig,
    pub statsd: StatsdExporterConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrometheusExporterConfig {
    pub enabled: bool,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OtlpExporterConfig {
    pub enabled: bool,
    pub endpoint: Option<String>,
    pub insecure: bool,
    pub headers: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatsdExporterConfig {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub prefix: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                port: 9090,
                metrics_path: "/metrics".to_string(),
                health_path: "/health".to_string(),
                pprof_enabled: false,
                interval: std::time::Duration::from_secs(30),
            },
            collectors: CollectorsConfig {
                enabled: vec!["system".to_string(), "process".to_string()],
                system: SystemCollectorConfig { enabled: true, interval: Duration::from_secs(30) },
                process: ProcessCollectorConfig { enabled: true, interval: Duration::from_secs(30) },
                docker: DockerCollectorConfig { enabled: false, interval: Duration::from_secs(30), socket: "/var/run/docker.sock".to_string() },
                kubernetes: KubernetesCollectorConfig { enabled: false, interval: Duration::from_secs(30), kubeconfig: None, namespace: None },
                aws: AwsCollectorConfig { enabled: false, interval: Duration::from_secs(60), region: None, namespaces: vec![] },
                azure: AzureCollectorConfig { enabled: false, interval: Duration::from_secs(60), subscription_id: None, resource_groups: vec![] },
                gcp: GcpCollectorConfig { enabled: false, interval: Duration::from_secs(60), project_id: None, metrics: vec![] },
            },
            exporters: ExportersConfig {
                prometheus: PrometheusExporterConfig { enabled: true, path: "/metrics".to_string() },
                otlp: OtlpExporterConfig { enabled: false, endpoint: None, insecure: false, headers: std::collections::HashMap::new() },
                statsd: StatsdExporterConfig { enabled: false, host: "localhost".to_string(), port: 8125, prefix: "cloud".to_string() },
            },
        }
    }
}