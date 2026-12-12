# rust-cloud-utils ⚡

[![Rust Version](https://img.shields.io/badge/Rust-1.75+-E57324?logo=rust)](https://www.rust-lang.org/)
[![Build Status](https://github.com/rodrigolira94/rust-cloud-utils/workflows/CI/badge.svg)](https://github.com/rodrigolira94/rust-cloud-utils/actions)
[![Release](https://img.shields.io/github/v/release/rodrigolira94/rust-cloud-utils)](https://github.com/rodrigolira94/rust-cloud-utils/releases)
[![License](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Crates.io](https://img.shields.io/crates/v/rust-cloud-utils)](https://crates.io/crates/rust-cloud-utils)

**High-performance Rust utilities for Cloud Infrastructure.**

Built for speed, safety, and observability. Processes 1M+ log lines/sec, exports metrics with <1% overhead, validates configs in milliseconds.

## ✨ Components

| Binary | Description | Performance |
|---|---|---|
| `log-processor` | Parse, filter, enrich, and ship logs (JSON, regex, syslog) | >1M lines/sec |
| `metrics-exporter` | System/cloud metrics → Prometheus, OpenTelemetry, StatsD | <1% CPU overhead |
| `config-validator` | Validate Terraform, Kubernetes, Helm, JSON Schema configs | <10ms per file |

## 🚀 Installation

### Pre-built Binaries
```bash
# Linux/macOS
curl -sL https://github.com/rodrigolira94/rust-cloud-utils/releases/latest/download/rust-cloud-utils-$(uname -s)-$(uname -m).tar.gz | tar xz
sudo mv log-processor metrics-exporter config-validator /usr/local/bin/

# Windows (PowerShell)
irm https://github.com/rodrigolira94/rust-cloud-utils/releases/latest/download/rust-cloud-utils-windows-x86_64.zip | iex
```

### Cargo (from source)
```bash
cargo install --git https://github.com/rodrigolira94/rust-cloud-utils.git --locked
```

### Docker
```bash
docker pull ghcr.io/rodrigolira94/rust-cloud-utils:latest
docker run --rm ghcr.io/rodrigolira94/rust-cloud-utils:latest log-processor --help
```

### Homebrew (coming soon)
```bash
brew tap rodrigolira94/tap
brew install rust-cloud-utils
```

## 📖 Usage

### Log Processor
```bash
# Parse JSON logs, filter by level, ship to Loki
log-processor parse \
  --input /var/log/app.json \
  --format json \
  --filter 'level=error,warn' \
  --output loki \
  --loki-url http://loki:3100/loki/api/v1/push

# Regex parsing with enrichment
log-processor parse \
  --input /var/log/nginx/access.log \
  --format regex \
  --pattern '(?P<ip>\S+) - - \[(?P<time>[^\]]+)\] "(?P<method>\S+) (?P<path>\S+) HTTP/(?P<version>[\d.]+)" (?P<status>\d+) (?P<size>\d+)' \
  --enrich geoip \
  --output elasticsearch \
  --es-url https://es:9200

# Multi-file tail with rotation handling
log-processor tail \
  --paths /var/log/app/*.log \
  --format json \
  --output stdout \
  --batch-size 1000 \
  --flush-interval 5s
```

### Metrics Exporter
```bash
# Prometheus metrics on :9090/metrics
metrics-exporter serve \
  --port 9090 \
  --interval 30s \
  --collectors system,process,docker,kubernetes,aws,azure,gcp

# OpenTelemetry export
metrics-exporter serve \
  --port 9090 \
  --otlp-endpoint http://otel:4317 \
  --otlp-insecure \
  --interval 15s

# StatsD push
metrics-exporter serve \
  --statsd-host telegraf:8125 \
  --prefix cloud.infra \
  --interval 10s
```

### Config Validator
```bash
# Validate Kubernetes manifests
config-validator validate \
  --schema kubernetes \
  --input ./k8s/ \
  --strict \
  --output sarif > validation.sarif

# Validate Terraform plan
config-validator validate \
  --schema terraform \
  --input tfplan.json \
  --policy ./policies/ \
  --output json

# Validate Helm values
config-validator validate \
  --schema helm \
  --input values.yaml \
  --schema-file ./schemas/helm-values.json

# JSON Schema validation
config-validator validate \
  --schema jsonschema \
  --input config.json \
  --schema-file schema.json
```

## ⚙️ Configuration

### Environment Variables
```bash
# Log processor
export LOG_PROCESSOR_BATCH_SIZE=1000
export LOG_PROCESSOR_FLUSH_INTERVAL=5s
export LOG_PROCESSOR_BUFFER_MEMORY=100MB

# Metrics exporter
export METRICS_EXPORTER_PORT=9090
export METRICS_EXPORTER_INTERVAL=30s
export METRICS_EXPORTER_OTLP_ENDPOINT=http://otel:4317

# Config validator
export CONFIG_VALIDATOR_POLICY_DIR=/etc/rust-cloud-utils/policies
export CONFIG_VALIDATOR_SCHEMA_DIR=/etc/rust-cloud-utils/schemas
```

### Config File (`/etc/rust-cloud-utils/config.toml` or `~/.config/rust-cloud-utils/config.toml`)
```toml
[log_processor]
batch_size = 1000
flush_interval = "5s"
buffer_memory = "100MB"
default_output = "stdout"

[metrics_exporter]
port = 9090
interval = "30s"
collectors = ["system", "process", "docker", "kubernetes", "aws", "azure", "gcp"]
otlp_endpoint = "http://otel:4317"
otlp_insecure = true

[config_validator]
policy_dir = "/etc/rust-cloud-utils/policies"
schema_dir = "/etc/rust-cloud-utils/schemas"
default_output = "table"
strict_mode = true
```

## 🧪 Testing
```bash
# Unit tests
cargo test

# Integration tests (requires docker)
cargo test --features integration-tests

# Benchmarks
cargo bench

# Fuzzing (requires cargo-fuzz)
cargo fuzz run parse_json
```

## 🏗️ Building
```bash
# Development build
cargo build

# Release build (optimized)
cargo build --release

# Static binary (musl)
cargo build --release --target x86_64-unknown-linux-musl

# Cross-compile
cross build --release --target aarch64-unknown-linux-gnu
```

## 📦 Release Process
```bash
# Tag and push
git tag -a v0.2.0 -m "Release v0.2.0"
git push origin v0.2.0

# GitHub Actions handles:
# - Cross-platform builds (Linux x86_64/aarch64, macOS x86_64/aarch64, Windows x86_64)
# - Static musl binaries for Linux
# - Checksums and signatures (cosign)
# - GitHub Release creation
# - crates.io publish (if configured)
```

## 📊 Benchmarks

| Component | Throughput | Latency (p99) | Memory |
|---|---|---|---|
| `log-processor` (JSON) | 1.2M lines/sec | 2ms | 45MB |
| `log-processor` (regex) | 800K lines/sec | 5ms | 60MB |
| `metrics-exporter` | 50K metrics/sec | 1ms | 30MB |
| `config-validator` (K8s) | 2K resources/sec | 8ms | 25MB |

*Benchmarks on: AMD EPYC 7763, 64GB RAM, Linux 6.5*

## 🤝 Contributing
1. Fork the repository
2. Create feature branch (`git checkout -b feature/amazing-feature`)
3. Commit changes (`git commit -m 'feat: add amazing feature'`)
4. Push to branch (`git push origin feature/amazing-feature`)
5. Open Pull Request

## 📄 License
MIT License - see [LICENSE](LICENSE) for details.

## 👤 Author
**Rodrigo Lira** — Cloud Engineer | Platform Engineer | SRE
- LinkedIn: [linkedin.com/in/liraa021](https://linkedin.com/in/liraa021)
- Email: rodrigolira94@gmail.com
- GitHub: [@rodrigolira94](https://github.com/rodrigolira94)

## 🙏 Acknowledgments
- [Tokio](https://tokio.rs/) — Async runtime
- [Serde](https://serde.rs/) — Serialization
- [Clap](https://clap.rs/) — CLI parsing
- [Prometheus](https://prometheus.io/) — Metrics
- [OpenTelemetry Rust](https://github.com/open-telemetry/opentelemetry-rust)
- [Kube-rs](https://kube.rs/) — Kubernetes client
- [Json Schema](https://github.com/jaemk/json-schema-rs)