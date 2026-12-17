#!/bin/bash
# =============================================================================
# Script: setup-distrobox.sh
# Descripción: Configurar Distrobox para desarrollo eBPF blockchain
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

# Importar logging si está disponible
if [ -f "$(dirname "${BASH_SOURCE[0]}")/06-utility/00-logging.sh" ]; then
    source "$(dirname "${BASH_SOURCE[0]}")/06-utility/00-logging.sh"
else
    # Funciones de logging básicas
    GREEN='\033[0;32m'
    RED='\033[0;31m'
    YELLOW='\033[1;33m'
    NC='\033[0m'
    log_info() { echo -e "${GREEN}[INFO]${NC} $1"; }
    log_error() { echo -e "${RED}[ERROR]${NC} $1"; }
    log_warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
fi

CONTAINER_NAME="ebpf-lab"
PROJECT_DIR="/home/maxi/Documentos/source/ebpf-blockchain"
UBUNTU_VERSION="24.04"

log_info "=== Configuración de Distrobox para eBPF Blockchain ==="

# Verificar si distrobox ya está instalado
if ! command -v distrobox &> /dev/null; then
    log_error "Distrobox no está instalado."
    log_info "Instalar Distrobox primero:"
    log_info "  https://github.com/containers/distrobox"
    exit 1
fi

# Verificar si el contenedor ya existe
if distrobox list | grep -q "$CONTAINER_NAME"; then
    log_warn "Contenedor '$CONTAINER_NAME' ya existe."
    echo ""
    read -p "¿Desea eliminarlo y recrearlo? (y/n): " confirm
    if [ "$confirm" = "y" ]; then
        log_info "Eliminando contenedor existente..."
        distrobox rm -f "$CONTAINER_NAME"
    else
        log_info "Usando contenedor existente."
        exit 0
    fi
fi

# Crear contenedor
log_info "Creando contenedor Distrobox: $CONTAINER_NAME..."
distrobox create --name "$CONTAINER_NAME" --image "ubuntu:$UBUNTU_VERSION" --enter-default

echo ""
log_info "Contenedor creado. Configurando dependencias..."

# Dentro del contenedor, instalar dependencias
log_info "Actualizando paquetes dentro del contenedor..."
distrobox enter "$CONTAINER_NAME" -- bash -c "
    sudo apt update &&
    sudo apt install -y \
        build-essential \
        llvm \
        clang \
        pkg-config \
        libssl-dev \
        libelf-dev \
        git \
        curl \
        wget \
        cmake \
        libclang-dev \
        libclang-cpp14 \
        zlib1g-dev \
        libbz2-dev \
        liblz4-dev \
        libsnappy-dev \
        libzstd-dev
"

echo ""
log_info "Instalando Rust dentro del contenedor..."
distrobox enter "$CONTAINER_NAME" -- bash -c "
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y &&
    source \$HOME/.cargo/env &&
    rustup component add rustfmt clippy
"

echo ""
log_info "Instalando herramientas de Cargo..."
distrobox enter "$CONTAINER_NAME" -- bash -c "
    source \$HOME/.cargo/env &&
    cargo install cargo-edit &&
    cargo install cargo-watch &&
    cargo install cargo-udeps &&
    cargo install cargo-audit &&
    cargo install cargo-nextest --locked
"

echo ""
log_info "Verificando compilación del proyecto..."
distrobox enter "$CONTAINER_NAME" -- bash -c "
    source \$HOME/.cargo/env &&
    cd '$PROJECT_DIR/ebpf-node/ebpf-node' &&
    cargo check --release
"

echo ""
log_info "=== Configuración completada ==="
echo ""
log_info "Para usar el entorno:"
log_info "  distrobox enter ebpf-lab"
echo ""
log_info "O usar el script helper:"
log_info "  ./local-lab/use-distrobox.sh"
echo ""
log_info "El proyecto estará disponible en:"
log_info "  $PROJECT_DIR"
