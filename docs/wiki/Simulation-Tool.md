# Simulation Tool

Herramienta de simulación de tráfico blockchain realista con capacidades de ataque.

---

## Arquitectura del Simulador

```mermaid
graph TB
    subgraph SimTool["EBPF SIMULATION TOOL"]
        direction TB

        subgraph CLI["CLI Interface"]
            C1["ebpf-simulation --nodes 5 --duration 300"]
            C2["--load-pattern realistic --malicious-rate 0.3"]
            C3["--rpc-port 8080 --ws-port 9092"]
        end

        subgraph TrafficGen["Traffic Generator Engine"]
            direction LR
            subgraph LoadPattern["Load Pattern"]
                LP1["realistic:<br/>Low(0-15s), Medium(15-30), High(30-45), Peak(45-60)"]
                LP2["constant: all phases same"]
                LP3["attack: max malicious"]
            end

            subgraph MalRate["Malicious Rate Controller"]
                MR1["malicious-rate: 0.0 = clean, 0.3 = 30% mal, 1.0 = all mal"]
                MR2["Determines how many txs are malicious"]
            end
        end

        subgraph TxFactory["Transaction Factory"]
            direction TB
            subgraph Normal["NORMAL"]
                N1["Transfer"]
                N2["ContractCall"]
                N3["Stake"]
                N4["Governance"]
            end

            subgraph Malicious["MALICIOUS"]
                M1["ReplayAttack"]
                M2["DoubleSpend"]
                M3["SybilTx"]
                M4["DDoSTx"]
            end

            TF1["Deterministic RNG (seeded)"]
            TF2["Per-sender nonce tracking"]
            TF3["Jittered intervals"]
            TF4["JSON payload → POST /api/v1/transactions"]
        end

        subgraph WsMonitor["WebSocket Monitor"]
            W1["block_proposed → log block height"]
            W2["block_validated → confirm finality"]
            W3["transaction → track tx throughput"]
            W4["peer_connected → monitor network growth"]
            W5["security_alert → detect attack impact"]
            W6["slashing_event → verify slashing works"]
        end
    end

    CLI --> TrafficGen
    TrafficGen --> TxFactory
    TxFactory --> WsMonitor
    style CLI fill:#333,color:#fff
    style TrafficGen fill:#2196f3,color:#fff
    style WsMonitor fill:#4caf50,color:#fff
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

```mermaid
xychart-beta
    title "Transactions per second (Realistic Load Pattern)"
    x-axis [0s, 15s, 30s, 45s, 60s, 75s, 90s, 105s, 120s]
    y-axis "tx/s" 0 --> 12
    bar [2, 2, 4, 4, 8, 8, 10, 10, 8, 6, 4, 2, 2, 4, 6, 8, 10, 10, 8, 6, 4, 2]

    title "Fases del Patrón"
    x-axis ["0-15s", "15-30s", "30-45s", "45-60s"]
    y-axis "tx/s" 0 --> 12
    bar [2, 4, 8, 10]

    title "Descripción de Fases"
    x-axis [Low, Medium, High, Peak]
    y-axis "Load" 0 --> 10
    bar [2, 4, 8, 10]
```

**O alternativa (flowchart):**

```mermaid
graph LR
    subgraph Low["Fase LOW 0-15s<br/>2 tx/s — Horario nocturno"]
        L1["Bajo tráfico"]
    end

    subgraph Medium["Fase MEDIUM 15-30s<br/>4 tx/s — Horario laboral temprano"]
        M1["Tráfico moderado"]
    end

    subgraph High["Fase HIGH 30-45s<br/>8 tx/s — Horario laboral pico"]
        H1["Alto tráfico"]
    end

    subgraph Peak["Fase PEAK 45-60s<br/>10 tx/s — Eventos especiales"]
        P1["Máximo tráfico"]
    end

    Low --> Medium --> High --> Peak
    Peak --> Low

    style Low fill:#e8f5e9,color:#000
    style Medium fill:#fff3e0,color:#000
    style High fill:#ffebee,color:#000
    style Peak fill:#f44336,color:#fff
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

```mermaid
flowchart TB
    Start["1. Parse CLI args"] --> RNG["2. Initialize RNG with deterministic seed"]
    RNG --> WS["3. Connect to node WebSocket (/ws)"]
    WS --> GenLoop["4. Start transaction generation loop"]

    subgraph GenSteps["Transaction Generation Steps"]
        direction TB
        G1["Calculate load based on phase"]
        G2["Determine if malicious (based on rate)"]
        G3["Select transaction type"]
        G4["Generate payload (deterministic)"]
        G5["Track nonce per sender (incremental)"]
        G6["Add jitter to interval"]
        G7["POST to /api/v1/transactions"]
        G8["Log result"]
    end

    GenLoop --> GenSteps
    GenSteps --> WsMonitor["5. Monitor WebSocket events"]

    subgraph WsEvents["WebSocket Events"]
        direction TB
        W1["block_proposed → Log height"]
        W2["transaction → Track throughput"]
        W3["security_alert → Log alert type"]
        W4["slashing_event → Verify slashing"]
    end

    WsMonitor --> WsEvents
    WsEvents --> Complete["6. On completion"]

    subgraph Summary["Summary Output"]
        direction TB
        S1["Print summary statistics"]
        S2["Transaction counts by type"]
        S3["Accepted vs rejected rates"]
        S4["Security alerts triggered"]
        S5["Slashing events detected"]
    end

    Complete --> Summary

    style Start fill:#2196f3,color:#fff
    style Complete fill:#ff9800,color:#000
    style Summary fill:#4caf50,color:#fff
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

```mermaid
flowchart TB
    subgraph Simulation["ebpf-simulation"]
        direction TB
        ST1["Normal Traffic: POST /api/v1/transactions"]
        ST2["WebSocket /ws → block_proposed, transaction events"]
        ST3["Malicious: ReplayAttack → 400 invalid_nonce"]
        ST4["Malicious: SybilTx → Security alert"]
        ST5["Malicious: DDoS → Memory pressure"]
    end

    subgraph Node["ebpf-node"]
        direction TB
        N1["Accept/Reject transactions"]
        N2["Security modules (replay, sybil)"]
        N3["Slashing on double-vote"]
    end

    subgraph Monitoring["Monitoring Stack"]
        direction TB
        M1["Prometheus metrics"]
        M2["Promtail → Loki (logs)"]
        M3["Grafana queries → Prometheus + Loki"]
    end

    subgraph Results["Result"]
        direction TB
        R1["Dashboards show load increase"]
        R2["Alerts fire when thresholds exceeded"]
        R3["Security modules activate"]
        R4["Slashing triggers on double-vote"]
    end

    Simulation --> Node
    Node --> Monitoring
    Monitoring --> Results

    style Simulation fill:#2196f3,color:#fff
    style Node fill:#ff9800,color:#000
    style Monitoring fill:#4caf50,color:#fff
    style Results fill:#9c27b0,color:#fff
```

---

## Referencias

- [ebpf-simulation source](https://github.com/87maxi/ebpf-blockchain/blob/main/tools/ebpf-simulation/src/main.rs)
- [ebpf-simulation Cargo.toml](https://github.com/87maxi/ebpf-blockchain/blob/main/tools/ebpf-simulation/Cargo.toml)
- [Issue #3: Simulation Bug Report](https://github.com/87maxi/ebpf-blockchain/issues/3)
- [block-generator](https://github.com/87maxi/ebpf-blockchain/blob/main/tools/block-generator/block_generator.py)
