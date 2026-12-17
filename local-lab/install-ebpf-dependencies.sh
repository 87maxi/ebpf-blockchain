#!/bin/bash
# =============================================================================
# Script: install-ebpf-dependencies.sh
# Descripción: Instalar dependencias eBPF compatible con todas las distribuciones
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
PKG_UPDATE=""
PKG_INSTALL=""

detect_distribution() {
    if [ -f /etc/os-release ]; then
        . /etc/os-release
        case "${ID:-}" in
            ubuntu|debian|pop|linuxmint)
                DETECTED_DISTRIBUTION="debian"
                PACKAGE_MANAGER="apt"
                PKG_UPDATE="sudo apt update"
                PKG_INSTALL="sudo apt install -y"
                ;;
            arch|manjaro|endeavouros)
                DETECTED_DISTRIBUTION="arch"
                PACKAGE_MANAGER="pacman"
                PKG_UPDATE="sudo pacman -Sy"
                PKG_INSTALL="sudo pacman -S --noconfirm"
                ;;
            suse|opensuse-leap|opensuse-tumbleweed|sles)
                DETECTED_DISTRIBUTION="opensuse"
                PACKAGE_MANAGER="zypper"
                PKG_UPDATE="sudo zypper refresh"
                PKG_INSTALL="sudo zypper install -y"
                ;;
            fedora)
                DETECTED_DISTRIBUTION="fedora"
                PACKAGE_MANAGER="dnf"
                PKG_UPDATE="sudo dnf check-update"
                PKG_INSTALL="sudo dnf install -y"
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
    
    log_debug "Distribución detectada: ${DETECTED_DISTRIBUTION}"
}

# =============================================================================
# Paquetes por Distribución
# =============================================================================

install_debian_packages() {
    log_info "Instalando paquetes para Debian/Ubuntu..."
    
    ${PKG_UPDATE}
    
    ${PKG_INSTALL} \
        build-essential \
        clang \
        llvm \
        pkg-config \
        libelf-dev \
        libssl-dev \
        git \
        curl \
        wget \
        cmake \
        libclang-dev \
        zlib1g-dev \
        libbz2-dev \
        liblz4-dev \
        libsnappy-dev \
        libzstd-dev \
        linux-headers-$(uname -r) \
        bpftool \
        libbpf-dev
}

install_arch_packages() {
    log_info "Instalando paquetes para Arch Linux..."
    
    ${PKG_UPDATE}
    
    ${PKG_INSTALL} \
        base-devel \
        clang \
        llvm \
        pkgconf \
        elfutils \
        openssl \
        git \
        curl \
        wget \
        cmake \
        zlib \
        bzip2 \
        lz4 \
        snappy \
        zstd \
        linux-headers \
        bpf-tools
}

install_opensuse_packages() {
    log_info "Instalando paquetes para openSUSE..."
    
    ${PKG_UPDATE}
    
    ${PKG_INSTALL} \
        gcc-c++ \
        make \
        clang \
        llvm \
        pkg-config \
        elfutils-devel \
        openssl-devel \
        git \
        curl \
        wget \
        cmake \
        zlib-devel \
        bzip2-devel \
        lz4-devel \
        snappy-devel \
        zstd-devel \
        kernel-devel \
        libbpf-tools
    
    # openSUSE específico: bpftool en paquete separado
    ${PKG_INSTALL} libbpf0
}

install_fedora_packages() {
    log_info "Instalando paquetes para Fedora..."
    
    ${PKG_UPDATE}
    
    ${PKG_INSTALL} \
        gcc-c++ \
        make \
        clang \
        llvm \
        pkgconfig \
        elfutils-devel \
        openssl-devel \
        git \
        curl \
        wget \
        cmake \
        zlib-devel \
        bzip2-devel \
        lz4-devel \
        snappy-devel \
        zstd-devel \
        kernel-devel \
        bpf-tools
}

# =============================================================================
# Función Principal
# =============================================================================

main() {
    echo ""
    log_info "=== Instalación de Dependencias eBPF ==="
    echo ""
    
    # Detectar distribución
    detect_distribution
    
    echo ""
    log_info "Distribución: ${DETECTED_DISTRIBUTION}"
    
    # Instalar según la distribución
    case "${DETECTED_DISTRIBUTION}" in
        debian)
            install_debian_packages
            ;;
        arch)
            install_arch_packages
            ;;
        opensuse)
            install_opensuse_packages
            ;;
        fedora)
            install_fedora_packages
            ;;
        *)
            log_error "❌ Distribución no soportada: ${DETECTED_DISTRIBUTION}"
            exit 1
            ;;
    esac
    
    echo ""
    log_success "✅ Paquetes instalados exitosamente"
    
    # Verificar instalaciones clave
    echo ""
    log_info "Verificando instalaciones clave:"
    
    if command -v clang &> /dev/null; then
        log_success "   clang instalado"
    else
        log_warn "   clang no encontrado"
    fi
    
    if command -v llvm &> /dev/null; then
        log_success "   llvm instalado"
    else
        log_warn "   llvm no encontrado"
    fi
    
    if command -v bpftool &> /dev/null; then
        log_success "   bpftool instalado"
    else
        log_warn "   bpftool no encontrado"
    fi
    
    echo ""
}

# Ejecutar si se ejecuta directamente
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi
