# CI/CD Pipeline

Pipelines de CI/CD para el proyecto eBPF Blockchain: lint, formato, build, test, security audit y despliegue automatizado.

---

## Pipeline CI

**Archivo**: `.github/workflows/ci.yml`

```
┌─────────────────────────────────────────────────────────────────┐
│                    CI PIPELINE (6 jobs)                          │
│                                                                  │
│  Stage 1: Lint & Format (paralelos)                              │
│  ┌──────────────────┐  ┌──────────────────┐                    │
│  │  clippy           │  │  rustfmt          │                    │
│  │  cargo clippy     │  │  cargo fmt --check│                    │
│  │  --all-targets    │  └──────────────────┘                    │
│  └──────────────────┘                                          │
│         │                                                        │
│         ▼                                                        │
│  Stage 2: Build (depende de lint)                                │
│  ┌──────────────────┐                                            │
│  │  build            │                                            │
│  │  cargo build      │                                            │
│  │  --workspace      │                                            │
│  └──────────────────┘                                            │
│         │                                                        │
│         ▼                                                        │
│  Stage 3: Test (depende de build)                                │
│  ┌──────────────────┐                                            │
│  │  test             │                                            │
│  │  cargo test       │                                            │
│  │  --workspace      │                                            │
│  └──────────────────┘                                            │
│         │                                                        │
│         ▼                                                        │
│  Stage 4: Security Audit (depende de build)                      │
│  ┌──────────────────┐  ┌──────────────────┐                    │
│  │  security-audit   │  │  docs            │                    │
│  │  cargo audit      │  │  mdbook build    │                    │
│  │  --deny warnings  │  │  wiki validation │                    │
│  └──────────────────┘  └──────────────────┘                    │
└─────────────────────────────────────────────────────────────────┘
```

### Jobs del CI

| Job | Comandos | Propósito |
|---|---|---|
| **clippy** | `cargo clippy --all-targets -- -D warnings` | Linting estático, errores de código |
| **rustfmt** | `cargo fmt --all -- --check` | Verificar formato de código |
| **build** | `cargo build --workspace` | Compilar todos los crates |
| **test** | `cargo test --workspace` | Ejecutar suite de tests |
| **security-audit** | `cargo audit --deny warnings` | Detectar vulnerabilidades en deps |
| **docs** | Validación de docs/wiki | Verificar documentación |

---

## Pipeline CI/CD

**Archivo**: `.github/workflows/ci-cd.yml`

```
┌─────────────────────────────────────────────────────────────────┐
│                  CI/CD PIPELINE (6 stages)                       │
│                                                                  │
│  1. lint ──► 2. test ──► 3. build ──► 4. deploy-staging ──►    │
│                                                    │            │
│                                                    ▼            │
│                                             5. deploy-production│
│                                                    │            │
│                                                    ▼            │
│                                             6. verification   │
└─────────────────────────────────────────────────────────────────┘
```

### Stages

| Stage | Trigger | Descripción |
|---|---|---|
| **1. Lint** | Push/Pull Request | Clippy + rustfmt |
| **2. Test** | Push/Pull Request | cargo test --workspace |
| **3. Build** | Push/Pull Request | cargo build --release |
| **4. Deploy Staging** | Push a `staging` branch | Despliegue en staging |
| **5. Deploy Prod** | Tag `v*` | Despliegue en producción |
| **6. Verification** | Post-deploy | Verificar health endpoints |

---

## Scripts de Pipeline

### test-pipeline.sh

**Archivo**: `.github/workflows/scripts/test-pipeline.sh`

Valida la integridad del pipeline:
```bash
# Verifica:
# 1. cargo clippy sin warnings
# 2. cargo fmt sin cambios pendientes
# 3. cargo build exitoso
# 4. cargo test exitoso
# 5. cargo audit sin vulnerabilities críticas
```

---

## Configuración de Build

### Cargo Workspace

```toml
# ebpf-node/Cargo.toml
[workspace]
members = [
    "ebpf-node",           # Main node binary
    "ebpf-node-ebpf",      # eBPF kernel programs
    "ebpf-node-common",    # Shared types
]

resolver = "2"
```

### Cargo Config

```toml
# .cargo/config.toml
[runner]
runner = "sudo -E"

[target.bpfel-unknown-unknown]
rustflags = [
    "-C", "relocation-model=pic",
]
```

### Rust Toolchain

```toml
# ebpf-node-ebpf/rust-toolchain.toml
[toolchain]
channel = "nightly"
components = ["rustfmt", "clippy"]
targets = ["bpfel-unknown-unknown"]
```

---

## Referencias

- [ci.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/.github/workflows/ci.yml)
- [ci-cd.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/.github/workflows/ci-cd.yml)
- [test-pipeline.sh](https://github.com/87maxi/ebpf-blockchain/blob/main/.github/workflows/scripts/test-pipeline.sh)
