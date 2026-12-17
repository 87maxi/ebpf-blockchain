#!/bin/bash
# =============================================================================
# Script: use-distrobox.sh
# Descripción: Entrar fácilmente al contenedor Distrobox para desarrollo
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

CONTAINER_NAME="ebpf-lab"
PROJECT_DIR="/home/maxi/Documentos/source/ebpf-blockchain"

# Verificar si distrobox está disponible
if ! command -v distrobox &> /dev/null; then
    echo "❌ Distrobox no está instalado."
    echo ""
    echo "Instalar Distrobox primero:"
    echo "  https://github.com/containers/distrobox#installation"
    exit 1
fi

# Verificar si el contenedor existe
if ! distrobox list | grep -q "$CONTAINER_NAME"; then
    echo "❌ Contenedor '$CONTAINER_NAME' no existe."
    echo ""
    echo "Configurar primero con:"
    echo "  ./setup-distrobox.sh"
    exit 1
fi

# Entrar al contenedor
echo "🚀 Entrando al contenedor Distrobox '$CONTAINER_NAME'..."
echo ""
echo "El proyecto estará disponible en:"
echo "  $PROJECT_DIR"
echo ""
echo "Comandos útiles dentro del contenedor:"
echo "  - cargo build --release    # Compilar"
echo "  - cargo test --release     # Ejecutar tests"
echo "  - cargo clippy --release   # Verificar código"
echo "  - distrobox exit          # Salir del contenedor"
echo ""

distrobox enter "$CONTAINER_NAME" -- bash -c "
    cd '$PROJECT_DIR' &&
    echo '' &&
    echo '✅ Entorno de desarrollo eBPF Blockchain activo' &&
    echo '   Proyecto: '$PROJECT_DIR &&
    echo '' &&
    exec bash
"
