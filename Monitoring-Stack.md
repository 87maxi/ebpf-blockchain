# Monitoring Stack

Stack de observabilidad GLPM: Grafana, Loki, Prometheus, Tempo, Alertmanager y Node Exporter. 8 servicios Docker, 50+ métricas, 22 alertas, 12 dashboards.

---

## Arquitectura del Stack

```
┌──────────────────────────────────────────────────────────────────────┐
│               MONITORING STACK (Docker Compose)                       │
│                                                                      │
│  Docker Network: ebpf-observability (bridge)                         │
│                                                                      │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐           │
│  │  Prometheus  │    │  Grafana     │    │    Loki      │           │
│  │  :9090       │    │  :3000       │    │  :3100       │           │
│  │              │    │              │    │              │           │
│  │ Scrape       │    │ Dashboards   │    │ Log          │           │
│  │ Alerts       │    │ Visualize    │    │ Ingest       │           │
│  │ Storage 15d  │    │ Query        │    │ Query        │           │
│  └──────┬───────┘    └──────┬───────┘    └──────┬───────┘           │
│         │                   │                   │                    │
│  ┌──────▼───────┐    ┌──────▼───────┐    ┌──────▼───────┐           │
│  │  Alert       │    │  Tempo       │    │  Promtail    │           │
│  │  Manager     │    │  :3200       │    │  :9080       │           │
│  │  :9093       │    │  :4317       │    │              │           │
│  │              │    │  :4318       │    │ Log          │           │
│  │ Route &      │    │  OTLP        │    │ Collector    │           │
│  │ Inhibit      │    │  Traces      │    │ JSON +       │           │
│  └──────────────┘    └──────────────┘    │ Docker +     │           │
│                                          │ System       │           │
│  ┌──────────────────┐    ┌──────────────▼──────────────┐           │
│  │ Node             │    │  EBPF Log                   │           │
│  │ Exporter         │    │  Forwarder                  │           │
│  │  :9100           │    │  (Custom Docker)            │           │
│  │                  │    │  SSH + Python               │           │
│  │ System metrics   │    │  Scrapes remote eBPF logs   │           │
│  └──────────────────┘    └─────────────────────────────┘           │
└──────────────────────────────────────────────────────────────────────┘
```

---

## Servicios del Stack

### 1. Prometheus

**Puerto**: `:9090` | **Retención**: 15 días, 10GB | **Scrape**: cada 15s

#### Targets

| Target | Address | Job |
|---|---|---|
| ebpf-node-1 | 192.168.2.210:9090 | ebpf-node metrics |
| ebpf-node-2 | 192.168.2.211:9090 | ebpf-node metrics |
| ebpf-node-3 | 192.168.2.212:9090 | ebpf-node metrics |
| ebpf-attacker-1 | 192.168.2.230:9090 | attacker metrics |
| ebpf-attacker-2 | 192.168.2.231:9090 | attacker metrics |
| ebpf-victim-1 | 192.168.2.220:9090 | victim metrics |
| ebpf-victim-2 | 192.168.2.221:9090 | victim metrics |
| node-exporter | localhost:9100 | system metrics |
| grafana | localhost:3000 | grafana metrics |

### 2. Alertmanager

**Puerto**: `:9093`

#### Routing

```
root
├── severity=critical → critical-alerts (wait: 10s, repeat: 1h)
└── severity=warning  → warning-alerts  (wait: 30s, repeat: 4h)

Inhibition: Critical inhibits Warning (same alert + cluster)
```

### 3. Grafana

**Puerto**: `:3000`

#### Datasources Provisionados

| Name | Type | URL |
|---|---|---|
| Prometheus | Prometheus | http://prometheus:9090 |
| Loki | Loki | http://loki:3100 |
| Tempo | Tempo | http://tempo:3200 |

#### Dashboards (12 archivos JSON)

| Dashboard | Archivos JSON | Enfoque |
|---|---|---|
| **Health Overview** | `health-overview.json` | Estado general del clúster |
| **Network P2P** | `network-p2p.json` | Actividad de red P2P |
| **Consensus** | `consensus.json` | Consenso PoS y bloques |
| **Transactions** | `transactions.json` | Transacciones y mempool |
| **Security Threats** | `security-threat.json` | Amenazas y detección |
| **eBPF Security Monitor** | `ebpf-security-monitor.json` | Monitoreo eBPF |
| **Network Attack Surface** | `network-attack-surface.json` | Superficie de ataque |
| **Consensus Integrity** | `consensus-integrity.json` | Integridad del consenso |
| **Block Generator Debug** | `block-generator-debug.json` | Debug del generador |
| **Log Pipeline Health** | `log-pipeline-health.json` | Salud del pipeline de logs |
| **Network Activity Debug** | `network-activity-debug.json` | Debug de actividad de red |

### 4. Loki

**Puerto**: `:3100` | **Retención**: 7 días | **Schema**: v13 + TSDB

```yaml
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

### 5. Promtail

**Puerto**: `:9080`

#### Scrape Jobs

| Job | Type | Sources | Pipeline |
|---|---|---|---|
| **ebpf-nodes** | JSON | `/var/log/ebpf-*.json` | JSON parse → regex |
| **docker-logs** | Docker | `container_*` | Docker format |
| **system-logs** | journald | `journald_*` | System journal |

### 6. Tempo

**Puertos**: `:3200` (HTTP), `:4317` (gRPC OTLP), `:4318` (HTTP OTLP)

```yaml
storage:
  trace:
    backend: local
    local:
      path: /tmp/tempo/blocks
```

### 7. Node Exporter

**Puerto**: `:9100`

| Categoría | Métricas |
|---|---|
| CPU | node_cpu_seconds_total, node_cpu_frequency_hertz |
| Memory | node_memory_MemTotal_bytes, node_memory_MemAvailable_bytes |
| Disk | node_disk_read_bytes_total, node_disk_written_bytes_total |
| Network | node_network_receive_bytes_total, node_network_transmit_bytes_total |
| Load | node_load1, node_load5, node_load15 |

### 8. EBPF Log Forwarder

**Script**: `monitoring/promtail/ebpf-log-forwarder.py`
**SSH Scraper**: `monitoring/promtail/ssh-log-scraper.sh`

Scrapear logs de nodos eBPF remotos vía SSH y enviarlos a Promtail/Loki.

---

## Prometheus Alert Rules (22 alerts)

### Network Alerts

| Alert | Condition | Severity |
|---|---|---|
| **HighPeerCount** | `p2p_peers_connected > 20` | warning |
| **PeerDisconnectionRate** | `rate(p2p_connections_closed[5m]) > 5` | warning |
| **HighNetworkLatency** | `network_latency_p99_milliseconds > 100` | critical |
| **BandwidthSaturation** | `rate(p2p_bandwidth_bytes[5m]) > 100000000` | warning |

### Consensus Alerts

| Alert | Condition | Severity |
|---|---|---|
| **ConsensusSlow** | `increase(consensus_rounds_total[5m]) < 1` | critical |
| **LowValidatorCount** | `validator_count < 2` | critical |
| **HighConsensusRoundRate** | `increase(consensus_rounds_total[1m]) > 10` | warning |
| **SlashingEventDetected** | `increase(slashing_events_total[1m]) > 0` | critical |

### Transaction Alerts

| Alert | Condition | Severity |
|---|---|---|
| **TransactionQueueOverflow** | `tx_queue_size > 1000` | warning |
| **HighTransactionFailureRate** | `rate(tx_failed_total[5m]) / rate(tx_processed_total[5m]) > 0.1` | critical |
| **LowTransactionThroughput** | `rate(tx_processed_total[5m]) < 1` | warning |
| **TransactionReplayAttack** | `increase(tx_replay_rejected_total[5m]) > 5` | critical |

### Security Alerts

| Alert | Condition | Severity |
|---|---|---|
| **SybilAttackDetected** | `security_sybil_blocked_total > 10` | critical |
| **XDPPacketDropRate** | `rate(xdp_packets_dropped_total[5m]) > 1000` | warning |
| **XDPBlacklistGrowing** | `xdp_blacklist_size > 50` | warning |

### System Alerts

| Alert | Condition | Severity |
|---|---|---|
| **HighMemoryUsage** | `node_memory_MemAvailable_bytes / node_memory_MemTotal_bytes < 0.1` | critical |
| **NodeDown** | `up == 0` | critical |
| **UptimeAnomaly** | `node_uptime_seconds < 300 AND up == 1` | warning |

---

## Métricas del Stack (50+)

| Categoría | Variables | Ejemplos |
|---|---|---|
| **eBPF** | 5 | `ebpf_node_xdp_packets_processed_total`, `ebpf_node_xdp_blacklist_size` |
| **Network** | 8 | `ebpf_node_peers_connected`, `ebpf_node_messages_received_total` |
| **Consensus** | 8 | `ebpf_node_blocks_proposed_total`, `ebpf_node_consensus_rounds_total` |
| **Transactions** | 8 | `ebpf_node_transactions_processed_total`, `ebpf_node_tx_replay_rejected_total` |
| **P2P** | 4 | `ebpf_node_messages_sent_total`, `ebpf_node_bandwidth_sent_bytes_total` |
| **Database** | 3 | `ebpf_node_rocksdb_write_rate_bytes_total`, `ebpf_node_rocksdb_db_size_bytes` |
| **Security** | 5 | `ebpf_node_security_vote_validation_failures`, `ebpf_node_security_blacklist_size` |
| **eBPF Hot Reload** | 2 | `ebpf_node_hot_reload_success_total`, `ebpf_node_hot_reload_failure_total` |
| **API** | 2 | `ebpf_node_api_request_duration`, `ebpf_node_api_requests_total` |
| **KProbes** | 1 | `ebpf_node_kprobe_hit_count_total` |

---

## Referencias

- [ADR-006: Observability Stack](../adr/006-observability-stack.md)
- [docker-compose.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/monitoring/docker-compose.yml)
- [prometheus.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/monitoring/prometheus/prometheus.yml)
- [alerts.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/monitoring/prometheus/alerts.yml)
- [loki-config.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/monitoring/loki/loki-config.yml)
