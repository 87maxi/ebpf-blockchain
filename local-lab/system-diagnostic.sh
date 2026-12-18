#!/bin/bash
# =============================================================================
# Script: system-diagnostic.sh
# Descripción: Diagnóstico multi-distribución para preparar entorno de desarrollo
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

# Importar logging
if [ -f "$(dirname "${BASH_SOURCE[0]}")/06-utility/00-logging.sh" ]; then
    source "$(dirname "${BASH_SOURCE[0]}")/06-utility/00-logging.sh"
else
    GREEN='\033[0;32m'
    RED='\033[0;31m'
    YELLOW='\033[1;33m'
    NC='\033[0m'
    log_info() { echo -e "${GREEN}[INFO]${NC} $1"; }
    log_error() { echo -e "${RED}[ERROR]${NC} $1"; }
    log_warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
fi

# =============================================================================
# Detección de Distribución
# =============================================================================

DETECTED_DISTRIBUTION=""
PACKAGE_MANAGER=""
DETECT_DISTRO_SCRIPT="$(dirname "${BASH_SOURCE[0]}")/detect-distro.sh"

detect_distribution() {
    if [ -f "$DETECT_DISTRO_SCRIPT" ]; then
        DETECTED_DISTRIBUTION=$(bash "$DETECT_DISTRO_SCRIPT" detect)
    else
        # Detección manual si detect-distro.sh no existe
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
    fi
    
    log_debug "Distribución detectada: ${DETECTED_DISTRIBUTION}"
}

# =============================================================================
# Mostrar información de la distribución
# =============================================================================

show_distribution_info() {
    echo ""
    log_info "=== Información del Sistema ==="
    echo ""
    echo "Distribución:  ${DISTRO_NAME:-Unknown}"
    echo "ID:            ${DISTRO_ID:-unknown}"
    echo "Familia:       ${DETECTED_DISTRIBUTION:-unknown}"
    echo "Package Manager: ${PACKAGE_MANAGER:-unknown}"
    echo "Kernel:        $(uname -r)"
    echo "Hostname:      $(hostname)"
    echo ""
    
    # Mostrar paquetes de sistema según distribución
    log_info "Paquetes de sistema instalados:"
    echo "----------------------------------------"
    
    case "${DETECTED_DISTRIBUTION}" in
        debian)
            dpkg -l | grep -E "(lxd|docker|podman)" 2>/dev/null | head -10 || echo "  Ninguno encontrado"
            ;;
        arch)
            pacman -Q | grep -E "(lxd|docker|podman)" 2>/dev/null | head -10 || echo "  Ninguno encontrado"
            ;;
        opensuse)
            rpm -qa | grep -E "(lxd|docker|podman)" 2>/dev/null | head -10 || echo "  Ninguno encontrado"
            ;;
        fedora)
            rpm -qa | grep -E "(lxd|docker|podman)" 2>/dev/null | head -10 || echo "  Ninguno encontrado"
            ;;
        *)
            echo "  Familia no reconocida"
            ;;
    esac
}

# =============================================================================
# Función Principal
# =============================================================================

main() {
    echo ""
    log_info "=== Diagnóstico del Sistema (Multi-Distribución) ==="
    echo ""
    
    # Detectar distribución
    log_info "Detectando distribución Linux..."
    detect_distribution
    
    echo ""
    log_info "Distribución detectada: ${DETECTED_DISTRIBUTION}"
    
    # Verificar herramientas
    echo ""
    log_info "Herramientas instaladas:"
    echo "----------------------------------------"
    
    local TOOLS_INSTALLED=0
    local TOOLS_TOTAL=6
    
    # 1. Distrobox
    if command -v distrobox &> /dev/null; then
        VERSION=$(distrobox --version 2>&1 | head -1 || echo "unknown")
        log_success "✅ Distrobox: $VERSION"
        ((TOOLS_INSTALLED++))
    else
        log_warn "❌ Distrobox no instalado"
    fi
    
    # 2. LXD
    if command -v lxc &> /dev/null; then
        VERSION=$(lxc version 2>/dev/null || echo "no version info")
        log_success "✅ LXD: $VERSION"
        ((TOOLS_INSTALLED++))
        
        # Verificar usuario en grupo lxd
        if groups $USER | grep -q "lxd"; then
            log_success "   Usuario en grupo lxd"
        else
            log_warn "   Usuario NO en grupo lxd"
            log_info "   Ejecutar: sudo usermod -a -G lxd $USER"
        fi
    else
        log_warn "❌ LXD no instalado"
        log_info "   Instalar: $(case ${DETECTED_DISTRIBUTION} in debian) echo 'apt install lxd';; arch) echo 'pacman -S lxd';; opensuse) echo 'zypper install lxd';; esac)"
    fi
    
    # 3. Rust
    if command -v rustc &> /dev/null; then
        VERSION=$(rustc --version)
        log_success "✅ Rust: $VERSION"
        ((TOOLS_INSTALLED++))
    else
        log_warn "❌ Rust no instalado"
    fi
    
    # 4. Cargo
    if command -v cargo &> /dev/null; then
        VERSION=$(cargo --version)
        log_success "✅ Cargo: $VERSION"
        ((TOOLS_INSTALLED++))
    else
        log_warn "❌ Cargo no instalado"
    fi
    
    # 5. bpftool
    if command -v bpftool &> /dev/null; then
        VERSION=$(bpftool --version 2>/dev/null | head -1 || echo "unknown")
        log_success "✅ bpftool: $VERSION"
        ((TOOLS_INSTALLED++))
    else
        log_warn "❌ bpftool no instalado"
        log_info "   Instalar: $(case ${DETECTED_DISTRIBUTION} in debian) echo 'apt install bpf-tools';; arch) echo 'pacman -S bpf-tools';; opensuse) echo 'zypper install libbpf-tools';; esac)"
    fi
    
    # 6. clang/llvm
    if command -v clang &> /dev/null; then
        VERSION=$(clang --version | head -1)
        log_success "✅ clang: $VERSION"
        ((TOOLS_INSTALLED++))
    else
        log_warn "❌ clang no instalado"
    fi
    
    echo ""
    
    # Resumen
    echo ""
    log_info "=== Resumen ==="
    echo ""
    
    if [ -n "${DETECTED_DISTRIBUTION}" ] && [ "${DETECTED_DISTRIBUTION}" != "unknown" ]; then
        log_success "✅ Sistema está bien configurado para ${DETECTED_DISTRIBUTION}"
    else
        log_warn "⚠️ Sistema necesita configuración adicional"
        echo ""
        log_info "Pasos recomendados:"
        log_info "  1. Detectar distribución: ./local-lab/detect-distro.sh"
        log_info "  2. Instalar LXD: ./local-lab/install-lxd.sh"
        log_info "  3. Configurar Distrobox: ./local-lab/setup-distrobox.sh"
        log_info "  4. Fix problemas de compilación (ver docs)"
    fi
    
    echo ""
    show_distribution_info
    
    # Mostrar paquetes necesarios según la distribución
    echo ""
    log_info "Paquetes necesarios para eBPF:"
    echo "----------------------------------------"
    
    case "${DETECTED_DISTRIBUTION}" in
        debian)
            log_info "  apt install -y clang llvm bpftool bpf-tools linux-headers-\\$(uname -r)"
            ;;
        arch)
            log_info "  pacman -S clang llvm bpf-tools linux-headers"
            ;;
        opensuse)
            log_info "  zypper install clang llvm libbpf-tools kernel-devel"
            ;;
        fedora)
            log_info "  dnf install clang llvm bpf-tools kernel-devel"
            ;;
        *)
            log_info "  Consulta la documentación oficial de LXD para tu distribución"
            ;;
    esac
}

# Ejecutar si se ejecuta directamente
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi
