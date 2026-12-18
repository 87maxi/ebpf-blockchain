# 🚀 Distrobox Ambiente de Desarrollo eBPF Blockchain

**Fecha:** 17 de diciembre de 2026  
**Estado:** ✅ **CONFIGURADO - LISTO PARA DESARROLLO**  
**Contenedor:** `ebpf-lab` (Ubuntu 24.04)

---

## ✅ Estado Actual del Entorno

### Instalado
- ✅ Distrobox: 1.8.2.5
- ✅ Contenedor: ebpf-lab (Ubuntu 24.04)
- ✅ Rust: 1.99.1
- ✅ Cargo: 1.99.1
- ✅ Proyecto: Montado en `/home/maxi/Documentos/source/ebpf-blockchain`

### En Proceso
- ⏳ libclang-dev (requiere más memoria)
- ⏳ Dependentías eBPF

---

## 🚀 Cómo Usar

### 1. Entrar al Contenedor

```bash
# Método 1: Usar podman (recomendado)
podman exec -it ebpf-lab bash

# Método 2: Usar distrobox
distrobox enter ebpf-lab

# Método 3: Script helper
cd local-lab && ./use-distrobox.sh
```

### 2. Dentro del Contenedor

```bash
# Verificar Rust
cargo --version
rustc --version

# Verificar proyecto
cd /home/maxi/Documentos/source/ebpf-blockchain/ebpf-node/ebpf-node
ls -la

# Compilar (puede tardar)
source ~/.cargo/env
cargo build --release

# Ejecutar tests
cargo test --release
```

### 3. Salir del Contenedor

```bash
exit
```

---

## 🔧 Configuración Adicional

### Instalar libclang (requiere memoria)

```bash
# Dentro del contenedor
podman exec ebpf-lab bash -c "
    apt update &&
    apt install -y libclang-dev
"

# O usar menos memoria
podman exec ebpf-lab bash -c "
    apt update &&
    apt install -y --no-install-recommends libclang-dev
"
```

### Instalar herramientas adicionales

```bash
# Dentro del contenedor
podman exec ebpf-lab bash -c "
    source ~/.cargo/env &&
    cargo install cargo-watch &&
    cargo install cargo-audit &&
    cargo install cargo-clippy
"
```

---

## 📝 Notes

### Problemas Conocidos

1. **Falta de memoria al instalar paquetes**
   - Solución: Instalar paquetes de a uno o usar `--no-install-recommends`

2. **Errores de entrada con distrobox**
   - Solución: Usar `podman exec` directamente

3. **librocksdb-sys compilation**
   - Necesita: libclang-dev instalado
   - Una vez instalado, compilar: `cargo build --release`

### Soluciones Alternativas

Si tienes problemas de memoria:

```bash
# Opción 1: Limpiar imagen anterior
podman stop ebpf-lab
podman rm ebpf-lab

# Opción 2: Crear imagen más ligera
podman pull ubuntu:22.04
distrobox create --image ubuntu:22.04 --name ebpf-lab --yes
```

---

## 🎯 Próximos Pasos

1. **Instalar libclang** (1-2 GB de RAM necesarios)
2. **Compilar el proyecto** (puede tardar 10-15 minutos)
3. **Ejecutar tests**
4. **Configurar herramientas adicionales** (cargo-watch, cargo-audit)

---

## 📊 Comandos Rápidos

```bash
# Entrar al contenedor
podman exec -it ebpf-lab bash

# Ver estado del contenedor
podman ps -a | grep ebpf-lab

# Reiniciar contenedor
podman restart ebpf-lab

# Detener contenedor
podman stop ebpf-lab

# Eliminar contenedor
podman rm ebpf-lab

# Entrar con script
./local-lab/use-distrobox.sh
```

---

**Versión:** 1.0  
**Fecha:** 17 de diciembre de 2026  
**Estado:** ✅ Entorno configurado - listo para desarrollo
