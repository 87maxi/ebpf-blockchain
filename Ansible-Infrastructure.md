# Ansible Infrastructure

Playbooks, roles y automatización de despliegue para el clúster de 7 nodos LXC.

---

## Arquitectura Ansible

```
┌─────────────────────────────────────────────────────────────────┐
│                    ANSIBLE AUTOMATION                            │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │  Control Node (localhost)                                │   │
│  │  ┌────────────────────────────────────────────────────┐  │   │
│  │  │  ansible.cfg                                       │  │   │
│  │  │  · inventory → inventory/hosts.yml                 │  │   │
│  │  │  · roles_path → roles/                             │  │   │
│  │  │  · fork = 10                                       │  │   │
│  │  └────────────────────────────────────────────────────┘  │   │
│  │                                                          │   │
│  │  ┌────────────────────────────────────────────────────┐  │   │
│  │  │  inventory/hosts.yml                               │  │   │
│  │  │  ┌──────────────┐ ┌──────────────┐ ┌───────────┐  │  │   │
│  │  │  │ lxc_nodes    │ │ victim_nodes │ │attacker_  │  │  │   │
│  │  │  │ ebpf-node-1  │ │ ebpf-victim-1│ │ nodes     │  │  │   │
│  │  │  │ ebpf-node-2  │ │ ebpf-victim-2│ │ ebpf-     │  │  │   │
│  │  │  │ ebpf-node-3  │ │              │ │ attacker-1│  │  │   │
│  │  │  └──────────────┘ └──────────────┘ │ ebpf-     │  │  │   │
│  │  │                                    │ attacker-2│  │  │   │
│  │  │  ┌──────────────┐ ┌──────────────┐ └───────────┘  │  │   │
│  │  │  │ monitoring   │ │ dev_env    │                   │  │   │
│  │  │  │ localhost    │ │ localhost  │                   │  │   │
│  │  │  └──────────────┘ └──────────────┘                   │  │   │
│  │  └────────────────────────────────────────────────────┘  │   │
│  │                                                          │   │
│  │  ┌────────────────────────────────────────────────────┐  │   │
│  │  │  inventory/group_vars/all.yml                      │  │   │
│  │  │  · Subred: 192.168.2.0/24                          │  │   │
│  │  │  · LXC: ubuntu:22.04, ebpf-blockchain profile      │  │   │
│  │  │  · Puertos: RPC=8080, Metrics=9090, P2P=50000+     │  │   │
│  │  │  · System packages: clang, llvm, libelf-dev, ...   │  │   │
│  │  └────────────────────────────────────────────────────┘  │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │  Roles (reutilizables)                                    │   │
│  │                                                          │   │
│  │  ┌──────────────┐ ┌──────────────┐ ┌───────────────┐   │   │
│  │  │ dependencies │ │ lxc_node     │ │ monitoring    │   │   │
│  │  │              │ │              │ │               │   │   │
│  │  │ · System     │ │ · Install    │ │ · Docker      │   │   │
│  │  │   packages   │ │   Rust       │ │   compose     │   │   │
│  │  │ · Rust       │ │   Binary     │ │   services    │   │   │
│  │  │   compiler   │ │   from src   │ │   provision   │   │   │
│  │  │ · eBPF dev   │ │   Deploy     │ │ · Dashboard   │   │   │
│  │  │   libs       │ │   systemd    │ │   JSON load   │   │   │
│  │  │ · Docker     │ │   service    │ │ · Alert rules │   │   │
│  │  │   + compose  │ │   start      │ │ · Promtail    │   │   │
│  │  └──────────────┘ └──────────────┘ └───────────────┘   │   │
│  │                                                          │   │
│  │  ┌──────────────────────┐                                │   │
│  │  │ dev_environment      │                                │   │
│  │  │                      │                                │   │
│  │  │ · Dev tools          │                                │   │
│  │  │ · Git config         │                                │   │
│  │  │ · Shell setup        │                                │   │
│  │  └──────────────────────┘                                │   │
│  └──────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
```

---

## Inventario

### hosts.yml

```yaml
all:
  children:
    lxc_nodes:
      hosts:
        ebpf-node-1:
          ansible_host: 192.168.2.210
          node_role: validator
        ebpf-node-2:
          ansible_host: 192.168.2.211
          node_role: validator
        ebpf-node-3:
          ansible_host: 192.168.2.212
          node_role: validator

    victim_nodes:
      hosts:
        ebpf-victim-1:
          ansible_host: 192.168.2.220
          node_role: victim
        ebpf-victim-2:
          ansible_host: 192.168.2.221
          node_role: victim

    attacker_nodes:
      hosts:
        ebpf-attacker-1:
          ansible_host: 192.168.2.230
          node_role: attacker
          attack_types:
            - sybil
            - ddos
            - replay
        ebpf-attacker-2:
          ansible_host: 192.168.2.231
          node_role: attacker
          attack_types:
            - eclipse
            - double_vote

    monitoring:
      hosts:
        localhost:
          ansible_connection: local
          ansible_python_interpreter: /usr/bin/python3

    dev_environment:
      hosts:
        localhost:
          ansible_connection: local
          ansible_python_interpreter: /usr/bin/python3
```

---

## Playbooks

### deploy_cluster.yml — Despliegue Completo (8 pasos)

```yaml
# Ubicado en: ansible/playbooks/deploy_cluster.yml

# Fase 1: Network Setup
- name: Configure LXD bridge and network
  hosts: localhost
  tasks:
    - Configure bridge lxdbr1
    - Set IP ranges
    - Configure port forwarding

# Fase 2: LXC Container Creation
- name: Create LXC containers
  hosts: localhost
  tasks:
    - Create 7 LXC containers (3 validators + 2 victims + 2 attackers)
    - Apply ebpf-blockchain profile
    - Configure resources (2 CPU, 4GiB)
    - Expose ports (RPC, Metrics, P2P)

# Fase 3: System Dependencies
- name: Install system dependencies on all nodes
  hosts: lxc_nodes,attacker_nodes,victim_nodes
  roles:
    - dependencies

# Fase 4: Build eBPF Node
- name: Build and install eBPF node from source
  hosts: lxc_nodes,attacker_nodes,victim_nodes
  tasks:
    - Clone source repository
    - Compile with cargo (bpf-target + host-target)
    - Install binary to /usr/local/bin/
    - Configure systemd service

# Fase 5: Deploy Configuration
- name: Deploy node configuration
  hosts: lxc_nodes
  tasks:
    - Generate Ed25519 keypair
    - Configure bootstrap peers
    - Set network parameters
    - Configure security policies

# Fase 6: Start Services
- name: Start eBPF node services
  hosts: lxc_nodes,attacker_nodes,victim_nodes
  tasks:
    - Enable and start systemd service
    - Verify service is running
    - Check health endpoint

# Fase 7: Deploy Monitoring
- name: Deploy monitoring stack
  hosts: monitoring
  roles:
    - monitoring

# Fase 8: Validation
- name: Validate cluster health
  hosts: lxc_nodes
  tasks:
    - Check health endpoint on all nodes
    - Verify P2P connectivity
    - Verify consensus is running
    - Generate validation report
```

### Otros Playbooks

| Playbook | Archivo | Propósito | Hosts |
|---|---|---|---|
| **deploy** | `deploy.yml` | Despliegue de nodo individual | Grupo específico |
| **deploy_attacker** | `deploy_attacker.yml` | Configurar nodos attacker | attacker_nodes |
| **deploy_victim** | `deploy_victim.yml` | Configurar nodos victim | victim_nodes |
| **health_check** | `health_check.yml` | Verificación extendida de salud | Todos los grupos |
| **validate_network** | `validate_network.yml` | Validar attacker↔victim connectivity | attacker_nodes + victim_nodes |
| **validate_lab** | `validate_lab.yml` | Validación completa del laboratorio | Todos los grupos |
| **setup_ebpf_nodes** | `setup_ebpf_nodes.yml` | Configuración específica eBPF | lxc_nodes |
| **setup_dev_environment** | `setup_dev_environment.yml` | Configurar ambiente de desarrollo | dev_environment |
| **backup** | `backup.yml` | Backup de todos los nodos | lxc_nodes |
| **rollback** | `rollback.yml` | Rollback a versión anterior | lxc_nodes |
| **disaster_recovery** | `disaster_recovery.yml` | Recovery en 6 fases | lxc_nodes |
| **factory_reset** | `factory_reset.yml` | Reset completo de nodos | lxc_nodes |
| **fix_network** | `fix_network.yml` | Reparar conectividad de red | lxc_nodes |
| **rebuild_and_restart** | `rebuild_and_restart.yml` | Reconstruir y reiniciar | lxc_nodes |

---

## Roles

### 1. dependencies

**Archivo**: `ansible/roles/dependencies/tasks/main.yml`

```
Instalación de dependencias del sistema en todos los nodos:

┌──────────────────────────────────────────────────────────┐
│  System Packages                                         │
│  ├── build-essential                                     │
│  ├── clang + llvm                                        │
│  ├── libelf-dev + libbpf-dev                             │
│  ├── pkg-config + libssl-dev                             │
│  ├── jq + curl + git                                     │
│  └── docker.io + docker-compose                         │
│                                                          │
│  Rust Toolchain                                          │
│  ├── rustup + stable toolchain                           │
│  ├── bpf-linker (compilación eBPF)                      │
│  └── cargo-watch (hot reload development)               │
│                                                          │
│  LXC Utilities                                           │
│  ├── lxc-cli                                             │
│  └── lxd                                                 │
└──────────────────────────────────────────────────────────┘
```

### 2. lxc_node

**Archivo**: `ansible/roles/lxc_node/tasks/main.yml`

```
Despliegue del nodo eBPF en LXC:

┌──────────────────────────────────────────────────────────┐
│  Build & Install                                          │
│  ├── Clone repository → /opt/ebpf-blockchain             │
│  ├── cargo build --release (host target)                 │
│  ├── cargo build --target bpfel-unknown-unknown (ebpf)  │
│  └── Install binary → /usr/local/bin/ebpf-blockchain     │
│                                                          │
│  Service Configuration                                   │
│  ├── Generate Ed25519 keypair                            │
│  ├── Write config.toml                                   │
│  └── Deploy systemd unit → /etc/systemd/system/          │
│                                                          │
│  Service Start                                           │
│  ├── systemctl daemon-reload                             │
│  ├── systemctl enable ebpf-blockchain-node               │
│  └── systemctl start ebpf-blockchain-node                │
└──────────────────────────────────────────────────────────┘
```

### 3. monitoring

**Archivo**: `ansible/roles/monitoring/tasks/main.yml`

```
Despliegue del stack GLPM:

┌──────────────────────────────────────────────────────────┐
│  Docker Compose Deployment                               │
│  ├── Create network: ebpf-observability                  │
│  ├── Deploy Prometheus + Alertmanager                    │
│  ├── Deploy Grafana + provision dashboards               │
│  ├── Deploy Loki + retention policy                      │
│  ├── Deploy Promtail + scrape config                     │
│  ├── Deploy Tempo + OTLP receivers                       │
│  └── Deploy Node Exporter                                │
│                                                          │
│  Prometheus Configuration                                │
│  ├── Scrape all eBPF nodes (15s interval)               │
│  ├── Load alert rules from files                         │
│  └── Configure retention (15d, 10GB)                     │
│                                                          │
│  Grafana Provisioning                                    │
│  ├── Provision datasources: Prometheus, Loki, Tempo      │
│  ├── Load 12 dashboard JSON files                        │
│  └── Configure admin credentials                         │
│                                                          │
│  Loki Configuration                                      │
│  ├── Schema v13 + TSDB store                             │
│  ├── 7-day retention                                     │
│  └── Embedded cache 250MB                                │
└──────────────────────────────────────────────────────────┘
```

### 4. dev_environment

**Archivo**: `ansible/roles/dev_environment/tasks/main.yml`

```
Configuración del ambiente de desarrollo local:

┌──────────────────────────────────────────────────────────┐
│  Development Tools                                       │
│  ├── Rust toolchain + cargo-expand + rust-analyzer       │
│  ├── Docker + Docker Compose                             │
│  ├── Python 3 + pip dependencies                         │
│  ├── Node.js (block-monitor frontend)                    │
│  └── gh CLI + jq                                         │
│                                                          │
│  Git Configuration                                       │
│  ├── gh auth setup-git                                   │
│  └── Pre-commit hooks setup                              │
│                                                          │
│  Shell Setup                                             │
│  ├── gh completion                                       │
│  └── Useful aliases (gs, gpr, gir, gco)                 │
└──────────────────────────────────────────────────────────┘
```

---

## Ejecución

### Comandos Principales

```bash
# Deploy completo del clúster
ansible-playbook ansible/playbooks/deploy_cluster.yml

# Deploy de un solo nodo
ansible-playbook ansible/playbooks/deploy.yml -l ebpf-node-1

# Deploy de nodos attacker
ansible-playbook ansible/playbooks/deploy_attacker.yml

# Deploy de nodos victim
ansible-playbook ansible/playbooks/deploy_victim.yml

# Health check extendido
ansible-playbook ansible/playbooks/health_check.yml

# Validación de red
ansible-playbook ansible/playbooks/validate_network.yml

# Validación completa del laboratorio
ansible-playbook ansible/playbooks/validate_lab.yml

# Backup de todos los nodos
ansible-playbook ansible/playbooks/backup.yml

# Rollback a versión anterior
ansible-playbook ansible/playbooks/rollback.yml

# Disaster recovery
ansible-playbook ansible/playbooks/disaster_recovery.yml

# Factory reset
ansible-playbook ansible/playbooks/factory_reset.yml

# Reparar red
ansible-playbook ansible/playbooks/fix_network.yml
```

### ansible.cfg

```ini
[defaults]
inventory = inventory/hosts.yml
roles_path = roles
forks = 10
timeout = 30
retry_files_enabled = false
stdout_callback = yaml
deprecation_warnings = false

[ssh_connection]
pipelining = true
ssh_args = -o ControlMaster=auto -o ControlPersist=60s
```

---

## Referencias

- [ansible.cfg](https://github.com/87maxi/ebpf-blockchain/blob/main/ansible/ansible.cfg)
- [hosts.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/ansible/inventory/hosts.yml)
- [group_vars/all.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/ansible/inventory/group_vars/all.yml)
- [deploy_cluster.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/ansible/playbooks/deploy_cluster.yml)
- [ANALYSIS: Ansible Structure](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/ansible-structure-restructure.md)
