# Deployment Guide

Guía completa de despliegue: scripts, servicios systemd, backups y operaciones del clúster.

---

## Opciones de Despliegue

| Método | Comandos | Uso recomendado |
|---|---|---|
| **Ansible** (recomendado) | `ansible-playbook deploy_cluster.yml` | Producción, laboratorio |
| **Scripts** | `scripts/deploy.sh` | Desarrollo rápido |
| **Manual** | `cargo build && systemctl start` | Debugging, educación |

---

## 1. Despliegue con Ansible (Recomendado)

### Prerrequisitos

```bash
# En el control node (localhost)
sudo apt update
sudo apt install ansible python3-pip

# Instalar colecciones
ansible-galaxy collection install community.general

# Configurar SSH (si los nodos son remotos)
ssh-copy-id user@192.168.2.210
ssh-copy-id user@192.168.2.211
ssh-copy-id user@192.168.2.212
```

### Deploy Completo

```bash
# 1. Verificar inventario
ansible all --list-hosts

# 2. Deploy del clúster completo
ansible-playbook ansible/playbooks/deploy_cluster.yml

# 3. Verificar health
ansible-playbook ansible/playbooks/health_check.yml

# 4. Validar red
ansible-playbook ansible/playbooks/validate_network.yml
```

### Deploy Individual

```bash
# Desplegar un solo validator
ansible-playbook ansible/playbooks/deploy.yml -l ebpf-node-1

# Desplegar attacker-1
ansible-playbook ansible/playbooks/deploy_attacker.yml -l ebpf-attacker-1

# Desplegar victim-1
ansible-playbook ansible/playbooks/deploy_victim.yml -l ebpf-victim-1
```

---

## 2. Despliegue con Scripts

### deploy.sh

**Archivo**: `scripts/deploy.sh`

```bash
#!/bin/bash
# Despliegue completo del nodo eBPF

set -euo pipefail

# Variables
NODE_NAME="${1:-ebpf-node}"
BRANCH="${2:-main}"
RPC_PORT="${3:-8080}"
METRICS_PORT="${4:-9090}"
P2P_PORT="${5:-50000}"

echo "=== Deploying $NODE_NAME (branch: $BRANCH) ==="

# 1. Clone repository
git clone --branch "$BRANCH" https://github.com/87maxi/ebpf-blockchain.git /opt/ebpf-blockchain
cd /opt/ebpf-blockchain

# 2. Build
cargo build --release --package ebpf-node
cargo build --release --package ebpf-node-ebpf --target bpfel-unknown-unknown

# 3. Install binary
sudo cp target/release/ebpf-blockchain /usr/local/bin/
sudo chmod +x /usr/local/bin/ebpf-blockchain

# 4. Generate config
sudo mkdir -p /etc/ebpf-blockchain
cat > /etc/ebpf-blockchain/config.toml <<EOF
[node]
name = "$NODE_NAME"
rpc_port = $RPC_PORT
metrics_port = $METRICS_PORT

[p2p]
port = $P2P_PORT
bootstrap_peers = [
  "/dns4/ebpf-node-1/tcp/50000/p2p/...",
  "/dns4/ebpf-node-2/tcp/50000/p2p/...",
  "/dns4/ebpf-node-3/tcp/50000/p2p/..."
]

[ebpf]
interface = "eth0"

[security]
sybil_max_per_ip = 3
replay_cleanup_hours = 24
checkpoint_interval = 100
EOF

# 5. Deploy systemd service
sudo cp services/ebpf-blockchain-node${NODE_NAME#*-}.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable ebpf-blockchain-node${NODE_NAME#*-}
sudo systemctl start ebpf-blockchain-node${NODE_NAME#*-}

# 6. Health check
sleep 5
curl -sf http://localhost:$RPC_PORT/health || echo "Health check failed"

echo "=== Deploy complete ==="
```

### Ejecución

```bash
# Deploy node 1
sudo bash scripts/deploy.sh ebpf-node1 main 8080 9090 50000

# Deploy node 2
sudo bash scripts/deploy.sh ebpf-node2 main 8080 9090 50001

# Deploy node 3
sudo bash scripts/deploy.sh ebpf-node3 main 8080 9090 50002
```

---

## 3. Servicios Systemd

### ebpf-blockchain-node{1,2,3}.service

**Ubicación**: `services/ebpf-blockchain-node{1,2,3}.service`

```ini
[Unit]
Description=eBPF Blockchain Node
After=network.target docker.service
Wants=docker.service

[Service]
Type=simple
User=root
Group=root
ExecStart=/usr/local/bin/ebpf-blockchain \
  --interface eth0 \
  --rpc-port 8080 \
  --metrics-port 9090 \
  --p2p-port 50000 \
  --bootstrap-peer /ip4/192.168.2.210/tcp/50000 \
  --bootstrap-peer /ip4/192.168.2.211/tcp/50000 \
  --bootstrap-peer /ip4/192.168.2.212/tcp/50000
Restart=always
RestartSec=10
StandardOutput=journal
StandardError=journal
SyslogIdentifier=ebpf-blockchain-node

# Security hardening
NoNewPrivileges=true
ProtectSystem=strict
ReadWritePaths=/var/lib/ebpf-blockchain /var/log/ebpf-blockchain
ProtectHome=true
PrivateTmp=true

# Resource limits
LimitNOFILE=65536
LimitMEMLOCK=infinity

[Install]
WantedBy=multi-user.target
```

### Gestión de Servicios

```bash
# Ver estado
systemctl status ebpf-blockchain-node1

# Reiniciar
systemctl restart ebpf-blockchain-node1

# Ver logs
journalctl -u ebpf-blockchain-node1 -f

# Verificar que escucha puertos
ss -tlnp | grep -E '8080|9090|50000'
```

---

## 4. Scripts de Operación

### live-logs.sh

**Archivo**: `scripts/live-logs.sh`

```bash
#!/bin/bash
# Visualizador de logs en tiempo real desde Loki

LOKI_URL="${LOKI_URL:-http://localhost:3100}"
JOB="${1:-ebpf-nodes}"
LEVEL="${2:-info}"

# Query Loki
QUERY="{job=\"$JOB\", level=\"$LEVEL\"}"

echo "=== Live Logs: job=$JOB, level=$LEVEL ==="
echo "Loki: $LOKI_URL"
echo "----------------------------------------"

# Fetch and display logs
curl -s "$LOKI_URL/api/v1/query_range" \
  -d "query=$QUERY" \
  -d "limit=100" \
  -d "start=$(date -u +%s%3N)000000" \
  -d "end=$(date -u +%s%3N)000000" \
  --data-urlencode 'query={job="ebpf-nodes"}' \
  | jq -r '.data.result[].streams[] | .stream + " | " + (.values[] | join(","))' \
  | while read -r line; do
      echo "$line" | awk -F'|' '{print $1}'
      echo "$line" | awk -F'|' '{print $2}' | jq -r '.' 2>/dev/null || echo ""
    done

# Follow mode
watch -n 2 'curl -s "$LOKI_URL/api/v1/query_range" -d "query={job=\"$JOB\"}" -d "limit=50" -d "start=$(( $(date +%s) - 10 ))000000000" -d "end=$(date +%s)000000000"'
```

### backup.sh

**Archivo**: `scripts/backup.sh`

```bash
#!/bin/bash
# Backup automatizado del nodo eBPF

set -euo pipefail

BACKUP_BASE="/var/lib/ebpf-blockchain/backups"
TIMESTAMP=$(date +%Y-%m-%dT%H:%M:%SZ)
BACKUP_DIR="$BACKUP_BASE/${HOSTNAME}/${TIMESTAMP}"
MAX_BACKUPS=7

# Crear directorio de backup
mkdir -p "$BACKUP_DIR"

echo "=== Backup starting: $TIMESTAMP ==="

# 1. Backup RocksDB
if [ -d "/var/lib/ebpf-blockchain/data" ]; then
    cp -a /var/lib/ebpf-blockchain/data "$BACKUP_DIR/data"
    echo "[OK] RocksDB backed up"
fi

# 2. Backup configuration
cp -a /etc/ebpf-blockchain "$BACKUP_DIR/config" 2>/dev/null || true
echo "[OK] Configuration backed up"

# 3. Backup logs
if [ -d "/var/log/ebpf-blockchain" ]; then
    cp -a /var/log/ebpf-blockchain "$BACKUP_DIR/logs" 2>/dev/null || true
    echo "[OK] Logs backed up"
fi

# 4. Backup state
cp -a /var/lib/ebpf-blockchain/state "$BACKUP_DIR/state" 2>/dev/null || true
echo "[OK] State backed up"

# 5. Cleanup old backups
BACKUP_COUNT=$(ls -1d "$BACKUP_BASE/${HOSTNAME}/"* 2>/dev/null | wc -l)
if [ "$BACKUP_COUNT" -gt "$MAX_BACKUPS" ]; then
    REMOVE_COUNT=$((BACKUP_COUNT - MAX_BACKUPS))
    ls -1dt "$BACKUP_BASE/${HOSTNAME}/"* | tail -n "$REMOVE_COUNT" | xargs rm -rf
    echo "[OK] Removed $REMOVE_COUNT old backups"
fi

# 6. Update latest symlink
ln -sfn "$BACKUP_DIR" "$BACKUP_BASE/${HOSTNAME}/latest"
echo "[OK] Updated latest symlink"

echo "=== Backup complete: $BACKUP_DIR ==="

# Cron: 0 0,6,12,18 * * * /opt/ebpf-blockchain/scripts/backup.sh
```

### configure-lxd-ports.sh

**Archivo**: `scripts/configure-lxd-ports.sh`

```bash
#!/bin/bash
# Exponer puertos de los containers LXC

NAMES=("ebpf-node-1" "ebpf-node-2" "ebpf-node-3" "ebpf-victim-1" "ebpf-victim-2" "ebpf-attacker-1" "ebpf-attacker-2")

for name in "${NAMES[@]}"; do
    echo "Configuring ports for $name..."
    
    # RPC
    lxc config device add "$name" rpcipv4 unix-proxy listen=tcp:0.0.0.0:8080 connect=tcp:127.0.0.1:8080
    
    # Metrics
    lxc config device add "$name" metricsipv4 unix-proxy listen=tcp:0.0.0.0:9090 connect=tcp:127.0.0.1:9090
    
    # P2P TCP
    lxc config device add "$name" p2ptcp unix-proxy listen=tcp:0.0.0.0:50000 connect=tcp:127.0.0.1:50000
    
    # P2P QUIC
    lxc config device add "$name" p2pquic unix-datagram listen=udp:0.0.0.0:50001 connect=udp:127.0.0.1:50001
    
    echo "  [OK] Ports configured for $name"
done

echo "=== All ports configured ==="
```

---

## 5. Verificación Post-Deploy

### Health Checks

```bash
# Verificar que todos los nodos responden
for ip in 192.168.2.210 192.168.2.211 192.168.2.212; do
    echo "=== Node $ip ==="
    curl -sf "http://$ip:8080/health" | jq .status
done

# Verificar métricas
for ip in 192.168.2.210 192.168.2.211 192.168.2.212; do
    echo "=== Metrics $ip ==="
    curl -sf "http://$ip:9090/metrics" | grep -E "^(xdp_|p2p_|blocks_|transactions_)" | head -5
done

# Verificar monitoreo
echo "=== Prometheus Targets ==="
curl -s http://localhost:3000/api/health | jq .

echo "=== Grafana Dashboards ==="
curl -s "http://localhost:3000/api/search?query=" | jq -r '.[].title'
```

### Logs de Verificación

```bash
# Verificar pipeline de logs
bash scripts/verify-log-pipeline.sh

# Ver logs en vivo
bash scripts/live-logs.sh ebpf-nodes info
```

---

## 6. Backup y Restore

### Backup Manual

```bash
# En cada nodo
bash /opt/ebpf-blockchain/scripts/backup.sh

# Verificar backups
ls -la /var/lib/ebpf-blockchain/backups/${HOSTNAME}/
```

### Restore desde Backup

```bash
# Detener el servicio
sudo systemctl stop ebpf-blockchain-node1

# Restaurar datos
RESTORE_DIR="/var/lib/ebpf-blockchain/backups/ebpf-node1/latest/data"
sudo rm -rf /var/lib/ebpf-blockchain/data
sudo cp -a "$RESTORE_DIR" /var/lib/ebpf-blockchain/data

# Reiniciar
sudo systemctl start ebpf-blockchain-node1

# Verificar
curl -sf http://localhost:8080/health | jq .
```

---

## 7. Troubleshooting

### Problema: Nodo no responde en /health

```bash
# Verificar servicio
sudo systemctl status ebpf-blockchain-node1

# Ver logs
sudo journalctl -u ebpf-blockchain-node1 -n 100 --no-pager

# Verificar puertos
sudo ss -tlnp | grep -E '8080|9090'

# Verificar eBPF programs
sudo cat /sys/kernel/debug/tracing/trace_pipe | head -20
```

### Problema: P2P no conecta

```bash
# Verificar firewall
sudo ufw status
sudo iptables -L -n | grep 50000

# Verificar conectividad
nc -zv 192.168.2.211 50000
nc -zv 192.168.2.211 50001

# Verificar peers conectados
curl -sf http://localhost:8080/api/v1/network/peers | jq .
```

### Problema: Monitoreo no muestra datos

```bash
# Verificar targets de Prometheus
curl -s http://localhost:9090/api/v1/targets | jq '.data.activeTargets[].health'

# Verificar logs de Promtail
curl -s http://localhost:9080/metrics | grep promtail

# Verificar ingestión de Loki
curl -s 'http://localhost:3100/loki/api/v1/label/job/values'

# Verificar dashboards de Grafana
curl -s 'http://localhost:3000/api/search?query=' | jq '.[].title'
```

---

## Referencias

- [DEPLOYMENT.md](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/DEPLOYMENT.md)
- [OPERATIONS.md](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/OPERATIONS.md)
- [deploy.sh](https://github.com/87maxi/ebpf-blockchain/blob/main/scripts/deploy.sh)
- [backup.sh](https://github.com/87maxi/ebpf-blockchain/blob/main/scripts/backup.sh)
- [configure-lxd-ports.sh](https://github.com/87maxi/ebpf-blockchain/blob/main/scripts/configure-lxd-ports.sh)
- [deploy_cluster.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/ansible/playbooks/deploy_cluster.yml)
- [ANALYSIS: Log Collection](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/LOG_COLLECTION_ANALYSIS.md)
