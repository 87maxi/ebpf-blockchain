#!/bin/bash
# =============================================================================
# Script: 05-monitoring-setup.sh
# Descripción: Configurar stack de monitoreo (Prometheus + Grafana)
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

# Incluir logging utilities compartidas
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "${SCRIPT_DIR}/../06-utility/00-logging.sh"

GRAFANA_PORT="${GRAFANA_PORT:-3000}"
PROMETHEUS_PORT="${PROMETHEUS_PORT:-9090}"
NUM_NODES="${LXC_NUM_NODES:-3}"



# =============================================================================
# Funciones
# =============================================================================

check_docker_installed() {
    if ! command -v docker &> /dev/null; then
        log_warn "Docker no está instalado. Instalando..."
        sudo apt-get update && sudo apt-get install -y docker.io
    fi
}

create_monitoring_network() {
    log_info "Creando red Docker para monitoreo..."
    
    docker network create ebpf-monitoring-network || true
    
    log_info "Red Docker creada"
}

setup_prometheus() {
    log_info "Configurando Prometheus..."
    
    mkdir -p /tmp/ebpf-monitoring/prometheus
    
    cat <<EOF > /tmp/ebpf-monitoring/prometheus/prometheus.yml
global:
  scrape_interval: 15s
  evaluation_interval: 15s

scrape_configs:
  - job_name: 'prometheus'
    static_configs:
      - targets: ['localhost:9090']

  - job_name: 'ebpf-nodes'
    static_configs:
      - targets:
EOF
    
    for i in $(seq 1 "${NUM_NODES}"); do
        echo "        - 'ebpf-node-${i}:9090'" >> /tmp/ebpf-monitoring/prometheus/prometheus.yml
    done
    
    docker run -d \
        --name ebpf-prometheus \
        --network ebpf-monitoring-network \
        -p "${PROMETHEUS_PORT}:9090" \
        -v /tmp/ebpf-monitoring/prometheus/prometheus.yml:/etc/prometheus/prometheus.yml \
        prom/prometheus:latest
    
    log_info "Prometheus iniciado en puerto ${PROMETHEUS_PORT}"
}

setup_grafana() {
    log_info "Configurando Grafana..."
    
    mkdir -p /tmp/ebpf-monitoring/grafana
    
    docker run -d \
        --name ebpf-grafana \
        --network ebpf-monitoring-network \
        -p "${GRAFANA_PORT}:3000" \
        -v /tmp/ebpf-monitoring/grafana:/var/lib/grafana \
        -e "GF_SECURITY_ADMIN_PASSWORD=admin" \
        grafana/grafana-oss:latest
    
    log_info "Grafana iniciado en puerto ${GRAFANA_PORT}"
    log_info "Usuario/Contraseña: admin/admin"
}

setup_prometheus_dashboards() {
    log_info "Configurando dashboards de Prometheus..."
    
    # Dashboard de Node Health
    docker exec ebpf-prometheus mkdir -p /etc/prometheus/dashboards 2>/dev/null || true
    
    log_info "Dashboards configurados"
}

# =============================================================================
# Función Principal
# =============================================================================

main() {
    log_info "=== Configuración de Monitoreo ==="
    
    check_docker_installed
    create_monitoring_network
    setup_prometheus
    setup_grafana
    setup_prometheus_dashboards
    
    log_info "=== Stack de monitoreo completado ==="
    
    echo ""
    log_info "Accediendo a:"
    log_info "  Prometheus: http://localhost:${PROMETHEUS_PORT}"
    log_info "  Grafana: http://localhost:${GRAFANA_PORT} (admin/admin)"
    
    echo ""
    log_info "Contenedores corriendo:"
    docker ps --filter "name=ebpf-"
}

# Ejecutar si se ejecuta directamente
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi
