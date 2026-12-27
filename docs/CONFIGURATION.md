# eBPF Blockchain Configuration Guide

**Version:** 1.0  
**Last Updated:** 2026-12-27  
**Status:** Complete

---

## 📋 Table of Contents

- [Overview](#overview)
- [Environment Configuration](#environment-configuration)
- [Configuration Categories](#configuration-categories)
- [Parameter Reference](#parameter-reference)
- [Configuration Files](#configuration-files)
- [Deployment Examples](#deployment-examples)
- [Best Practices](#best-practices)
- [Troubleshooting](#troubleshooting)

---

## Overview

The eBPF Blockchain node supports comprehensive configuration through:

1. **Environment Variables** (`.env` file) - Runtime configuration
2. **CLI Arguments** - Command-line overrides
3. **Central Constants** (`src/config/constants.rs`) - Compile-time defaults

This guide documents all configuration options and their intended use cases.

---

## Environment Configuration

### Getting Started

1. Copy the example file:
   ```bash
   cp .env.example .env
   ```

2. Customize the values for your deployment:
   ```bash
   # Edit your local configuration
   nano .env
   ```

3. Start the node (environment variables are automatically loaded):
   ```bash
   cargo run --release
   ```

### Configuration Priority

Configuration values are resolved in the following order (highest to lowest priority):

1. **CLI Arguments** (`cargo run -- --interface=eth1`)
2. **Environment Variables** (`.env` file or shell `export`)
3. **Default Constants** (`src/config/constants.rs`)

---

## Configuration Categories

### 1. Network Configuration

Controls network interfaces, ports, and P2P communication parameters.

| Parameter | Default | Type | Description |
|-----------|---------|------|-------------|
| `INTERFACE` | `eth0` | string | Network interface to bind |
| `NETWORK_P2P_PORT` | `50000` | uint16 | P2P port for libp2p |
| `METRICS_PORT` | `9090` | uint16 | Prometheus metrics port |
| `RPC_PORT` | `8080` | uint16 | REST API port |
| `WS_PORT` | `9092` | uint16 | WebSocket port |

**Example:**
```bash
INTERFACE=ens33
NETWORK_P2P_PORT=50000
METRICS_PORT=9090
RPC_PORT=8080
WS_PORT=9092
```

### 2. Security Parameters

Controls security-sensitive settings including replay protection and Sybil resistance.

| Parameter | Default | Valid Range | Description |
|-----------|---------|-------------|-------------|
| `NONCE_MAX_AGE_SECS` | `300` | 60-3600 | Nonce expiration (seconds) |
| `SYBIL_MAX_CONNECTIONS_PER_IP` | `3` | 1-10 | Max connections per IP |
| `KEY_ROTATION_INTERVAL` | `1000` | 500-5000 | Key rotation (operations) |
| `MIN_SECURITY_BITS` | `80` | 80-256 | Minimum security level |
| `NOISE_SAFETY_MARGIN` | `0.2` | 0.0-1.0 | Noise budget margin |
| `TIMING_PROTECTION` | `Standard` | Standard/High/Maximum | Timing attack protection |

**Security Notes:**
- Lower `NONCE_MAX_AGE_SECS` = faster replay protection but more frequent nonce checks
- Higher `SYBIL_MAX_CONNECTIONS_PER_IP` = more resilience but higher attack surface
- Development environments should use lower security for debugging

### 3. Network Behavior

Controls P2P networking behavior including Kademlia DHT and connection management.

| Parameter | Default | Type | Description |
|-----------|---------|------|-------------|
| `KADEMLIA_PUBLICATION_INTERVAL_SECS` | `60` | uint64 | Kademlia publication interval |
| `KADEMLIA_PROVIDER_PUBLICATION_INTERVAL_SECS` | `3600` | uint64 | Provider publication interval |
| `CONNECTION_RETRIES` | `10` | uint32 | Connection retry count |
| `CONNECTION_RETRY_INTERVAL_SECS` | `30` | uint64 | Retry interval (seconds) |
| `IDLE_CONNECTION_TIMEOUT_SECS` | `120` | uint64 | Idle timeout (seconds) |
| `GOSSIPSUB_HEARTBEAT_SECS` | `1` | uint64 | Gossipsub heartbeat |

**Performance Impact:**
- Shorter intervals = faster convergence but more network traffic
- Longer timeouts = more resilient but slower peer discovery

### 4. Consensus Parameters

Controls Proof of Stake consensus behavior.

| Parameter | Default | Type | Description |
|-----------|---------|------|-------------|
| `CONSENSUS_ROUND_TIMEOUT_SECS` | `30` | uint64 | Consensus round timeout |
| `CHECKPOINT_INTERVAL` | `100` | uint64 | Blocks between checkpoints |

**Consensus Notes:**
- Lower timeouts = faster consensus but higher risk of timeout failures
- Higher checkpoint intervals = less storage but longer recovery time

### 5. Database Configuration

Controls RocksDB storage and backup behavior.

| Parameter | Default | Type | Description |
|-----------|---------|------|-------------|
| `ROCKSDB_DATA_DIR` | `/var/lib/ebpf-blockchain/data` | path | Database directory |
| `BACKUP_DIR` | `/var/lib/ebpf-blockchain/backup` | path | Backup directory |
| `BACKUP_INTERVAL_HOURS` | `24` | uint64 | Backup interval |

**Storage Requirements:**
- Minimum: 20 GB for development
- Recommended: 50+ GB SSD for production
- Backups require additional 2x storage

### 6. Logging & Tracing

Controls log output and diagnostic information.

| Parameter | Default | Valid Values | Description |
|-----------|---------|--------------|-------------|
| `RUST_LOG` | `info` | trace/debug/info/warn/error | Log level |
| `LOG_FORMAT` | `pretty` | json/pretty/compact | Output format |

**Log Level Guidelines:**
- `trace`: Detailed debugging (development only)
- `debug`: Debug information (development)
- `info`: Normal operation (production)
- `warn`: Warnings only (production)
- `error`: Errors only (production monitoring)

### 7. eBPF Configuration

Controls eBPF program loading and behavior.

| Parameter | Default | Type | Description |
|-----------|---------|------|-------------|
| `EBPF_IFACE` | *(matches INTERFACE)* | string | eBPF interface |
| `XDP_MODE` | `generic` | native/generic/driver | XDP attachment mode |
| `EBPF_MEMLOCK_KB` | `0` | uint64 | Memory lock limit (0=unlimited) |

**XDP Mode Recommendations:**
- `generic`: Works on all kernels (recommended)
- `native`: Better performance, requires kernel support
- `driver`: Best performance, requires NIC driver support

### 8. Monitoring Configuration

Controls metrics collection and export.

| Parameter | Default | Type | Description |
|-----------|---------|------|-------------|
| `PROMETHEUS_ENABLED` | `true` | bool | Enable Prometheus |
| `PROMETHEUS_SCRAPE_INTERVAL` | `15` | uint64 | Scrape interval (seconds) |
| `SYSTEM_METRICS_ENABLED` | `true` | bool | System metrics |
| `EBPF_METRICS_ENABLED` | `true` | bool | eBPF metrics |

---

## Parameter Reference

### Complete Parameter List

#### Network Parameters
```bash
INTERFACE=eth0
NETWORK_P2P_PORT=50000
METRICS_PORT=9090
RPC_PORT=8080
WS_PORT=9092
METRICS_FALLBACK_PORTS=9091,9092,8080,3000
RPC_FALLBACK_PORTS=9092,8080,3000,8081
```

#### Security Parameters
```bash
NONCE_MAX_AGE_SECS=300
SYBIL_MAX_CONNECTIONS_PER_IP=3
KEY_ROTATION_INTERVAL=1000
MIN_SECURITY_BITS=80
NOISE_SAFETY_MARGIN=0.2
TIMING_PROTECTION=Standard
```

#### Network Behavior Parameters
```bash
KADEMLIA_PUBLICATION_INTERVAL_SECS=60
KADEMLIA_PROVIDER_PUBLICATION_INTERVAL_SECS=3600
CONNECTION_RETRIES=10
CONNECTION_RETRY_INTERVAL_SECS=30
IDLE_CONNECTION_TIMEOUT_SECS=120
GOSSIPSUB_HEARTBEAT_SECS=1
```

#### Consensus Parameters
```bash
CONSENSUS_ROUND_TIMEOUT_SECS=30
CHECKPOINT_INTERVAL=100
DEV_MODE=false
```

#### Database Parameters
```bash
ROCKSDB_DATA_DIR=/var/lib/ebpf-blockchain/data
BACKUP_DIR=/var/lib/ebpf-blockchain/backup
BACKUP_INTERVAL_HOURS=24
```

#### Identity & Authentication
```bash
IDENTITY_KEY_PATH=/var/lib/ebpf-blockchain/identity.key
BOOTSTRAP_PEERS=
```

#### Logging Parameters
```bash
RUST_LOG=info
LOG_FORMAT=pretty
```

#### eBPF Parameters
```bash
EBPF_IFACE=eth0
XDP_MODE=generic
EBPF_MEMLOCK_KB=0
```

#### Monitoring Parameters
```bash
PROMETHEUS_ENABLED=true
PROMETHEUS_SCRAPE_INTERVAL=15
SYSTEM_METRICS_ENABLED=true
EBPF_METRICS_ENABLED=true
```

---

## Configuration Files

### Central Constants (`src/config/constants.rs`)

All default values are defined in the Rust source code:

```rust
// Security
pub const NONCE_MAX_AGE_SECS: u64 = 300;
pub const SYBIL_MAX_CONNECTIONS_PER_IP: u32 = 3;
pub const KEY_ROTATION_INTERVAL: u64 = 1000;

// Network
pub const KADEMLIA_PUBLICATION_INTERVAL_SECS: u64 = 60;
pub const IDLE_CONNECTION_TIMEOUT_SECS: u64 = 120;

// Ports
pub const DEFAULT_METRICS_PORT: u16 = 9090;
pub const DEFAULT_RPC_PORT: u16 = 8080;
```

These defaults are used unless overridden by environment variables or CLI arguments.

### Environment File (`.env`)

Located in the project root. Contains runtime configuration:

```bash
# Example .env file
INTERFACE=eth0
NETWORK_P2P_PORT=50000
RUST_LOG=info
```

### CLI Arguments

Override environment variables:

```bash
cargo run --release -- --interface=ens33 --rpc-port=9090
```

---

## Deployment Examples

### Production Deployment

```bash
# Production configuration
INTERFACE=ens33
NETWORK_P2P_PORT=50000
METRICS_PORT=9090
RPC_PORT=8080
WS_PORT=9092

# Security hardened
NONCE_MAX_AGE_SECS=300
SYBIL_MAX_CONNECTIONS_PER_IP=5
DEV_MODE=false

# Logging
RUST_LOG=info
LOG_FORMAT=pretty
```

### Development/Test Deployment

```bash
# Development configuration
INTERFACE=docker0
NETWORK_P2P_PORT=50001
METRICS_PORT=9091
RPC_PORT=8081
WS_PORT=9093

# Relaxed security for debugging
NONCE_MAX_AGE_SECS=60
SYBIL_MAX_CONNECTIONS_PER_IP=10
DEV_MODE=true

# Verbose logging
RUST_LOG=debug
LOG_FORMAT=pretty
```

### Kubernetes Deployment

```yaml
env:
  - name: INTERFACE
    value: "eth0"
  - name: NETWORK_P2P_PORT
    value: "50000"
  - name: NONCE_MAX_AGE_SECS
    value: "300"
  - name: SYBIL_MAX_CONNECTIONS_PER_IP
    value: "5"
  - name: DEV_MODE
    value: "false"
  - name: RUST_LOG
    value: "info"
```

---

## Best Practices

### Security Best Practices

1. **Use appropriate NONCE_MAX_AGE_SECS:**
   - Production: 300-600 seconds (5-10 min)
   - Development: 60-120 seconds (1-2 min)

2. **Limit SYBIL_MAX_CONNECTIONS_PER_IP:**
   - Production: 3-5 connections
   - Testnet: 10-20 connections
   - Local test: Unlimited (10+)

3. **Enable Key Rotation:**
   - Set `KEY_ROTATION_INTERVAL` to 1000-5000 operations
   - Monitor rotation events in logs

### Performance Best Practices

1. **Optimize Network Intervals:**
   - Shorter Kademlia intervals for faster convergence
   - Longer intervals for reduced network traffic

2. **Configure XDP Mode:**
   - Use `native` mode for best performance (if supported)
   - Fall back to `generic` for compatibility

3. **Tune Timeout Values:**
   - Increase `IDLE_CONNECTION_TIMEOUT_SECS` for stable networks
   - Decrease for resource-constrained environments

### Monitoring Best Practices

1. **Enable All Metrics:**
   ```bash
   PROMETHEUS_ENABLED=true
   SYSTEM_METRICS_ENABLED=true
   EBPF_METRICS_ENABLED=true
   ```

2. **Configure Appropriate Scrape Intervals:**
   - Production: 15-30 seconds
   - Development: 5-10 seconds

3. **Use Structured Logging:**
   ```bash
   LOG_FORMAT=json
   RUST_LOG=info
   ```

---

## Troubleshooting

### Common Configuration Issues

#### "Failed to bind to port"
**Cause:** Port already in use  
**Solution:** Change port or stop conflicting service:
```bash
# Check port usage
netstat -tlnp | grep 50000
# Change port in .env
NETWORK_P2P_PORT=50001
```

#### "XDP attach failed"
**Cause:** Insufficient privileges or wrong interface  
**Solution:** Run as root or add capabilities:
```bash
# Add BPF capability
sudo setcap cap_sys_admin+ep /path/to/binary
# Or run with sudo
sudo cargo run --release
```

#### "Connection refused by peer"
**Cause:** Firewall blocking P2P port  
**Solution:** Open firewall ports:
```bash
sudo ufw allow 50000/tcp
sudo ufw allow 50000/udp
```

#### "RocksDB initialization failed"
**Cause:** Permission issue on data directory  
**Solution:** Fix permissions:
```bash
sudo chown -R $USER:$USER /var/lib/ebpf-blockchain
sudo chmod -R 755 /var/lib/ebpf-blockchain
```

### Debug Mode

Enable debug mode for detailed diagnostics:

```bash
# Set environment
export RUST_LOG=debug
export DEV_MODE=true

# Run node
cargo run --release
```

### Verifying Configuration

Check effective configuration:

```bash
# Log shows loaded configuration
cargo run --release 2>&1 | grep -i "config"

# Verify constants
cargo expand --lib 2>/dev/null | grep "NONCE_MAX_AGE_SECS"
```

---

## Appendix

### Default Values Reference

For a complete list of all default values, see:
- `src/config/constants.rs` - Rust source constants
- `.env.example` - Example environment file

### Version Compatibility

This configuration file is compatible with:
- Rust: 1.70+ (nightly for eBPF)
- Linux: 5.10+ (with BTF support)
- eBPF: Aya 0.13+

### Changelog

- **v1.0 (2026-12-27):** Initial release with complete parameter reference
- Added all configuration categories
- Added deployment examples
- Added troubleshooting guide

---

**For issues or questions, please consult the main README.md or open an issue on GitHub.**
