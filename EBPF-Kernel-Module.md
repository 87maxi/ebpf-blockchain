# EBPF Kernel Module

Programas eBPF que operan en el kernel del sistema: filtrado XDP a nivel driver, monitoreo de latencia con KProbes y buffers de eventos. Implementado con Aya 0.13.1.

---

## Arquitectura del Módulo

```
┌──────────────────────────────────────────────────────────────────────────┐
│                    USER SPACE (ebpf-node/src/ebpf/)                      │
│                                                                          │
│  ┌─────────────────┐    ┌──────────────────┐    ┌──────────────────┐   │
│  │  loader.rs      │    │  programs.rs     │    │  hot_reload.rs   │   │
│  │  ───────────────│    │  ─────────────── │    │  ─────────────── │   │
│  │  load_binary()  │    │  attach_all()    │    │  new(iface)      │   │
│  │  load(ebpf)     │    │  list_programs() │    │  init()          │   │
│  │                 │    │  detach_all()    │    │  watch()         │   │
│  └────────┬────────┘    │  reload_program()│    │  on_file_change  │   │
│           │             └──────────────────┘    │  rebuild+reattach│   │
│           │                                     └────────┬─────────┘   │
│           │                                              │              │
│           │          Aya Ebpf instance                   │              │
│           │          ─────────────────                    │              │
│           │          ┌────────────────┐                  │              │
│           │          │ ebpf           │                  │              │
│           │          │  programs:     │                  │              │
│           │          │    ebpf_node   │◄─────────────────┘              │
│           │          │    kprobe      │                                  │
│           │          │  maps:         │                                  │
│           │          │    WHITELIST   │                                  │
│           │          │    BLACKLIST   │                                  │
│           │          │    LATENCY     │                                  │
│           │          │    START_TIMES │                                  │
│           │          └───────┬────────┘                                  │
│           │                  │ bpf() syscall                              │
└───────────┼──────────────────┼─────────────────────────────────────────────┘
            │                  │
┌───────────▼──────────────────▼─────────────────────────────────────────────┐
│                    KERNEL SPACE (no_std · eBPF VM)                         │
│                                                                            │
│  ┌──────────────────────────────────────────────────────────────────┐     │
│  │  XDP Program: ebpf_node                                          │     │
│  │  ┌──────────────────────────────────────────────────────────┐   │     │
│  │  │ #[xdp(name = "ebpf_node")]                                │   │     │
│  │  │ fn ebpf_node(ctx: XdpContext) -> u32 {                   │   │     │
│  │  │   1. Parse Ethernet header                                │   │     │
│  │  │   2. Parse IPv4 header                                   │   │     │
│  │  │   3. Lookup src_ip in NODES_BLACKLIST (LPM Trie)         │   │     │
│  │  │      → Found → return XDP_DROP                           │   │     │
│  │  │   4. Lookup src_ip in NODES_WHITELIST (LPM Trie)         │   │     │
│  │  │      → Found → continue                                  │   │     │
│  │  │      → Not found → return XDP_DROP                       │   │     │
│  │  │   5. return XDP_PASS                                     │   │     │
│  │  └──────────────────────────────────────────────────────────┘   │     │
│  └──────────────────────────────────────────────────────────────────┘     │
│                                                                            │
│  ┌──────────────────────────────────────────────────────────────────┐     │
│  │  KProbes                                                         │     │
│  │  ┌──────────────────────────────────────────────────────────┐   │     │
│  │  │ kprobe: netif_receive_skb                                 │   │     │
│  │  │   1. key = skb as u64                                    │   │     │
│  │  │   2. start_ns = bpf_ktime_get_ns()                       │   │     │
│  │  │   3. START_TIMES.insert(key, start_ns, ...)              │   │     │
│  │  │   4. return 0                                            │   │     │
│  │  └──────────────────────────────────────────────────────────┘   │     │
│  │                                                                   │     │
│  │  [Paquete procesado por TCP/IP stack...]                         │     │
│  │                                                                   │     │
│  │  ┌──────────────────────────────────────────────────────────┐   │     │
│  │  │ kprobe: napi_consume_skb                                  │   │     │
│  │  │   1. key = skb as u64                                    │   │     │
│  │  │   2. start_ns = START_TIMES.lookup(key, ...)?            │   │     │
│  │  │   3. end_ns = bpf_ktime_get_ns()                         │   │     │
│  │  │   4. latency = end_ns - start_ns                         │   │     │
│  │  │   5. Calculate histogram bucket                          │   │     │
│  │  │   6. LATENCY_STATS.increment(bucket, ...)                │   │     │
│  │  │   7. START_TIMES.delete(key)                             │   │     │
│  │  │   8. return 0                                            │   │     │
│  │  └──────────────────────────────────────────────────────────┘   │     │
│  └──────────────────────────────────────────────────────────────────┘     │
│                                                                            │
│  ┌──────────────────────────────────────────────────────────────────┐     │
│  │  Kernel Maps (shared kernel↔user)                                 │     │
│  │  ┌─────────────────────┐  ┌─────────────────────┐               │     │
│  │  │ NODES_WHITELIST     │  │ NODES_BLACKLIST     │               │     │
│  │  │ BPF_MAP_TYPE_LPM    │  │ BPF_MAP_TYPE_LPM    │               │     │
│  │  │ Trie                │  │ Trie                │               │     │
│  │  │ Key: LpmPrefix<Ipv4>│  │ Key: LpmPrefix<Ipv4>│               │     │
│  │  │ Val: u32 (drop flag)│  │ Val: u32 (drop flag)│               │     │
│  │  └─────────────────────┘  └─────────────────────┘               │     │
│  │                                                                   │     │
│  │  ┌─────────────────────┐  ┌─────────────────────┐               │     │
│  │  │ LATENCY_STATS       │  │ START_TIMES         │               │     │
│  │  │ Perf Event Array    │  │ BPF_MAP_TYPE_HASH   │               │     │
│  │  │ Key: none           │  │ Key: u64 (skb ptr)  │               │     │
│  │  │ Val: hist_data      │  │ Val: u64 (nsecs)    │               │     │
│  │  └─────────────────────┘  └─────────────────────┘               │     │
│  └──────────────────────────────────────────────────────────────────┘     │
└──────────────────────────────────────────────────────────────────────────┘
```

---

## 1. Programa XDP (xdp.rs)

**Archivo**: `ebpf-node/ebpf-node-ebpf/src/programs/xdp.rs`
**Estado**: ✅ ~95% implementado
**Attach**: IFINDEX dinámico (desde CLI --iface)
**Retorno**: `XDP_PASS`, `XDP_DROP`, `XDP_ABORT`

### Lógica de Filtrado

```
Paquete Ethernet entra (NIC driver)
        │
        ▼
┌──────────────────────────────────┐
│ Parse Ethernet Header            │
│ · src_mac (6 bytes)              │
│ · dst_mac (6 bytes)              │
│ · eth_type (2 bytes)             │
└──────────────┬───────────────────┘
               │ eth_type == 0x0800? (IPv4)
               ▼
┌──────────────────────────────────┐
│ Parse IPv4 Header                │
│ · version (4 bits)               │
│ · IHL (4 bits)                   │
│ · src_ip (4 bytes) ← clave       │
│ · dst_ip (4 bytes)               │
│ · protocol (1 byte)              │
│ · total_length (2 bytes)         │
└──────────────┬───────────────────┘
               │
               ▼
┌──────────────────────────────────┐
│ NODES_BLACKLIST lookup           │
│ LPM Trie: match src_ip prefix    │
│                                  │
│ Encontrado? ──YES──► return      │
│                      XDP_DROP    │
│         │                        │
│         NO                       │
│         ▼                        │
└──────────────────────────────────┘
               │
               ▼
┌──────────────────────────────────┐
│ NODES_WHITELIST lookup           │
│ LPM Trie: match src_ip prefix    │
│                                  │
│ Encontrado? ──YES──► continue    │
│         │                        │
│         NO                       │
│         ▼                        │
│   return XDP_DROP                │
└──────────────────────────────────┘
               │
               ▼
┌──────────────────────────────────┐
│ return XDP_PASS                  │
│ Paquete pasa al stack de red     │
│ del host                         │
└──────────────────────────────────┘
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

```
┌────────────────────────────────────────────────────────────────┐
│  kprobe: netif_receive_skb                                     │
│                                                                │
│  Entrada: skb: *const skb_protocol                            │
│  Acción:                                                       │
│    1. key = unsafe { skb as u64 }                             │
│    2. start_ns = bpf_ktime_get_ns()                           │
│    3. START_TIMES.insert(&key, &start_ns, BPF_NO_EXIST)       │
│    4. KPROBE_HIT_COUNT.inc()                                  │
│    5. return 0                                                 │
└────────────────────────────────────────────────────────────────┘
                           │
              [Paquete procesado por TCP/IP stack]
              [Aplicación lee/envía datos, etc.]
                           │
                           ▼
┌────────────────────────────────────────────────────────────────┐
│  kprobe: napi_consume_skb                                      │
│                                                                │
│  Entrada: skb: *const skb_protocol                            │
│  Acción:                                                       │
│    1. key = unsafe { skb as u64 }                             │
│    2. start_ns = START_TIMES.lookup(&key, 0)?                 │
│    3. end_ns = bpf_ktime_get_ns()                             │
│    4. latency_ns = end_ns - start_ns                          │
│    5. bucket = calculate_bucket(latency_ns)                   │
│    6. hist_data = bpf_get_smp_processor_id()                  │
│    7. bpf_perf_event_output(ctx, &LATENCY_STATS, ...)         │
│    8. START_TIMES.delete(&key)                                │
│    9. return 0                                                 │
└────────────────────────────────────────────────────────────────┘
```

### Histograma de Latencias

```
LATENCY_STATS buckets (nanosegundos):
┌──────────────────────────────────────────────────────────────┐
│ 0-100ns     → Ultra-fast (mismo NUMA node)                   │
│ 100ns-1µs   → Fast (memoria local)                           │
│ 1µs-10µs    → Normal (stack TCP procesamiento)               │
│ 10µs-100µs  → Alto (context switch, locking)                 │
│ 100µs-1ms   → Muy alto (I/O wait, lock contention)          │
│ 1ms-10ms    → Crítico (scheduling delay)                    │
│ 10ms+       → Muy crítico (timeout, starvation)             │
└──────────────────────────────────────────────────────────────┘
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

```
USER-SPACE INIT (main.rs)
        │
        ▼
┌─────────────────────────────────────────────────────────────────┐
│ 1. load_binary()                                               │
│    · cargo build --target bpfel-unknown-unknown                │
│    · Read ELF binary (.o file)                                 │
│    · Create Aya Ebpf instance                                  │
└───────────────────────────────┬─────────────────────────────────┘
                                │
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│ 2. load(ebpf, iface)                                           │
│    · Load programs into kernel via bpf() syscall               │
│    · Attach XDP to network interface                           │
│    · Attach KProbes to netif_receive_skb, napi_consume_skb     │
│    · Create maps in kernel                                     │
└───────────────────────────────┬─────────────────────────────────┘
                                │
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│ 3. EbpfHotReloadManager::new(iface).init()                      │
│    · Start file system watcher on Cargo.toml                    │
│    · Watch for changes in ebpf-node-ebpf/src/                  │
└───────────────────────────────┬─────────────────────────────────┘
                                │
                                │ [On file change]
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│ 4. Hot Reload Cycle                                             │
│    a) detach_all() — remove all kernel attachments              │
│    b) cargo build — recompile eBPF programs                     │
│    c) load_binary() — read new ELF                              │
│    d) load() — re-attach to kernel                              │
│    e) Update metrics: hot_reload_success_total.inc()            │
└─────────────────────────────────────────────────────────────────┘
                                │
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│ 5. API Management (optional manual control)                     │
│    GET  /api/v1/ebpf/programs — list all programs               │
│    GET  /api/v1/ebpf/maps — list all maps                       │
│    PUT  /api/v1/ebpf/reload — trigger reload                    │
└─────────────────────────────────────────────────────────────────┘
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
