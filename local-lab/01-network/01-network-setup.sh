#!/bin/bash
# =============================================================================
# Script: 01-network-setup.sh
# Descripción: Configuración de red LXD para la POC eBPF Blockchain
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

# Configuración
BRIDGE_NAME="${LXC_BRIDGE:-lxdbr1}"
BASE_IP="${LXC_NETWORK:-192.168.2}"
GATEWAY="${LXC_GATEWAY:-192.168.2.1}"
NETMASK="24"

# Colores para output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

log_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

log_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# =============================================================================
# Funciones de Red
# =============================================================================

# Verificar si LXD está instalado
check_lxd_installed() {
    if ! command -v lxd &> /dev/null; then
        log_error "LXD no está instalado. Por favor instale LXD primero."
        exit 1
    fi
}

# Crear bridge LXD si no existe
create_lxd_bridge() {
    log_info "Verificando bridge LXD: ${BRIDGE_NAME}..."
    
    if lxc network show "${BRIDGE_NAME}" &> /dev/null; then
        log_warn "Bridge ${BRIDGE_NAME} ya existe. Saltando creación."
        return 0
    fi
    
    log_info "Creando bridge LXD: ${BRIDGE_NAME}..."
    lxc network create "${BRIDGE_NAME}" \
        ipv4.address="${BASE_IP}.1/${NETMASK}" \
        ipv4.nat=true \
        ipv6.address=none
    
    log_info "Bridge ${BRIDGE_NAME} creado exitosamente"
}

# Habilitar IP forwarding
enable_ip_forwarding() {
    log_info "Habilitando IP forwarding..."
    
    if sysctl net.ipv4.ip_forward | grep -q "1"; then
        log_warn "IP forwarding ya está habilitado"
        return 0
    fi
    
    sudo sysctl -w net.ipv4.ip_forward=1
    log_info "IP forwarding habilitado"
}

# Configurar iptables para permitir tráfico entre nodos
configure_iptables() {
    log_info "Configurando iptables para tráfico LXC..."
    
    # Permitir FORWARD entre interfaces LXC
    sudo iptables -A FORWARD -i "${BRIDGE_NAME}" -o "${BRIDGE_NAME}" -j ACCEPT 2>/dev/null || true
    
    # Permitir tráfico P2P (puertos 50000-50010)
    sudo iptables -A INPUT -p tcp --dport 50000:50010 -j ACCEPT 2>/dev/null || true
    
    # Permitir QUIC/UDP
    sudo iptables -A INPUT -p udp --dport 50000:50010 -j ACCEPT 2>/dev/null || true
    
    log_info "iptables configurado exitosamente"
}

# Configurar DNS
configure_dns() {
    log_info "Configurando DNS en bridge..."
    
    lxc network set "${BRIDGE_NAME}" \
        ipv4.dns.server="8.8.8.8,8.8.4.4" \
        ipv4.dns.forward_servers="8.8.8.8,8.8.4.4"
    
    log_info "DNS configurado: 8.8.8.8, 8.8.4.4"
}

# =============================================================================
# Función Principal
# =============================================================================

main() {
    log_info "=== Configuración de Red LXD ==="
    
    check_lxd_installed
    create_lxd_bridge
    enable_ip_forwarding
    configure_iptables
    configure_dns
    
    log_info "=== Configuración de red completada ==="
    
    # Mostrar estado actual
    echo ""
    log_info "Estado actual de LXD networks:"
    lxc network list
    
    echo ""
    log_info "Detalles del bridge ${BRIDGE_NAME}:"
    lxc network show "${BRIDGE_NAME}"
}

# Ejecutar si se ejecuta directamente
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi
