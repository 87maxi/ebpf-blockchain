# eBPF Blockchain Wiki

Documentación completa del sistema eBPF Blockchain — laboratorio experimental de observabilidad en kernel, consenso Proof of Stake y networking P2P.

---

## Tabla de Contenidos

### Arquitectura General
- [[System-Architecture]] — Visión general, capas del sistema, diagrama de arquitectura, principios de diseño
- [[Network-Topology]] — Topología del laboratorio LXD, topología de red, asignación de puertos, diagrama de red

### Módulos del Sistema
- [[Module-Overview]] — Vista general de todos los módulos, estructura del workspace, dependencias
- [[ebpf-kernel-module]] — Programas eBPF (XDP, KProbes), mapas del kernel, hot-reload
- [[consensus-module]] — Consenso PoS, generación de bloques, quorum, Ed25519, slashing
- [[p2p-networking-module]] — libp2p, Gossipsub, Kademlia DHT, transporte TCP/QUIC
- [[security-module]] — Replay Protection, Sybil Protection, Eclipse Attack Detection, Peer Store
- [[api-gateway-module]] — API REST (Axum), WebSocket, endpoints, JSON-RPC

### Capa de Datos
- [[storage-module]] — RocksDB, modelado de datos, backup y recovery

### Observabilidad
- [[monitoring-stack]] — Stack GLPM (Grafana, Loki, Prometheus, Tempo), dashboards, alertas

### Infraestructura
- [[ansible-infrastructure]] — Playbooks, roles, inventario, despliegue automatizado
- [[deployment-guide]] — Guía de despliegue, scripts, servicios systemd

### Herramientas
- [[simulation-tool]] — ebpf-simulation (tráfico realista, ataques)
- [[block-generator]] — Generador de transacciones con métricas Prometheus

---

## Características Principales

| Característica | Descripción |
|---|---|
| **eBPF en Kernel** | XDP para filtrado a nivel driver + KProbes para monitoreo de latencia |
| **Consenso PoS** | Proof of Stake con rotación de proponentes, quorum 2/3, firmas Ed25519 |
| **Networking P2P** | libp2p con Gossipsub 1.1, Kademlia DHT, QUIC/TCP, Noise encryption |
| **Seguridad** | Anti-replay, anti-Sybil, anti-eclipse, anti-double-vote, blacklist/whitelist |
| **Observabilidad** | 12 dashboards Grafana, 22 alertas Prometheus, logs estructurados, distributed tracing |
| **Despliegue** | Ansible automatizado, 7 nodos LXC, 3 playbooks de ataque |
| **Simulación** | Tráfico realista con patrones de carga y simulación de ataques |

## Quick Links

- [GitHub Repository](https://github.com/87maxi/ebpf-blockchain)
- [Issues](https://github.com/87maxi/ebpf-blockchain/issues)
- [Architecture Decision Records](https://github.com/87maxi/ebpf-blockchain/tree/main/docs/adr)
- [API Documentation](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/API.md)
- [Architecture Document](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/ARCHITECTURE.md)
