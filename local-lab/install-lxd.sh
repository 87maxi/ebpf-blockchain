#!/bin/bash
# =============================================================================
# Script: install-lxd.sh
# Descripción: Instalar y configurar LXD para entorno eBPF blockchain
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

log_info() {
    echo -e "\033[0;32m[INFO]\033[0m $1"
}

log_error() {
    echo -e "\033[0;31m[ERROR]\033[0m $1"
}

# Verificar si ya está instalado
if command -v lxc &> /dev/null; then
    log_info "LXD ya está instalado. Verificando versión..."
    lxc version
    echo ""
    log_info "Verificando que el usuario está en el grupo lxd..."
    
    if groups $USER | grep -q "lxd"; then
        log_info "✅ Usuario en grupo lxd"
    else
        log_warn "Usuario no en grupo lxd. Añadiendo..."
        sudo usermod -a -G lxd $USER
        echo ""
        echo "Para aplicar los cambios, cerrar sesión y volver a entrar."
        log_info "Próximos pasos:"
        log_info "  1. Cerrar sesión y volver a entrar"
        log_info "  2. Ejecutar: lxd init --auto"
    fi
    
    # Verificar si LXD está inicializado
    if lxc network list &> /dev/null; then
        log_info "✅ LXD inicializado y funcionando"
    else
        log_warn "LXD no está inicializado. Ejecutando: lxd init --auto"
        sudo lxd init --auto
        log_info "✅ LXD inicializado"
    fi
else
    log_info "Instalando LXD..."
    echo ""
    log_info "Actualizando paquetes..."
    sudo apt update
    
    echo ""
    log_info "Instalando LXD..."
    sudo apt install -y lxd
    
    echo ""
    log_info "Inicializando LXD..."
    sudo lxd init --auto
    
    echo ""
    log_info "Añadiendo usuario al grupo lxd..."
    sudo usermod -a -G lxd $USER
    
    echo ""
    log_info "✅ Instalación completada!"
    echo ""
    log_info "Para aplicar los cambios:"
    log_info "  1. Cerrar sesión y volver a entrar, o"
    log_info "  2. Ejecutar: newgrp lxd"
    echo ""
    log_info "Verificar instalación:"
    log_info "  lxc version"
fi

echo ""
log_info "LXD está listo para uso."
