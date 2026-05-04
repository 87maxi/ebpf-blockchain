# Future Roadmap

Objetivos futuros, features en planificación y áreas de mejora para el proyecto eBPF Blockchain.

---

## Resumen de Estado Actual

| Componente | Avance | Estado |
|---|---|---|
| eBPF XDP Program | ~95% | ✅ Casi completo |
| eBPF KProbes | ~90% | ✅ Casi completo |
| eBPF Ringbuf | ~40% | ⚠️ Comentado (verifier issues) |
| eBPF Hot Reload | ~95% | ✅ Casi completo |
| P2P Transport | ~95% | ✅ Casi completo |
| Gossipsub 1.1 | ~95% | ✅ Casi completo |
| Kademlia DHT | ~90% | ✅ Casi completo |
| P2P Sync | ~85% | ✅ Funcional |
| Event Loop | ~90% | ✅ Funcional |
| Consensus PoS | ~30% | ⚠️ Funcional básico |
| Security Modules | ~80% | ✅ Casi completo |
| API REST | ~100% | ✅ Completo |
| WebSocket | ~100% | ✅ Completo |
| Storage | ~100% | ✅ Completo |
| Monitoring | ~100% | ✅ Completo |
| Testing | ~60% | ⚠️ Unit tests parciales |
| CI/CD | ~100% | ✅ Completo |

---

## Phase 1: Consolidación (Alto Prioridad)

### 1.1 Completar eBPF Ringbuf

**Estado**: ⚠️ Comentado por issues con verifier de eBPF

**Objetivo**:
- Activar `LATENCY_RINGBUF` y `PACKET_RINGBUF`
- Resolver restricciones del verifier eBPF
- Implementar lectura de ringbuf en user-space
- Enviar eventos de latencia y paquetes a Grafana/Loki

**Tareas**:
- [ ] Debug verifier errors en ringbuf.rs
- [ ] Probar con diferentes versiones de Aya
- [ ] Implementar ringbuf reader en user-space
- [ ] Conectar ringbuf events a Prometheus metrics

### 1.2 Expandir Tests Unitarios

**Estado**: ⚠️ 22 tests solo cubren seguridad y consenso básico

**Objetivo**:
- Tests de P2P networking
- Tests de API REST
- Tests de storage/backup
- Tests de eBPF loader (simulación)
- Integration tests completos

**Tareas**:
- [ ] Test mock para P2P swarm
- [ ] Test de endpoints REST con Actix test client
- [ ] Test de backup/restore cycle
- [ ] Test de hot reload simulation
- [ ] Fuzz testing para transaction parsing

### 1.3 Mejorar Consensus

**Estado**: ⚠️ Funcional básico, necesita robustez

**Objetivo**:
- Implementar stake manager real
- Mejorar detección de double-vote
- Implementar checkpoint signing
- Timeout mejorado con backoff

**Tareas**:
- [ ] Stake manager (balance, delegation)
- [ ] Double-vote evidence collection
- [ ] Checkpoint con firma multi-validator
- [ ] Timeout exponential backoff

---

## Phase 2: Nuevas Features (Media Prioridad)

### 2.1 Web UI

**Estado**: 📋 Planificado, no implementado

**Objetivo**: Dashboard web para monitoreo en tiempo real

**Features planificadas**:
- Real-time block explorer
- Peer topology visualization
- Security threat dashboard
- Transaction tracker
- eBPF program monitor

**Stack sugerido**: Rust + Leptos o TypeScript + React

### 2.2 CLI Tool

**Estado**: 📋 Planificado, no implementado

**Objetivo**: CLI para interactuar con el nodo

**Commands planificadas**:
- `ebpf-blockchain node info` — Info del nodo
- `ebpf-blockchain tx send` — Enviar transacción
- `ebpf-blockchain block list` — Listar bloques
- `ebpf-blockchain peer list` — Listar peers
- `ebpf-blockchain security blacklist` — Gestionar blacklist
- `ebpf-blockchain backup` — Trigger backup

**Stack**: clap + reqwest

### 2.3 Tracepoints

**Estado**: 📋 No implementado (solo KProbes)

**Objetivo**: Agregar tracepoints para observabilidad avanzada

**Tracepoints planificados**:
- `net:netif_receive_skb` (ya cubierto por KProbe)
- `sched:sched_switch` — Latencia de scheduling
- `block:block_rq_issue` — Latencia de disco
- `syscalls:sys_enter_read` — Latencia de I/O

### 2.4 Consensus Avanzado

**Objetivo**: Mejorar el algoritmo de consenso

**Features planificadas**:
- Tendermint-style consensus (2 fases: propose + commit)
- View change mechanism
- BFT fault tolerance
- Slashing automatizado con penalización proporcional
- Validator加入/exit (bond/unbond)

---

## Phase 3: Escalabilidad (Baja Prioridad)

### 3.1 Sharding

**Estado**: 📋 Investigación

**Objetivo**: Particionar la chain en shards

**Consideraciones**:
- Cross-shard transactions
- Sharding del state
- Sharding del P2P network
- Consensus inter-shard

### 3.2 State Pruning

**Estado**: 📋 Investigación

**Objetivo**: Reducir el tamaño de la DB

**Features**:
- Pruning de bloques antiguos (keep solo últimos N)
- State trie pruning
- Transaction history archival (off-chain)
- Checkpoint-based fast sync

### 3.3 Performance Optimization

**Objetivo**: Mejorar throughput y latencia

**Tareas**:
- [ ] Parallel transaction processing
- [ ] Batch database operations
- [ ] Connection pooling优化
- [ ] Gossipsub optimization (message caching)
- [ ] Memory profiling y optimization
- [ ] CPU affinity optimization

---

## Phase 4: Seguridad Avanzada

### 4.1 Zero Knowledge Proofs

**Estado**: 📋 Investigación

**Objetivo**: Privacy-preserving transactions

**Consideraciones**:
- zk-SNARKs para tx privacy
- Anonymous voting en consensus
- Private validator registration

### 4.2 Enhanced Security

**Objetivo**: Mejorar módulos de seguridad existentes

**Tareas**:
- [ ] DDoS protection layer (rate limiting mejorado)
- [ ] DNS seed nodes para bootstrap
- [ ] Peer scoring algorithm mejorado
- [ ] Automated threat response
- [ ] Security event correlation engine

### 4.3 Formal Verification

**Estado**: 📋 Investigación

**Objetivo**: Verificar correctness del consensus

**Tools**:
- TLA+ para model checking del consenso
- Prover para invariantes de la chain
- Model checking para eBPF programs

---

## Phase 5: Integración y Ecosistema

### 5.1 Cross-Chain

**Estado**: 📋 Investigación

**Objetivo**: Interoperabilidad con otras blockchains

**Consideraciones**:
- Bridge con Ethereum (via relayer)
- IBC (Inter-Blockchain Communication) compatibility
- Token swapping entre chains

### 5.2 Developer Tools

**Objetivo**: Mejorar experiencia de desarrollo

**Tareas**:
- [ ] SDK para dApps
- [ ] Smart contract support (WASM VM)
- [ ] IDE plugin
- [ ] Testnet deployment automation
- [ ] Explorer web completo

### 5.3 Production Hardening

**Objetivo**: Preparar para producción

**Tareas**:
- [ ] Load testing a escala
- [ ] Chaos engineering experiments
- [ ] Disaster recovery drill automation
- [ ] Performance benchmarking suite
- [ ] Compliance/security audit

---

## Milestones

| Milestone | Fecha Objetivo | Deliverables |
|---|---|---|
| **M1: Ringbuf + Tests** | Q1 2026 | Ringbuf activado, +50 tests unitarios |
| **M2: CLI Tool** | Q1 2026 | CLI funcional con 8+ commands |
| **M3: Consensus v2** | Q2 2026 | Tendermint-style, stake manager |
| **M4: Web UI Alpha** | Q2 2026 | Dashboard web básico |
| **M5: Production Ready** | Q3 2026 | Load testing, security audit |
| **M6: Cross-Chain** | Q4 2026 | Bridge con Ethereum |

---

## Contributing

### Áreas donde se necesita ayuda:

1. **Tests**: Expandir suite de tests unitarios e integración
2. **Web UI**: Frontend para monitoring y exploration
3. **Documentation**: Mejorar docs existentes, traducir
4. **Performance**: Profiling y optimization
5. **Security**: Audit y formal verification
6. **Deployment**: Docker/Kubernetes configurations

### Cómo contribuir:

1. Fork del repositorio
2. Crear feature branch
3. Implementar cambios + tests
4. Submit pull request
5. Follow [CONTRIBUTING.md](../CONTRIBUTING.md)

---

## Referencias

- [MEJORAS_SISTEMA_TODO.md](../plans/MEJORAS_SISTEMA_TODO.md)
- [SECURITY-OBSERVABILITY-STRATEGIC-PLAN.md](../plans/SECURITY-OBSERVABILITY-STRATEGIC-PLAN.md)
- [complete-refactoring-plan.md](../docs/complete-refactoring-plan.md)
- [core-migration.md](../docs/core-migration.md)
- [ARCHITECTURE.md](../ARCHITECTURE.md)
