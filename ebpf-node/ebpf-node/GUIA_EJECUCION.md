# GUÍA DE EJECUCIÓN - Sistema FHE/RLWE Blockchain

**Fecha:** 16 de diciembre de 2026  
**Versión:** 1.0  
**Estado:** ⚠️ **PENDIENTE: Rust Toolchain Requerido**

---

## 🚨 PRERREQUISITOS

### 1. Instalar Rust Toolchain

El sistema requiere Rust 1.70+ con los siguientes componentes:

```bash
# Instalar rustup (gestionador de Rust)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# O instalar manualmente:
# wget https://sh.rustup.rs -O rustup-init.sh
# sh rustup-init.sh

# Agregar Rust al PATH
source $HOME/.cargo/env

# Verificar instalación
rustc --version
cargo --version
```

**Versiones Requeridas:**
- Rust: 1.70.0+
- Cargo: 1.70.0+

### 2. Dependencias del Sistema

```bash
# Ubuntu/Debian
sudo apt-get update
sudo apt-get install -y \
    build-essential \
    libssl-dev \
    pkg-config \
    cmake \
    protobuf-compiler \
    libclang-dev

# Para aya (eBPF)
sudo apt-get install -y \
    llvm \
    clang \
    libelf-dev
```

---

## 🏃‍♂️ INICIALIZACIÓN DEL SISTEMA

### Paso 1: Verificar eBPF Node

```bash
cd /home/maxi/Documentos/source/ebpf-blockchain/ebpf-node/ebpf-node

# Verificar estructura del proyecto
cargo metadata --format-version 1 | jq '.packages[] | {name, version}'

# Listar dependencies
cargo tree
```

### Paso 2: Compilar el Proyecto

```bash
# Compilación base (sin tests)
cargo check

# Compilación con tests
cargo test --no-run

# Compilación completa
cargo build --release
```

### Paso 3: Verificar Errores

```bash
# Buscar warnings
cargo clippy -- -D warnings

# Formatear código
cargo fmt --check

# Análisis estático
cargo clippy -- -A clippy::all
```

---

## 🔧 CONFIGURACIÓN PREVIA A EJECUCIÓN

### 1. Configurar Variables de Entorno

```bash
export INTERFACE="eth0"  # Cambiar por tu interfaz de red
export NETWORK_P2P_PORT=50000
export METRICS_PORT=9090
export RPC_PORT=8080
export WS_PORT=9092
export CONNECTION_RETRIES=3
export RETRY_INTERVAL_SECS=5

# Opciones FHE (opcionales)
export FHE_ENABLED=true
export FHE_DEGREE=1024
export FHE_SECURITY_BITS=80
```

### 2. Configuración de Bootstrap Peers

Crear archivo `/tmp/bootstrap_peers.txt`:
```
# Formato: /ip4/192.168.1.1/tcp/50000/p2p/16Uiu2HAm...
# Agregar todos los peers iniciales
```

---

## 🚀 EJECUCIÓN DEL SISTEMA

### Modo 1: Node Individual (Development)

```bash
# Node único sin bootstrap peers
cargo run --release -- \
    --iface eth0 \
    --bootstrap-peers "" \
    --listen-addresses "/ip4/0.0.0.0/tcp/50000" \
    --connection-retries 3 \
    --retry-interval-secs 5
```

### Modo 2: Múltiples Nodes (Test Network)

**Terminal 1 - Node 1:**
```bash
cargo run --release -- \
    --iface eth0 \
    --network-p2p-port 50001 \
    --metrics-port 9091 \
    --rpc-port 8081
```

**Terminal 2 - Node 2:**
```bash
cargo run --release -- \
    --iface eth0 \
    --network-p2p-port 50002 \
    --metrics-port 9092 \
    --rpc-port 8082 \
    --bootstrap-peers /ip4/127.0.0.1/tcp/50001/p2p/<PEER_ID_1>
```

**Terminal 3 - Node 3:**
```bash
cargo run --release -- \
    --iface eth0 \
    --network-p2p-port 50003 \
    --metrics-port 9093 \
    --rpc-port 8083 \
    --bootstrap-peers /ip4/127.0.0.1/tcp/50001/p2p/<PEER_ID_1>
```

---

## 🧪 EJECUCIÓN DE TESTS

### Tests Unitarios

```bash
# Todos los tests
cargo test

# Tests FHE específicos
cargo test --package ebpf-node crypto::fhe

# Tests P2P
cargo test --package ebpf-node p2p::fhe_consensus

# Tests con output detallado
cargo test -- --nocapture
```

### Tests de Integración

```bash
# Tests específicos de FHE
cargo test --package ebpf-node fhe_quorum
cargo test --package ebpf-node batch_encrypt
cargo test --package ebpf-node threshold_decryption
```

### Benchmark Básico

```bash
# Instalar criterion
cargo install cargo-criterion

# Run benchmarks
cargo criterion --bench batch_performance
```

---

## 📊 MONITOREO

### Prometheus Metrics

Acceder a métricas en:
- Node 1: `http://localhost:9091/metrics`
- Node 2: `http://localhost:9092/metrics`
- Node 3: `http://localhost:9093/metrics`

Métricas FHE clave:
- `ebpf_node_fhe_encrypted_messages_sent_total`
- `ebpf_node_fhe_encrypted_messages_received_total`
- `ebpf_node_fhe_encryption_time_ms`
- `ebpf_node_fhe_decryption_time_ms`
- `ebpf_node_fhe_key_rotations_total`

### REST API

```bash
# Health check
curl http://localhost:8080/health

# Node info
curl http://localhost:8080/api/node_info

# Peers list
curl http://localhost:8080/api/peers

# Metrics
curl http://localhost:8080/api/metrics

# Create transaction
curl -X POST http://localhost:8080/api/rpc/tx \
  -H "Content-Type: application/json" \
  -d '{"id":"tx123","data":"test","nonce":0}'
```

---

## 🔍 VERIFICACIÓN DE ESTADO

### Verificar conexiones P2P

```bash
# Ver PeerID guardado
cat /tmp/peer_id.txt

# Ver peers conectados
curl http://localhost:8080/api/peers | jq '.peers[] | {peer_id, address, connected}'
```

### Verificar base de datos

```bash
# Ver latest_height
sqlite3 ~/.local/share/ebpf-blockchain/data/TODO.db "SELECT * FROM kv WHERE key='latest_height';"

# Listar bloques
sqlite3 ~/.local/share/ebpf-blockchain/data/TODO.db "SELECT height, hash, proposer FROM blocks;"
```

### Ver logs FHE

```bash
# Filtrar logs FHE
journalctl -u ebpf-node -f | grep -i fhe

# O si no systemd
tail -f /var/log/ebpf-node.log | grep -i "fhe_\|encrypted"
```

---

## 🐛 SOLUCIÓN DE PROBLEMAS COMUNES

### Error: eBPF map no encontrado

```bash
# Verificar permissions
sudo chown $USER /sys/fs/bpf

# Verificar kallsyms
cat /proc/kallsyms | grep syscall

# Recargar eBPF module
sudo systemctl restart ebpf-node
```

### Error: Port already in use

```bash
# Ver procesos usando puertos
lsof -i :50000
lsof -i :9090

# Matar proceso
kill -9 <PID>

# O cambiar puerto
export NETWORK_P2P_PORT=50001
```

### Error: Cannot create socket

```bash
# Verificar firewall
sudo ufw allow 50000
sudo ufw allow 9090
sudo ufw allow 8080

# Verificar IPv4 enabled
cat /proc/sys/net/ipv4/ip_forward
```

---

## 📋 CHECKLIST FINAL DE EJECUCIÓN

- [ ] Rust toolchain instalado (1.70+)
- [ ] Dependencias del sistema instaladas
- [ ] Variables de entorno configuradas
- [ ] Código compilado sin errores (`cargo check`)
- [ ] Tests unitarios pasan (`cargo test`)
- [ ] Node inicia correctamente
- [ ] Peers se conectan
- [ ] Metrics exponen datos FHE
- [ ] REST API responde

---

## 🎯 PRUEBAS DE INTEGRACIÓN RECOMENDADAS

### Test 1: Encriptación/Desencriptación

```bash
cargo test test_encrypt_decrypt -- --nocapture
```

### Test 2: Quorum Verification

```bash
cargo test test_quorum_verification -- --nocapture
```

### Test 3: Batch Operations

```bash
cargo test test_batch_encrypt -- --nocapture
cargo test test_batch_decrypt -- --nocapture
```

### Test 4: Threshold Decryption

```bash
cargo test test_threshold_decryption_creation -- --nocapture
cargo test test_proxy_re_encryption_token_generation -- --nocapture
```

### Test 5: Security Hardening

```bash
cargo test test_constant_time_compare -- --nocapture
cargo test test_security_auditor -- --nocapture
```

---

## 📞 SOPORTE

### Documentación Relacionada

- `FHE_IMPLEMENTATION_SUMMARY.md` - Resumen completo de implementación
- `AUDITORIA_CORRECCIONES.md` - Auditorías realizadas
- `ANALISIS_FHE_RLWE.md` - Análisis técnico FHE/RLWE
- `CHECKLIST_FINAL.md` - Checklist de implementación

### GitHub Issues

Reportar problemas en:
- Errores de compilación
- Fallos en tests
- Problemas de runtime

---

**Estado Actual:** ⚠️ **PENDIENTE: Instalación de Rust requerida**  
**Próximo Paso:** Instalar Rust y ejecutar `cargo check`

---

Generated: 16 de diciembre de 2026  
Version: 1.0  
Status: READY_FOR_EXECUTION
