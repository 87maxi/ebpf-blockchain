#!/bin/bash
# =============================================================================
# Script: 04-build-deploy.sh
# Descripción: Compilar y desplegar binary eBPF en todos los nodos
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

NUM_NODES="${LXC_NUM_NODES:-3}"
NUM_SOURCE="$LXC_NODE_SOURCE:-1}"
LXC_BRIDGE="${LXC_BRIDGE:-lxdbr1}"
PROJECT_DIR="${PROJECT_DIR:-/home/maxi/Documentos/source/ebpf-blockchain}"
EBPF_NODE_DIR="${PROJECT_DIR}/ebpf-node/ebpf-node"

log_info() {
    echo -e "\033[0;32m[INFO]\033[0m $1"
}

log_warn() {
    echo -e "\033[1;33m[WARN]\033[0m $1"
}

log_error() {
    echo -e "\033[0;31m[ERROR]\033[0m $1"
}

# =============================================================================
# Funciones
# =============================================================================

check_project_exists() {
    if [ ! -d "${EBPF_NODE_DIR}" ]; then
        log_error "Directorio del proyecto no encontrado: ${EBPF_NODE_DIR}"
        exit 1
    fi
}

build_ebpf_node() {
    log_info "Compilando ebpf-node en node-${NUM_SOURCE}..."
    
    lxc exec "ebpf-node-${NUM_SOURCE}" -- bash -c "
        cd /root/ebpf-blockchain/ebpf-node
        source /root/.cargo/env
        cargo build --release
    " || {
        log_error "Error al compilar ebpf-node"
        exit 1
    }
    
    log_info "ebpf-node compilado exitosamente"
}

sync_project_to_node() {
    local target_node=$1
    log_info "Sincronizando proyecto a node-${target_node}..."
    
    lxc file push -r "${PROJECT_DIR}/ebpf-node/ebpf-node" "ebpf-node-${target_node}/root/ebpf-blockchain/ebpf-node/"
    lxc file push "${PROJECT_DIR}/ebpf-node/Cargo.toml" "ebpf-node-${target_node}/root/ebpf-blockchain/ebpf-node/Cargo.toml"
    
    log_info "Proyecto sincronizado a node-${target_node}"
}

build_on_node() {
    local target_node=$1
    log_info "Compilando ebpf-node en node-${target_node}..."
    
    lxc exec "ebpf-node-${target_node}" -- bash -c "
        cd /root/ebpf-blockchain/ebpf-node
        source /root/.cargo/env
        cargo build --release
    " || {
        log_error "Error al compilar en node-${target_node}"
        exit 1
    }
    
    log_info "ebpf-node compilado en node-${target_node}"
}

copy_binary_from_source() {
    log_info "Copiando binary desde node-${NUM_SOURCE}..."
    
    lxc file pull "ebpf-node-${NUM_SOURCE}/root/ebpf-blockchain/ebpf-node/target/release/ebpf-node" "/tmp/ebpf-node-binary"
    
    log_info "Binary copiado a /tmp/ebpf-node-binary"
}

distribute_binary() {
    log_info "Distribuyendo binary a todos los nodos..."
    
    for i in $(seq 1 "${NUM_NODES}"); do
        if [ "$i" -ne "${NUM_SOURCE}" ]; then
            lxc file push "/tmp/ebpf-node-binary" "ebpf-node-${i}/root/ebpf-blockchain/ebpf-node/target/release/ebpf-node"
            log_info "Binary distribuido a node-${i}"
        fi
    done
    
    rm -f /tmp/ebpf-node-binary
}

set_permissions() {
    log_info "Estableciendo permisos de ejecución..."
    
    for i in $(seq 1 "${NUM_NODES}"); do
        lxc exec "ebpf-node-${i}" -- bash -c "
            chmod +x /root/ebpf-blockchain/ebpf-node/target/release/ebpf-node
        "
    done
    
    log_info "Permisos establecidos"
}

# =============================================================================
# Función Principal
# =============================================================================

main() {
    log_info "=== Compilación y Despliegue de eBPF Node ==="
    
    check_project_exists
    
    log_info "Configuración:"
    log_info "  Nodos: ${NUM_NODES}"
    log_info "  Nodo fuente: ${NUM_SOURCE}"
    log_info "  Proyecto: ${PROJECT_DIR}"
    
    # Sync proyecto a nodo fuente
    sync_project_to_node "${NUM_SOURCE}"
    
    # Compilar en nodo fuente
    build_on_node "${NUM_SOURCE}"
    
    # Copiar binary
    copy_binary_from_source
    
    # Distribuir a otros nodos
    distribute_binary
    
    # Establecer permisos
    set_permissions
    
    # Verificar instalación
    log_info "Verificando instalación..."
    for i in $(seq 1 "${NUM_NODES}"); do
        local result
        result=$(lxc exec "ebpf-node-${i}" -- bash -c "
            ls -la /root/ebpf-blockchain/ebpf-node/target/release/ebpf-node 2>&1
        " 2>&1)
        
        if echo "${result}" | grep -q "ebpf-node"; then
            log_info "  node-${i}: OK"
        else
            log_warn "  node-${i}: Binary no encontrado"
        fi
    done
    
    log_info "=== Compilación y despliegue completados ==="
}

# Ejecutar si se ejecuta directamente
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi
