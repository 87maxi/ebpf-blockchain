# eBPF Blockchain - Local Lab Setup

Sistema de inicialización POC eBPF Blockchain con **Distrobox** para desarrollo y **LXC/LXD** para testing de cluster.

## 🎯 Estrategia Híbrida

### Desarrollo: Distrobox (Recomendado)
- **Herramienta:** Distrobox (Ubuntu 24.04 container)
- **Propósito:** Desarrollo local, compilación, desarrollo eBPF
- **Ventaja:** Integración transparente de archivos (proyecto ya dentro)
- **Seguridad:** Rootless por defecto
- **eBPF:** Modo privileged para soporte completo

### Testing Cluster: LXC/LXD
- **Herramienta:** LXC con LXD
- **Propósito:** Testing de multi-nodo, P2P networking, observabilidad
- **Configuración:** 3 nodos LXC (ebpf-node-1, ebpf-node-2, ebpf-node-3)
- **Networking:** LXD bridges con subnets privadas
- **Monitoreo:** Docker containers (Prometheus, Grafana)

---

## 📁 Estructura de Directorios

```
local-lab/
├── README.md                    # Este archivo
├── system-diagnostic.sh         # Diagnóstico del sistema
├── install-lxd.sh               # Instalar y configurar LXD
├── setup-distrobox.sh           # Configurar Distrobox
├── use-distrobox.sh             # Entrar a Distrobox rápidamente
├── distrobox-setup-plan.md      # Plan de implementación detallado
├── 01-network/
│   └── 01-network-setup.sh
├── 02-lxc-profile/
│   ├── lxc-profile.yaml
│   └── 02-lxc-profile-apply.sh
├── 03-node-setup/
│   └── 03-node-setup.sh
├── 04-build-deploy/
│   └── 04-build-deploy.sh
├── 05-monitoring/
│   └── 05-monitoring-setup.sh
└── 06-utility/
    ├── 00-logging.sh
    └── 06-cluster.sh
```

---

## 🚀 Uso Rápido

### Verificación del Sistema

```bash
# Ejecutar diagnóstico
./local-lab/system-diagnostic.sh
```

### 1. Instalar LXD (si no está instalado)

```bash
# Instalar LXD
sudo ./local-lab/install-lxd.sh
```

### 2. Configurar Distrobox para Desarrollo

```bash
# Configurar Distrobox
sudo ./local-lab/setup-distrobox.sh
```

### 3. Entrar al Entorno de Desarrollo

```bash
# Entrar rápidamente
sudo ./local-lab/use-distrobox.sh
```

### 4. Desplegar Cluster (requiere LXD)

```bash
# Inicializar cluster
sudo ./local-lab/06-utility/06-cluster.sh init -n 3

# Desplegar binary eBPF
sudo ./local-lab/06-utility/06-cluster.sh deploy -n 3 -s 1

# Ver estado
sudo ./local-lab/06-utility/06-cluster.sh status
```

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
