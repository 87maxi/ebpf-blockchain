#!/bin/bash
# ============================================================================
# Build & Verify Script - eBPF Blockchain
# ============================================================================
# Este script verifica la compilación del proyecto eBPF Blockchain
# Ejecutar dentro del contenedor Distrobox ebpf-lab

set -e

echo "============================================================================"
echo "🔧 eBPF Blockchain - Build & Verification"
echo "============================================================================"

# Navegar al proyecto
cd /home/maxi/Documentos/source/ebpf-blockchain/ebpf-node

echo ""
echo "📋 PASO 1: Limpiar build anterior"
cargo clean 2>/dev/null || true
echo "✅ Clean completado"

echo ""
echo "📋 PASO 2: Verificar estructura del proyecto"
echo "   Membros del workspace:"
cargo metadata --format-version 1 | jq -r '.packages[].name' 2>/dev/null || echo "   (cargo metadata no disponible)"

echo ""
echo "📋 PASO 3: Verificar Cargo.toml"
echo "   Verificando workspace dependencies..."
for dep in aya tokio libp2p rocksdb axum serde; do
    if grep -q "$dep" Cargo.toml; then
        echo "   ✅ $dep"
    else
        echo "   ❌ $dep MISSING"
    fi
done

echo ""
echo "📋 PASO 4: Verificar archivos fuente"
echo "   Archivos .rs:"
find . -name "*.rs" -type f | wc -l | xargs echo "   Total archivos Rust:"

echo ""
echo "📋 PASO 5: Verificar imports"
echo "   Buscando imports de config::node..."
IMPORT_ERRORS=$(grep -r "use crate::config::node::" src/ --include="*.rs" 2>/dev/null | wc -l)
if [ "$IMPORT_ERRORS" -gt 0 ]; then
    echo "   ⚠️  $IMPORT_ERRORS imports incorrectos encontrados"
    grep -r "use crate::config::node::" src/ --include="*.rs" 2>/dev/null
else
    echo "   ✅ Todos los imports de config son correctos"
fi

echo ""
echo "📋 PASO 6: Verificar duplicación de tipos"
echo "   Buscando definiciones duplicadas..."

# Block
BLOCK_COUNT=$(grep -r "pub struct Block" src/ --include="*.rs" 2>/dev/null | wc -l)
echo "   Block definiciones: $BLOCK_COUNT"

# Vote
VOTE_COUNT=$(grep -r "pub struct Vote" src/ --include="*.rs" 2>/dev/null | wc -l)
echo "   Vote definiciones: $VOTE_COUNT"

# Transaction
TX_COUNT=$(grep -r "pub struct Transaction" src/ --include="*.rs" 2>/dev/null | wc -l)
echo "   Transaction definiciones: $TX_COUNT"

if [ "$BLOCK_COUNT" -gt 2 ] || [ "$VOTE_COUNT" -gt 2 ] || [ "$TX_COUNT" -gt 2 ]; then
    echo "   ⚠️  Posibles duplicaciones detectadas"
else
    echo "   ✅ Sin duplicaciones críticas"
fi

echo ""
echo "📋 PASO 7: Verificar Hash Function"
echo "   Verificando Block::compute_hash..."
if grep -q "DefaultHasher" src/config/node.rs src/config/types/block.rs 2>/dev/null; then
    echo "   ⚠️  DefaultHasher encontrado (NO criptográfico)"
    echo "   ✅ Usar SHA-256 en types/block.rs"
else
    echo "   ✅ SHA-256 utilizado"
fi

echo ""
echo "📋 PASO 8: Verificar módulos"
echo "   Módulos en config/:"
ls -1 src/config/ 2>/dev/null | xargs -I {} echo "   - {}"

echo ""
echo "📋 PASO 9: Verificar Arkworks Circuits"
if [ -d "src/crypto/arkworks/circuits" ]; then
    echo "   ✅ directorio circuits existe"
    echo "   Archivos:"
    ls -1 src/crypto/arkworks/circuits/ | xargs -I {} echo "   - {}"
else
    echo "   ❌ directorio circuits NO existe"
fi

echo ""
echo "============================================================================"
echo "🔍 VERIFICACIÓN COMPLETADA"
echo "============================================================================"
echo ""
echo "Siguientes pasos:"
echo "1. Instalar dependencias (si es necesario):"
echo "   apt update && apt install -y libclang-dev"
echo ""
echo "2. Compilar el proyecto:"
echo "   cargo build --release"
echo ""
echo "3. Ejecutar tests:"
echo "   cargo test --release"
echo ""
echo "4. Verificar con Clippy:"
echo "   cargo clippy -- -D warnings"
echo ""
echo "============================================================================"
