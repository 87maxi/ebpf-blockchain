# Monitoring Stack

Stack de observabilidad GLPM: Grafana, Loki, Prometheus, Tempo, Alertmanager y Node Exporter.

---

## Arquitectura del Stack

```
┌──────────────────────────────────────────────────────────────────────┐
│                   MONITORING STACK (Docker Compose)                   │
│                                                                      │
│  ┌──────────────────────────────────────────────────────────────┐   │
│  │                    Docker Network                            │   │
│  │              ebpf-observability (bridge)                     │   │
│  │                                                              │   │
│  │  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐   │   │
│  │  │  Prometheus  │    │  Grafana     │    │    Loki      │   │   │
│  │  │  :9090       │    │  :3000       │    │  :3100       │   │   │
│  │  │              │    │              │    │              │   │   │
│  │  │ Scrape       │    │ Dashboards   │    │ Log          │   │   │
│  │  │ Alerts       │    │ Visualize    │    │ Ingest       │   │   │
│  │  │ Storage 15d  │    │ Query        │    │ Query        │   │   │
│  │  └──────┬───────┘    └──────┬───────┘    └──────┬───────┘   │   │
│  │         │                   │                   │           │   │
│  │  ┌──────▼───────┐    ┌──────▼───────┐    ┌──────▼───────┐   │   │
│  │  │  Alert       │    │  Tempo       │    │  Promtail    │   │   │
│  │  │  Manager     │    │  :3200       │    │  :9080       │   │   │
│  │  │  :9093       │    │  :4317       │    │              │   │   │
│  │  │              │    │  :4318       │    │ Log          │   │   │
│  │  │ Route &      │    │  OTLP        │    │ Collector    │   │   │
│  │  │ Inhibit      │    │  Traces      │    │ JSON +       │   │   │
│  │  └──────────────┘    └──────────────┘    │ Docker +     │   │   │
│  │                                          │ System       │   │   │
│  │  ┌──────────────────┐    ┌──────────────▼──────────────┐   │   │
│  │  │ Node             │    │  EBPF Log                   │   │   │
│  │  │ Exporter         │    │  Forwarder                  │   │   │
│  │  │  :9100           │    │  (Custom Docker)            │   │   │
│  │  │                  │    │  SSH + Python               │   │   │
│  │  │ System metrics   │    │  Scrapes remote eBPF logs   │   │   │
│  │  └──────────────────┘    └─────────────────────────────┘   │   │
│  └──────────────────────────────────────────────────────────────┘   │
│                                                                      │
│  ┌──────────────────────────────────────────────────────────────┐   │
│  │                    Data Flow                                │   │
│  │                                                              │   │
│  │  Nodos eBPF ──► Prometheus (scrape :9090/metrics)           │   │
│  │  Nodos eBPF ──► Node Exporter (scrape :9100)                │   │
│  │  Nodos eBPF ──► Promtail (push logs :9080)                  │   │
│  │  Promtail ─────► Loki (ingest logs :3100)                   │   │
│  │  EBPF Forwarder ──► Promtail (SSH scrape)                   │   │
│  │  Prometheus ─────► Alertmanager (alert notifications)        │   │
│  │  Grafana ───────► Prometheus, Loki, Tempo (query)           │   │
│  │  Tempo ─────────► OTLP receivers (gRPC:4317, HTTP:4318)     │   │
│  └──────────────────────────────────────────────────────────────┘   │
└──────────────────────────────────────────────────────────────────────┘
```

---

## Servicios del Stack

### 1. Prometheus

**Configuración**: `monitoring/prometheus/prometheus.yml`
**Puerto**: `:9090`
**Retención**: 15 días, máx 10GB

#### Target Scraping

| Target | Address | Interval | Job |
|---|---|---|---|
| ebpf-node-1 | 192.168.2.210:9090 | 15s | ebpf-node metrics |
| ebpf-node-2 | 192.168.2.211:9090 | 15s | ebpf-node metrics |
| ebpf-node-3 | 192.168.2.212:9090 | 15s | ebpf-node metrics |
| ebpf-attacker-1 | 192.168.2.230:9090 | 15s | attacker metrics |
| ebpf-attacker-2 | 192.168.2.231:9090 | 15s | attacker metrics |
| ebpf-victim-1 | 192.168.2.220:9090 | 15s | victim metrics |
| ebpf-victim-2 | 192.168.2.221:9090 | 15s | victim metrics |
| ebpf-block-generator | localhost:9090 | 15s | generator metrics |
| prometheus | localhost:9090 | 15s | self-monitoring |
| node-exporter | localhost:9100 | 15s | system metrics |
| grafana | localhost:3000 | 15s | grafana metrics |

#### Alert Files

| Archivo | Contenido |
|---|---|
| `prometheus/alerts.yml` | 19 alertas principales |
| `prometheus/alerts/security-alerts.yml` | Alertas de seguridad específicas |

---

### 2. Alertmanager

**Configuración**: `monitoring/prometheus/alertmanager.yml`
**Puerto**: `:9093`

#### Routing Tree

```
root
├── match: severity=critical
│   ├── wait: 10s
│   ├── repeat_interval: 1h
│   └── receiver: critical-alerts
│
└── match: severity=warning
    ├── wait: 30s
    ├── repeat_interval: 4h
    └── receiver: warning-alerts
```

#### Inhibition Rules

```
Critical inhibits Warning
│
When: alertname = same + cluster = same
Result: Warning suppressed
```

---

### 3. Grafana

**Puerto**: `:3000`
**Dashboards**: 12 archivos JSON auto-provisionados
**Datasources**: 3 provisionados automáticamente

#### Datasources Provisionados

| Name | Type | URL | Access |
|---|---|---|---|
| Prometheus | Prometheus | http://prometheus:9090 | Direct |
| Loki | Loki | http://loki:3100 | Direct |
| Tempo | Tempo | http://tempo:3200 | Direct |

#### Dashboards

| Dashboard | Archivos | Paneles | Enfoque |
|---|---|---|---|
| **Health Overview** | `health-overview.json` | 14 | Estado general del clúster |
| **Network P2P** | `network-p2p.json` | 13 | Actividad de red P2P |
| **Consensus** | `consensus.json` | 12 | Consenso PoS y bloques |
| **Transactions** | `transactions.json` | 11 | Transacciones y mempool |
| **Security Threats** | `security-threat.json` | 14 | Amenazas y detección |
| **eBPF Security Monitor** | `ebpf-security-monitor.json` | 8 | Monitoreo eBPF |
| **Network Attack Surface** | `network-attack-surface.json` | 7 | Superficie de ataque |
| **Consensus Integrity** | `consensus-integrity.json` | 8 | Integridad del consenso |
| **Block Generator Debug** | `block-generator-debug.json` | 6 | Debug del generador |
| **Log Pipeline Health** | `log-pipeline-health.json` | 7 | Salud del pipeline de logs |
| **Network Activity Debug** | `network-activity-debug.json` | 7 | Debug de actividad de red |

#### Provisioning

```yaml
# grafana/provisioning/dashboards/dashboards.yaml
apiVersion: 1

providers:
  - name: 'default'
    orgId: 1
    folder: ''
    type: file
    options:
      path: /var/lib/grafana/dashboards
      foldersFromFilesStructure: false
```

---

### 4. Loki

**Configuración**: `monitoring/loki/loki-config.yml`
**Puerto**: `:3100`
**Retención**: 7 días

#### Configuración

```yaml
schema_config:
  configs:
    - schema: v13
      store: tsdb

server:
  http_listen_port: 3100

storage:
  tsdb:
    index:
      period: 24h

limits_config:
  retention_period: 168h  # 7 days
  max_entries_limit_per_query: 5000

cache:
  embedded:
    ttl: 30m
    object_store: memory
    size_mb: 250
```

---

### 5. Promtail

**Configuración**: `monitoring/promtail/promtail-config.yml`
**Puerto**: `:9080`

#### Scrape Jobs

| Job | Type | Sources | Pipeline |
|---|---|---|---|
| **ebpf-nodes** | JSON | `/var/log/ebpf-*.json` | JSON parse → regex extraction |
| **docker-logs** | Docker | `container_*` | Docker log format |
| **system-logs** | journald | `journald_*` | System journal |
| **prometheus-logs** | Promtail | `prometheus_*` | Prometheus internal |

#### Pipeline Stage (ejemplo ebpf-nodes)

```yaml
pipeline_stages:
  - json:
      expressions:
        timestamp: timestamp
        level: level
        event: event
        message: message
  - regex:
      expression: '.*event=(?P<event_type>\w+).*'
  - timestamp:
      source: timestamp
      format: RFC3339Nano
  - labels:
      event:
      level:
```

---

### 6. Tempo

**Configuración**: `monitoring/tempo/tempo-config.yml`
**Puertos**: `:3200` (HTTP), `:4317` (gRPC OTLP), `:4318` (HTTP OTLP)

#### Receivers

| Protocol | Port | Purpose |
|---|---|---|
| OTLP gRPC | 4317 | OpenTelemetry spans (gRPC) |
| OTLP HTTP | 4318 | OpenTelemetry spans (HTTP) |

#### Storage

```yaml
storage:
  trace:
    backend: local
    local:
      path: /tmp/tempo/blocks
```

---

### 7. Node Exporter

**Imagen**: `prom/node-exporter:v1.7.0`
**Puerto**: `:9100`

#### Métricas Expon

| Categoría | Métricas |
|---|---|
| **CPU** | node_cpu_seconds_total, node_cpu_frequency_hertz |
| **Memory** | node_memory_MemTotal_bytes, node_memory_MemAvailable_bytes |
| **Disk** | node_disk_read_bytes_total, node_disk_written_bytes_total |
| **Network** | node_network_receive_bytes_total, node_network_transmit_bytes_total |
| **Load** | node_load1, node_load5, node_load15 |
| **Filesystem** | node_filesystem_avail_bytes, node_filesystem_size_bytes |

---

### 8. EBPF Log Forwarder

**Dockerfile**: `monitoring/promtail/Dockerfile.log-forwarder`
**Script principal**: `monitoring/promtail/ebpf-log-forwarder.py`
**SSH scraper**: `monitoring/promtail/ssh-log-scraper.sh`

#### Propósito

Scrapear logs de los nodos eBPF remotos vía SSH y enviarlos a Promtail/Loki.

```
SSH Scraping Flow:
┌──────────────┐     SSH      ┌──────────────┐     Push     ┌─────────┐
│ EBPF Log     │ ◄──────────► │ Log          │ ◄──────────► │ Promtail│
│ Forwarder    │  (read logs) │ Scraper      │  (JSON)      │ :9080   │
│ (Python)     │              │ (Bash)       │              │         │
└──────────────┘              └──────────────┘              │    │
                                                             ▼
                                                       ┌─────────┐
                                                       │   Loki  │
                                                       │ :3100   │
                                                       └─────────┘
```

---

## Prometheus Alert Rules

### Network Alerts (4)

| Alert | Condition | Severity | Description |
|---|---|---|---|
| **HighPeerCount** | `p2p_peers_connected > 20` | warning | Demasiados peers (posible Sybil) |
| **PeerDisconnectionRate** | `rate(p2p_connections_closed[5m]) > 5` | warning | Tasa alta de desconexiones |
| **HighNetworkLatency** | `network_latency_p99_milliseconds > 100` | critical | Latencia de red muy alta |
| **BandwidthSaturation** | `rate(p2p_bandwidth_bytes[5m]) > 100000000` | warning | Saturación de bandwidth |

### Consensus Alerts (4)

| Alert | Condition | Severity | Description |
|---|---|---|---|
| **ConsensusSlow** | `increase(consensus_rounds_total[5m]) < 1` | critical | Consenso no progresa |
| **LowValidatorCount** | `validator_count < 2` | critical | Pocos validadores (seguridad comprometida) |
| **HighConsensusRoundRate** | `increase(consensus_rounds_total[1m]) > 10` | warning | Rondas de consenso muy frecuentes |
| **SlashingEventDetected** | `increase(slashing_events_total[1m]) > 0` | critical | Evento de slashing detectado |

### Transaction Alerts (4)

| Alert | Condition | Severity | Description |
|---|---|---|---|
| **TransactionQueueOverflow** | `tx_queue_size > 1000` | warning | Cola de transacciones llena |
| **HighTransactionFailureRate** | `rate(tx_failed_total[5m]) / rate(tx_processed_total[5m]) > 0.1` | critical | 10%+ de txs fallidas |
| **LowTransactionThroughput** | `rate(tx_processed_total[5m]) < 1` | warning | Tasa de txs < 1/seg |
| **TransactionReplayAttack** | `increase(tx_replay_rejected_total[5m]) > 5` | critical | Ataque de replay detectado |

### Security Alerts (3)

| Alert | Condition | Severity | Description |
|---|---|---|---|
| **SybilAttackDetected** | `security_sybil_blocked_total > 10` | critical | Posible ataque Sybil |
| **XDPPacketDropRate** | `rate(xdp_packets_dropped_total[5m]) > 1000` | warning | Alta tasa de drops XDP |
| **XDPBlacklistGrowing** | `xdp_blacklist_size > 50` | warning | Blacklist eBPF creciendo |

### System Alerts (3)

| Alert | Condition | Severity | Description |
|---|---|---|---|
| **HighMemoryUsage** | `node_memory_MemAvailable_bytes / node_memory_MemTotal_bytes < 0.1` | critical | < 10% memoria disponible |
| **NodeDown** | `up == 0` | critical | Node no responde |
| **UptimeAnomaly** | `node_uptime_seconds < 300 AND up == 1` | warning | Reinicio reciente (< 5 min) |

---

## Grafana Dashboard Structure

### Health Overview (14 panels)

```
┌────────────────────────────────────────────────────────┐
│  Row 1: Cluster Status                                  │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐  │
│  │ Nodes Up │ │ Height   │ │ Peers    │ │ Uptime   │  │
│  │ Gauge    │ │ Gauge    │ │ Gauge    │ │ Gauge    │  │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘  │
│                                                        │
│  Row 2: Consensus Metrics                              │
│  ┌────────────────────┐ ┌────────────────────┐        │
│  │ Blocks Proposed (line) │ Consensus Rounds (bar)   │
│  └────────────────────┘ └────────────────────┘        │
│                                                        │
│  Row 3: Network Activity                               │
│  ┌────────────────────┐ ┌────────────────────┐        │
│  │ Latency P50/P99 (line) │ Peer Connections (gauge)  │
│  └────────────────────┘ └────────────────────┘        │
│                                                        │
│  Row 4: System Resources                               │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐              │
│  │ CPU %    │ │ Memory % │ │ Disk %   │              │
│  │ Gauge    │ │ Gauge    │ │ Gauge    │              │
│  └──────────┘ └──────────┘ └──────────┘              │
└────────────────────────────────────────────────────────┘
```

---

## Log Pipeline Verification

**Script**: `scripts/verify-log-pipeline.sh`

```bash
#!/bin/bash
# Verifica que el pipeline de logs esté funcionando

echo "=== Prometheus Targets ==="
curl -s http://localhost:9090/api/v1/targets | jq '.data.activeTargets[] | {job, health}'

echo "=== Loki Ingest Rate ==="
curl -s 'http://localhost:3100/loki/api/v1/stats' | jq

echo "=== Promtail Jobs ==="
curl -s http://localhost:9080/metrics | grep promtail

echo "=== Grafana Dashboards ==="
curl -s http://localhost:3000/api/search?query= | jq '.[].title'
```

---

## Referencias

- [ADR-006: Observability Stack](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/006-observability-stack.md)
- [docker-compose.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/monitoring/docker-compose.yml)
- [prometheus.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/monitoring/prometheus/prometheus.yml)
- [alerts.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/monitoring/prometheus/alerts.yml)
- [loki-config.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/monitoring/loki/loki-config.yml)
- [promtail-config.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/monitoring/promtail/promtail-config.yml)
- [ANALYSIS: Log Collection](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/LOG_COLLECTION_ANALYSIS.md)
