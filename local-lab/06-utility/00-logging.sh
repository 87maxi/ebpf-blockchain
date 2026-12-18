#!/bin/bash
# =============================================================================
# Script: 00-logging.sh
# Descripción: Funciones de logging compartidas entre scripts de local-lab
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

# Colores para output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Funciones de logging
log_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

log_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

log_debug() {
    echo -e "${BLUE}[DEBUG]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_step() {
    echo ""
    echo -e "${YELLOW}========================================${NC}"
    echo -e "${YELLOW}  $1${NC}"
    echo -e "${YELLOW}========================================${NC}"
    echo ""
}

# Incluir si no está ya definido
if ! declare -f log_info &> /dev/null; then
    source "$(dirname "${BASH_SOURCE[0]}")/00-logging.sh"
fi
