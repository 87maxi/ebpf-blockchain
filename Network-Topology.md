# Network Topology

Topología completa del laboratorio de 7 nodos, configuración de red LXD y asignación de puertos.

---

## Diagrama de Topología del Laboratorio

```mermaid
graph TB
    subgraph Host["HOST PRINCIPAL<br/>Bridge: lxdbr1 (192.168.2.1/24)"]
        direction TB
        subgraph Validators["VALIDATORS"]
            V1["node-1 .210"]
            V2["node-2 .211"]
            V3["node-3 .212"]
        end

        subgraph Targets["TARGETS"]
            T1["victim-1 .220"]
            T2["victim-2 .221"]
        end

        subgraph Attackers["ATTACKERS"]
            A1["attacker-1 .230"]
            A2["attacker-2 .231"]
        end

        subgraph Monitoring["MONITORING STACK"]
            M1["Prometheus :9090"]
            M2["AlertMgr :9093"]
            M3["Grafana :3000"]
            M4["Loki + Promtail :9080"]
            M5["Tempo :3200"]
            M6["Node Exporter :9100"]
            M7["Block Generator"]
        end
    end

    V1 <-->|P2P Mesh| V2 <--> V3
    A1 -->|Attack| T1
    A2 -->|Attack| T2
    V1 -.->|Scrape| Monitoring
    V2 -.->|Scrape| Monitoring
    V3 -.->|Scrape| Monitoring
    T1 -.->|Scrape| Monitoring
    T2 -.->|Scrape| Monitoring
    A1 -.->|Scrape| Monitoring
    A2 -.->|Scrape| Monitoring

    style Host fill:#333,color:#fff
    style Validators fill:#2196f3,color:#fff
    style Targets fill:#ff9800,color:#000
    style Attackers fill:#f44336,color:#fff
    style Monitoring fill:#4caf50,color:#fff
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

### Representación Visual

```mermaid
graph LR
    subgraph Validator["Validator (3 nodos)<br/>Consenso PoS · Bloques · Ed25519"]
        direction TB
        V1["Seguridad completa<br/>Todos los módulos"]
    end

    subgraph Victim["Victim (2 nodos)<br/>Objetivos de ataque"]
        direction TB
        V2["Sin Sybil protection<br/>Blacklist desactivada"]
    end

    subgraph Attacker["Attacker (2 nodos)<br/>Simula ataques reales"]
        direction TB
        A1["Herramientas de ataque"]
    end

    subgraph Monitoring["Monitoring (1 nodo)<br/>Stack GLPM completo"]
        direction TB
        M1["Prometheus · Grafana · Loki · Tempo"]
    end

    style Validator fill:#2196f3,color:#fff
    style Victim fill:#ff9800,color:#000
    style Attacker fill:#f44336,color:#fff
    style Monitoring fill:#4caf50,color:#fff
```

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

```mermaid
flowchart LR
    V1["Validator 1<br/>192.168.2.210"]
    V2["Validator 2<br/>192.168.2.211"]
    V3["Validator 3<br/>192.168.2.212"]

    V1 <==|"TCP:50000 (bidirectional)"==> V2
    V1 <==|"QUIC:50001 (bidirectional)"==> V2
    V2 <==|"TCP:50000 (bidirectional)"==> V3
    V2 <==|"QUIC:50001 (bidirectional)"==> V3
    V1 <==|"P2P Mesh (Gossipsub + Kademlia)"==> V3

    style V1 fill:#2196f3,color:#fff
    style V2 fill:#2196f3,color:#fff
    style V3 fill:#2196f3,color:#fff
```

### Tráfico de Monitoreo (Todos → Monitoring)

```mermaid
flowchart LR
    subgraph Nodes["Todos los nodos"]
        N1["P2P + RPC metrics"]
        N2["logs"]
        N3["sysmetrics"]
    end

    subgraph MonitoringStack["Stack de Monitoreo"]
        direction TB
        Prometheus["Prometheus :9090<br/>scrape cada 15s"]
        Promtail["Promtail :9080"]
        NodeExp["Node Exporter :9100"]
        AlertMgr["Alertmanager :9093"]
        Grafana["Grafana :3000"]
        Loki["Loki :3100"]
        Tempo["Tempo :3200"]
    end

    N1 -->|"scrape 15s"| Prometheus
    N2 --> Promtail --> Loki
    N3 --> NodeExp --> Prometheus
    Prometheus -->|"alertas"| AlertMgr
    Grafana -->|"query"| Prometheus
    Grafana -->|"query"| Loki
    Grafana -->|"query"| Tempo
```

### Tráfico de Ataque (Attackers → Victims/Validators)

```mermaid
flowchart LR
    A1["attacker-1 .230"]
    A2["attacker-2 .231"]
    T1["victim-1 .220 :8080"]
    T2["victim-2 .221 :8080"]
    V1["validator-1 .210 :50000"]
    V2["validator-2 .211 :50000"]

    A1 -->|"Sybil, DDoS, Replay"| T1
    A1 -->|"Flood mensajes P2P"| V1
    A2 -->|"Eclipse attack"| V2
    A2 -->|"Double-vote, Blacklist bypass"| T2

    style A1 fill:#f44336,color:#fff
    style A2 fill:#f44336,color:#fff
    style T1 fill:#ff9800,color:#000
    style T2 fill:#ff9800,color:#000
    style V1 fill:#2196f3,color:#fff
    style V2 fill:#2196f3,color:#fff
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
