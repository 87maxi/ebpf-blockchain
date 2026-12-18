#!/bin/bash
# =============================================================================
# Script: detect-distro.sh
# Descripción: Detectar distribución Linux (Debian, Arch, openSUSE)
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

# Colores
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

# Funciones de logging
log_info() { echo -e "${GREEN}[INFO]${NC} $1"; }
log_warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
log_debug() { echo -e "${BLUE}[DEBUG]${NC} $1"; }

# =============================================================================
# Detección de Distribución
# =============================================================================

detect_distribution() {
    log_debug "Detectando distribución Linux..."
    
    # Método 1: Verificar /etc/os-release
    if [ -f /etc/os-release ]; then
        . /etc/os-release
        DISTRO_ID="${ID:-}"
        DISTRO_ID_LIKE="${ID_LIKE:-}"
        DISTRO_NAME="${NAME:-Unknown}"
        DISTRO_VERSION="${VERSION:-}"
    else
        log_warn "No se encontró /etc/os-release"
        DISTRO_ID="unknown"
        DISTRO_NAME="Unknown"
        DISTRO_VERSION=""
    fi
    
    # Determinar familia
    case "${DISTRO_ID}" in
        ubuntu|debian|pop|linuxmint)
            FAMILY="debian"
            PACKAGE_MANAGER="apt"
            PKG_UPDATE="sudo apt update"
            PKG_INSTALL="sudo apt install -y"
            PKG_REMOVE="sudo apt remove -y"
            ;;
        arch|manjaro|endeavouros)
            FAMILY="arch"
            PACKAGE_MANAGER="pacman"
            PKG_UPDATE="sudo pacman -Sy"
            PKG_INSTALL="sudo pacman -S --noconfirm"
            PKG_REMOVE="sudo pacman -Rns --noconfirm"
            ;;
        suse|opensuse|sles)
            FAMILY="opensuse"
            PACKAGE_MANAGER="zypper"
            PKG_UPDATE="sudo zypper refresh"
            PKG_INSTALL="sudo zypper install -y"
            PKG_REMOVE="sudo zypper remove"
            ;;
        fedora)
            FAMILY="fedora"
            PACKAGE_MANAGER="dnf"
            PKG_UPDATE="sudo dnf check-update"
            PKG_INSTALL="sudo dnf install -y"
            PKG_REMOVE="sudo dnf remove -y"
            ;;
        *)
            FAMILY="unknown"
            PACKAGE_MANAGER="unknown"
            PKG_UPDATE=""
            PKG_INSTALL=""
            PKG_REMOVE=""
            ;;
    esac
    
    log_info "✅ Distribución detectada: ${DISTRO_NAME}"
    log_info "   ID: ${DISTRO_ID}"
    log_info "   Familia: ${FAMILY}"
    log_info "   Package Manager: ${PACKAGE_MANAGER}"
    log_info "   Version: ${DISTRO_VERSION}"
    
    # Exportar variables
    export DISTRO_FAMILY="${FAMILY}"
    export DISTRO_ID="${DISTRO_ID}"
    export DISTRO_NAME="${DISTRO_NAME}"
    export DISTRO_VERSION="${DISTRO_VERSION}"
    export PACKAGE_MANAGER="${PACKAGE_MANAGER}"
    
    # Retornar como JSON para otros scripts
    echo "${FAMILY}"
}

# =============================================================================
# Mostrar información de la distribución
# =============================================================================

show_distribution_info() {
    echo ""
    log_info "=== Información del Sistema ==="
    echo ""
    echo "Distribución:  ${DISTRO_NAME:-$(detect_distribution)}"
    echo "ID:            ${DISTRO_ID:-unknown}"
    echo "Familia:       ${DISTRO_FAMILY:-unknown}"
    echo "Package Manager: ${PACKAGE_MANAGER:-unknown}"
    echo "Kernel:        $(uname -r)"
    echo "Hostname:      $(hostname)"
    echo ""
    
    # Mostrar paquetes de sistema
    log_info "Paquetes de sistema instalados:"
    echo "----------------------------------------"
    
    case "${DISTRO_FAMILY}" in
        debian)
            dpkg -l | grep -E "(lxd|docker|podman)" 2>/dev/null | head -10 || echo "  Ninguno encontrado"
            ;;
        arch)
            pacman -Q | grep -E "(lxd|docker|podman)" 2>/dev/null | head -10 || echo "  Ninguno encontrado"
            ;;
        opensuse)
            rpm -qa | grep -E "(lxd|docker|podman)" 2>/dev/null | head -10 || echo "  Ninguno encontrado"
            ;;
        *)
            echo "  Familia no reconocida"
            ;;
    esac
}

# =============================================================================
# Función principal
# =============================================================================

main() {
    local mode="${1:-detect}"
    
    case "${mode}" in
        detect)
            detect_distribution
            ;;
        info)
            detect_distribution > /dev/null
            show_distribution_info
            ;;
        json)
            local family=$(detect_distribution)
            case "${family}" in
                debian)
                    echo '{"family":"debian","package_manager":"apt"}'
                    ;;
                arch)
                    echo '{"family":"arch","package_manager":"pacman"}'
                    ;;
                opensuse)
                    echo '{"family":"opensuse","package_manager":"zypper"}'
                    ;;
                fedora)
                    echo '{"family":"fedora","package_manager":"dnf"}'
                    ;;
                *)
                    echo '{"family":"unknown","package_manager":"unknown"}'
                    ;;
            esac
            ;;
        *)
            echo "Uso: $0 [detect|info|json]"
            exit 1
            ;;
    esac
}

# Ejecutar si se ejecuta directamente
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi
