#!/bin/bash
# =============================================================================
# Script: 06-cluster.sh
# Descripción: Script maestro para gestión del cluster LXC eBPF
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LAB_DIR="${LAB_DIR:-/home/maxi/Documentos/source/ebpf-blockchain/local-lab}"

show_help() {
    cat <<EOF
eBPF Blockchain Local Lab - Management Script

Uso: $0 <comando> [opciones]

Comandos:
  init              Inicializar el cluster (red, perfil, nodos, deploy)
  deploy            Desplegar nodo eBPF (construir y distribuir)
  start             Iniciar todos los nodos
  stop              Detener todos los nodos
  restart           Reiniciar todos los nodos
  status            Mostrar estado del cluster
  logs              Ver logs de todos los nodos
  clean             Eliminar todos los nodos y limpiar
  rebuild           Reconstruir todo el cluster

Opciones comunes:
  -n <num>          Número de nodos (default: 3)
  -s <num>          Nodo fuente para compilación (default: 1)
  -h                Mostrar este mensaje de ayuda

Ejemplos:
  $0 init -n 3              # Crear cluster de 3 nodos
  $0 deploy -n 3 -s 1       # Desplegar binary
  $0 status                 # Ver estado
  $0 clean                  # Limpiar todo

EOF
}

# Funciones de gestión
cluster_init() {
    local num_nodes="${1:-3}"
    
    echo "=== Inicializando cluster eBPF ==="
    echo "Nodos: ${num_nodes}"
    echo ""
    
    log_info "Paso 1: Configurando red LXD..."
    "${LAB_DIR}/01-network/01-network-setup.sh"
    
    log_info "Paso 2: Aplicando perfil LXC..."
    "${LAB_DIR}/02-lxc-profile/02-lxc-profile-apply.sh"
    
    log_info "Paso 3: Creando nodos..."
    LXC_NUM_NODES="${num_nodes}" "${LAB_DIR}/03-node-setup/03-node-setup.sh"
    
    log_info "Paso 4: Configurando monitoreo..."
    "${LAB_DIR}/05-monitoring/05-monitoring-setup.sh"
    
    echo ""
    log_info "=== Cluster inicializado exitosamente ==="
}

cluster_deploy() {
    local num_nodes="${1:-3}"
    local source_node="${2:-1}"
    
    echo "=== Desplegando eBPF Node ==="
    echo "Nodos: ${num_nodes}, Nodo fuente: ${source_node}"
    echo ""
    
    log_info "Compilando y distribuyendo binary..."
    LXC_NUM_NODES="${num_nodes}" LXC_NODE_SOURCE="${source_node}" \
        "${LAB_DIR}/04-build-deploy/04-build-deploy.sh"
    
    echo ""
    log_info "=== Despliegue completado ==="
}

cluster_start() {
    local num_nodes="${1:-3}"
    
    log_info "Iniciando todos los nodos..."
    for i in $(seq 1 "${num_nodes}"); do
        lxc start "ebpf-node-${i}"
        log_info "  ebpf-node-${i} iniciado"
    done
    
    log_info "=== Todos los nodos iniciados ==="
}

cluster_stop() {
    local num_nodes="${1:-3}"
    
    log_info "Deteniendo todos los nodos..."
    for i in $(seq 1 "${num_nodes}"); do
        lxc stop "ebpf-node-${i}"
        log_info "  ebpf-node-${i} detenido"
    done
    
    log_info "=== Todos los nodos detenidos ==="
}

cluster_restart() {
    local num_nodes="${1:-3}"
    
    log_info "Reiniciando cluster..."
    cluster_stop "${num_nodes}"
    sleep 5
    cluster_start "${num_nodes}"
    
    log_info "=== Cluster reiniciado ==="
}

cluster_status() {
    log_info "Estado del cluster LXC:"
    echo "----------------------------------------"
    lxc list
    
    echo ""
    log_info "Estado de monitoreo:"
    docker ps --filter "name=ebpf-" 2>/dev/null || log_warn "Docker no disponible"
}

cluster_logs() {
    local num_nodes="${1:-3}"
    
    log_info "Logs de todos los nodos..."
    for i in $(seq 1 "${num_nodes}"); do
        echo ""
        log_info "Logs de ebpf-node-${i}:"
        lxc exec "ebpf-node-${i}" -- journalctl -f --no-pager 2>/dev/null || \
        lxc exec "ebpf-node-${i}" -- tail -f /var/log/syslog 2>/dev/null || true
    done
}

cluster_clean() {
    local num_nodes="${1:-3}"
    
    echo "=== Limpiando cluster ==="
    
    log_warn "Esto eliminará todos los nodos!"
    read -p "¿Está seguro? (s/n): " confirm
    if [ "${confirm}" != "s" ]; then
        echo "Cancelado"
        exit 0
    fi
    
    log_info "Deteniendo contenedores Docker..."
    docker stop ebpf-prometheus ebpf-grafana 2>/dev/null || true
    docker rm ebpf-prometheus ebpf-grafana 2>/dev/null || true
    docker network rm ebpf-monitoring-network 2>/dev/null || true
    
    log_info "Eliminando nodos LXC..."
    for i in $(seq 1 "${num_nodes}"); do
        lxc stop "ebpf-node-${i}" 2>/dev/null || true
        lxc delete "ebpf-node-${i}" 2>/dev/null || true
    done
    
    log_info "=== Cluster limpiado ==="
}

cluster_rebuild() {
    local num_nodes="${1:-3}"
    local source_node="${2:-1}"
    
    log_warn "Reconstruirá todo el cluster (eliminará nodos existentes)"
    read -p "¿Está seguro? (s/n): " confirm
    if [ "${confirm}" != "s" ]; then
        echo "Cancelado"
        exit 0
    fi
    
    log_info "Limpiando cluster existente..."
    cluster_clean "${num_nodes}"
    sleep 3
    
    log_info "Inicializando nuevo cluster..."
    cluster_init "${num_nodes}"
    cluster_deploy "${num_nodes}" "${source_node}"
    
    log_info "=== Cluster reconstruido ==="
}

# =============================================================================
# Función Principal
# =============================================================================

main() {
    local command="${1:-help}"
    shift || true
    
    case "${command}" in
        init)
            cluster_init "${1:-3}"
            ;;
        deploy)
            cluster_deploy "${1:-3}" "${2:-1}"
            ;;
        start)
            cluster_start "${1:-3}"
            ;;
        stop)
            cluster_stop "${1:-3}"
            ;;
        restart)
            cluster_restart "${1:-3}"
            ;;
        status)
            cluster_status
            ;;
        logs)
            cluster_logs "${1:-3}"
            ;;
        clean)
            cluster_clean "${1:-3}"
            ;;
        rebuild)
            cluster_rebuild "${1:-3}" "${2:-1}"
            ;;
        help|--help|-h)
            show_help
            ;;
        *)
            log_error "Comando desconocido: ${command}"
            show_help
            exit 1
            ;;
    esac
}

# Ejecutar si se ejecuta directamente
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi
