# 📘 eBPF Blockchain Documentation

**Version:** 3.0 - Consolidated  
**Status:** ✅ Fully Consolidated  
**Last Updated:** 2026-12-29

---

## 📋 Quick Navigation

### Core Documentation

| Document | Description |
|----------|-------------|
| **[README.md](../README.md)** | Project overview and quick start |
| **[CONSOLIDATED.md](CONSOLIDATED.md)** | Unified documentation guide |
| **[ARCHITECTURE.md](ARCHITECTURE.md)** | Complete system architecture |
| **[API.md](API.md)** | API reference and endpoints |
| **[CONTRIBUTING.md](CONTRIBUTING.md)** | Contribution guidelines |

### Project Status

| Document | Description |
|----------|-------------|
| **[IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md)** | Current implementation status |

### Reference & Decision Records

| Document | Description |
|----------|-------------|
| **[ADR_CONSOLIDATED.md](ADR_CONSOLIDATED.md)** | All ADRs consolidated reference |
| **[adr/README.md](adr/README.md)** | Architecture Decision Records |

### Technical Deep Dives

| Category | Description |
|----------|-------------|
| **[eBPF](eBPF/)** | XDP, KProbes, hot-reload |
| **[Consensus](consensus/)** | Proof of Stake mechanism |
| **[Security](security/)** | Security architecture |
| **[Monitoring](monitoring/)** | Observability setup |

### Archive

| Directory | Description |
|-----------|-------------|
| **[archive/obsolete/](archive/obsolete/)** | Obsolete and duplicate documentation |
| **[archive/session-logs/](archive/session-logs/)** | Session logs and checkpoints |
| **[archive/wiki/](archive/wiki/)** | Archived wiki documentation |

---

## 🎯 Project Overview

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

## 📁 Documentation Structure

```
docs/
├── CONSOLIDATED.md              ← Main unified documentation
├── ADR_CONSOLIDATED.md          ← All ADRs reference
├── INDEX.md                     ← This index
├── ARCHITECTURE.md              ← System architecture
├── API.md                       ← API reference
├── CONTRIBUTING.md              ← Contribution guidelines
├── IMPLEMENTATION_STATUS.md     ← Implementation status
├── ROADMAP_REFACTOR_ARCHIVE.md  ← Archived roadmap
│
├── archive/                     ← Archived documentation
│   ├── obsolete/                ← Obsolete files
│   ├── session-logs/            ← Session logs
│   └── wiki/                    ← Wiki archives
│
├── adr/                         ← Architecture Decision Records
│   ├── 001-rust-implementation.md
│   ├── 002-consensus-algorithm.md
│   ├── 003-ebpf-for-security.md
│   ├── 004-rocksdb-storage.md
│   ├── 005-libp2p-networking.md
│   ├── 006-observability-stack.md
│   └── README.md
│
├── eBPF/                        ← eBPF documentation
│   ├── ady-framework-architecture.md
│   ├── hot-reload-architecture.md
│   └── ringbuf-migration.md
│
├── consensus/                   ← Consensus documentation
│   └── README.md
│
├── security/                    ← Security documentation
│   ├── OPERATIONS.md
│   └── README.md
│
└── monitoring/                  ← Monitoring documentation
    ├── DEPLOYMENT.md
    └── README.md
```

---

## 🔗 Related Documentation

- **[Main README](../README.md)** - Start here
- **[Consolidated Guide](CONSOLIDATED.md)** - Unified documentation
- **[Architecture](ARCHITECTURE.md)** - System design
- **[API Reference](API.md)** - HTTP/WebSocket endpoints
- **[ADR Reference](ADR_CONSOLIDATED.md)** - Architecture decisions
- **[Implementation Status](IMPLEMENTATION_STATUS.md)** - Current status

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
