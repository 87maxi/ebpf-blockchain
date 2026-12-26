# eBPF Blockchain Monitoring Documentation

This directory contains monitoring and observability documentation for the eBPF Blockchain system.

## 📋 Overview

The monitoring stack provides comprehensive observability through:

- **Prometheus** - Time-series metrics collection
- **Grafana** - Visualization and dashboards
- **Structured Logging** - JSON-formatted application logs
- **eBPF Metrics** - Kernel-level performance data

## 📁 Files

| File | Description |
|------|-------------|
| `DEPLOYMENT.md` | Monitoring stack deployment guide |
| `LOG_COLLECTION_ANALYSIS.md` | Log collection and analysis setup |

## 📊 Monitoring Stack

### Prometheus Metrics

The system exposes metrics at `http://localhost:9090/metrics`:

#### eBPF Metrics
- `ebpf_xdp_packets_total` - Packets processed by XDP
- `ebpf_kprobe_latencies_seconds` - KProbes latency distribution
- `ebpf_programs_loaded` - Currently loaded eBPF programs

#### Network Metrics
- `p2p_peers_connected` - Active P2P peer connections
- `p2p_messages_received_total` - P2P messages received
- `p2p_messages_sent_total` - P2P messages sent

#### Consensus Metrics
- `consensus_height` - Current blockchain height
- `consensus_votes_total` - Total votes processed
- `consensus_blocks_proposed` - Blocks proposed

#### Transaction Metrics
- `transactions_processed_total` - Total transactions processed
- `transactions_pending` - Pending transactions in pool

### Grafana Dashboards

Preconfigured dashboards available at `http://localhost:3000`:

1. **System Health** - Overall system status and performance
2. **Network Overview** - P2P networking metrics and topology
3. **Consensus** - Block production and voting activity
4. **Transactions** - Transaction processing and latency
5. **eBPF Performance** - Kernel-level metrics and filtering

## 🔧 Configuration

### Prometheus Configuration

Create `prometheus.yml`:

```yaml
global:
  scrape_interval: 15s

scrape_configs:
  - job_name: 'ebpf-blockchain'
    static_configs:
      - targets: ['localhost:9090']
```

### Grafana Dashboards

Import dashboards from `grafana/dashboards/`:

```bash
grafana-cli plugins install grafana-piechart-panel
grafana-cli dashboards import dashboard.json
```

## 📈 Metrics Export

### Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `METRICS_ENABLED` | Enable metrics export | `true` |
| `METRICS_PORT` | Metrics server port | `9090` |
| `METRICS_PATH` | Metrics endpoint path | `/metrics` |

## 📊 Alerting Rules

Example Prometheus alerting rules:

```yaml
groups:
  - name: ebpf-blockchain
    rules:
      - alert: HighBlockLatency
        expr: consensus_block_latency_seconds > 10
        for: 5m
        labels:
          severity: warning
        annotations:
          summary: High block latency detected
```

## 🔗 Related Documentation

- **[Main Monitoring Guide](../README.md#monitoring)** - Monitoring overview
- **[Architecture](../ARCHITECTURE.md)** - Monitoring architecture
- **[DEPLOYMENT.md](DEPLOYMENT.md)** - Deployment instructions

---

**Last Updated:** 2026-12-25
