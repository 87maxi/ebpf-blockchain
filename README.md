# eBPF Blockchain Laboratory 🔬

[![Rust](https://img.shields.io/badge/Rust-nightly-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-Apache--2.0%20OR%20GPL--2.0-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Linux-lightgrey.svg)](https://www.kernel.org/)
[![CI/CD](https://img.shields.io/badge/CI%2FCD-Stable-blue.svg)](.github/workflows/)

> **Experimental laboratory** for eBPF kernel-level observability, Proof of Stake consensus, and libp2p P2P networking. A distributed system combining kernel network monitoring with decentralized blockchain technology.

---

## 📋 Table of Contents

- [Overview](#overview)
- [Key Features](#key-features)
- [System Architecture](#system-architecture)
- [Quick Start](#quick-start)
- [Installation](#installation)
- [Configuration](#configuration)
- [API Reference](#api-reference)
- [Security](#security)
- [Monitoring](#monitoring)
- [Troubleshooting](#troubleshooting)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [License](#license)

---

## 🎯 Overview

The eBPF Blockchain Laboratory is an **experimental research platform** designed to:

1. **Validate advanced blockchain architectures** through functional PoC implementation
2. **Compare cryptographic technologies** (ZK-SNARK vs FHE vs traditional cryptography)
3. **Simulate network attacks** in controlled laboratory with multi-node topology
4. **Generate validated technical knowledge** with benchmarks, measurements, and ADRs

### Technology Stack

| Technology | Purpose | Status |
|------------|---------|--------|
| **eBPF** | Kernel network observability (XDP, KProbes) | ✅ Operational |
| **libp2p** | P2P networking (gossipsub, QUIC, DHT) | ✅ Operational |
| **Rust** | Core implementation language | ✅ Operational |
| **RocksDB** | Persistent storage | ✅ Operational |
| **OpenTelemetry** | Distributed tracing & metrics | ✅ Operational |
| **Prometheus** | Metrics collection | ✅ Operational |

---

## ✨ Key Features

### eBPF Kernel Integration
- ✅ **XDP Filtering** - Real-time packet filtering at kernel level
- ✅ **KProbes Monitoring** - Network stack instrumentation
- ✅ **Hot Reload** - Update eBPF programs without restart
- ✅ **Tracepoints** - System call monitoring

### Proof of Stake Consensus
- ✅ **Validator Rotation** - Round-robin proposer selection with AtomicU64
- ✅ **Quorum Mechanism** - 2/3 majority voting with real verification
- ✅ **Slashing Conditions** - Misbehavior penalties with O(1) counter
- ✅ **Checkpointing** - State recovery points

### P2P Networking (libp2p)
- ✅ **Gossipsub** - Message propagation
- ✅ **QUIC Transport** - Encrypted transport
- ✅ **mDNS Discovery** - Local network discovery
- ✅ **DHT** - Distributed hash table

### Security & Privacy
- ✅ **Sybil Protection** - Peer identity verification (max 3 connections/IP)
- ✅ **Replay Protection** - Nonce-based deduplication
- ✅ **Eclipse Protection** - Network isolation detection
- ✅ **FHE Encryption** - Fully Homomorphic Encryption (experimental)
- ✅ **ZK-SNARKs** - Zero-knowledge proofs (experimental)

### Observability
- ✅ **OpenTelemetry Metrics** - Time-series metrics with OTLP export
- ✅ **Prometheus Integration** - Compatible metrics export
- ✅ **Distributed Tracing** - Jaeger, Tempo, SigNoz support
- ✅ **Structured Logging** - JSON logs with tracing

### Performance Optimizations
- ✅ **HashSet Validators** - O(1) validator operations (10-1000x improvement)
- ✅ **Prefix Seek** - O(K) quorum verification vs O(N)
- ✅ **Atomic Counters** - Lock-free proposer rotation
- ✅ **WriteBatch** - Atomic block persistence

---

## 🏗️ System Architecture

### High-Level Architecture Diagram

```mermaid
graph TB
    subgraph "CLIENT LAYER"
        CLI[CLI Application]
        WEB[Web UI]
        EXT[External Apps]
    end
    
    subgraph "API LAYER (Axum)"
        HTTP[HTTP API :9091]
        WS[WebSocket :9092]
        PROM[Prometheus :9090]
    end
    
    subgraph "APPLICATION LAYER (Rust/Tokio)"
        CONSENSUS[Consensus Engine]
        TX_POOL[Transaction Pool]
        STATE[State Manager]
        P2P[P2P Layer libp2p]
        SECURITY[Security Module]
        METRICS[Metrics Collector]
    end
    
    subgraph "STORAGE LAYER"
        ROCKSDB[RocksDB Persistent Storage]
    end
    
    subgraph "KERNEL SPACE (eBPF)"
        XDP[XDP Filtering]
        KPROBES[KProbes Monitoring]
        TRACE[Tracepoints]
    end
    
    CLI --> HTTP
    WEB --> HTTP
    EXT --> HTTP
    HTTP --> CONSENSUS
    HTTP --> TX_POOL
    HTTP --> STATE
    HTTP --> P2P
    CONSENSUS --> P2P
    TX_POOL --> STATE
    STATE --> ROCKSDB
    P2P --> SECURITY
    METRICS --> PROM
    XDP --> KPROBES
    KPROBES --> TRACE
    ROCKSDB --> METRICS
```

### Component Interaction Diagram

```mermaid
sequenceDiagram
    participant Client
    participant API
    participant Consensus
    participant P2P
    participant Storage
    participant eBPF
    
    Client->>API: POST /transactions
    API->>Consensus: Validate transaction
    Consensus->>Storage: Check nonce
    Storage-->>Consensus: OK
    Consensus->>P2P: Propagate transaction
    P2P->>P2P: Gossip propagation
    P2P->>eBPF: Rate limiting check
    eBPF-->>P2P: Pass
    P2P-->>API: Transaction propagated
    API-->>Client: Transaction accepted
    
    Note over Consensus,Storage: Block Creation Cycle
    Consensus->>Storage: Get latest block
    Storage-->>Consensus: Block N
    Consensus->>P2P: Broadcast proposal
    P2P->>P2P: Validator voting
    P2P->>P2P: Quorum verification (2/3)
    P2P->>Storage: Commit block N+1
    Storage-->>Consensus: Block committed
```

### Security Architecture

```mermaid
graph LR
    subgraph "External Threats"
        SYBIL[Sybil Attack]
        REPLAY[Replay Attack]
        ECLIPSE[Eclipse Attack]
        DDOS[DDoS Attack]
    end
    
    subgraph "Security Layers"
        VERIFY[Peer Verification]
        NONCE[Nonce Validation]
        DIVERSITY[IP Diversity]
        RATE[Rate Limiting]
    end
    
    subgraph "eBPF Protection"
        XDP[XDP Filtering]
        MONITOR[Monitoring]
        BLOCK[Blacklist]
    end
    
    SYBIL --> VERIFY
    REPLAY --> NONCE
    ECLIPSE --> DIVERSITY
    DDOS --> RATE
    RATE --> XDP
    XDP --> BLOCK
    MONITOR --> BLOCK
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

## ⚙️ Configuration

### Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `OTEL_EXPORTER_OTLP_ENDPOINT` | OTLP endpoint for tracing | `http://localhost:4317` |
| `OTEL_SERVICE_NAME` | Service name for tracing | `ebpf-blockchain-node` |
| `EBPF_NETWORK_INTERFACE` | Network interface for eBPF | `eth0` |
| `XDP_ATTACH_MODE` | XDP attach mode | `generic` |
| `EBPF_MEMLOCK_LIMIT` | eBPF memory limit in KB | `0` (unlimited) |
| `P2P_PORT` | P2P networking port | `9000` |
| `RPC_PORT` | HTTP API port | `9091` |
| `WS_PORT` | WebSocket port | `9092` |
| `METRICS_PORT` | Prometheus port | `9090` |
| `DATA_DIR` | Database directory | `./data/<hostname>` |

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
data_dir = "./data"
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
| GET | `/health` | Health check |
| GET | `/metrics` | Prometheus metrics |

### Example Request

```bash
curl -X GET http://localhost:9091/api/v1/node/info \
  -H "Content-Type: application/json"
```

**Response:**
```json
{
  "node_id": "12D3KooW...",
  "version": "3.0.0",
  "uptime_seconds": 3600,
  "peers_connected": 5,
  "current_height": 42,
  "is_validator": true,
  "proposer_rotation_index": 1234,
  "blocks_proposed": 42,
  "transactions_processed": 156
}
```

See [docs/API.md](docs/API.md) for complete API documentation.

---

## 🔒 Security

### Security Features

- **Sybil Attack Protection** - Peer identity verification (max 3 connections per IP)
- **Replay Attack Protection** - Nonce-based deduplication (300s expiration)
- **Eclipse Attack Detection** - Network diversity monitoring
- **DDoS Mitigation** - Rate limiting and XDP filtering
- **Slashing Conditions** - Validator misbehavior penalties

### Known Security Considerations

⚠️ **This is experimental software**. Production deployment requires:
- Security audit completion
- Penetration testing
- Incident response planning
- Key management system

See [docs/security/README.md](docs/security/README.md) for details.

---

## 📊 Monitoring

### OpenTelemetry Metrics

Metrics are exposed via OTLP at `http://localhost:4317`:

```protobuf
// Available metrics
ebpf_node_xdp_packets_total
ebpf_node_xdp_packets_dropped_total
ebpf_node_peers_connected
ebpf_node_blocks_proposed_total
ebpf_node_transactions_processed_total
ebpf_node_slashing_events_total
```

### Prometheus Integration

Metrics available at `http://localhost:9090/metrics`:

```
# eBPF Metrics
ebpf_node_xdp_packets_processed_total{node="default"} 1000
ebpf_kprobe_hit_count{probe_name="network_handler"} 500

# Network Metrics
ebpf_node_peers_connected{status="active"} 5

# Consensus Metrics
ebpf_node_blocks_proposed_total 42
ebpf_node_slashing_events_total 0

# Transaction Metrics
ebpf_node_transactions_processed_total 156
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

For more issues, see [docs/troubleshooting.md](docs/troubleshooting.md).

---

## 📚 Documentation

Complete documentation available in `docs/`:

| Document | Description |
|----------|-------------|
| [docs/CONSOLIDATED.md](docs/CONSOLIDATED.md) | Unified documentation guide |
| [docs/INDEX.md](docs/INDEX.md) | Documentation index and navigation |
| [docs/architecture/ARCHITECTURE.md](docs/architecture/ARCHITECTURE.md) | System architecture |
| [docs/api/API.md](docs/api/API.md) | API reference |
| [docs/refactoring/ROADMAP.md](docs/refactoring/ROADMAP.md) | Refactoring roadmap |
| [docs/implementation/IMPLEMENTATION.md](docs/implementation/IMPLEMENTATION.md) | Implementation status |
| [docs/testing/TESTING.md](docs/testing/TESTING.md) | Testing guide |
| [docs/operations/OPERATIONS.md](docs/operations/OPERATIONS.md) | Operations guide |
| [docs/security/README.md](docs/security/README.md) | Security documentation |
| [docs/monitoring/MONITORING.md](docs/monitoring/MONITORING.md) | Monitoring guide |

---

## 🤝 Contributing

We welcome contributions! Please see:

- [Contributing Guide](docs/CONTRIBUTING.md)
- [Architecture Documentation](docs/architecture/ARCHITECTURE.md)
- [Implementation Status](docs/implementation/IMPLEMENTATION.md)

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

## 🔍 Audit History

### December 2026 Stability Audit (Completed)

**Date:** December 29, 2026  
**Status:** ✅ STABLE - All critical issues resolved

| Category | Issues Found | Fixed | Status |
|----------|--------------|-------|--------|
| CI/CD Workflows | 3 | 3 | ✅ |
| Legacy Code | 5 | 5 | ✅ |
| Environment Config | 2 | 2 | ✅ |
| Documentation | 4 | 4 | ✅ |

**Key Changes:**
- ✅ Added eBPF toolchain verification to CI/CD workflows
- ✅ Deprecated legacy timeout functions in favor of `TimeoutManager`
- ✅ Marked ARKWORKS/ZK-SNARK as experimental (not for production)
- ✅ Documented Ringbuf limitations in eBPF programs
- ✅ Fixed environment variable naming consistency
- ✅ Added comprehensive error documentation

**Production-Ready Components:**
- ✅ BLAKE3 hashing for block integrity
- ✅ Merkle Trees for inclusion proofs
- ✅ Prometheus metrics collection
- ✅ RocksDB persistence
- ✅ libp2p P2P networking

**Experimental Components (Research Only):**
- ⚠️ ARKWORKS/ZK-SNARK circuits (placeholder implementation)
- ⚠️ FHE (Fully Homomorphic Encryption)
- ⚠️ Poseidon hash for ZK circuits

See [docs/AUDIT_2026_12.md](docs/AUDIT_2026_12.md) for complete audit report.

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
