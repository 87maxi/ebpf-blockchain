#!/bin/bash
# =============================================================================
# Script: 03-node-setup.sh
# Descripción: Crear y configurar nodos LXC para eBPF Blockchain
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

# Configuración
NUM_NODES="${LXC_NUM_NODES:-3}"
BASE_IP="${LXC_NETWORK:-192.168.2}"
START_IP="${LXC_START_IP:-10}"
LXC_BRIDGE="${LXC_BRIDGE:-lxdbr1}"
LXC_PROFILE="${LXC_PROFILE:-ebpf-blockchain}"
UBUNTU_VERSION="${LXC_UBUNTU_VERSION:-24.04}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="${PROJECT_DIR:-/home/maxi/Documentos/source/ebpf-blockchain}"

log_info() {
    echo -e "\033[0;32m[INFO]\033[0m $1"
}

log_warn() {
    echo -e "\033[1;33m[WARN]\033[0m $1"
}

# =============================================================================
# Funciones
# =============================================================================

check_lxd_network() {
    if ! lxc network show "${LXC_BRIDGE}" &> /dev/null; then
        log_warn "Bridge ${LXC_BRIDGE} no existe. Ejecute primero 01-network-setup.sh"
        exit 1
    fi
}

check_lxc_profile() {
    if ! lxc profile show "${LXC_PROFILE}" &> /dev/null; then
        log_warn "Perfil ${LXC_PROFILE} no existe. Ejecute primero 02-lxc-profile-apply.sh"
        exit 1
    fi
}

create_node() {
    local node_num=$1
    local node_name="ebpf-node-${node_num}"
    local ip_addr="${BASE_IP}.$((START_IP + node_num))"
    
    log_info "Creando nodo ${node_name} (${ip_addr})..."
    
    if lxc info "${node_name}" &> /dev/null; then
        log_warn "Nodo ${node_name} ya existe. Saltando..."
        return 0
    fi
    
    lxc launch ubuntu:${UBUNTU_VERSION} "${node_name}" \
        -p "${LXC_PROFILE}" \
        --cloud-init hostname="${node_name}" \
        --cloud-init user-data <<EOF
#cloud-config
hostname: ${node_name}
disable_root: false
ssh_pwauth: false
chpasswd: { expire: False }
runcmd:
  - bash -c 'ip addr add ${ip_addr}/24 dev eth0'
  - bash -c 'ip route add default via ${BASE_IP}.1 dev eth0'
  - bash -c 'echo "nameserver 8.8.8.8" > /etc/resolv.conf'
EOF
    
    log_info "Nodo ${node_name} creado exitosamente"
}

configure_node_network() {
    local node_num=$1
    local node_name="ebpf-node-${node_num}"
    local ip_addr="${BASE_IP}.$((START_IP + node_num))"
    local gateway="${BASE_IP}.1"
    
    log_info "Configurando red en ${node_name}..."
    
    lxc exec "${node_name}" -- bash -c "
        ip addr flush dev eth0
        ip addr add ${ip_addr}/24 dev eth0
        ip route del default 2>/dev/null || true
        ip route add default via ${gateway} dev eth0
    "
    
    log_info "Red configurada en ${node_name}"
}

configure_dns() {
    log_info "Configurando DNS en todos los nodos..."
    
    for i in $(seq 1 "${NUM_NODES}"); do
        local node_name="ebpf-node-${i}"
        lxc exec "${node_name}" -- bash -c "
            rm -f /etc/resolv.conf
            echo 'nameserver 8.8.8.8' > /etc/resolv.conf
            echo 'nameserver 8.8.4.4' >> /etc/resolv.conf
            chattr +i /etc/resolv.conf 2>/dev/null || true
        "
    done
    
    log_info "DNS configurado en todos los nodos"
}

start_nodes() {
    log_info "Iniciando todos los nodos..."
    
    for i in $(seq 1 "${NUM_NODES}"); do
        local node_name="ebpf-node-${i}"
        lxc start "${node_name}" || log_warn "No se pudo iniciar ${node_name}"
    done
    
    log_info "Todos los nodos iniciados"
}

show_cluster_status() {
    echo ""
    log_info "Estado del cluster LXC:"
    echo "----------------------------------------"
    lxc list
    
    echo ""
    log_info "Direcciones IP de los nodos:"
    echo "----------------------------------------"
    for i in $(seq 1 "${NUM_NODES}"); do
        local node_name="ebpf-node-${i}"
        local ip_addr="${BASE_IP}.$((START_IP + i))"
        echo "  ${node_name}: ${ip_addr}"
    done
}

# =============================================================================
# Función Principal
# =============================================================================

main() {
    log_info "=== Configuración de Nodos LXC ==="
    
    check_lxd_network
    check_lxc_profile
    
    log_info "Creando ${NUM_NODES} nodos eBPF..."
    
    for i in $(seq 1 "${NUM_NODES}"); do
        create_node "${i}"
        configure_node_network "${i}"
    done
    
    configure_dns
    start_nodes
    
    show_cluster_status
    
    log_info "=== Configuración de nodos completada ==="
}

# Ejecutar si se ejecuta directamente
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi
