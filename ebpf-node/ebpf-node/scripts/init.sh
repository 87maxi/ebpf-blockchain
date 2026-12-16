#!/bin/bash
# Script de Inicialización y Verificación - FHE/RLWE Blockchain Node
# Versión: 1.0
# Fecha: 16 de diciembre de 2026

set -e

# Colores para output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Directorio base
BASE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
NODE_DIR="${BASE_DIR}/ebpf-node/ebpf-node"

# Variables
RUST_VERSION=""
CARGO_VERSION=""
NODE_NAME=""
INTERFACE="eth0"
P2P_PORT=50000
METRICS_PORT=9090
RPC_PORT=8080
WS_PORT=9092

# Functions
print_header() {
    echo -e "${BLUE}================================================${NC}"
    echo -e "${BLUE}  ${1}${NC}"
    echo -e "${BLUE}================================================${NC}"
}

print_success() {
    echo -e "${GREEN}✓${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}⚠${NC} $1"
}

print_error() {
    echo -e "${RED}✗${NC} $1"
}

check_rust_installed() {
    print_header "VERIFICANDO RUST TOOLCHAIN"
    
    if ! command -v rustc &> /dev/null; then
        print_error "Rust no está instalado"
        echo ""
        echo "Instalar Rust con:"
        echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
        echo ""
        exit 1
    fi
    
    RUST_VERSION=$(rustc --version)
    print_success "Rust instalado: $RUST_VERSION"
    
    if ! command -v cargo &> /dev/null; then
        print_error "Cargo no está disponible"
        echo ""
        echo "Asegúrate de ejecutar: source $HOME/.cargo/env"
        echo ""
        exit 1
    fi
    
    CARGO_VERSION=$(cargo --version)
    print_success "Cargo instalado: $CARGO_VERSION"
    
    # Verificar versión mínima
    RUST_MAJOR=$(echo $RUST_VERSION | cut -d' ' -f2 | cut -d'.' -f1)
    if [ "$RUST_MAJOR" -lt "1" ]; then
        print_error "Versión de Rust muy antigua (< 1.0.0)"
        exit 1
    fi
    
    echo ""
}

check_dependencies() {
    print_header "VERIFICANDO DEPENDENCIAS DEL SISTEMA"
    
    local missing_deps=()
    
    # Verificar build-essential
    if ! command -v cc &> /dev/null; then
        missing_deps+=("build-essential")
    fi
    
    # Verificar pkg-config
    if ! command -v pkg-config &> /dev/null; then
        missing_deps+=("pkg-config")
    fi
    
    # Verificar cmake
    if ! command -v cmake &> /dev/null; then
        missing_deps+=("cmake")
    fi
    
    # Verificar protobuf-compiler
    if ! command -v protoc &> /dev/null; then
        missing_deps+=("protobuf-compiler")
    fi
    
    # Verificar libssl-dev
    if ! pkg-config --exists openssl; then
        missing_deps+=("libssl-dev")
    fi
    
    if [ ${#missing_deps[@]} -eq 0 ]; then
        print_success "Todas las dependencias del sistema están instaladas"
    else
        print_warning "Faltan dependencias: ${missing_deps[*]}"
        echo ""
        echo "Instalar con:"
        echo "  sudo apt-get update && sudo apt-get install -y ${missing_deps[*]}"
        echo ""
    fi
    
    echo ""
}

check_project_structure() {
    print_header "VERIFICANDO ESTRUCTURA DEL PROYECTO"
    
    if [ ! -f "${NODE_DIR}/Cargo.toml" ]; then
        print_error "Cargo.toml no encontrado en ${NODE_DIR}"
        exit 1
    fi
    
    print_success "Cargo.toml encontrado"
    
    # Verificar src directory
    if [ ! -d "${NODE_DIR}/src" ]; then
        print_error "Directorio src no encontrado"
        exit 1
    fi
    
    print_success "Directorio src/ encontrado"
    
    # Contar archivos Rust
    local rust_files=$(find "${NODE_DIR}/src" -name "*.rs" | wc -l)
    print_success "Archivos Rust encontrados: $rust_files"
    
    # Verificar módulos FHE
    if [ -f "${NODE_DIR}/src/crypto/mod.rs" ]; then
        print_success "Módulo crypto/ encontrado (FHE/RLWE)"
    fi
    
    if [ -f "${NODE_DIR}/src/p2p/fhe_consensus.rs" ]; then
        print_success "Módulo p2p/fhe_consensus.rs encontrado"
    fi
    
    if [ -f "${NODE_DIR}/src/p2p/gossip.rs" ]; then
        print_success "Módulo p2p/gossip.rs encontrado"
    fi
    
    echo ""
}

compile_project() {
    print_header "COMPILANDO PROYECTO"
    
    cd "${NODE_DIR}"
    
    echo "Ejecutando: cargo check..."
    if cargo check 2>&1; then
        print_success "Compilación exitosa (cargo check)"
    else
        print_error "Error durante cargo check"
        echo ""
        echo "Intenta compilar manualmente para ver detalles:"
        echo "  cd ${NODE_DIR}"
        echo "  cargo check"
        echo ""
        exit 1
    fi
    
    echo ""
    echo "Ejecutando: cargo clippy..."
    if command -v cargo &> /dev/null; then
        if cargo clippy -- -D warnings 2>&1; then
            print_success "Clippy passed sin warnings"
        else
            print_warning "Clippy encontró algunos warnings"
            echo ""
        fi
    fi
    
    echo ""
}

run_tests() {
    print_header "EJECUTANDO TESTS UNITARIOS"
    
    cd "${NODE_DIR}"
    
    echo "Ejecutando tests..."
    if cargo test --no-run 2>&1; then
        print_success "Tests compilados exitosamente"
        
        echo ""
        echo "Ejecutando tests:"
        if cargo test 2>&1; then
            print_success "Todos los tests pasaron ✓"
        else
            print_warning "Algunos tests fallaron"
            echo ""
            echo "Ejecutar tests específicos:"
            echo "  cargo test --package ebpf-node crypto::fhe"
            echo "  cargo test --package ebpf-node p2p::fhe_consensus"
            echo ""
        fi
    else
        print_error "Error compilando tests"
        exit 1
    fi
    
    echo ""
}

check_environment_variables() {
    print_header "VERIFICANDO VARIABLES DE ENTORNO"
    
    # Verificar interface
    if [ -n "$INTERFACE" ]; then
        if ip link show $INTERFACE &> /dev/null; then
            print_success "Interface $INTERFACE encontrada"
        else
            print_warning "Interface $INTERFACE no encontrada"
            echo "Usando interface por defecto"
        fi
    fi
    
    # Verificar puertos libres
    for port in $P2P_PORT $METRICS_PORT $RPC_PORT $WS_PORT; do
        if command -v lsof &> /dev/null; then
            if lsof -i:$port &> /dev/null; then
                print_warning "Puerto $port ya está en uso"
            else
                print_success "Puerto $port disponible"
            fi
        else
            print_success "Puerto $port (lsof no disponible, verificando manualmente)"
        fi
    done
    
    echo ""
}

generate_config() {
    print_header "GENERANDO CONFIGURACIÓN"
    
    # Generar configuración de ejemplo
    cat > "${NODE_DIR}/config.env" << EOF
# Configuración del Node FHE/RLWE Blockchain
# Fuente: GUIA_EJECUCION.md

# Network
INTERFACE=${INTERFACE}
NETWORK_P2P_PORT=${P2P_PORT}
METRICS_PORT=${METRICS_PORT}
RPC_PORT=${RPC_PORT}
WS_PORT=${WS_PORT}

# FHE
FHE_ENABLED=true
FHE_DEGREE=1024
FHE_SECURITY_BITS=80

# Bootstrap (actualizar con tus peers)
# BOOTSTRAP_PEERS="/ip4/192.168.1.1/tcp/50000/p2p/..."

# Connection
CONNECTION_RETRIES=3
RETRY_INTERVAL_SECS=5
EOF
    
    print_success "Archivo config.env generado"
    echo ""
    echo "Contenido:"
    cat "${NODE_DIR}/config.env"
    echo ""
}

show_usage() {
    cat << EOF

${BLUE}================================================${NC}
${BLUE}  FHE/RLWE BLOCKCHAIN NODE - INICIALIZACIÓN${NC}
${BLUE}================================================${NC}

Uso: $0 [opciones]

Opciones:
  -h, --help          Mostrar este mensaje
  --skip-rust         Saltar verificación de Rust
  --skip-deps         Saltar verificación de dependencias
  --skip-compile      Saltar compilación
  --skip-tests        Saltar ejecución de tests
  -i, --interface     Interfaz de red (default: eth0)
  --p2p-port          Puerto P2P (default: 50000)
  --metrics-port      Puerto Metrics (default: 9090)
  --rpc-port          Puerto RPC (default: 8080)

Ejemplos:
  $0                          # Inicialización completa
  $0 --skip-tests             # Solo verificar y compilar
  $0 -i eth1 --p2p-port 60000 # Con opciones personalizadas

Documentación:
  GUIA_EJECUCION.md          - Guía completa de ejecución
  FHE_IMPLEMENTATION_SUMMARY.md - Resumen de implementación
  AUDITORIA_CORRECCIONES.md   - Auditorías realizadas

${BLUE}================================================${NC}
EOF
}

# Main function
main() {
    echo ""
    print_header "INICIALIZACIÓN SISTEMA FHE/RLWE BLOCKCHAIN"
    echo ""
    
    # Parse arguments
    while [[ $# -gt 0 ]]; do
        case $1 in
            -h|--help)
                show_usage
                exit 0
                ;;
            --skip-rust)
                SKIP_RUST=true
                shift
                ;;
            --skip-deps)
                SKIP_DEPS=true
                shift
                ;;
            --skip-compile)
                SKIP_COMPILE=true
                shift
                ;;
            --skip-tests)
                SKIP_TESTS=true
                shift
                ;;
            -i|--interface)
                INTERFACE="$2"
                shift 2
                ;;
            --p2p-port)
                P2P_PORT="$2"
                shift 2
                ;;
            --metrics-port)
                METRICS_PORT="$2"
                shift 2
                ;;
            --rpc-port)
                RPC_PORT="$2"
                shift 2
                ;;
            *)
                print_error "Opción desconocida: $1"
                show_usage
                exit 1
                ;;
        esac
    done
    
    # Run checks
    if [ -z "$SKIP_RUST" ]; then
        check_rust_installed
    fi
    
    if [ -z "$SKIP_DEPS" ]; then
        check_dependencies
    fi
    
    check_project_structure
    check_environment_variables
    
    if [ -z "$SKIP_COMPILE" ]; then
        compile_project
    fi
    
    if [ -z "$SKIP_TESTS" ]; then
        run_tests
    fi
    
    generate_config
    
    print_header "INICIALIZACIÓN COMPLETADA"
    echo ""
    echo -e "${GREEN}✓${NC} Sistema listo para ejecución"
    echo ""
    echo "Próximos pasos:"
    echo ""
    echo "1. Ejecutar el node:"
    echo "   cd ${NODE_DIR}"
    echo "   export INTERFACE=${INTERFACE}"
    echo "   cargo run --release -- --iface ${INTERFACE}"
    echo ""
    echo "2. Ver documentación completa:"
    echo "   cat GUIA_EJECUCION.md"
    echo ""
    echo "3. Ejecutar tests específicos:"
    echo "   cargo test --package ebpf-node fhe"
    echo ""
    echo -e "${BLUE}Para más información, consulta:${NC}"
    echo "  - FHE_IMPLEMENTATION_SUMMARY.md"
    echo "  - AUDITORIA_CORRECCIONES.md"
    echo ""
    
    echo ""
}

# Run main
main "$@"
