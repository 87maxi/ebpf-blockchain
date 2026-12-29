# Architecture Decision Records (ADR) - Consolidated Reference

**Version:** 1.0  
**Last Updated:** 2026-12-29

---

## Overview

This document provides a consolidated reference of all Architecture Decision Records (ADRs) for the eBPF Blockchain project. Individual ADRs in the `adr/` directory contain detailed context and reasoning.

| ID | Topic | Decision | Status | Date |
|----|-------|----------|--------|------|
| ADR-001 | Rust Implementation | Memory safety + eBPF support | ✅ Accepted | 2026-01-15 |
| ADR-002 | Consensus Algorithm | PoS with 2/3 quorum | ✅ Accepted | 2026-01-16 |
| ADR-003 | eBPF for Security | XDP + KProbes observability | ✅ Accepted | 2026-01-17 |
| ADR-004 | RocksDB Storage | Column families for persistence | ✅ Accepted | 2026-01-18 |
| ADR-005 | P2P Networking | libp2p with gossipsub + QUIC | ✅ Accepted | 2026-01-19 |
| ADR-006 | Observability Stack | Prometheus + Loki + Tempo | ✅ Accepted | 2026-01-20 |

---

## ADR-001: Choice of Rust for Implementation

**Status:** Accepted | **Date:** 2026-01-15

### Context
The eBPF Blockchain project requires a systems programming language that can operate in both kernel space (eBPF programs) and user space (blockchain node logic).

**Key Requirements:**
1. Memory safety without garbage collection overhead
2. High performance comparable to C/C++ for real-time packet processing
3. Reliable concurrency for P2P networking and consensus
4. Interoperability with eBPF through the Aya framework
5. Security against common vulnerabilities

### Decision
We chose **Rust** as the primary implementation language.

### Rationale
- **Memory safety without GC** - Ownership system prevents memory bugs at compile time
- **Zero-cost abstractions** - Performance comparable to C/C++
- **Excellent eBPF support** - Aya framework provides mature eBPF bindings
- **Async ecosystem** - Tokio provides high-performance async runtime
- **Growing ecosystem** - libp2p, RocksDB, Prometheus client

### References
- [ADR-001 Details](./001-rust-implementation.md)

---

## ADR-002: Consensus Algorithm Choice

**Status:** Accepted | **Date:** 2026-01-16

### Context
The consensus mechanism is the core of any blockchain system. Requirements include:
1. Works in a trusted environment (LXD containers, known validators)
2. Provides finality without excessive latency
3. Supports security against Sybil attacks
4. Integrates with eBPF-based identity verification
5. Scales efficiently with validator count

### Decision
We chose **Proof of Stake (PoS) with 2/3 quorum**.

### Algorithm Overview
```
1. Validators are selected based on stake weight
2. Proposer creates a block proposal
3. Validators vote via Gossipsub broadcast
4. Block finalized when 2/3 quorum reached
5. Finality is probabilistic (N confirmations = high confidence)
```

### Rationale
- **Energy efficiency** - No wasteful mining competition
- **Fast finality** - 2/3 quorum achievable with few validators
- **Sybil resistance** - Stake requirement prevents Sybil attacks
- **eBPF integration** - Stake and reputation managed via eBPF-verified identity
- **Simplicity** - Easier to implement and audit than PBFT or HotStuff

### References
- [ADR-002 Details](./002-consensus-algorithm.md)

---

## ADR-003: eBPF for Security

**Status:** Accepted | **Date:** 2026-01-17

### Context
The project requires kernel-level observability and security capabilities for:
1. Real-time network packet filtering
2. Latency monitoring and performance analysis
3. System call tracing for security events
4. Minimal overhead for production use

### Decision
We chose **eBPF with Aya framework** for kernel security and observability.

### Components
- **XDP (eXpress Data Path)** - Highest-performance packet filtering
- **KProbes** - Function-level tracing for latency monitoring
- **Tracepoints** - System call monitoring for security events

### Rationale
- **Kernel-level** - Filter packets before they reach user space
- **Zero overhead** - eBPF programs run in kernel without context switches
- **Hot reload** - Update programs without restart
- **Safety** - eBPF verifier ensures memory safety

### References
- [ADR-003 Details](./003-ebpf-for-security.md)

---

## ADR-004: RocksDB Storage Choice

**Status:** Accepted | **Date:** 2026-01-18

### Context
The blockchain requires persistent storage for:
1. Blocks and transactions
2. State data (stake, reputation, nonces)
3. Vote records and consensus data
4. Efficient querying and indexing

### Decision
We chose **RocksDB with Column Families**.

### Column Families
- `blocks_cf` - Block data by height
- `state_cf` - State transitions and data
- `votes_cf` - Consensus votes
- `txs_cf` - Transaction pool

### Rationale
- **High performance** - Log-structured merge-tree for writes
- **Compact storage** - Excellent compression
- **Column families** - Logical separation with single storage engine
- **Rust bindings** - Native rocksdb-rs crate available

### References
- [ADR-004 Details](./004-rocksdb-storage.md)

---

## ADR-005: P2P Networking with libp2p

**Status:** Accepted | **Date:** 2026-01-19

### Context
The blockchain requires decentralized peer-to-peer networking for:
1. Block and transaction propagation
2. Consensus message dissemination
3. Peer discovery and maintenance
4. Encrypted communication

### Decision
We chose **libp2p with gossipsub and QUIC**.

### Protocol Stack
- **Transport:** QUIC + TCP
- **Multiplexing:** Yamux
- **Encryption:** Noise
- **Discovery:** mDNS + Kademlia DHT
- **Message propagation:** Gossipsub 1.1

### Rationale
- **Mature ecosystem** - Battle-tested in production
- **Protocol flexibility** - Easy to add new protocols
- **Async-friendly** - Built on Tokio
- **Security** - Built-in encryption and authentication

### References
- [ADR-005 Details](./005-libp2p-networking.md)

---

## ADR-006: Observability Stack

**Status:** Accepted | **Date:** 2026-01-20

### Context
The system requires comprehensive observability for:
1. Performance monitoring and alerting
2. Debugging and troubleshooting
3. Capacity planning
4. Security incident response

### Decision
We chose the **Loki-Prometheus-Tempo stack**.

### Components
- **Prometheus** - Metrics collection and alerting
- **Loki** - Log aggregation
- **Tempo** - Distributed tracing
- **Grafana** - Visualization and dashboards

### Metrics Categories
- **eBPF** - XDP packets, KProbe latency
- **Network** - Peer connections, message counts
- **Consensus** - Block production, quorum status
- **Transactions** - Processing rates, mempool size
- **System** - CPU, memory, disk usage

### Rationale
- **Industry standard** - Widely adopted stack
- **Integration** - Seamless Prometheus-Grafana integration
- **Scalability** - Handles high cardinality metrics
- **Open source** - No vendor lock-in

### References
- [ADR-006 Details](./006-observability-stack.md)

---

## Writing New ADRs

### When to Create an ADR
- **Significant Architectural Change** - When making decisions affecting system architecture
- **Technology Selection** - When choosing between multiple options
- **Design Pattern** - When implementing patterns with long-term impact

### ADR Template

```markdown
# ADR-XXX: <Title>

## Status

[Proposed | Accepted | Deprecated | Superseded]

## Context

<Description of the problem and context>

## Decision

<Description of the decision made>

## Consequences

### Positive
- <Positive outcome>

### Negative
- <Negative outcome>

## References

- [Related document](link)
```

---

**Last Updated:** 2026-12-29  
**For detailed information, see individual ADR files in `adr/` directory.**
