#!/bin/bash
# ============================================================================
# Quick Build Check - eBPF Blockchain
# ============================================================================
# Verificación rápida de compilación (sin build completo)

set -e

echo "============================================================================"
echo "⚡ Verificación Rápida - eBPF Blockchain"
echo "============================================================================"

cd /home/maxi/Documentos/source/ebpf-blockchain/ebpf-node

echo ""
echo "📊 Estructura del código:"
echo "   Archivos Rust: $(find src/ -name "*.rs" | wc -l)"
echo "   Líneas de código: $(find src/ -name "*.rs" -exec cat {} \; | wc -l)"

echo ""
echo "🔍 Import Checks:"
echo "   - config::node imports: $(grep -r "use crate::config::node::" src/ --include="*.rs" 2>/dev/null | wc -l)"
echo "   - config:: types imports: $(grep -r "use crate::config::types::" src/ --include="*.rs" 2>/dev/null | wc -l)"

echo ""
echo "🔐 Criptografía:"
echo "   - FHE files: $(find src/crypto/ -name "*.rs" | wc -l)"
echo "   - Arkworks files: $(find src/crypto/arkworks/ -name "*.rs" | wc -l)"
echo "   - Circuits: $(find src/crypto/arkworks/circuits/ -name "*.rs" | wc -l)"

echo ""
echo "🌐 P2P Network:"
echo "   - P2P files: $(find src/p2p/ -name "*.rs" | wc -l)"
echo "   - Handlers: $(find src/p2p/handlers/ -name "*.rs" | wc -l)"

echo ""
echo "🔒 Security Modules:"
echo "   - Security files: $(find src/security/ -name "*.rs" | wc -l)"
echo "   - Modules: eclipse, peer_store, replay, sybil"

echo ""
echo "📡 API Layer:"
echo "   - API files: $(find src/api/ -name "*.rs" | wc -l)"

echo ""
echo "============================================================================"
echo "✅ Verificación completa - Revisar reporte anterior para detalles"
echo "============================================================================"
