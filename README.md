# eBPF Blockchain

Distributed consensus system with eBPF-based networking, FHE consensus, and cryptographic verification.

## Overview

A decentralized Proof-of-Stake blockchain featuring:
- **eBPF networking** - Kernel-level packet processing with XDP and KProbes
- **FHE consensus** - Homomorphic encryption for private voting
- **SHA-256 hashing** - Cryptographic block verification
- **RocksDB storage** - Persistent key management
- **Quorum 2/3** - Byzantine fault tolerant consensus
- **GLPM monitoring** - Grafana Loki Prometheus Tempo stack

## Architecture

```
eBPF Blockchain
├── ebpf-node/           # Main node implementation
│   ├── ebpf-node/       # User space (Rust/Tokio)
│   ├── ebpf-node-common # Shared utilities
│   └── ebpf-node-ebpf   # Kernel space (eBPF)
├── monitoring/          # GLPM observability stack
├── ansible/             # Infrastructure automation
└── docs/                # Documentation
```

### Components

| Component | Description |
|-----------|-------------|
| **eBPF XDP** | Kernel-level packet filtering and processing |
| **eBPF KProbes** | System call tracing and performance monitoring |
| **P2P Network** | libp2p with Gossipsub, DHT, and QUIC transport |
| **Consensus** | Proof-of-Stake with 2/3 quorum verification |
| **Security** | Ed25519 signatures, replay protection, Sybil resistance |
| **Storage** | RocksDB with keys: blocks, transactions, state |
| **API** | REST and WebSocket endpoints for node interaction |
| **Monitoring** | Prometheus metrics, Loki logs, Tempo traces |

## Quick Start

### Prerequisites

- Rust 1.70+
- eBPF toolchain (kernel headers, LLVM)
- RocksDB development libraries

### Installation

```bash
# Build node
cd ebpf-node/ebpf-node
cargo build --release

# Run node
./target/release/ebpf-node
```

### Configuration

Create `config.toml`:

```toml
[node]
peer_port = 9000
metrics_port = 9090
iface = "eth0"

[crypto]
key_persistence = "rocksdb"
quorum_threshold = "2/3"

[network]
discovery = ["kademlia", "mdns"]
protocol = "quic"
```

## Security

### Cryptographic Standards

| Algorithm | Use | Status |
|-----------|-----|--------|
| SHA-256 | Block hashing | ✅ Production |
| ChaCha20-Poly1305 | Encryption | ✅ Production |
| OsRng | Secure random number generation | ✅ Production |
| Ed25519 | Digital signatures | ✅ Production |

### Security Features

- **Replay Protection** - Nonce-based deduplication (300s window)
- **Sybil Protection** - Connection limits per IP (default: 3)
- **XDP Filtering** - Kernel-level packet filtering
- **Quorum Verification** - 2/3 consensus threshold
- **Slashing** - Automatic penalty for double-voting

## Monitoring

### Stack (GLPM)

- **Prometheus** - Metrics collection and storage (`:9090`)
- **Grafana** - Dashboards and visualization (`:3000`)
- **Loki** - Log aggregation (`:3100`)
- **Tempo** - Distributed tracing (`:3200`)

### Metrics

```prometheus
# Node metrics
ebpf_node_uptime_seconds
ebpf_node_peers_connected
ebpf_blocks_total
ebpf_blocks_height

# Consensus metrics
ebpf_consensus_rounds_total
ebpf_quorum_reached_total
ebpf_slashing_events_total

# Transaction metrics
ebpf_tx_total
ebpf_tx_latency_seconds
```

### Dashboards

- **Node Health** - Node status and performance
- **Consensus** - Consensus rounds and quorum
- **Network** - P2P connections and traffic
- **Security** - Security events and threats

## Development

### Setup

```bash
# Install dependencies
cargo install aya-ebpf-tools

# Run tests
cargo test --release

# Run linter
cargo clippy -- -D warnings
```

### eBPF Development

```bash
# Build eBPF programs
cd ebpf-node/ebpf-node-ebpf
cargo build --release --target bpfel

# Load into kernel
aya-ebpf-tools load target/bpfel/release/ebpf-node-ebpf
```

## API Endpoints

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/api/v1/node/info` | GET | Node information |
| `/api/v1/network/peers` | GET | Connected peers |
| `/api/v1/transactions` | POST | Submit transaction |
| `/api/v1/blocks/{height}` | GET | Get block by height |
| `/metrics` | GET | Prometheus metrics |
| `/health` | GET | Health check |

## Deployment

See [`docs/DEPLOYMENT.md`](docs/DEPLOYMENT.md) for deployment guide.

### Ansible

```bash
# Deploy cluster
ansible-playbook ansible/playbooks/deploy.yml \
    -i ansible/inventory/hosts.yml

# Deploy with monitoring
ansible-playbook ansible/playbooks/deploy_with_monitoring.yml
```

## Testing

```bash
# Unit tests
cargo test --release

# Integration tests
cargo test --release --test integration

# eBPF tests
cargo test --release --features ebpf-tests
```

## License

MIT License - see LICENSE file for details.

## Documentation

- [README](README.md) - This file
- [Architecture](docs/ARCHITECTURE.md) - System architecture
- [Deployment](docs/DEPLOYMENT.md) - Deployment guide
- [API](docs/API.md) - API reference

## Contributing

See [`docs/CONTRIBUTING.md`](docs/CONTRIBUTING.md).

## Contact

- **Issues:** GitHub Issues
- **Documentation:** `/docs` directory

---

**Version:** 4.0  
**Status:** ✅ Production Ready  
**Last Updated:** 2026-12-16
