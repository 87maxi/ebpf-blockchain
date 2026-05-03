# Simulation Tool

Herramienta de simulación de tráfico blockchain realista con capacidades de ataque.

---

## Arquitectura del Simulador

```
┌─────────────────────────────────────────────────────────────────────┐
│                  EBPF SIMULATION TOOL                                │
│                                                                      │
│  ┌──────────────────────────────────────────────────────────────┐   │
│  │                  CLI Interface                               │   │
│  │                                                              │   │
│  │  ebpf-simulation --nodes 5 --duration 300 \                  │   │
│  │    --load-pattern realistic --malicious-rate 0.3             │   │
│  │    --rpc-port 8080 --ws-port 9092                            │   │
│  └──────────────────────────┬───────────────────────────────────┘   │   │
│                             │                                        │
│  ┌──────────────────────────▼───────────────────────────────────┐   │   │
│  │              Traffic Generator Engine                        │   │
│  │                                                              │   │
│  │  ┌─────────────────┐    ┌─────────────────┐                 │   │
│  │  │ Load Pattern    │    │ Malicious Rate  │                 │   │
│  │  │                 │    │ Controller      │                 │   │
│  │  │ realistic:      │    │                 │                 │   │
│  │  │  · Low (0-15s)  │    │ malicious-rate: │                 │   │
│  │  │  · Medium(15-30)│    │  0.0 = clean    │                 │   │
│  │  │  · High (30-45) │    │  0.3 = 30% mal  │                 │   │
│  │  │  · Peak  (45-60)│    │  1.0 = all mal  │                 │   │
│  │  │                 │    │                 │                 │   │
│  │  │ constant: all   │    │ Determines      │                 │   │
│  │  │   phases same   │    │ how many txs   │                 │   │
│  │  │                 │    │ are malicious  │                 │   │
│  │  │ attack: max     │    │                │                 │   │
│  │  │   malicious     │    │                │                 │   │
│  │  └─────────────────┘    └─────────────────┘                 │   │
│  └──────────────────────────┬───────────────────────────────────┘   │   │
│                             │                                        │
│  ┌──────────────────────────▼───────────────────────────────────┐   │   │
│  │              Transaction Factory                             │   │
│  │                                                              │   │
│  │  ┌──────────────────── NORMAL ─────────────────────┐        │   │
│  │  │ · Transfer          · ContractCall              │        │   │
│  │  │ · Stake             · Governance                │        │   │
│  │  └────────────────────────────────────────────────┘        │   │
│  │                                                              │   │
│  │  ┌──────────────────── MALICIOUS ──────────────────┐        │   │
│  │  │ · ReplayAttack      · DoubleSpend               │        │   │
│  │  │ · SybilTx           · DDoSTx                    │        │   │
│  │  └────────────────────────────────────────────────┘        │   │
│  │                                                              │   │
│  │  Each transaction:                                           │   │
│  │  ├── Deterministic RNG (seeded for reproducibility)          │   │
│  │  ├── Per-sender nonce tracking (incremental)                 │   │
│  │  ├── Jittered intervals (avoid perfect timing)               │   │
│  │  └── JSON payload → POST /api/v1/transactions               │   │
│  └──────────────────────────┬───────────────────────────────────┘   │   │
│                             │                                        │
│  ┌──────────────────────────▼───────────────────────────────────┐   │   │
│  │              WebSocket Monitor                               │   │
│  │                                                              │   │
│  │  ┌────────────────────────────────────────────────────┐      │   │
│  │  │ Events received from node WebSocket (/ws):         │      │   │
│  │  │ · block_proposed     → log block height           │      │   │
│  │  │ · block_validated    → confirm finality           │      │   │
│  │  │ · transaction        → track tx throughput        │      │   │
│  │  │ · peer_connected     → monitor network growth     │      │   │
│  │  │ · security_alert     → detect attack impact       │      │   │
│  │  │ · slashing_event     → verify slashing works      │      │   │
│  │  └────────────────────────────────────────────────────┘      │   │
│  └──────────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────────┘
```

---

## Configuración CLI

### Opciones

```
ebpf-simulation [OPTIONS]

Required:
  --nodes <COUNT>           Number of simulated nodes (default: 3)

Optional:
  --duration <SECONDS>      Simulation duration (default: 60)
  --load-pattern <TYPE>     Load pattern: realistic | constant | attack
                            (default: realistic)
  --malicious-rate <F>      Malicious transaction ratio: 0.0-1.0
                            (default: 0.0)
  --rpc-port <PORT>         Node RPC port (default: 8080)
  --ws-port <PORT>          WebSocket port (default: 9092)
  --help                    Show help
```

### Ejemplos

```bash
# Simulación básica (3 nodos, 60s, sin ataques)
ebpf-simulation --nodes 3 --duration 60

# Simulación con carga realista
ebpf-simulation --nodes 5 --duration 300 --load-pattern realistic

# Simulación con 30% de tráfico malicioso
ebpf-simulation --nodes 5 --duration 300 --load-pattern realistic \
  --malicious-rate 0.3

# Simulación de ataque puro
ebpf-simulation --nodes 3 --duration 120 --load-pattern attack \
  --malicious-rate 1.0

# Conectar a nodo específico
ebpf-simulation --nodes 3 --duration 60 \
  --rpc-port 8080 --ws-port 9092
```

---

## Patrones de Carga

### Realistic (Por defecto)

Ciclo de 60 segundos con fases variables:

```
┌────────────────────────────────────────────────────────────────┐
│  Transactions per second                                       │
│                                                                │
│  10 ┤                    ┌──────┐                            │
│     │                    │PEAK  │                            │
│   8 ┤              ┌─────┤      ├─────┐                      │
│     │         ┌────┤     │      │     │                      │
│   6 ┤    ┌────┤    │     │      │     │    ┌────┐            │
│     │    │HIGH│    │     │      │     │    │LOW │            │
│   4 ┤    │    │MEDIUM│   │      │     │    │    │            │
│     │ LOW  │    │    │     │      │     │    │    │            │
│   2 ┤──────┤    │    │     │      │     │    │    │            │
│     │      │    │    │     │      │     │    │    │            │
│   0 ┼──────┼────┼────┼─────┼──────┼─────┼────┼────┼── time (s)  │
│     0     15   30    45    60     75    90   105  120            │
│                                                                │
│  Fase Low:      0-15s    (2 tx/s)    — Horario nocturno        │
│  Fase Medium:  15-30s   (4 tx/s)    — Horario laboral temprano │
│  Fase High:    30-45s   (8 tx/s)    — Horario laboral pico     │
│  Fase Peak:    45-60s   (10 tx/s)   — Eventos especiales       │
└────────────────────────────────────────────────────────────────┘
```

### Constant

```
Carga uniforme durante toda la simulación:
  5 tx/s (configurable) durante toda la duración
```

### Attack

```
Máximo de transacciones maliciosas:
  80% ReplayAttack
  10% SybilTx
  10% DDoSTx
```

---

## Tipos de Transacciones

### Normales

| Tipo | Descripción | Payload |
|---|---|---|
| **Transfer** | Transferencia de valor entre cuentas | `{ to: addr, amount: u64 }` |
| **ContractCall** | Llamada a contrato inteligente | `{ contract: addr, data: bytes }` |
| **Stake** | Apuesta de validador | `{ validator: addr, amount: u64 }` |
| **Governance** | Voto de gobernanza | `{ proposal: id, vote: bool }` |

### Maliciosas

| Tipo | Descripción | Impacto |
|---|---|---|
| **ReplayAttack** | Reenvío de transacción ya procesada | Provoca rechazo por Replay Protection |
| **DoubleSpend** | Mismo nonce, diferente destino | Provoca slashing si es validador |
| **SybilTx** | Misma IP, múltiples identidades | Provoca bloqueo por Sybil Protection |
| **DDoSTx** | Flujo masivo de transacciones | Satura mempool, activa alertas |

---

## Flujo de Ejecución

```
1. Parse CLI args
        │
        ▼
2. Initialize RNG with deterministic seed
        │
        ▼
3. Connect to node WebSocket (/ws)
        │
        ▼
4. Start transaction generation loop
        │
        ├─ Calculate load based on phase
        ├─ Determine if malicious (based on rate)
        ├─ Select transaction type
        ├─ Generate payload (deterministic)
        ├─ Track nonce per sender (incremental)
        ├─ Add jitter to interval
        ├─ POST to /api/v1/transactions
        └─ Log result
        │
        ▼
5. Monitor WebSocket events
        │
        ├─ block_proposed → Log height
        ├─ transaction → Track throughput
        ├─ security_alert → Log alert type
        └─ slashing_event → Verify slashing
        │
        ▼
6. On completion:
        │
        ├─ Print summary statistics
        ├─ Transaction counts by type
        ├─ Accepted vs rejected rates
        ├─ Security alerts triggered
        └─ Slashing events detected
```

---

## Ejemplo de Output

```
=== eBPF Simulation Tool v0.2.0 ===
Nodes: 3 | Duration: 120s | Pattern: realistic | Malicious: 30%

[00:00] Connected to WebSocket
[00:01] Starting transaction generation...

[00:05] Phase: LOW (2 tx/s) | Total: 10 | Accepted: 10 | Rejected: 0
[00:15] Phase: MEDIUM (4 tx/s) | Total: 50 | Accepted: 48 | Rejected: 2
[00:15] ⚠ security_alert: tx_replay_rejected_total > 0
[00:30] Phase: HIGH (8 tx/s) | Total: 180 | Accepted: 165 | Rejected: 15
[00:30] ⚠ security_alert: security_sybil_blocked_total > 5
[00:45] Phase: PEAK (10 tx/s) | Total: 350 | Accepted: 310 | Rejected: 40
[00:45] ⚠ slashing_event: DOUBLE_VOTE detected
[01:00] Phase: LOW (2 tx/s) | Total: 370 | Accepted: 325 | Rejected: 45

=== Simulation Complete ===
Total transactions: 420
  Normal: 294 (70%)
    Transfer: 147
    ContractCall: 73
    Stake: 44
    Governance: 30
  Malicious: 126 (30%)
    ReplayAttack: 101
    SybilTx: 13
    DoubleSpend: 7
    DDoSTx: 5

Accepted: 325 (77.4%)
Rejected: 95 (22.6%)
  Replay rejected: 60
  Sybil blocked: 20
  Other: 15

Security alerts triggered: 3
Slashing events: 1
```

---

## Integración con el Sistema

```
┌─────────────────────────────────────────────────────────────┐
│                  Simulation Impact                          │
│                                                             │
│  Normal Traffic:                                            │
│  ebpf-simulation ──POST /api/v1/transactions──► ebpf-node   │
│                    ◄── 201 Created / 400 Error              │
│  ebpf-simulation ──WS /ws──► ebpf-node                     │
│                    ◄── block_proposed, transaction events   │
│                                                             │
│  Malicious Traffic:                                         │
│  ebpf-simulation ──POST /api/v1/transactions──► ebpf-node   │
│  (ReplayAttack)              ◄── 400 invalid_nonce          │
│  (SybilTx)                   ◄── Security alert triggered   │
│  (DDoS)                      ◄── Memory pressure            │
│                                                             │
│  Monitoring:                                                │
│  ebpf-node ──Prometheus metrics──► Prometheus               │
│  ebpf-node ──Structured logs──► Promtail ──► Loki           │
│  Grafana ──queries──► Prometheus + Loki                     │
│                                                             │
│  Result:                                                  │
│  · Dashboards show load increase                          │
│  · Alerts fire when thresholds exceeded                   │
│  · Security modules activate (replay, sybil)              │
│  · Slashing triggers on double-vote                       │
└─────────────────────────────────────────────────────────────┘
```

---

## Referencias

- [ebpf-simulation source](https://github.com/87maxi/ebpf-blockchain/blob/main/tools/ebpf-simulation/src/main.rs)
- [ebpf-simulation Cargo.toml](https://github.com/87maxi/ebpf-blockchain/blob/main/tools/ebpf-simulation/Cargo.toml)
- [Issue #3: Simulation Bug Report](https://github.com/87maxi/ebpf-blockchain/issues/3)
- [block-generator](https://github.com/87maxi/ebpf-blockchain/blob/main/tools/block-generator/block_generator.py)
