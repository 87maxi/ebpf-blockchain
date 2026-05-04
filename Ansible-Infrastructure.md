# Ansible Infrastructure

Playbooks, roles y automatización de despliegue para el clúster de 7 nodos LXC.

---

## Arquitectura Ansible

```mermaid
graph TB
    subgraph Control["Control Node (localhost)"]
        direction TB

        subgraph Config["ansible.cfg"]
            C1["inventory → inventory/hosts.yml"]
            C2["roles_path → roles/"]
            C3["fork = 10"]
        end

        subgraph Inventory["inventory/hosts.yml"]
            direction LR
            I1["lxc_nodes<br/>ebpf-node-1,2,3"]
            I2["victim_nodes<br/>ebpf-victim-1,2"]
            I3["attacker_nodes<br/>ebpf-attacker-1,2"]
            I4["monitoring<br/>localhost"]
            I5["dev_env<br/>localhost"]
        end

        subgraph GroupVars["inventory/group_vars/all.yml"]
            G1["Subred: 192.168.2.0/24"]
            G2["LXC: ubuntu:22.04"]
            G3["Puertos: RPC=8080, Metrics=9090"]
            G4["System packages"]
        end
    end

    subgraph Roles["Roles (reutilizables)"]
        direction LR

        subgraph Deps["dependencies"]
            D1["System packages"]
            D2["Rust compiler"]
            D3["eBPF dev libs"]
            D4["Docker + compose"]
        end

        subgraph LXC["lxc_node"]
            L1["Install Rust Binary"]
            L2["Deploy systemd service"]
            L3["Service start"]
        end

        subgraph Mon["monitoring"]
            M1["Docker compose services"]
            M2["Dashboard JSON load"]
            M3["Alert rules"]
            M4["Promtail"]
        end

        subgraph Dev["dev_environment"]
            DV1["Dev tools"]
            DV2["Git config"]
            DV3["Shell setup"]
        end
    end

    Control --> Roles
    Config --> Inventory --> GroupVars

    style Control fill:#333,color:#fff
    style Roles fill:#4caf50,color:#fff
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

```mermaid
graph TB
    subgraph Deps["dependencies Role"]
        direction TB

        subgraph SysPkgs["System Packages"]
            S1["build-essential"]
            S2["clang + llvm"]
            S3["libelf-dev + libbpf-dev"]
            S4["pkg-config + libssl-dev"]
            S5["jq + curl + git"]
            S6["docker.io + docker-compose"]
        end

        subgraph RustToolchain["Rust Toolchain"]
            R1["rustup + stable toolchain"]
            R2["bpf-linker (compilación eBPF)"]
            R3["cargo-watch (hot reload development)"]
        end

        subgraph LXCUtils["LXC Utilities"]
            LX1["lxc-cli"]
            LX2["lxd"]
        end
    end

    SysPkgs --> RustToolchain --> LXCUtils
    style Deps fill:#2196f3,color:#fff
```

### 2. lxc_node

**Archivo**: `ansible/roles/lxc_node/tasks/main.yml`

```mermaid
flowchart TB
    subgraph Build["Build & Install"]
        B1["Clone repository → /opt/ebpf-blockchain"]
        B2["cargo build --release (host target)"]
        B3["cargo build --target bpfel-unknown-unknown (ebpf)"]
        B4["Install binary → /usr/local/bin/ebpf-blockchain"]
    end

    subgraph ServiceConfig["Service Configuration"]
        SC1["Generate Ed25519 keypair"]
        SC2["Write config.toml"]
        SC3["Deploy systemd unit → /etc/systemd/system/"]
    end

    subgraph ServiceStart["Service Start"]
        SS1["systemctl daemon-reload"]
        SS2["systemctl enable ebpf-blockchain-node"]
        SS3["systemctl start ebpf-blockchain-node"]
    end

    Build --> ServiceConfig --> ServiceStart
    style Build fill:#2196f3,color:#fff
    style ServiceStart fill:#4caf50,color:#fff
```

### 3. monitoring

**Archivo**: `ansible/roles/monitoring/tasks/main.yml`

```mermaid
graph TB
    subgraph Deploy["Docker Compose Deployment"]
        direction TB
        D1["Create network: ebpf-observability"]
        D2["Deploy Prometheus + Alertmanager"]
        D3["Deploy Grafana + provision dashboards"]
        D4["Deploy Loki + retention policy"]
        D5["Deploy Promtail + scrape config"]
        D6["Deploy Tempo + OTLP receivers"]
        D7["Deploy Node Exporter"]
    end

    subgraph PrometheusConf["Prometheus Configuration"]
        P1["Scrape all eBPF nodes (15s interval)"]
        P2["Load alert rules from files"]
        P3["Configure retention (15d, 10GB)"]
    end

    subgraph GrafanaProv["Grafana Provisioning"]
        G1["Provision datasources: Prometheus, Loki, Tempo"]
        G2["Load 12 dashboard JSON files"]
        G3["Configure admin credentials"]
    end

    subgraph LokiConf["Loki Configuration"]
        L1["Schema v13 + TSDB store"]
        L2["7-day retention"]
        L3["Embedded cache 250MB"]
    end

    Deploy --> PrometheusConf
    Deploy --> GrafanaProv
    Deploy --> LokiConf
    style Deploy fill:#2196f3,color:#fff
    style GrafanaProv fill:#4caf50,color:#fff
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
