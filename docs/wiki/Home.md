# eBPF Blockchain Wiki

Documentación completa del sistema eBPF Blockchain — laboratorio experimental de observabilidad en kernel, consenso Proof of Stake y networking P2P.

---

## Tabla de Contenidos

### Arquitectura General
- [[System-Architecture]] — Visión general, capas del sistema, diagramas UML, principios de diseño, flujos de datos
- [[Network-Topology]] — Topología del laboratorio LXD, topología de red, asignación de puertos, diagrama de red
- [[Module-Overview]] — Vista general de todos los módulos, estructura del workspace, dependencias, tipos de datos

### Núcleo del Nodo
- [[EBPF-Kernel-Module]] — Programas eBPF (XDP, KProbes, Ringbuf), mapas del kernel, hot-reload
- [[Consensus-Module]] — Consenso PoS, generación de bloques, quorum 2/3, Ed25519, slashing, checkpoints
- [[P2P-Networking-Module]] — libp2p, Gossipsub 1.1, Kademlia DHT, transporte TCP/QUIC, event loop
- [[Security-Module]] — Replay Protection, Sybil Protection, Eclipse Attack Detection, Peer Store, integración
- [[Storage-Module]] — RocksDB, modelado de datos, key-space schema, backup y recovery

### Interfaz
- [[API-Gateway-Module]] — API REST (Axum), WebSocket, endpoints, JSON-RPC, gestión eBPF

### Observabilidad
- [[Monitoring-Stack]] — Stack GLPM (Grafana, Loki, Prometheus, Tempo), dashboards, alertas, log pipeline

### Infraestructura
- [[Ansible-Infrastructure]] — Playbooks, roles, inventario, despliegue automatizado
- [[Deployment-Guide]] — Guía de despliegue, scripts, servicios systemd, backup/restore, troubleshooting

### Testing & Quality
- [[Testing-Overview]] — Suite de tests unitarios, tests de seguridad, tests de consenso, cobertura

### CI/CD
- [[CI-CD-Pipeline]] — GitHub Actions, pipelines CI/CD, stages de despliegue

### Herramientas
- [[Simulation-Tool]] — ebpf-simulation (tráfico realista, ataques, patrones de carga)

### Roadmap
- [[Future-Roadmap]] — Objetivos futuros, features en planificación, áreas de mejora

---

## Características Principales

| Característica | Estado | Implementación |
|---|---|---|
| **eBPF en Kernel** | ✅ Implementado (~90%) | XDP con LPM Trie + KProbes latencia + Hot Reload |
| **Consenso PoS** | ✅ Implementado (~30%) | Rotación proponentes + quorum 2/3 + Ed25519 + slashing + checkpoints |
| **Networking P2P** | ✅ Implementado (~85%) | libp2p + Gossipsub 1.1 + Kademlia DHT + QUIC/TCP + mDNS + sync |
| **Seguridad** | ✅ Implementado (~80%) | Anti-replay + anti-Sybil + anti-eclipse + Peer Store + Ed25519 votes |
| **API REST** | ✅ 100% | 13 endpoints REST + WebSocket + JSON-RPC + eBPF management |
| **Observabilidad** | ✅ 100% | 50+ métricas Prometheus + 22 alertas + 12 dashboards Grafana + Loki + Tempo |
| **Despliegue** | ✅ 100% | Ansible (16 playbooks, 6 roles) + scripts + systemd |
| **Testing** | ✅ Parcial | Suite unitaria 482 líneas (replay, sybil, eclipse, block hash, signatures, quorum) |

## Quick Links

- [GitHub Repository](https://github.com/87maxi/ebpf-blockchain)
- [Architecture Decision Records](../adr/)
- [API Documentation](../API.md)
- [Architecture Document](../ARCHITECTURE.md)
- [OpenAPI Spec](../openapi.yml)
- [Deep System Analysis](../ANALISIS_PROFUNDO_SISTEMA.md)

---

## Resumen del Proyecto

eBPF Blockchain es un laboratorio experimental que integra tres tecnologías de vanguardia:

1. **eBPF** — Observabilidad y seguridad a nivel kernel: XDP para filtrado de paquetes en microsegundos, KProbes para monitoreo de latencia de red, Hot Reload para recarga dinámica sin reiniciar.

2. **Proof of Stake Consensus** — Consenso distribuido con rotación determinística de proponentes, quorum de 2/3, firmas criptográficas Ed25519 y mecanismo de slashing para penalizar mal comportamiento.

3. **libp2p P2P Networking** — Networking descentralizado con Gossipsub 1.1 para broadcast de mensajes, Kademlia DHT para routing, transporte QUIC/TCP con Noise encryption y mDNS discovery local.

**Principios de diseño:**
- Separación de kernel y user-space
- Defense in depth (5 capas de seguridad)
- Observability by default (métricas, logs, tracing)
- Zero trust architecture
- Graceful degradation under partial failure
