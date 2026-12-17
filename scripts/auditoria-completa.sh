#!/bin/bash
# Script de Auditoría y Limpieza Automatizada
# eBPF Blockchain Project
# Fecha: 16 de diciembre de 2026

set -e

echo "=========================================="
echo "AUDITORÍA Y LIMPIEZA AUTOMATIZADA"
echo "eBPF Blockchain Project"
echo "=========================================="
echo ""

# Colores
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Contadores
FILES_REMOVED=0
FILES_SKIPPED=0
ERRORS=0

# Directorio raíz del proyecto
PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$PROJECT_ROOT"

echo -e "${YELLOW}📊 Iniciando auditoría en: $PROJECT_ROOT${NC}"
echo ""

# ==========================================
# 1. IDENTIFICAR DOCUMENTACIÓN OBSELETA
# ==========================================
echo -e "${YELLOW}🔍 Paso 1: Identificando documentación obsoleta...${NC}"

# Archivos de progreso intermedio en ebpf-node/ebpf-node
PROGRESS_FILES=(
    "ebpf-node/ebpf-node/PHASE1_PROGRESS.md"
    "ebpf-node/ebpf-node/PHASE2_PROGRESS.md"
    "ebpf-node/ebpf-node/PHASE3_PROGRESS.md"
    "ebpf-node/ebpf-node/PHASE4_PROGRESS.md"
    "ebpf-node/ebpf-node/PHASE5_PROGRESS.md"
    "ebpf-node/ebpf-node/PROGRESS_GENERAL.md"
)

# Archivos de verificación intermedia
VERIFICATION_FILES=(
    "ebpf-node/ebpf-node/VERIFICATION_PHASE1.md"
    "ebpf-node/ebpf-node/VERIFICATION_PHASE2.md"
    "ebpf-node/ebpf-node/VERIFICATION_PHASE3.md"
    "ebpf-node/ebpf-node/FINAL_VERIFICATION_PHASES_1_3.md"
)

# Resúmenes duplicados
SUMMARY_FILES=(
    "ebpf-node/ebpf-node/FINAL_SUMMARY.md"
    "ebpf-node/ebpf-node/FINAL_SUMMARY_PHASES_1_4.md"
    "ebpf-node/ebpf-node/SUMMARY_PHASES_1_2.md"
    "ebpf-node/ebpf-node/SUMMARY_PHASES_1_3.md"
    "ebpf-node/ebpf-node/FHE_IMPLEMENTATION_SUMMARY.md"
)

# Planes obsoletos
PLAN_FILES=(
    "ebpf-node/ebpf-node/PLAN_INTEGRATIONARKWORKS.md"
    "ebpf-node/ebpf-node/PLAN_INTEGRATION_FHE_OTEL.md"
    "ebpf-node/ebpf-node/ANALISIS_LIBRERIAS_CRIPTOGRAFICAS.md"
)

# Commit messages antiguos
COMMIT_FILES=(
    "ebpf-node/ebpf-node/COMMIT_FHE_QUORUM.md"
)

# Auditorías intermedias
AUDIT_FILES=(
    "ebpf-node/ebpf-node/AUDITORIA_CORRECCIONES.md"
)

# Guias obsoletas
GUIDE_FILES=(
    "ebpf-node/ebpf-node/GUIA_EJECUCION.md"
)

# Archivos en raíz del proyecto
ROOT_OBSELETE=(
    "AJUSTE_DE_PLAN.md"
    "ANALISIS_FHE_RLWE.md"
    "CHECKLIST_FINAL.md"
    "PLAN_DE_ACCION.md"
    "REARQUITECTURA_HEXAGONAL.md"
    "RESUMEN_FINAL.md"
    "RESUMEN_PROGRESO_FHE.md"
    "SIMPLIFICACION_ESTRUCTURAS.md"
)

# ==========================================
# 2. ELIMINAR ARCHIVOS OBSELETOS
# ==========================================
echo ""
echo -e "${YELLOW}🗑️  Paso 2: Eliminando archivos obsoletos...${NC}"

remove_file() {
    local file="$1"
    if [[ -f "$file" ]]; then
        echo -e "  ${YELLOW}Eliminando:${NC} $file"
        rm -f "$file" && ((FILES_REMOVED++)) || ((ERRORS++))
    else
        echo -e "  ${GREEN}Ya eliminado:${NC} $file"
    fi
}

# Eliminar archivos de progreso
for file in "${PROGRESS_FILES[@]}"; do
    remove_file "$file"
done

# Eliminar archivos de verificación
for file in "${VERIFICATION_FILES[@]}"; do
    remove_file "$file"
done

# Eliminar resúmenes duplicados
for file in "${SUMMARY_FILES[@]}"; do
    remove_file "$file"
done

# Eliminar planes obsoletos
for file in "${PLAN_FILES[@]}"; do
    remove_file "$file"
done

# Eliminar commit messages antiguos
for file in "${COMMIT_FILES[@]}"; do
    remove_file "$file"
done

# Eliminar auditorías intermedias
for file in "${AUDIT_FILES[@]}"; do
    remove_file "$file"
done

# Eliminar guías obsoletas
for file in "${GUIDE_FILES[@]}"; do
    remove_file "$file"
done

# Eliminar archivos obsoletos en raíz
for file in "${ROOT_OBSELETE[@]}"; do
    remove_file "$file"
done

echo ""
echo -e "${GREEN}✅ ${FILES_REMOVED} archivos eliminados exitosamente${NC}"

# ==========================================
# 3. LIMPIAR DIRECTORIO ARCHIVE
# ==========================================
echo ""
echo -e "${YELLOW}🗑️  Paso 3: Limpiando directorio archive...${NC}"

if [[ -d "archive" ]]; then
    echo "  Total de archivos en archive/: $(find archive -type f | wc -l)"
    
    # Mover legacy a old
    if [[ -d "archive/legacy" ]] && [[ ! -d "archive/old" ]]; then
        echo "  Moviendo archive/legacy/ → archive/old/"
        mv archive/legacy archive/old 2>/dev/null || true
    fi
    
    # Listar archivos antiguos para revisión manual
    echo "  Archivos antiguos para revisión manual:"
    find archive -type f -name "*.md" | while read file; do
        echo "    - $file"
    done
else
    echo "  No existe directorio archive/"
fi

# ==========================================
# 4. VERIFICAR CÓDIGO CRÍTICO
# ==========================================
echo ""
echo -e "${YELLOW}🔍 Paso 4: Verificando código crítico...${NC}"

# Verificar arkworks
if [[ -d "ebpf-node/ebpf-node/src/crypto/arkworks" ]]; then
    arkworks_count=$(find ebpf-node/ebpf-node/src/crypto/arkworks -name "*.rs" | wc -l)
    echo -e "  ${GREEN}✅ arkworks/ tiene $arkworks_count archivos${NC}"
else
    echo -e "  ${RED}⚠️  arkworks/ no encontrado${NC}"
fi

# Verificar FHE
fhe_files=(
    "ebpf-node/ebpf-node/src/crypto/fhe.rs"
    "ebpf-node/ebpf-node/src/crypto/encrypt.rs"
    "ebpf-node/ebpf-node/src/crypto/decrypt.rs"
)

for file in "${fhe_files[@]}"; do
    if [[ -f "$file" ]]; then
        echo -e "  ${GREEN}✅ $file${NC}"
    else
        echo -e "  ${RED}⚠️  $file no encontrado${NC}"
    fi
done

# ==========================================
# 5. VERIFICAR TODOs PENDIENTES
# ==========================================
echo ""
echo -e "${YELLOW}🔍 Paso 5: Identificando TODOs pendientes...${NC}"

todo_count=$(grep -r "TODO" ebpf-node/ebpf-node/src/ --include="*.rs" 2>/dev/null | wc -l)
echo "  Total de TODOs identificados: $todo_count"

if [[ $todo_count -gt 0 ]]; then
    echo "  TODOs encontrados:"
    grep -r "TODO" ebpf-node/ebpf-node/src/ --include="*.rs" -n 2>/dev/null | head -20 | while read line; do
        echo "    - $line"
    done
fi

# ==========================================
# 6. ESTADÍSTICAS DEL PROYECTO
# ==========================================
echo ""
echo -e "${YELLOW}📊 Paso 6: Estadísticas del proyecto...${NC}"

total_files=$(find . -type f ! -path './.git/*' ! -path './target/*' | wc -l)
md_files=$(find . -name "*.md" | wc -l)
rs_files=$(find . -name "*.rs" | wc -l)
shell_scripts=$(find . -name "*.sh" | wc -l)
yaml_files=$(find . -name "*.yml" -o -name "*.yaml" | wc -l)
toml_files=$(find . -name "*.toml" | wc -l)

echo "  Total archivos: $total_files"
echo "  Archivos Markdown: $md_files"
echo "  Archivos Rust: $rs_files"
echo "  Scripts Shell: $shell_scripts"
echo "  Archivos YAML: $yaml_files"
echo "  Archivos TOML: $toml_files"

# ==========================================
# 7. REPORTES DE ERRORES
# ==========================================
echo ""
echo -e "${YELLOW}📋 Paso 7: Reportes...${NC}"

if [[ $ERRORS -gt 0 ]]; then
    echo -e "  ${RED}⚠️  $ERRORS errores durante la limpieza${NC}"
else
    echo -e "  ${GREEN}✅ Sin errores${NC}"
fi

# ==========================================
# 8. FINALIZACIÓN
# ==========================================
echo ""
echo "=========================================="
echo -e "${GREEN}✅ AUDITORÍA COMPLETADA${NC}"
echo "=========================================="
echo ""
echo "Resumen:"
echo "  - Archivos eliminados: $FILES_REMOVED"
echo "  - Errores: $ERRORS"
echo "  - TODOs pendientes: $todo_count"
echo ""
echo "Recomendaciones:"
echo "  1. Revisar archivos en archive/ para eliminación final"
echo "  2. Priorizar TODOs críticos en fhe_consensus.rs"
echo "  3. Reemplazar DefaultHasher con Sha256"
echo "  4. Implementar quorum 2/3"
echo ""
echo -e "${YELLOW}Próxima auditoría recomendada: 16 de febrero de 2027${NC}"
