# EBPF Kernel Module

Programas eBPF que operan en el kernel del sistema: filtrado XDP a nivel driver, monitoreo de latencia con KProbes y buffers de eventos. Implementado con Aya 0.13.1.

---

## Arquitectura del Módulo

```mermaid
graph TB
    subgraph UserSpace["USER SPACE (ebpf-node/src/ebpf/)"]
        direction TB
        Loader["loader.rs<br/>load_binary(), load(ebpf)"]
        Programs["programs.rs<br/>attach_all(), list_programs(), detach_all(), reload_program()"]
        HotReload["hot_reload.rs<br/>new(iface), init(), watch(), on_file_change"]

        HotReload -.->|"rebuild+reattach"| Programs
    end

    Aya["Aya Ebpf instance"]
    Loader --> Aya
    Aya -->|"bpf() syscall"| KernelSpace
    Programs --> Aya

    subgraph KernelSpace["KERNEL SPACE (no_std · eBPF VM)"]
        direction TB
        subgraph XDP["XDP Program: ebpf_node"]
            direction LR
            XDP1["1. Parse Ethernet header"]
            XDP2["2. Parse IPv4 header"]
            XDP3["3. Lookup src_ip in BLACKLIST (LPM Trie)<br/>Found → XDP_DROP"]
            XDP4["4. Lookup src_ip in WHITELIST (LPM Trie)<br/>Found → continue"]
            XDP5["5. return XDP_PASS"]
            XDP1 --> XDP2 --> XDP3
            XDP3 -->|"YES"| Drop1["XDP_DROP"]
            XDP3 -->|"NO"| XDP4
            XDP4 -->|"Found"| XDP5
            XDP4 -->|"NO"| Drop2["XDP_DROP"]
        end

        subgraph KProbes["KProbes"]
            direction LR
            K1["kprobe: netif_receive_skb<br/>1. key = skb as u64<br/>2. start_ns = bpf_ktime_get_ns()<br/>3. START_TIMES.insert(key, start_ns)"]
            NetProc["TCP/IP stack processes packet"]
            K2["kprobe: napi_consume_skb<br/>1. key = skb as u64<br/>2. start_ns = START_TIMES.lookup(key)<br/>3. latency = end_ns - start_ns<br/>4. LATENCY_STATS.increment(bucket)<br/>5. START_TIMES.delete(key)"]
            K1 --> NetProc --> K2
        end

        subgraph Maps["Kernel Maps (shared kernel↔user)"]
            direction LR
            WL["NODES_WHITELIST<br/>BPF_MAP_TYPE_LPM_TRIE<br/>Key: LpmPrefix&lt;Ipv4&gt; Val: u32"]
            BL["NODES_BLACKLIST<br/>BPF_MAP_TYPE_LPM_TRIE<br/>Key: LpmPrefix&lt;Ipv4&gt; Val: u32"]
            LAT["LATENCY_STATS<br/>BPF_MAP_TYPE_PERF_EVENT_ARRAY<br/>Val: hist_data"]
            ST["START_TIMES<br/>BPF_MAP_TYPE_HASH<br/>Key: u64 (skb ptr) Val: u64 (nsecs)"]
        end
    end
```

---

## 1. Programa XDP (xdp.rs)

**Archivo**: `ebpf-node/ebpf-node-ebpf/src/programs/xdp.rs`
**Estado**: ✅ ~95% implementado
**Attach**: IFINDEX dinámico (desde CLI --iface)
**Retorno**: `XDP_PASS`, `XDP_DROP`, `XDP_ABORT`

### Lógica de Filtrado

```mermaid
flowchart TD
    A["Paquete Ethernet entra NIC driver"] --> B["Parse Ethernet Header<br/>src_mac · dst_mac · eth_type"]
    B --> C["Verificar eth_type == 0x0800 IPv4"]
    C -->|NO| D["XDP_PASS"]
    C -->|YES| E["Parse IPv4 Header<br/>src_ip · dst_ip · protocol"]
    E --> F["NODES_BLACKLIST lookup<br/>LPM Trie match src_ip prefix"]
    F --> G{"Encontrado en BLACKLIST"}
    G -->|YES| H["XDP_DROP<br/>Descartar en driver NIC"]
    G -->|NO| I["NODES_WHITELIST lookup<br/>LPM Trie match src_ip prefix"]
    I --> J{"Encontrado en WHITELIST"}
    J -->|YES| K["XDP_PASS<br/>Continuar al stack de red"]
    J -->|NO| L["XDP_DROP<br/>Descartar en driver NIC"]
```

### Decisiones de Retorno

| Condición | Mapa | Retorno | Acción |
|---|---|---|---|
| IP en NODES_BLACKLIST | BLACKLIST (LPM) | `XDP_DROP` | Descartar en driver NIC |
| IP NO en NODES_WHITELIST | WHITELIST (LPM) | `XDP_DROP` | Descartar en driver NIC |
| IP en WHITELIST y NO en BLACKLIST | — | `XDP_PASS` | Continuar al stack de red |
| Parse error | — | `XDP_ABORT` | Abort (kernel error) |

### Métricas XDP

| Métrica | Tipo | Descripción |
|---|---|---|
| `ebpf_node_xdp_packets_processed_total` | IntGauge | Total paquetes procesados |
| `ebpf_node_xdp_packets_dropped_total` | IntGauge | Total paquetes descartados |
| `ebpf_node_xdp_blacklist_size` | IntGauge | Tamaño blacklist actual |
| `ebpf_node_xdp_whitelist_size` | IntGauge | Tamaño whitelist actual |
| `ebpf_node_errors_total` | IntCounter | Total errores eBPF |

---

## 2. KProbes (kprobes.rs)

**Archivo**: `ebpf-node/ebpf-node-ebpf/src/programs/kprobes.rs`
**Estado**: ✅ ~90% implementado
**Puntos de attach**: `netif_receive_skb`, `napi_consume_skb`

### Objetivo

Medir la latencia de procesamiento de paquetes en el kernel, desde recepción hasta liberación del skb (socket buffer).

### Funcionamiento

```mermaid
sequenceDiagram
    participant K as Kernel (netif_receive_skb)
    participant Stack as TCP/IP Stack
    participant N as Kernel (napi_consume_skb)
    participant Map as START_TIMES Map

    K->>K: key = unsafe { skb as u64 }
    K->>K: start_ns = bpf_ktime_get_ns()
    K->>Map: START_TIMES.insert(&key, &start_ns, BPF_NO_EXIST)
    K->>K: KPROBE_HIT_COUNT.inc()
    K->>K: return 0

    Note over K,N: Paquete procesado por TCP/IP stack<br/>Aplicación lee/envía datos, etc.

    N->>Map: start_ns = START_TIMES.lookup(&key, 0)?
    N->>N: end_ns = bpf_ktime_get_ns()
    N->>N: latency_ns = end_ns - start_ns
    N->>N: bucket = calculate_bucket(latency_ns)
    N->>N: hist_data = bpf_get_smp_processor_id()
    N->>N: bpf_perf_event_output(ctx, &LATENCY_STATS, ...)
    N->>Map: START_TIMES.delete(&key)
    N->>N: return 0
```

### Histograma de Latencias

```mermaid
graph LR
    subgraph buckets["LATENCY_STATS Buckets (nanosegundos)"]
        direction TB
        B1["0-100ns<br/>Ultra-fast<br/>(mismo NUMA node)"]
        B2["100ns-1µs<br/>Fast<br/>(memoria local)"]
        B3["1µs-10µs<br/>Normal<br/>(stack TCP)"]
        B4["10µs-100µs<br/>Alto<br/>(context switch, locking)"]
        B5["100µs-1ms<br/>Muy alto<br/>(I/O wait, contention)"]
        B6["1ms-10ms<br/>Crítico<br/>(scheduling delay)"]
        B7["10ms+<br/>Muy crítico<br/>(timeout, starvation)"]
    end

    B1 --> B2 --> B3 --> B4 --> B5 --> B6 --> B7

    classDef ultra fill:#4caf50,color:#fff
    classDef fast fill:#8bc34a,color:#000
    classDef normal fill:#ffc107,color:#000
    classDef high fill:#ff9800,color:#fff
    classDef critical fill:#f44336,color:#fff
    classDef verycritical fill:#d32f2f,color:#fff

    class B1 ultra
    class B2 fast
    class B3 normal
    class B4 high
    class B5 critical
    class B6 verycritical
    class B7 verycritical
```

---

## 3. Ring Buffer (ringbuf.rs)

**Archivo**: `ebpf-node/ebpf-node-ebpf/src/programs/ringbuf.rs`
**Estado**: ⚠️ Definido pero comentado (verifier issues)

### Estructuras de Eventos

```rust
#[repr(C)]
pub struct LatencyEvent {
    pub timestamp: u64,        // bpf_ktime_get_ns()
    pub latency_ns: u64,       // Latencia calculada
    pub skb_ptr: u64,          // Pointer al skb
    pub cpu_id: u32,           // CPU que procesó
    pub padding: u32,
}

#[repr(C)]
pub struct PacketEvent {
    pub timestamp: u64,        // bpf_ktime_get_ns()
    pub src_ip: u32,           // IP origen (network byte order)
    pub dst_ip: u32,           // IP destino
    pub src_port: u16,         // Puerto origen
    pub dst_port: u16,         // Puerto destino
    pub protocol: u8,          // Protocolo (6=TCP, 17=UDP)
    pub packet_len: u32,       // Longitud del paquete
    pub event_type: u8,        // Tipo: RX/TX/DROP/ACCEPT
    pub padding: u8,
}
```

### Buffers

| Buffer | Tamaño | Estado | Propósito |
|---|---|---|---|
| `LATENCY_RINGBUF` | 1MB | ⚠️ Comentado | Eventos de latencia de paquetes |
| `PACKET_RINGBUF` | 1MB | ⚠️ Comentado | Eventos de paquetes (RX/TX/DROP) |

---

## 4. Maps del Kernel (maps.rs)

**Archivo**: `ebpf-node/ebpf-node-ebpf/src/programs/maps.rs`

### Definiciones

```rust
// Whitelist: LPM Trie — bloquea todo LO QUE NO ESTÁ listado
#[map(name = "NODES_WHITELIST")]
pub static mut NODES_WHITELIST: LpmMap<Ipv4Prefix, u32> = ...;

// Blacklist: LPM Trie — bloquea lo que ESTÁ listado
#[map(name = "NODES_BLACKLIST")]
pub static mut NODES_BLACKLIST: LpmMap<Ipv4Prefix, u32> = ...;

// Histograma de latencias (perf event array)
#[map(name = "LATENCY_STATS")]
pub static mut LATENCY_STATS: PerfEventMap = ...;

// Timestamps de inicio (skb → start_time)
#[map(name = "START_TIMES")]
pub static mut START_TIMES: HashMap<u64, u64> = ...;
```

### Tipos de Mapas

| Mapa | Tipo eBPF | Clave | Valor | Propósito |
|---|---|---|---|---|
| `NODES_WHITELIST` | `BPF_MAP_TYPE_LPM_TRIE` | `LpmPrefix<Ipv4Addr>` | `u32` (drop flag) | XDP whitelist filter |
| `NODES_BLACKLIST` | `BPF_MAP_TYPE_LPM_TRIE` | `LpmPrefix<Ipv4Addr>` | `u32` (drop flag) | XDP blacklist filter |
| `LATENCY_STATS` | `BPF_MAP_TYPE_PERF_EVENT_ARRAY` | — | `hist_data` | Histograma latencias |
| `START_TIMES` | `BPF_MAP_TYPE_HASH` | `u64` (skb ptr) | `u64` (nsecs) | KProbe timing |

---

## Ciclo de Vida del Programa eBPF

```mermaid
flowchart TB
    Init["USER-SPACE INIT (main.rs)"] --> Step1

    subgraph Step1["1. load_binary()"]
        direction TB
        S1A["cargo build --target bpfel-unknown-unknown"]
        S1B["Read ELF binary (.o file)"]
        S1C["Create Aya Ebpf instance"]
    end

    Step1 --> Step2

    subgraph Step2["2. load(ebpf, iface)"]
        direction TB
        S2A["Load programs into kernel via bpf() syscall"]
        S2B["Attach XDP to network interface"]
        S2C["Attach KProbes to netif_receive_skb, napi_consume_skb"]
        S2D["Create maps in kernel"]
    end

    Step2 --> Step3

    subgraph Step3["3. EbpfHotReloadManager::new(iface).init()"]
        direction TB
        S3A["Start file system watcher on Cargo.toml"]
        S3B["Watch for changes in ebpf-node-ebpf/src/"]
    end

    Step3 --> Step4

    subgraph Step4["4. Hot Reload Cycle"]
        direction TB
        S4A["detach_all() — remove all kernel attachments"]
        S4B["cargo build — recompile eBPF programs"]
        S4C["load_binary() — read new ELF"]
        S4D["load() — re-attach to kernel"]
        S4E["Update metrics: hot_reload_success_total.inc()"]
    end

    Step4 --> Step5

    subgraph Step5["5. API Management (optional manual control)"]
        direction TB
        S5A["GET  /api/v1/ebpf/programs — list all programs"]
        S5B["GET  /api/v1/ebpf/maps — list all maps"]
        S5C["PUT  /api/v1/ebpf/reload — trigger reload"]
    end

    Step3 -. On file change .-> Step4
```

---

## Referencias

- [ADR-003: eBPF for Security](../adr/003-ebpf-for-security.md)
- [Aya Documentation](https://aya-rs.dev/)
- [XDP Documentation](https://docs.kernel.org/networking/xdp.html)
- [eBPF Map Types](https://docs.kernel.org/bpf/map.html)
- [loader.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/ebpf/loader.rs)
- [xdp.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node-ebpf/src/programs/xdp.rs)
- [kprobes.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node-ebpf/src/programs/kprobes.rs)
