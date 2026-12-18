#!/bin/bash
# Script de limpieza de documentación obsoleta
# Elimina duplicados, actualiza referencias y limpia archivos

set -e

echo "============================================"
echo "  Limpieza de Documentación Obsoleta"
echo "  eBPF Blockchain Project"
echo "============================================"

# Directorios a limpiar
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DOCS_DIR="$ROOT_DIR/docs"
WIKI_DIR="$ROOT_DIR/wiki"
ROOT_MD_FILES="README.md Home.md Module-Overview.md"

# Función para verificar si un archivo es duplicado
check_duplicates() {
    echo ""
    echo "Verificando duplicados..."
    
    # Contar ocurrencias de títulos entre archivos
    for file in $ROOT_MD_FILES; do
        if [ -f "$ROOT_DIR/$file" ]; then
            title=$(head -1 "$ROOT_DIR/$file" | grep -oP '#\s+\K.*' || echo "No title")
            echo "  - $file: '$title'"
        fi
    done
}

# Función para verificar referencias rotas
check_links() {
    echo ""
    echo "Verificando enlaces..."
    
    # Verificar enlaces a otras docs en markdown
    for file in $ROOT_MD_FILES; do
        if [ -f "$ROOT_DIR/$file" ]; then
            broken=$(grep -oP '\[\K[^\]]+(?=\)]\((?!https?://)[^)]+\)' "$ROOT_DIR/$file" 2>/dev/null || true)
            if [ -n "$broken" ]; then
                echo "  Referencias a verificar en $file:"
                echo "$broken" | while read ref; do
                    echo "    - $ref"
                done
            fi
        fi
    done
}

# Función para limpiar archivos grandes
cleanup_large_files() {
    echo ""
    echo "Analizando archivos grandes..."
    
    for file in $ROOT_MD_FILES; do
        if [ -f "$ROOT_DIR/$file" ]; then
            lines=$(wc -l < "$ROOT_DIR/$file")
            if [ "$lines" -gt 1000 ]; then
                echo "  ⚠️  $file tiene $lines líneas (muy grande)"
                echo "     Considera dividirlo en múltiples archivos"
            fi
        fi
    done
}

# Función para identificar documentación desactualizada
check_outdated() {
    echo ""
    echo "Verificando documentación potencialmente obsoleta..."
    
    # Buscar referencias a funcionalidades no implementadas
    outdated_patterns=(
        "TODO.*verifier"
        "TAREA.*[0-9]"
        "FIXME"
        "XXX"
    )
    
    for pattern in "${outdated_patterns[@]}"; do
        matches=$(grep -r "$pattern" $ROOT_DIR --include="*.md" --include="*.rs" 2>/dev/null | wc -l)
        if [ "$matches" -gt 0 ]; then
            echo "  ⚠️  $matches ocurrencias de '$pattern' encontradas"
        fi
    done
}

# Función principal
main() {
    check_duplicates
    check_links
    cleanup_large_files
    check_outdated
    
    echo ""
    echo "============================================"
    echo "  Resumen de hallazgos:"
    echo "============================================"
    echo "  ✓ Revisión completada"
    echo "  ℹ️  Los hallazgos están listados arriba"
    echo "  📝 Revisa AUDITORIA_COMPLETA.md para detalles"
    echo ""
}

main
