# eBPF Blockchain - Local Lab Setup

Sistema de inicialización POC eBPF Blockchain con LXC/LXD usando scripts bash independientes.

## 🎯 Objetivo

Migrar de Ansible a scripts bash independientes para:
- **Simplicidad:** Menos complejidad que Ansible
- **Mantenibilidad:** Scripts pequeños y específicos
- **Transparencia:** Cada comando es visible y ejecutable manualmente
- **Debugging:** Fácil de encontrar errores sin abstracción de Ansible

## 📁 Estructura de Directorios

```
local-lab/
├── 01-network/           # Configuración de red LXD
│   └── 01-network-setup.sh
│
├── 02-lxc-profile/       # Perfiles LXC
│   ├── lxc-profile.yaml
│   └── 02-lxc-profile-apply.sh
│
├── 03-node-setup/        # Creación y configuración de nodos
│   └── 03-node-setup.sh
│
├── 04-build-deploy/      # Compilación y despliegue
│   └── 04-build-deploy.sh
│
├── 05-monitoring/        # Stack de monitoreo
│   └── 05-monitoring-setup.sh
│
└── 06-utility/           # Gestión del cluster
    └── 06-cluster.sh
```

## 🚀 Uso Rápido

### Inicialización completa (recomendado)

```bash
# Clonar script maestro
cd local-lab/06-utility

# Iniciar cluster de 3 nodos
sudo ./06-cluster.sh init -n 3

# Desplegar binary eBPF
sudo ./06-cluster.sh deploy -n 3 -s 1

# Ver estado
sudo ./06-cluster.sh status

# Iniciar nodos
sudo ./06-cluster.sh start -n 3
```

### Paso a paso (control total)

```bash
# Paso 1: Configurar red LXD
sudo ./01-network/01-network-setup.sh

# Paso 2: Aplicar perfil LXC
sudo ./02-lxc-profile/02-lxc-profile-apply.sh

# Paso 3: Crear nodos (3 nodos)
export LXC_NUM_NODES=3
sudo ./03-node-setup/03-node-setup.sh

# Paso 4: Compilar y desplegar
export LXC_NUM_NODES=3
export LXC_NODE_SOURCE=1
sudo ./04-build-deploy/04-build-deploy.sh

# Paso 5: Configurar monitoreo
sudo ./05-monitoring/05-monitoring-setup.sh

# Ver estado
sudo ./06-utility/06-cluster.sh status
```

## 📋 Comandos del Script Maestro

```bash
sudo ./06-utility/06-cluster.sh <comando> [opciones]

Comandos:
  init      Inicializar cluster completo (red, perfil, nodos, monitoreo)
  deploy    Desplegar binary eBPF en todos los nodos
  start     Iniciar todos los nodos
  stop      Detener todos los nodos
  restart   Reiniciar todos los nodos
  status    Mostrar estado del cluster
  logs      Ver logs de todos los nodos
  clean     Eliminar todos los nodos y limpiar
  rebuild   Reconstruir todo el cluster desde cero

Opciones:
  -n <num>  Número de nodos (default: 3)
  -s <num>  Nodo fuente para compilación (default: 1)
  -h        Mostrar ayuda
```

## 🔧 Variables de Entorno

| Variable | Valor por defecto | Descripción |
|----------|-------------------|-------------|
| `LXC_NUM_NODES` | 3 | Número de nodos eBPF |
| `LXC_NODE_SOURCE` | 1 | Nodo fuente para compilación |
| `LXC_BRIDGE` | lxdbr1 | Nombre del bridge LXD |
| `LXC_NETWORK` | 192.168.2 | Base IP de la red |
| `LXC_GATEWAY` | 192.168.2.1 | Gateway de la red |
| `LXC_PROFILE` | ebpf-blockchain | Nombre del perfil LXC |
| `LXC_UBUNTU_VERSION` | 24.04 | Versión de Ubuntu para nodos |

## 🛡️ Prerrequisitos

### Sistema Host

```bash
# Instalar LXD
sudo apt-get update
sudo apt-get install -y lxd

# Inicializar LXD
sudo lxd init --auto

# Instalar Docker (para monitoreo)
sudo apt-get install -y docker.io
sudo systemctl enable --now docker

# Instalar herramientas de compilación
sudo apt-get install -y build-essential
```

### Dependencias en Nodos

Los scripts bash instalarán automáticamente:
- Rust (stable)
- Cargo
- eBPF toolchain (bpftool, kernel headers)

## 🔍 Depuración

### Verificar estado de red
```bash
lxc network show lxdbr1
sudo iptables -L FORWARD
```

### Verificar nodos
```bash
lxc list
lxc exec ebpf-node-1 -- ip addr show eth0
```

### Verificar compilation
```bash
lxc exec ebpf-node-1 -- bash -c "
    cd /root/ebpf-blockchain/ebpf-node
    cargo build --release 2>&1 | tail -20
"
```

### Ver logs
```bash
lxc exec ebpf-node-1 -- journalctl -f
```

## ⚠️ Consideraciones

### Privilegios
- Algunos comandos requieren `sudo` (configuración de red, iptables)
- El perfil LXC usa `privileged=true` para soporte completo de eBPF

### Aislamiento
- Cada nodo corre en un contenedor LXC independiente
- Red aislada con bridge LXD dedicado
- Puertos 50000-50010 para comunicación P2P

### Limpieza
```bash
# Limpiar todo el cluster
sudo ./06-cluster.sh clean

# Reconstruir completamente
sudo ./06-cluster.sh rebuild -n 3
```

## 📊 Flujo de Inicialización

```
┌─────────────────────────────────────────────────────────────┐
│                    INICIALIZACIÓN COMPLETA                  │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  1. 01-network-setup.sh                                     │
│     └─ Crear bridge LXD, configurar IP forwarding          │
│                                                             │
│  2. 02-lxc-profile-apply.sh                                 │
│     └─ Aplicar perfil ebpf-blockchain                       │
│                                                             │
│  3. 03-node-setup.sh                                        │
│     └─ Crear N nodos LXC, configurar red y DNS            │
│                                                             │
│  4. 04-build-deploy.sh                                      │
│     └─ Compilar eBPF en nodo fuente, distribuir binary    │
│                                                             │
│  5. 05-monitoring-setup.sh                                  │
│     └─ Configurar Prometheus + Grafana                     │
│                                                             │
└─────────────────────────────────────────────────────────────┘

Tiempo estimado: 10-15 minutos (depende de compilation)
```

## 🆚 Comparación con Ansible

| Característica | Ansible | Scripts Bash |
|----------------|---------|--------------|
| **Complejidad** | Alta (YAML, roles, variables) | Baja (bash simple) |
| **Debugging** | Mediano (logs de Ansible) | Alto (ejecución visible) |
| **Mantenimiento** | Difícil (dependencias Ansible) | Fácil (text files) |
| **Transparencia** | Baja (abstracción) | Alta (comandos directos) |
| **Portabilidad** | Media (requiere Ansible) | Alta (bash es universal) |
| **Rapidez** | Mediana (overhead Ansible) | Alta (ejecución directa) |

## 📝 Notas

- Los scripts están diseñados para ser **individuales y ejecutables**
- Cada script puede correrse por separado para debugging
- No hay dependencias externas más allá de LXD y bash
- Fácil de modificar y adaptar a diferentes necesidades

## 🔄 Migración desde Ansible

Si necesitas migrar playbooks existentes:

1. Identificar tareas en cada playbook
2. Extraer lógica a scripts bash individuales
3. Referenciar scripts en el script maestro
4. Eliminar playbooks obsoletos

Ejemplo de migración:
- `deploy_cluster.yml` → `06-cluster.sh init`
- `rebuild_and_restart.yml` → `06-cluster.sh rebuild`
- `health_check.yml` → `06-cluster.sh status`

---

**Versión:** 1.0  
**Fecha:** 2026-12-17  
**Estado:** ✅ Activo y funcional
