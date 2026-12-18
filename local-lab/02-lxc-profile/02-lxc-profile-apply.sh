#!/bin/bash
# =============================================================================
# Script: 02-lxc-profile-apply.sh
# Descripción: Aplicar perfil LXC para la POC eBPF Blockchain
# Autor: eBPF Blockchain Team
# Fecha: 2026-12-17
# =============================================================================

set -euo pipefail

# Incluir logging utilities compartidas
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "${SCRIPT_DIR}/../06-utility/00-logging.sh"

PROFILE_NAME="ebpf-blockchain"
PROFILE_FILE="${BASH_SOURCE%/*}/lxc-profile.yaml"



# Verificar si el perfil ya existe
if lxc profile show "${PROFILE_NAME}" &> /dev/null; then
    log_warn "Perfil ${PROFILE_NAME} ya existe. Actualizando..."
    lxc profile delete "${PROFILE_NAME}"
fi

log_info "Aplicando perfil LXC: ${PROFILE_NAME}..."
lxc profile create "${PROFILE_NAME}"
lxc profile import "${PROFILE_NAME}" "${PROFILE_FILE}"

log_info "Perfil ${PROFILE_NAME} aplicado exitosamente"

# Mostrar configuración del perfil
echo ""
log_info "Configuración del perfil ${PROFILE_NAME}:"
lxc profile show "${PROFILE_NAME}"
