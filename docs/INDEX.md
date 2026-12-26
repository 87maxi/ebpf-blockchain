# 📘 eBPF Blockchain Documentation

**Version:** 2.0  
**Status:** ✅ Consolidated  
**Last Updated:** 2026-12-25

---

## 📋 Quick Navigation

### Core Documentation

| Document | Description |
|----------|-------------|
| **[README.md](../README.md)** | Project overview and quick start |
| **[ARCHITECTURE.md](ARCHITECTURE.md)** | Complete system architecture |
| **[API.md](API.md)** | API reference and endpoints |
| **[CONTRIBUTING.md](CONTRIBUTING.md)** | Contribution guidelines |

### Project Status

| Document | Description |
|----------|-------------|
| **[IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md)** | Current implementation status |
| **[IMPLEMENTATION_ANALYSIS.md](IMPLEMENTATION_ANALYSIS.md)** | Deep implementation analysis |

### Technical Deep Dives

| Category | Documents |
|----------|-----------|
| **[eBPF](eBPF/)** | XDP, KProbes, hot-reload |
| **[Consensus](consensus/)** | Proof of Stake mechanism |
| **[Security](security/)** | Security architecture |
| **[Monitoring](monitoring/)** | Observability setup |

### Reference

| Document | Description |
|----------|-------------|
| **[adr/README.md](adr/README.md)** | Architecture Decision Records |
| **[wiki/README.md](wiki/README.md)** | Common questions and answers |

---

## 🎯 Project Overview

The eBPF Blockchain Laboratory is an experimental system that combines three cutting-edge technologies:

- **eBPF** - Kernel-level network observability and security (XDP, KProbes)
- **Proof of Stake** - Distributed consensus with validator rotation and slashing
- **libp2p** - Decentralized P2P networking (gossipsub, DHT, QUIC)

### Key Features

- ✅ Real-time network packet analysis at kernel level
- ✅ Byzantine Fault Tolerant consensus
- ✅ Encrypted P2P communication
- ✅ Prometheus metrics and Grafana dashboards
- ✅ Hot-reload eBPF programs without restart
- ✅ Security threat detection and mitigation

### Technology Stack

| Technology | Purpose | Status |
|------------|---------|--------|
| **eBPF** | Kernel observability (XDP, KProbes) | ✅ Operational |
| **libp2p** | P2P networking (gossipsub, QUIC, DHT) | ✅ Operational |
| **Rust** | Core implementation language | ✅ Operational |
| **RocksDB** | Persistent storage | ✅ Operational |
| **Prometheus** | Metrics collection | ✅ Operational |
| **Grafana** | Visualization & monitoring | ✅ Operational |

---

## 📁 Documentation Structure

```
docs/
├── INDEX.md                    ← This index
├── README.md                   ← Main documentation (alias to INDEX.md)
├── ARCHITECTURE.md             ← System architecture
├── API.md                      ← API documentation
├── CONTRIBUTING.md             ← Contribution guidelines
├── IMPLEMENTATION_STATUS.md    ← Current implementation status
├── IMPLEMENTATION_ANALYSIS.md  ← Deep implementation analysis
│
├── adr/                        ← Architecture Decision Records
│   └── README.md
│
├── eBPF/                       ← eBPF programs documentation
│   ├── ady-framework-architecture.md
│   ├── ANALISIS_PROFUNDO_SISTEMA.md
│   ├── hot-reload-architecture.md
│   ├── ringbuf-migration.md
│   └── complete-refactoring-plan.md
│
├── consensus/                  ← Consensus documentation
│   └── README.md               ← To be created
│
├── security/                   ← Security documentation
│   └── OPERATIONS.md           ← To be created
│
└── monitoring/                 ← Monitoring documentation
    ├── DEPLOYMENT.md           ← Deployment guide
    └── LOG_COLLECTION_ANALYSIS.md
```

---

## 🔗 Related Documentation

- **[Main README](../README.md)** - Start here
- **[Architecture](docs/ARCHITECTURE.md)** - System design
- **[API Reference](docs/API.md)** - HTTP/WebSocket endpoints
- **[Deployment](docs/monitoring/DEPLOYMENT.md)** - Installation guide
- **[Contributing](docs/CONTRIBUTING.md)** - How to contribute

---

## 📝 Documentation Policy

All documentation follows these principles:

1. **Clear and Concise** - Easy to understand, no unnecessary complexity
2. **Up-to-Date** - Updated with each release
3. **Complete** - Covers all major topics
4. **Consistent** - Uniform style and formatting
5. **English** - All documentation in English

---

## 📜 License

Apache-2.0 AND GPL-2.0

---

**© 2026 eBPF Blockchain Laboratory**
