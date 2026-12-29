# eBPF Blockchain Laboratory 🔬

[![Rust](https://img.shields.io/badge/Rust-nightly-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-Apache--2.0%20OR%20GPL--2.0-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Linux-lightgrey.svg)](https://www.kernel.org/)

> **Experimental laboratory** for eBPF kernel-level observability, Proof of Stake consensus, and libp2p P2P networking. A distributed system combining kernel network monitoring with decentralized blockchain technology.

---

## 📋 Table of Contents

- [Overview](#overview)
- [Key Features](#key-features)
- [System Architecture](#system-architecture)
- [Quick Start](#quick-start)
- [Documentation](#documentation)
- [Installation](#installation)
- [Configuration](#configuration)
- [API Reference](#api-reference)
- [Security](#security)
- [Monitoring](#monitoring)
- [Troubleshooting](#troubleshooting)
- [Contributing](#contributing)
- [License](#license)

---

## 🎯 Overview

The eBPF Blockchain Laboratory is an **experimental research platform** designed to:

1. **Validate advanced blockchain architectures** through functional PoC implementation
2. **Compare cryptographic technologies** (ZK-SNARK vs FHE vs traditional cryptography)
3. **Simulate network attacks** in controlled laboratory with multi-node topology
4. **Generate validated technical knowledge** with benchmarks, benchmarks, and ADRs

### Technology Stack

| Technology | Purpose | Status |
|------------|---------|--------|
| **eBPF** | Kernel network observability (XDP, KProbes) | ✅ Operational |
| **libp2p** | P2P networking (gossipsub, QUIC, DHT) | ✅ Operational |
| **Rust** | Core implementation language | ✅ Operational |
| **RocksDB** | Persistent storage | ✅ Operational |
| **Prometheus** | Metrics collection | ✅ Operational |
| **Grafana** | Visualization & monitoring | ✅ Operational |

---

## ✨ Key Features

### eBPF Kernel Integration
- ✅ **XDP Filtering** - Real-time packet filtering at kernel level
- ✅ **KProbes Monitoring** - Network stack instrumentation
- ✅ **Hot Reload** - Update eBPF programs without restart
- ✅ **Tracepoints** - System call monitoring

### Proof of Stake Consensus
- 🚧 **Validator Rotation** - Round-robin proposer selection
- 🚧 **Quorum Mechanism** - 2/3 majority voting
- 🚧 **Slashing Conditions** - Misbehavior penalties
- 🚧 **Checkpointing** - State recovery points

### P2P Networking (libp2p)
- ✅ **Gossipsub** - Message propagation
- ✅ **QUIC Transport** - Encrypted transport
- ✅ **mDNS Discovery** - Local network discovery
- ✅ **DHT** - Distributed hash table

### Security & Privacy
- ✅ **Sybil Protection** - Peer identity verification
- ✅ **Replay Protection** - Nonce-based deduplication
- ✅ **Eclipse Protection** - Network isolation detection
- 🚧 **FHE Encryption** - Fully Homomorphic Encryption (experimental)
- 🚧 **ZK-SNARKs** - Zero-knowledge proofs (experimental)

### Observability
- ✅ **Prometheus Metrics** - Time-series metrics export
- ✅ **Grafana Dashboards** - 11+ preconfigured dashboards
- ✅ **Structured Logging** - JSON logs with tracing
- ✅ **Tracing** - Distributed tracing integration

---

## 🏗️ System Architecture

### High-Level Overview

```
┌─────────────────────────────────────────────────────────────┐
│                      CLIENT LAYER                           │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │    CLI       │  │   Web UI     │  │  External Apps   │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
└──────────────────────────┬──────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────┐
│                      API LAYER (Axum)                       │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │  HTTP API    │  │  WebSocket   │  │  Prometheus API  │  │
│  │  :9091       │  │  :9092       │  │  :9090           │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
└──────────────────────────┬──────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────┐
│                   APPLICATION LAYER (Rust/Tokio)            │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │  Consensus   │  │   Transaction│  │   State Manager  │  │
│  │   Engine     │  │     Pool     │  │                  │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │   P2P Layer  │  │  Security    │  │  Metrics         │  │
│  │  (libp2p)    │  │   Module     │  │  Collector       │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
└──────────────────────────┬──────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────┐
│                     STORAGE LAYER                           │
│  ┌──────────────────────────────────────────────────────┐  │
│  │              RocksDB (Persistent Storage)            │  │
│  └──────────────────────────────────────────────────────┘  │
└──────────────────────────┬──────────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────────┐
│                    KERNEL SPACE (eBPF)                      │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │    XDP       │  │   KProbes    │  │   Tracepoints    │  │
│  │  (Filtering) │  │  (Monitoring)│  │  (Debug)         │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

---

## 🚀 Quick Start

### Prerequisites

| Requirement | Minimum | Recommended |
|-------------|---------|-------------|
| OS | Linux 5.10 (with BTF) | Linux 6.5+ |
| CPU | 2 cores | 4+ cores |
| RAM | 4 GB | 8+ GB |
| Storage | 20 GB | 50+ GB SSD |

### Installation

```bash
# 1. Clone repository
git clone https://github.com/your-org/ebpf-blockchain.git
cd ebpf-blockchain

# 2. Install Rust nightly (required for eBPF)
rustup install nightly
rustup default nightly

# 3. Install eBPF dependencies
cargo install bpf-linker

# 4. Build the project
cargo build --release

# 5. Run the node
./target/release/ebpf-node --help
```

### Basic Usage

```bash
# Start a validator node
./target/release/ebpf-node --validator

# Connect to bootstrap nodes
./target/release/ebpf-node --bootstrap /ip4/192.168.1.100/tcp/9000

# Custom configuration
./target/release/ebpf-node \
  --iface eth0 \
  --port 9000 \
  --metrics-port 9090
```

---

## 📚 Documentation

Complete documentation is available in the `docs/` directory:

| Document | Description |
|----------|-------------|
| [docs/CONSOLIDATED.md](docs/CONSOLIDATED.md) | Unified documentation guide |
| [docs/INDEX.md](docs/INDEX.md) | Documentation index and navigation |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | System architecture |
| [docs/API.md](docs/API.md) | API reference |
| [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md) | Contribution guidelines |
| [docs/IMPLEMENTATION_STATUS.md](docs/IMPLEMENTATION_STATUS.md) | Current implementation status |
| [docs/ADR_CONSOLIDATED.md](docs/ADR_CONSOLIDATED.md) | Architecture decisions reference |

---

## ⚙️ Configuration

### Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `BOOTSTRAP_PEERS` | Comma-separated bootnodes | - |
| `IFACE` | Network interface | `eth0` |
| `P2P_PORT` | P2P networking port | `9000` |
| `API_PORT` | HTTP API port | `9091` |
| `WS_PORT` | WebSocket port | `9092` |
| `METRICS_PORT` | Prometheus port | `9090` |
| `DATA_DIR` | Database directory | `/var/lib/ebpf-blockchain/data` |

### Configuration File

Create `~/.ebpf-blockchain/config.toml`:

```toml
[node]
name = "validator-1"
validator = true

[p2p]
port = 9000
bootnodes = ["/ip4/192.168.1.100/tcp/9000"]

[api]
port = 9091
cors_origins = ["http://localhost:3000"]

[storage]
data_dir = "/var/lib/ebpf-blockchain/data"
```

---

## 🔌 API Reference

### Base URL
```
http://localhost:9091/api/v1
```

### Available Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/node/info` | Node information |
| GET | `/blocks/latest` | Latest block |
| GET | `/blocks/{height}` | Block by height |
| GET | `/transactions` | Transaction list |
| POST | `/transactions` | Create transaction |
| GET | `/peers` | Connected peers |
| GET | `/security/events` | Security events |

### Example Request

```bash
curl -X GET http://localhost:9091/api/v1/node/info \
  -H "Content-Type: application/json"
```

**Response:**
```json
{
  "node_id": "12D3KooW...",
  "version": "1.0.0",
  "uptime_seconds": 3600,
  "peers_connected": 5,
  "current_height": 42,
  "is_validator": true
}
```

See [docs/API.md](docs/API.md) for complete API documentation.

---

## 🔒 Security

### Security Features

- **Sybil Attack Protection** - Peer identity verification
- **Replay Attack Protection** - Nonce-based deduplication
- **Eclipse Attack Detection** - Network diversity monitoring
- **DDoS Mitigation** - Rate limiting and filtering

### Known Security Considerations

⚠️ **This is experimental software**. Production deployment requires:
- Security audit completion
- Penetration testing
- Incident response planning
- Key management system

See [docs/security/README.md](docs/security/README.md) for details.

---

## 📊 Monitoring

### Prometheus Metrics

Metrics are exposed at `http://localhost:9090/metrics`:

```
# eBPF Metrics
ebpf_xdp_packets_total
ebpf_kprobe_latencies_seconds
ebpf_programs_loaded

# Network Metrics
p2p_peers_connected
p2p_messages_received_total

# Consensus Metrics
consensus_height
consensus_votes_total
consensus_blocks_proposed

# Transaction Metrics
transactions_processed_total
transactions_pending
```

### Grafana Dashboards

Preconfigured dashboards available at `http://localhost:3000`:

1. **System Health** - Overall system status
2. **Network Overview** - P2P networking metrics
3. **Consensus** - Block production and voting
4. **Transactions** - Transaction processing
5. **eBPF Performance** - Kernel metrics

See [docs/monitoring/README.md](docs/monitoring/README.md) for setup.

---

## 🐛 Troubleshooting

### Common Issues

#### eBPF Build Fails
```
Error: bpf-linker not found
```
**Solution:**
```bash
cargo install bpf-linker
```

#### P2P Connection Issues
```
Error: Failed to dial peer
```
**Solution:**
- Check firewall rules (ports 9000, 9001)
- Verify bootstrap nodes are reachable
- Check network interface configuration

#### RocksDB Errors
```
Error: Database corrupted
```
**Solution:**
```bash
# Backup and restore from checkpoint
cp /var/lib/ebpf-blockchain/data/*.ldb /tmp/backup/
rm -rf /var/lib/ebpf-blockchain/data/*
# Restart node to rebuild
```

For more issues, see [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md).

---

## 🤝 Contributing

We welcome contributions! Please see:

- [Contributing Guide](docs/CONTRIBUTING.md)
- [Architecture Documentation](docs/ARCHITECTURE.md)
- [Implementation Status](docs/IMPLEMENTATION_STATUS.md)

### Development Setup

```bash
# Clone repository
git clone https://github.com/your-org/ebpf-blockchain.git
cd ebpf-blockchain

# Install development dependencies
cargo install cargo-watch cargo-tarpaulin

# Run tests
cargo test --all

# Run with auto-reload
cargo watch -x "test"
```

---

## 📄 License

This project is dual-licensed:

- **Apache License 2.0** ([LICENSE-APACHE](LICENSE-APACHE))
- **GPL-2.0** ([LICENSE-GPL](LICENSE-GPL))

Use the license that best fits your needs.

---

## 📞 Support

- **Documentation**: [docs/INDEX.md](docs/INDEX.md)
- **Issues**: [GitHub Issues](https://github.com/your-org/ebpf-blockchain/issues)
- **Discussions**: [GitHub Discussions](https://github.com/your-org/ebpf-blockchain/discussions)

---

**© 2026 eBPF Blockchain Laboratory**

Built with ❤️ using Rust, eBPF, and libp2p
