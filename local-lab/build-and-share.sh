#!/bin/bash
# =============================================================================
# Script: build-and-share.sh
# Descripción: Compilar en Distrobox y compartir binarios para Podman
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CONTAINER_NAME="ebpf-lab"
PROJECT_DIR="/home/maxi/Documentos/source/ebpf-blockchain"
BINARY_NAME="ebpf-node"
OUTPUT_DIR="${PROJECT_DIR}/distrobox-builds"

# Colores
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

log_info() { echo -e "${GREEN}[INFO]${NC} $1"; }
log_warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
log_error() { echo -e "${RED}[ERROR]${NC} $1"; }

# =============================================================================
# Funciones
# =============================================================================

check_prerequisites() {
    log_info "Verificando prerequisitos..."
    
    if ! command -v distrobox &> /dev/null; then
        log_error "Distrobox no instalado"
        exit 1
    fi
    
    if ! distrobox list | grep -q "$CONTAINER_NAME"; then
        log_error "Contenedor '$CONTAINER_NAME' no existe"
        exit 1
    fi
}

create_output_dir() {
    mkdir -p "$OUTPUT_DIR"
    log_info "Directorio de salida: $OUTPUT_DIR"
}

compile_in_distrobox() {
    log_info "Iniciando compilación en Distrobox..."
    
    # Compilar en Release mode
    podman exec "$CONTAINER_NAME" bash -c "
        export PATH=\$HOME/.cargo/bin:\$PATH
        cd $PROJECT_DIR/ebpf-node/ebpf-node
        cargo build --release
    "
    
    log_info "✅ Compilación completada"
}

copy_binaries() {
    log_info "Copiando binarios..."
    
    # Copiar binario principal
    podman cp "$CONTAINER_NAME:$PROJECT_DIR/ebpf-node/ebpf-node/target/release/ebpf-node" "$OUTPUT_DIR/ebpf-node"
    
    # Copiar archivos auxiliares si existen
    if podman exec "$CONTAINER_NAME" test -f "$PROJECT_DIR/ebpf-node/ebpf-node/target/release/ebpf-node-ebpf.xarch64"; then
        podman cp "$CONTAINER_NAME:$PROJECT_DIR/ebpf-node/ebpf-node/target/release/ebpf-node-ebpf.xarch64" "$OUTPUT_DIR/"
    fi
    
    # Copiar Cargo.toml para referencia
    cp "$PROJECT_DIR/ebpf-node/ebpf-node/Cargo.toml" "$OUTPUT_DIR/"
    
    log_info "✅ Binarios copiados a: $OUTPUT_DIR"
}

create_podman_volumes() {
    log_info "Creando volúmenes para Podman..."
    
    # Crear directorio para compartir binarios
    mkdir -p "$OUTPUT_DIR"
    mkdir -p "$PROJECT_DIR/podman-shared"
    
    # Crear symbolic link para Podman
    ln -sf "$OUTPUT_DIR" "$PROJECT_DIR/podman-shared/binaries"
    
    log_info "Directorio compartido: $PROJECT_DIR/podman-shared/binaries"
}

create_podman_image() {
    log_info "Creando imagen Podman con binarios..."
    
    # Crear Dockerfile para Podman
    cat <<EOF > "$PROJECT_DIR/podman-shared/Dockerfile"
FROM ubuntu:24.04

# Variables
ENV PROJECT_DIR=/opt/ebpf-blockchain
ENV BINARY_PATH=\$PROJECT_DIR/bin/ebpf-node

# Crear directorios
RUN mkdir -p \$PROJECT_DIR/bin \
    && mkdir -p \$PROJECT_DIR/logs \
    && mkdir -p /etc/ebpf-blockchain

# Copiar binarios
COPY binaries/ebpf-node \$BINARY_PATH

# Hacer executable
RUN chmod +x \$BINARY_PATH

# Configuración
ENV RUST_LOG=info
ENV EBPF_NODE_CONFIG=/etc/ebpf-blockchain/config.toml

# Exponer puertos
EXPOSE 9090 3000 50000-50010

# Entrypoint
ENTRYPOINT ["bash", "-c", "\$BINARY_PATH"]

CMD ["--help"]
EOF
    
    log_info "Dockerfile creado en: $PROJECT_DIR/podman-shared/Dockerfile"
    
    # Construir imagen
    cd "$PROJECT_DIR/podman-shared"
    podman build -t ebpf-blockchain/node:latest .
    
    log_info "✅ Imagen Podman creada: ebpf-blockchain/node:latest"
}

run_nodes() {
    log_info "Ejecutando nodos Podman..."
    
    # Detener nodos existentes si hay
    for i in 1 2 3; do
        podman stop "ebpf-node-$i" 2>/dev/null || true
        podman rm "ebpf-node-$i" 2>/dev/null || true
    done
    
    # Iniciar 3 nodos
    for i in 1 2 3; do
        local host_port=$((50000 + i))
        podman run -d \
            --name "ebpf-node-$i" \
            --hostname "ebpf-node-$i" \
            -p "$host_port:50000" \
            -p "9090:$host_port" \
            -p "3000:$host_port" \
            -v "$OUTPUT_DIR/ebpf-node:/opt/ebpf-blockchain/bin/ebpf-node:ro" \
            -e RUST_LOG=info \
            ebpf-blockchain/node:latest &
    done
    
    log_info "✅ 3 nodos Podman iniciados"
    
    echo ""
    log_info "Verificando nodos:"
    podman ps --filter "name=ebpf-node-"
}

cleanup() {
    log_info "Limpieza de archivos temporales..."
    
    # Limpiar cargo cache en Distrobox
    podman exec "$CONTAINER_NAME" bash -c "
        export PATH=\$HOME/.cargo/bin:\$PATH
        cd $PROJECT_DIR/ebpf-node/ebpf-node
        cargo clean
    "
    
    log_info "✅ Limpieza completada"
}

# =============================================================================
# Función Principal
# =============================================================================

main() {
    echo ""
    log_info "=== Compilación y Distribución eBPF Node ==="
    echo ""
    echo "Estrategia:"
    echo "  1. Compilar en Distrobox (una vez)"
    echo "  2. Copiar binarios a directorio compartido"
    echo "  3. Crear imagen Podman con binarios"
    echo "  4. Ejecutar nodos Podman (sin compilación)"
    echo ""
    
    check_prerequisites
    create_output_dir
    create_podman_volumes
    compile_in_distrobox
    copy_binaries
    create_podman_image
    run_nodes
    
    echo ""
    log_info "=== Proceso Completado ==="
    echo ""
    log_info "Binarios en: $OUTPUT_DIR"
    log_info "Imagen Podman: ebpf-blockchain/node:latest"
    log_info "Ver estado: podman ps"
    log_info "Ver logs: podman logs ebpf-node-1"
}

# Ejecutar si se ejecuta directamente
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi
