#!/bin/bash
# =============================================================================
# Script: system-diagnostic.sh
# Descripción: Diagnóstico del sistema para preparar entorno de desarrollo
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

# Importar logging
if [ -f "$(dirname "${BASH_SOURCE[0]}")/06-utility/00-logging.sh" ]; then
    source "$(dirname "${BASH_SOURCE[0]}")/06-utility/00-logging.sh"
else
    log_info() { echo -e "\033[0;32m[INFO]\033[0m $1"; }
    log_error() { echo -e "\033[0;31m[ERROR]\033[0m $1"; }
    log_warn() { echo -e "\033[1;33m[WARN]\033[0m $1"; }
    GREEN='\033[0;32m'
    RED='\033[0;31m'
    YELLOW='\033[1;33m'
    NC='\033[0m'
fi

echo ""
log_info "=== Diagnóstico del Sistema ==="
echo ""

# 1. Verificar Distrobox
log_info "1. Verificando Distrobox..."
if command -v distrobox &> /dev/null; then
    VERSION=$(distrobox --version 2>&1 | head -1)
    log_success "✅ Distrobox instalado: $VERSION"
    
    # Verificar contenedores existentes
    CONTAINERS=$(distrobox list 2>/dev/null | tail -n +2 | wc -l)
    if [ "$CONTAINERS" -gt 0 ]; then
        log_info "   Contenedores existentes: $CONTAINERS"
        distrobox list | tail -n +2
    fi
else
    log_warn "❌ Distrobox no instalado"
    log_info "   Instalar: https://github.com/containers/distrobox"
fi

echo ""

# 2. Verificar LXD
log_info "2. Verificando LXD..."
if command -v lxc &> /dev/null; then
    VERSION=$(lxc version 2>/dev/null || echo "no version info")
    log_success "✅ LXD instalado: $VERSION"
    
    # Verificar usuario en grupo lxd
    if groups $USER | grep -q "lxd"; then
        log_success "   Usuario en grupo lxd"
    else
        log_warn "   Usuario NO en grupo lxd"
        log_info "   Ejecutar: sudo usermod -a -G lxd $USER"
    fi
    
    # Verificar inicialización
    if lxc network list &> /dev/null; then
        log_success "   LXD está inicializado"
    else
        log_warn "   LXD no está inicializado"
        log_info "   Ejecutar: sudo lxd init --auto"
    fi
else
    log_warn "❌ LXD no instalado"
    log_info "   Instalar: sudo apt install -y lxd && sudo lxd init --auto"
fi

echo ""

# 3. Verificar Rust/Cargo
log_info "3. Verificando Rust/Cargo..."
if command -v rustc &> /dev/null; then
    VERSION=$(rustc --version)
    log_success "✅ Rust: $VERSION"
else
    log_warn "❌ Rust no instalado"
fi

if command -v cargo &> /dev/null; then
    VERSION=$(cargo --version)
    log_success "✅ Cargo: $VERSION"
else
    log_warn "❌ Cargo no instalado"
fi

echo ""

# 4. Verificar herramientas eBPF
log_info "4. Verificando herramientas eBPF..."
if command -v bpftool &> /dev/null; then
    VERSION=$(bpftool --version 2>/dev/null | head -1 || echo "unknown")
    log_success "✅ bpftool: $VERSION"
else
    log_warn "❌ bpftool no instalado"
    log_info "   Instalar: sudo apt install -y bpftool"
fi

if command -v clang &> /dev/null; then
    VERSION=$(clang --version | head -1)
    log_success "✅ clang: $VERSION"
else
    log_warn "❌ clang no instalado"
    log_info "   Instalar: sudo apt install -y clang"
fi

if command -v llvm &> /dev/null; then
    VERSION=$(llvm --version 2>/dev/null | head -1 || echo "llvm not found")
    log_success "✅ llvm: $VERSION"
else
    log_warn "❌ llvm no instalado"
    log_info "   Instalar: sudo apt install -y llvm"
fi

echo ""

# 5. Verificar proyecto
log_info "5. Verificando proyecto..."
PROJECT_DIR="/home/maxi/Documentos/source/ebpf-blockchain"
if [ -d "$PROJECT_DIR" ]; then
    log_success "✅ Proyecto existe: $PROJECT_DIR"
    
    # Verificar estructura básica
    if [ -f "$PROJECT_DIR/README.md" ]; then
        log_success "   README.md encontrado"
    else
        log_warn "   README.md no encontrado"
    fi
    
    if [ -d "$PROJECT_DIR/ebpf-node" ]; then
        log_success "   ebpf-node/ directorio encontrado"
    else
        log_warn "   ebpf-node/ no encontrado"
    fi
else
    log_error "❌ Proyecto no encontrado: $PROJECT_DIR"
fi

echo ""

# 6. Resumen
echo ""
log_info "=== Resumen ==="
echo ""

TOTAL_INSTALLED=0
TOTAL_TOTAL=6

if command -v distrobox &> /dev/null; then ((TOTAL_INSTALLED++)); fi
if command -v lxc &> /dev/null; then ((TOTAL_INSTALLED++)); fi
if command -v rustc &> /dev/null; then ((TOTAL_INSTALLED++)); fi
if command -v cargo &> /dev/null; then ((TOTAL_INSTALLED++)); fi
if command -v bpftool &> /dev/null; then ((TOTAL_INSTALLED++)); fi
if command -v clang &> /dev/null; then ((TOTAL_INSTALLED++)); fi

echo "Herramientas instaladas: $TOTAL_INSTALLED / $TOTAL_TOTAL"
echo ""

if [ "$TOTAL_INSTALLED" -ge 4 ]; then
    log_success "✅ Sistema está bien configurado"
else
    log_warn "⚠️ Sistema necesita configuración adicional"
    echo ""
    log_info "Pasos recomendados:"
    log_info "  1. Instalar LXD: sudo apt install -y lxd && sudo lxd init --auto"
    log_info "  2. Configurar Distrobox: ./local-lab/setup-distrobox.sh"
    log_info "  3. Fix problemas de compilación (ver docs)"
fi

echo ""
