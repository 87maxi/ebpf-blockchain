# Migración a Distrobox para eBPF Blockchain

**Fecha:** 17 de diciembre de 2026  
**Estado:** 🔄 EN PROGRESO  
**Objetivo:** Migrar entorno de desarrollo a Distrobox

---

## 📋 Estado Actual del Sistema

### ✅ Instalado
- Distrobox v1.8.2.5
- Rust/Cargo
- Herramientas de compilación básicas

### ❌ No Instalado
- **LXC/LXD** → Scripts `local-lab/` no funcionarán
- **bookblocks-sys** → Problema de compilación pendiente
- **eBPF toolchain** → bpftool, kernel headers

### ⚠️ Problemas Pendientes
- librocksdb-sys compilation error
- 3 hallazgos críticos en auditoría
- Scripts de cluster no probados

---

## 🎯 Arquitectura Recomendada

```
┌─────────────────────────────────────────────────────────────┐
│                    HOST SYSTEM                              │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  ┌───────────────────────────────────────────────────────┐ │
│  │  DISTROBOX (ebpf-dev)                                 │ │
│  │  - Ubuntu 24.04                                       │ │
│  │  - eBPF development                                   │ │
│  │  - Cargo, Rust, Clippy                               │ │
│  │  - Integración transparente con /source/ebpf-blockchain│ │
│  │  - Rootless (seguro)                                  │ │
│  │  - Privileged mode para eBPF                         │ │
│  └───────────────────────────────────────────────────────┘ │
│                                                             │
│  ┌───────────────────────────────────────────────────────┐ │
│  │  LXC Cluster (Future)                                 │ │
│  │  - ebpf-node-1, ebpf-node-2, ebpf-node-3             │ │
│  │  - LXD networking                                     │ │
│  │  - Docker containers (Prometheus, Grafana)           │ │
│  └───────────────────────────────────────────────────────┘ │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

---

## 📦 Fase 1: Configuración del Entorno

### 1.1 Instalar LXD (PREREQUISITO)

```bash
# Instalar LXD
sudo apt update
sudo apt install -y lxd

# Inicializar LXD
sudo lxd init --auto

# Verificar instalación
lxc version
lxc network list

# Añadir usuario actual al grupo lxd
sudo usermod -a -G lxd $USER
newgrp lxd
```

### 1.2 Instalar Dependencias eBPF

```bash
# Kernel headers y herramientas eBPF
sudo apt install -y \
    linux-headers-$(uname -r) \
    linux-image-$(uname -r) \
    bpftool \
    llvm \
    clang \
    libelf-dev

# BPF_LINKER para Rust eBPF
cargo install bpf-linker --locked

# Verificar
bpftool --version
rustc --version
cargo --version
```

### 1.3 Configurar Distrobox

```bash
# Crear contenedor eBPF development
distrobox create --name ebpf-lab --image ubuntu:24.04 \
    --enter-default \
    --pkg-manager apt

# Dentro del contenedor, instalar dependencias
sudo apt update
sudo apt install -y \
    build-essential \
    llvm \
    clang \
    pkg-config \
    libssl-dev \
    libelf-dev \
    git \
    curl \
    wget

# Instalar Rust dentro de distrobox
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source $HOME/.cargo/env

# Verificar
rustc --version
cargo --version
```

---

## 🔧 Fase 2: Configuración del Proyecto

### 2.1 Preparar el Proyecto

```bash
# En el host, el proyecto ya está en:
/home/maxi/Documentos/source/ebpf-blockchain

# Dentro de distrobox, el proyecto será accesible en:
/home/maxi/Documentos/source/ebpf-blockchain
# ¡No se necesita copiar!
```

### 2.2 Configurar Ambiente Distrobox

Crear script de setup en `distrobox/setup-env.sh`:

```bash
#!/bin/bash
# setup-env.sh - Configurar ambiente eBPF development

set -euo pipefail

# Instalar dependencias del proyecto
sudo apt update
sudo apt install -y \
    rocksdb-dev \
    librocksdb-dev \
    libclang-dev

# Configurar Cargo
cargo install cargo-edit
cargo install cargo-watch

# Instalar herramientas de desarrollo
cargo install cargo-watch
cargo install cargo-udeps
cargo install cargo-audit
cargo install nextest

# Configurar .cargo/config.toml
cat <<EOF > ~/.cargo/config.toml
[build]
rustflags = ["-C", "link-args=-fuse-ld=lld"]

[target.x86_64-unknown-linux-gnu]
linker = "clang"

[net]
git-fetch-with-cli = true
EOF

# Verificar compilación
cd /home/maxi/Documentos/source/ebpf-blockchain/ebpf-node/ebpf-node
cargo check --release

echo "✅ Setup completo"
```

---

## 🚀 Fase 3: Scripts de Uso

### 3.1 Script para iniciar Distrobox

Crear `local-lab/use-distrobox.sh`:

```bash
#!/bin/bash
# Use distrobox para desarrollo eBPF

set -euo pipefail

CONTAINER_NAME="ebpf-lab"
PROJECT_DIR="/home/maxi/Documentos/source/ebpf-blockchain"

if ! distrobox list | grep -q "$CONTAINER_NAME"; then
    echo "Creando contenedor $CONTAINER_NAME..."
    distrobox create --name "$CONTAINER_NAME" --image ubuntu:24.04
fi

echo "Entrando a distrobox..."
distrobox enter "$CONTAINER_NAME" -- bash -c "
    cd $PROJECT_DIR &&
    echo 'Proyecto cargado: $PROJECT_DIR' &&
    exec bash
"
```

### 3.2 Script para cluster LXC (cuando LXD esté instalado)

Actualizar `local-lab/06-utility/06-cluster.sh` para usar LXD:

```bash
#!/bin/bash
# Verificar LXD disponible
if ! command -v lxc &> /dev/null; then
    echo "❌ LXC no instalado"
    echo "Instalar LXD primero:"
    echo "  sudo apt install -y lxd"
    echo "  sudo lxd init --auto"
    exit 1
fi

# Resto del script...
```

---

## 📝 Fase 4: Fix de Problemas Pendientes

### 4.1 librocksdb-sys Compilation

Problema identificado: Error en compilación C++ de librocksdb-sys

```bash
# Solución 1: Usar versión específica de librocksdb-sys
# En ebpf-node/ebpf-node/Cargo.toml:

[dependencies]
librocksdb = "0.11.0"  # Versión específica, evitar latest

# Solución 2: Verificar C++ toolchain
sudo apt install -y g++ clang
g++ --version

# Solución 3: Limpiar y recompilar
cargo clean
cargo build --release
```

### 4.2 Hallazgos Críticos Auditoría

**1. Ringbuf Comentado** (xdp.rs, kprobes.rs)
- Código comentado, monitorización incompleta
- Reactivar o eliminar comments

**2. DefaultHasher en Bloques**
- Usar SHA-256 en lugar de DefaultHasher
- Cambiar en `config/node.rs:Block::compute_hash()`

**3. Quorum 2/3 No Implementado**
- Implementar lógica de quorum real
- Reemplazar TODOs con implementación completa

---

## 🔄 Fase 5: Testing y Validación

### 5.1 Test Unitario

```bash
# Dentro de distrobox
cd /home/maxi/Documentos/source/ebpf-blockchain/ebpf-node/ebpf-node
cargo test --release --lib

# Verificar coverage
cargo llvm-cov --release --all-features --workspace --html
```

### 5.2 Test de Compilación

```bash
# Verificar compilación limpia
cargo check --release
cargo clippy --release -- -D warnings

# Si hay warnings, fijarlos
# Ver: ebpf-node/ebpf-node/src/...
```

### 5.3 Test de Cluster (cuando LXD esté)

```bash
# Iniciar cluster
./local-lab/06-utility/06-cluster.sh init -n 3

# Verificar estado
./local-lab/06-utility/06-cluster.sh status
```

---

## ✅ Checklist de Implementación

### Pré-requisitos del Sistema
- [ ] ✅ Distrobox instalado
- [ ] ❌ LXD instalado (Fase 1.1)
- [ ] ❌ eBPF toolchain instalada (Fase 1.2)
- [ ] ❌ librocksdb-sys compilado (Fase 4.1)

### Distrobox Setup
- [ ] ❌ Contenedor creado `ebpf-lab` (Fase 1.3)
- [ ] ❌ Dependencias instaladas dentro (Fase 1.3)
- [ ] ❌ .cargo/config.toml configurado (Fase 2.2)

### Proyecto
- [ ] ❌ Fix DefaultHasher → SHA-256 (Fase 4.2)
- [ ] ❌ Fix Quorum 2/3 (Fase 4.2)
- [ ] ❌ Fix Ringbuf (Fase 4.2)
- [ ] ❌ Tests passing (Fase 5.1)
- [ ] ❌ Compilación limpia (Fase 5.2)

### Cluster (Opcional)
- [ ] LXD instalado y configurado
- [ ] Scripts de cluster probados
- [ ] Cluster de 3 nodos operativo
- [ ] Monitoreo (Prometheus/Grafana) funcional

---

## 🎯 Siguientes Pasos Inmediatos

### Prioridad 1: LXD Instalación
```bash
# Ejecutar para instalar LXD
sudo apt install -y lxd
sudo lxd init --auto
sudo usermod -a -G lxd $USER
newgrp lxd

# Verificar
lxc version
```

### Prioridad 2: Configurar Distrobox
```bash
# Ejecutar dentro del host
distrobox create --name ebpf-lab --image ubuntu:24.04 --enter-default
```

### Prioridad 3: Fix Problemas Críticos
- DefaultHasher → SHA-256
- Quorum 2/3 implementation
- Ringbuf debugging

### Prioridad 4: Testing
- cargo test --release
- cargo clippy
- Verificar todos los warnings eliminados

---

## 📊 Métricas Esperadas

| Fase | Tiempo Estimado | Estado |
|------|-----------------|--------|
| LXD Instalación | 5 min | ⏳ Pendiente |
| Distrobox Setup | 15 min | ⏳ Pendiente |
| Fix Críticos | 2 horas | ⏳ Pendiente |
| Testing | 30 min | ⏳ Pendiente |
| **Total** | **~2.5 horas** | **En progreso** |

---

**Versión:** 1.0  
**Fecha:** 17 de diciembre de 2026  
**Estado:** 🔄 Plan de implementación creado  
**Próximo:** Ejecutar Fase 1 (LXD + Distrobox)
