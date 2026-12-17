#!/bin/bash
# =============================================================================
# Script: install-lxd.sh
# Descripción: Instalar LXD compatible con Debian, Arch, openSUSE
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

# Importar funciones de logging
if [ -f "$(dirname "${BASH_SOURCE[0]}")/06-utility/00-logging.sh" ]; then
    source "$(dirname "${BASH_SOURCE[0]}")/06-utility/00-logging.sh"
else
    GREEN='\033[0;32m'
    RED='\033[0;31m'
    YELLOW='\033[1;33m'
    BLUE='\033[0;34m'
    NC='\033[0m'
    log_info() { echo -e "${GREEN}[INFO]${NC} $1"; }
    log_error() { echo -e "${RED}[ERROR]${NC} $1"; }
    log_warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
    log_debug() { echo -e "${BLUE}[DEBUG]${NC} $1"; }
fi

# =============================================================================
# Detección de Distribución
# =============================================================================

DETECTED_DISTRIBUTION=""
PACKAGE_MANAGER=""

detect_distribution() {
    if [ -f /etc/os-release ]; then
        . /etc/os-release
        case "${ID:-}" in
            ubuntu|debian|pop|linuxmint)
                DETECTED_DISTRIBUTION="debian"
                PACKAGE_MANAGER="apt"
                ;;
            arch|manjaro|endeavouros)
                DETECTED_DISTRIBUTION="arch"
                PACKAGE_MANAGER="pacman"
                ;;
            suse|opensuse-leap|opensuse-tumbleweed|sles)
                DETECTED_DISTRIBUTION="opensuse"
                PACKAGE_MANAGER="zypper"
                ;;
            fedora)
                DETECTED_DISTRIBUTION="fedora"
                PACKAGE_MANAGER="dnf"
                ;;
            *)
                DETECTED_DISTRIBUTION="unknown"
                PACKAGE_MANAGER="unknown"
                ;;
        esac
    else
        DETECTED_DISTRIBUTION="unknown"
        PACKAGE_MANAGER="unknown"
    fi
    
    log_debug "Distribución detectada: ${DETECTED_DISTRIBUTION} (${PACKAGE_MANAGER})"
}

# =============================================================================
# Instalación LXD por Distribución
# =============================================================================

install_lxd_debian() {
    log_info "Instalando LXD en Debian/Ubuntu..."
    
    # Verificar si ya está instalado
    if command -v lxc &> /dev/null; then
        log_warn "LXD ya está instalado. Saltando..."
        return 0
    fi
    
    # Actualizar paquetes
    log_info "Actualizando repositorios..."
    sudo apt update
    
    # Instalar LXD
    log_info "Instalando lxd y dependencias..."
    sudo apt install -y lxd lxd-client
    
    # Agregar usuario al grupo lxd
    sudo usermod -a -G lxd $USER
    
    # Inicializar LXD
    log_info "Inicializando LXD..."
    sudo lxd init --auto
    
    log_success "✅ LXD instalado exitosamente"
}

install_lxd_arch() {
    log_info "Instalando LXD en Arch Linux..."
    
    # Verificar si ya está instalado
    if command -v lxc &> /dev/null; then
        log_warn "LXD ya está instalado. Saltando..."
        return 0
    fi
    
    # Instalar LXD desde AUR (usando yay o paru si están disponibles, o manualmente)
    log_info "Instalando lxd desde AUR..."
    
    if command -v yay &> /dev/null; then
        sudo yay -S --noconfirm lxd
    elif command -v paru &> /dev/null; then
        sudo paru -S --noconfirm lxd
    else
        log_warn "yay o paru no encontrados. Instalando manualmente con pacman..."
        log_info "Nota: LXD puede no estar en los repositorios oficiales de Arch"
        log_info "Por favor instalar desde AUR manualmente"
        return 1
    fi
    
    # Agregar usuario al grupo lxd
    sudo usermod -a -G lxd $USER
    
    # Inicializar LXD
    log_info "Inicializando LXD..."
    sudo lxd init --auto
    
    log_success "✅ LXD instalado exitosamente"
}

install_lxd_opensuse() {
    log_info "Instalando LXD en openSUSE..."
    
    # Verificar si ya está instalado
    if command -v lxc &> /dev/null; then
        log_warn "LXD ya está instalado. Saltando..."
        return 0
    fi
    
    # Actualizar repositorios
    log_info "Actualizando repositorios..."
    sudo zypper refresh
    
    # Instalar LXD
    log_info "Instalando lxd..."
    sudo zypper install -y lxd
    
    # Agregar usuario al grupo lxd
    sudo usermod -a -G lxd $USER
    
    # Inicializar LXD
    log_info "Inicializando LXD..."
    sudo lxd init --auto
    
    log_success "✅ LXD instalado exitosamente"
}

install_lxd_fedora() {
    log_info "Instalando LXD en Fedora..."
    
    # Verificar si ya está instalado
    if command -v lxc &> /dev/null; then
        log_warn "LXD ya está instalado. Saltando..."
        return 0
    fi
    
    # Actualizar paquetes
    log_info "Actualizando repositorios..."
    sudo dnf check-update
    
    # Instalar LXD
    log_info "Instalando lxd..."
    sudo dnf install -y lxd
    
    # Agregar usuario al grupo lxd
    sudo usermod -a -G lxd $USER
    
    # Inicializar LXD
    log_info "Inicializando LXD..."
    sudo lxd init --auto
    
    log_success "✅ LXD instalado exitosamente"
}

# =============================================================================
# Función Principal
# =============================================================================

main() {
    echo ""
    log_info "=== Instalación de LXD ==="
    echo ""
    
    # Detectar distribución
    log_info "Detectando distribución Linux..."
    detect_distribution
    
    echo ""
    log_info "Distribución detectada: ${DETECTED_DISTRIBUTION}"
    
    # Verificar si la distribución es soportada
    case "${DETECTED_DISTRIBUTION}" in
        debian|arch|opensuse|fedora)
            log_info "✅ Distribución soportada"
            ;;
        unknown)
            log_warn "❌ Distribución no reconocida"
            echo ""
            log_info "LXD soporta principalmente:"
            log_info "  - Debian/Ubuntu (APT)"
            log_info "  - Arch Linux (Pacman)"
            log_info "  - openSUSE (Zypper)"
            log_info "  - Fedora (DNF)"
            echo ""
            log_info "Para instalar LXD manualmente:"
            log_info "  https://linuxcontainers.org/lxd/installation/"
            exit 1
            ;;
    esac
    
    echo ""
    log_info "Procediendo con la instalación..."
    
    # Instalar según la distribución
    case "${DETECTED_DISTRIBUTION}" in
        debian)
            install_lxd_debian
            ;;
        arch)
            install_lxd_arch
            ;;
        opensuse)
            install_lxd_opensuse
            ;;
        fedora)
            install_lxd_fedora
            ;;
    esac
    
    echo ""
    log_info "Verificando instalación..."
    
    if command -v lxc &> /dev/null; then
        log_success "✅ LXD instalado correctamente"
        echo ""
        log_info "Versión de LXD:"
        lxc version
        echo ""
        
        # Verificar grupo lxd
        if groups $USER | grep -q "lxd"; then
            log_success "   Usuario en grupo lxd"
        else
            log_warn "   Usuario no en grupo lxd"
            log_info "   Ejecutar: sudo usermod -a -G lxd $USER"
            log_info "   Luego: newgrp lxd"
        fi
        
        # Verificar configuración
        if lxc network list &> /dev/null; then
            log_success "   LXD está configurado"
        else
            log_warn "   LXD necesita inicialización: sudo lxd init"
        fi
    else
        log_error "❌ LXD no está instalado correctamente"
        exit 1
    fi
    
    echo ""
    log_success "=== Instalación completada ==="
}

# Ejecutar si se ejecuta directamente
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi
