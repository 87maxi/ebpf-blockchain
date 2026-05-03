# Network Topology

Topología completa del laboratorio de 7 nodos, configuración de red LXD y asignación de puertos.

---

## Diagrama de Topología del Laboratorio

```
                              ┌─────────────────────────────────────┐
                              │         HOST PRINCIPAL              │
                              │   Bridge: lxdbr1 (192.168.2.1/24)  │
                              └────────────┬───────────────────────┘
                                           │
          ┌────────────────────────────────┼────────────────────────────────┐
          │                                │                                │
   ┌──────▼──────┐                  ┌──────▼──────┐                  ┌──────▼──────┐
   │ VALIDATORS  │                  │   TARGETS   │                  │ ATTACKERS  │
   │             │                  │             │                  │             │
   │ node-1  .210│◄─────────────────┤ victim-1 .220│                 │ attacker-1 .230│
   │ node-2  .211│◄─── P2P Mesh ───┤ victim-2 .221│◄─── Attack ────┤ attacker-2 .231│
   │ node-3  .212│                  │             │                  │             │
   └──────┬──────┘                  └──────┬──────┘                  └─────────────┘
          │                                │
          │                                │
   ┌──────▼────────────────────────────────▼──────┐
   │           MONITORING STACK                   │
   │  ┌──────────┐ ┌──────────┐ ┌──────────────┐  │
   │  │ Prometheus│ │ Grafana  │ │  Loki +      │  │
   │  │  :9090    │ │  :3000   │ │  Promtail    │  │
   │  │ AlertMgr  │ │          │ │  :9080       │  │
   │  │  :9093    │ │          │ │ + SSH Scraper│  │
   │  └──────────┘ └──────────┘ └──────────────┘  │
   │  ┌──────────┐ ┌──────────────┐ ┌──────────┐  │
   │  │ Tempo    │ │ Node Exporter│ │ Block    │  │
   │  │  :3200   │ │  :9100       │ │ Generator│  │
   │  └──────────┘ └──────────────┘ └──────────┘  │
   └──────────────────────────────────────────────┘
```

---

## Topología de Red

### Subred: `192.168.2.0/24` (Bridge `lxdbr1`)

```
192.168.2.1    → Gateway (lxdbr1 bridge)
192.168.2.210  → ebpf-node-1  (Validator 1 — Proposer rotation)
192.168.2.211  → ebpf-node-2  (Validator 2)
192.168.2.212  → ebpf-node-3  (Validator 3)
192.168.2.220  → ebpf-victim-1 (Target: Reduced security config)
192.168.2.221  → ebpf-victim-2 (Target: Reduced security config)
192.168.2.230  → ebpf-attacker-1 (Attack simulation: External attacks)
192.168.2.231  → ebpf-attacker-2 (Attack simulation: Internal attacks)
```

### Tipos de Nodos

| Tipo | Cantidad | Propósito | Configuración |
|---|---|---|---|
| **Validator** | 3 | Participan en consenso PoS, proponen bloques, firman con Ed25519 | Seguridad completa, todos los módulos activados |
| **Victim** | 2 | Objetivos de ataque, configuración de seguridad reducida | Sin Sybil protection, blacklist desactivada |
| **Attacker** | 2 | Simulan ataques reales contra la red | Herramientas de ataque instaladas |
| **Monitoring** | 1 | Stack GLPM completo (Prometheus, Grafana, Loki, Tempo) | Desplegado con Docker Compose |

---

## Asignación de Puertos

### Puertos del Nodo eBPF (por cada nodo)

| Servicio | Puerto | Protocolo | Acceso | Descripción |
|---|---|---|---|---|
| P2P TCP | 50000 | TCP | Inter-node | libp2p transporte TCP |
| P2P QUIC | 50001 | QUIC (UDP) | Inter-node | libp2p transporte QUIC |
| P2P mDNS | 5353 | UDP | Local | Discovery en red local |
| RPC API | 8080 | HTTP | Externo | REST API endpoints |
| Metrics | 9090 | HTTP | Monitoring | Prometheus `/metrics` |
| WebSocket | 9092 | WS | Externo | Eventos en tiempo real |

### Puertos del Stack de Monitoreo

| Servicio | Puerto | Protocolo | Acceso | Descripción |
|---|---|---|---|---|
| Prometheus | 9090 | HTTP | Monitoring | Scraping + UI |
| Alertmanager | 9093 | HTTP | Monitoring | Routing de alertas |
| Grafana | 3000 | HTTP | Externo | Dashboards + UI |
| Loki | 3100 | HTTP | Monitoring | Log aggregation |
| Promtail | 9080 | HTTP | Interno | Log collection |
| Tempo | 3200 | HTTP | Monitoring | Distributed tracing |
| Tempo OTLP | 4317/4318 | gRPC/HTTP | Monitoring | OpenTelemetry ingestion |
| Node Exporter | 9100 | HTTP | Monitoring | System metrics |

### Puertos de Herramientas

| Herramienta | Puerto | Protocolo | Acceso | Descripción |
|---|---|---|---|---|
| Block Generator | — | HTTP | Interno | Genera transacciones simuladas |
| Simulation Tool | — | CLI | Local | Tráfico realista con ataques |

---

## Comunicación entre Capas

### Tráfico P2P (Validators ↔ Validators)

```
Validator 1 (192.168.2.210)
    │ TCP:50000 ───────────────────┐
    │ QUIC:50001 ──────────────────┼── P2P Mesh (Gossipsub + Kademlia)
    │ TCP:50000 ◄─────────────────┤
    │ QUIC:50001 ◄────────────────┘
Validator 2 (192.168.2.211)
    │ TCP:50000 ───────────────────┐
    │ QUIC:50001 ──────────────────┼── P2P Mesh (Gossipsub + Kademlia)
    │ TCP:50000 ◄─────────────────┤
    │ QUIC:50001 ◄────────────────┘
Validator 3 (192.168.2.212)
```

### Tráfico de Monitoreo (Todos → Monitoring)

```
Todos los nodos (P2P, RPC) ──► Prometheus :9090 (scrape cada 15s)
Todos los nodos (logs) ──────► Promtail :9080 ──► Loki :3100
Todos los nodos (sysmetrics) ──► Node Exporter :9100 ──► Prometheus :9090
Prometheus :9090 ──► Alertmanager :9093 (alertas)
Grafana :3000 ──► Prometheus :9090 + Loki :3100 + Tempo :3200 (query)
```

### Tráfico de Ataque (Attackers → Victims/Validators)

```
attacker-1 (.230) ──► victim-1 (.220)  :8080  — Sybil, DDoS, Replay
attacker-1 (.230) ──► validator-1 (.210) :50000 — Flood de mensajes P2P
attacker-2 (.231) ──► validator-2 (.211) :50000 — Eclipse attack
attacker-2 (.231) ──► victim-2 (.221)  :8080  — Double-vote, Blacklist bypass
```

---

## Configuración LXD

### Perfil `ebpf-blockchain`

```
config:
  limits.cpu: "2"
  limits.memory: "4GiB"
  raw.lxc: "lxc.cgroup2.devices.allow: c *:* rwm"
  user.user-data: |
    #cloud-config
    apt:
      sources:
        rust-lang.list:
          source: "ppa:rust-lang/rust"
    packages:
      - build-essential
      - clang
      - llvm
      - libelf-dev
      - libbpf-dev
      - pkg-config
      - libssl-dev
      - jq
      - curl
      - git
      - docker.io
      - python3
```

### Configuración de Puertos (configure-lxd-ports.sh)

```bash
# Cada container LXC necesita exposición de puertos
lxc config device set ebpf-node-1 rpcipv4.ipv4.address 192.168.2.210
lxc config device set ebpf-node-1 rpcipv4 host protocol=tcp source_port=8080 dest_port=8080
lxc config device set ebpf-node-1 metricsipv4 host protocol=tcp source_port=9090 dest_port=9090
lxc config device set ebpf-node-1 p2ptcp host protocol=tcp source_port=50000 dest_port=50000
lxc config device set ebpf-node-1 p2pquic host protocol=udp source_port=50001 dest_port=50001
```

---

## Validación de Red

### Conectividad Esperada

```
Validator ──► Validator : OK (P2P + RPC)
Validator ──► Victim   : OK (RPC)
Attacker ──► Victim    : OK (Ataque exitoso)
Attacker ──► Validator : Bloqueado por XDP si no está en whitelist
Monitoring ──► Todos   : OK (scrape metrics + logs)
```

### Comandos de Validación

```bash
# Desde cualquier nodo, verificar conectividad P2P
curl -s http://192.168.2.210:8080/health
curl -s http://192.168.2.211:8080/api/v1/network/peers
curl -s http://192.168.2.212:9090/metrics | grep xdp_packets_processed

# Verificar monitoreo
curl -s http://localhost:3000/api/health
curl -s http://localhost:9090/api/v1/targets

# Validar pipeline de logs
curl -s http://localhost:3100/loki/api/v1/label/job/values
```

---

## Referencias

- [Ansible Inventory](https://github.com/87maxi/ebpf-blockchain/blob/main/ansible/inventory/hosts.yml)
- [Group Variables](https://github.com/87maxi/ebpf-blockchain/blob/main/ansible/inventory/group_vars/all.yml)
- [Deploy Cluster Playbook](https://github.com/87maxi/ebpf-blockchain/blob/main/ansible/playbooks/deploy_cluster.yml)
- [Configure LXD Ports Script](https://github.com/87maxi/ebpf-blockchain/blob/main/scripts/configure-lxd-ports.sh)
- [Network Validation Playbook](https://github.com/87maxi/ebpf-blockchain/blob/main/ansible/playbooks/validate_network.yml)
- [Local Lab Validation](https://github.com/87maxi/ebpf-blockchain/blob/main/plans/local-lab-lxdbr1-network-validation.md)
