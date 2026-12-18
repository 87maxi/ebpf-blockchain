#!/bin/bash
# =============================================================================
# Script: setup-distrobox.sh
# Descripción: Configurar Distrobox compatible con Debian, Arch, openSUSE
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

# Importar logging si está disponible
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

CONTAINER_NAME="ebpf-lab"
PROJECT_DIR="/home/maxi/Documentos/source/ebpf-blockchain"

log_info "=== Configuración de Distrobox (Multi-Distribución) ==="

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
    log_info "Para entrar al contenedor, ejecutar:"
    log_info "  distrobox enter $CONTAINER_NAME"
    exit 0
fi

# Crear contenedor con imagen ubuntu (compatible con todas las distribuciones)
# --unshare-all evita problemas de dispositivos del host en openSUSE
log_info "Creando contenedor Distrobox: $CONTAINER_NAME..."
log_info "Usando --unshare-all para compatibilidad con openSUSE"

distrobox create \
    --image "ubuntu:24.04" \
    --name "$CONTAINER_NAME" \
    --yes \
    --additional-packages "curl git wget build-essential clang llvm pkg-config" \
    --unshare-all \
    --unshare-devsys

echo ""
log_success "✅ Contenedor Distrobox '$CONTAINER_NAME' creado exitosamente"
echo ""
log_info "Para entrar al contenedor:"
log_info "  distrobox enter $CONTAINER_NAME"
echo ""
log_info "Dentro del contenedor podrás:"
log_info "  - Trabajar en el proyecto: $PROJECT_DIR"
log_info "  - Compilar: cargo build --release"
log_info "  - Ejecutar tests: cargo test --release"
