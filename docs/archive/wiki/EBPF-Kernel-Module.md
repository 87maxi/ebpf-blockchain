# eBPF Kernel Module

Programas eBPF que operan en el kernel del sistema — filtrado XDP a nivel driver, monitoreo de latencia con KProbes y buffers de eventos.

---

## Arquitectura del Módulo

```
┌─────────────────────────────────────────────────────────────────┐
│                    KERNEL SPACE (no_std)                        │
│                                                                 │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    eBPF Programs                         │   │
│  │                                                          │   │
│  │  ┌─────────────┐    ┌─────────────┐    ┌─────────────┐  │   │
│  │  │  XDP Program │    │ KProbes     │    │ Ringbuf     │  │   │
│  │  │  (xdp.rs)    │    │ (kprobes.rs)│    │ (ringbuf.rs)│  │   │
│  │  │              │    │              │    │              │  │   │
│  │  │ Attach:      │    │ Attach:      │    │ Buffers:    │  │   │
│  │  │ IFINDEX      │    │ kprobe:      │    │ Ringbuf     │  │   │
│  │  │              │    │ netif_recv   │    │ (1MB)       │  │   │
│  │  │ Return:      │    │ kprobe:      │    │ Ringbuf     │  │   │
│  │  │ XDP_PASS/    │    │ napi_consume │    │ (1MB)       │  │   │
│  │  │ XDP_DROP/    │    │              │    │              │  │   │
│  │  │ XDP_ABORT    │    │ Return:      │    │ Return:     │  │   │
│  │  │              │    │ 0            │    │ 0           │  │   │
│  │  └─────────────┘    └─────────────┘    └─────────────┘  │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                 │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    Kernel Maps                           │   │
│  │                                                          │   │
│  │  ┌────────────────────┐  ┌────────────────────┐         │   │
│  │  │ NODES_WHITELIST    │  │ NODES_BLACKLIST    │         │   │
│  │  │ BPF_MAP_TYPE_LPM   │  │ BPF_MAP_TYPE_LPM   │         │   │
│  │  │ Trie (prefix match)│  │ Trie (prefix match)│         │   │
│  │  │ IPv4 prefix → drop │  │ IPv4 prefix → drop │         │   │
│  │  │ flag (u32)         │  │ flag (u32)         │         │   │
│  │  └────────────────────┘  └────────────────────┘         │   │
│  │                                                          │   │
│  │  ┌────────────────────┐  ┌────────────────────┐         │   │
│  │  │ LATENCY_STATS      │  │ START_TIMES        │         │   │
│  │  │ BPF_MAP_TYPE_HASH  │  │ BPF_MAP_TYPE_HASH  │         │   │
│  │  │ skb_context →      │  │ skb_context →      │         │   │
│  │  │ hist_data (u64)    │  │ start_ns (u64)     │         │   │
│  │  │ Histogram of       │  │ Timestamp in       │  │   │
│  │  │ nanosecond latencies│ │ nanoseconds        │  │   │
│  │  └────────────────────┘  └────────────────────┘         │   │
│  └──────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
                              │
                              │ ringbuf_output()
                              ▼
              ┌───────────────────────────────┐
              │  USER SPACE (ebpf-node/)      │
              │  ┌─────────────────────────┐  │
              │  │ LatencyEvent /          │  │
              │  │ PacketEvent structs     │  │
              │  └─────────────────────────┘  │
              └───────────────────────────────┘
```

---

## 1. Programa XDP (xdp.rs)

**Archivo**: `ebpf-node/ebpf-node-ebpf/src/programs/xdp.rs`
**Punto de adjunción**: Interface de red principal (IFINDEX dinámico)
**Retorno**: `XDP_PASS`, `XDP_DROP`, `XDP_ABORT`

### Función Principal

```rust
#[xdp(name = "ebpf_node")]
pub fn ebpf_node(ctx: XdpContext) -> u32 {
    // 1. Parsear headers Ethernet + IPv4
    // 2. Obtener IP de origen
    // 3. Verificar NODES_BLACKLIST (LPM trie)
    //    Si está → return XDP_DROP
    // 4. Verificar NODES_WHITELIST (LPM trie)
    //    Si NO está → return XDP_DROP
    // 5. return XDP_PASS
}
```

### Lógica de Filtrado

```
Paquete Ethernet entra
        │
        ▼
┌──────────────────────────────┐
│ Parse Ethernet Header        │
│ (src_mac, dst_mac, eth_type) │
└──────────────┬───────────────┘
               ▼
┌──────────────────────────────┐
│ Parse IPv4 Header            │
│ (src_ip, dst_ip, protocol)   │
└──────────────┬───────────────┘
               ▼
        ┌──────┴──────┐
        ▼             ▼
┌───────────┐  ┌───────────┐
│ Blacklist │  │ Whitelist │
│ Check     │  │ Check     │
└─────┬─────┘  └─────┬─────┘
      │              │
      ▼              ▼
  ENCONTRADO?    ENCONTRADO?
    │   │          │   │
    SÍ  NO         SÍ  NO
    │   │          │   │
    ▼   │          ▼   ▼
DROP    │        PASS DROP
        │          │   │
        └────┬─────┘   │
             │         │
             ▼         ▼
        XDP_DROP  XDP_PASS
```

### Decisiones de Retorno

| Condición | Mapa Consultado | Retorno | Acción |
|---|---|---|---|
| IP en blacklist | `NODES_BLACKLIST` | `XDP_DROP` | Descartar paquete inmediatamente |
| IP NO en whitelist | `NODES_WHITELIST` | `XDP_DROP` | Descartar paquete |
| IP en whitelist y NO en blacklist | — | `XDP_PASS` | Permitir al stack de red del host |
| Error de parsing | — | `XDP_ABORT` | Abortar (error de kernel) |

### Whitelist/Blacklist Management

Los mapas se gestionan desde user-space (`ebpf-node/src/api/security.rs`):

```rust
// Blacklist: agregar IP para bloquear
PUT /api/v1/security/blacklist
{ "action": "add", "ip": "192.168.2.230" }

// Whitelist: agregar peer permitido
PUT /api/v1/security/whitelist
{ "action": "add", "ip": "192.168.2.210" }

// Verificar estado
GET /api/v1/security/blacklist   # Lista IPs bloqueadas
GET /api/v1/security/whitelist   # Lista IPs permitidas
```

### Métricas XDP

| Métrica | Tipo | Descripción |
|---|---|---|
| `xdp_packets_processed_total` | Counter | Total de paquetes procesados por XDP |
| `xdp_packets_dropped_total` | Counter | Total de paquetes descartados |
| `xdp_whitelist_size` | Gauge | Cantidad de IPs en whitelist |
| `xdp_blacklist_size` | Gauge | Cantidad de IPs en blacklist |
| `xdp_errors_total` | Counter | Errores de parsing o adjunción |

---

## 2. KProbes (kprobes.rs)

**Archivo**: `ebpf-node/ebpf-node-ebpf/src/programs/kprobes.rs`
**Puntos de adjunción**: `netif_receive_skb`, `napi_consume_skb`

### Objetivo

Medir la latencia de procesamiento de paquetes en el kernel, desde la recepción hasta la liberación del skb (socket buffer).

### Funcionamiento

```
┌────────────────────────────────────────────────────────────┐
│  kprobe: netif_receive_skb                                 │
│                                                            │
│  Entrada: skb: *const skb_protocol                        │
│  Acción:                                                   │
│    1. Registrar timestamp de inicio en START_TIMES         │
│    2. key = skb as u64                                     │
│    3. value = bpf_ktime_get_ns()                           │
│    4. START_TIMES.insert(key, value, ...)                  │
│                                                            │
│  Salida: 0                                                 │
└────────────────────────────────────────────────────────────┘
                          │
                          ▼
              [Paquete procesado por kernel...]
              [TCP/IP stack, aplicación, etc.]
                          │
                          ▼
┌────────────────────────────────────────────────────────────┐
│  kprobe: napi_consume_skb                                  │
│                                                            │
│  Entrada: skb: *const skb_protocol                         │
│  Acción:                                                   │
│    1. Buscar inicio en START_TIMES                         │
│    2. key = skb as u64                                     │
│    3. start_ns = START_TIMES.lookup(key, ...)?             │
│    4. end_ns = bpf_ktime_get_ns()                          │
│    5. latency = end_ns - start_ns                          │
│    6. Calcular bucket de histograma                        │
│    7. LATENCY_STATS.increment(bucket, ...)                 │
│    8. Limpieza: START_TIMES.delete(key)                    │
│                                                            │
│  Salida: 0                                                 │
└────────────────────────────────────────────────────────────┘
```

### Mapa LATENCY_STATS (Histograma)

```rust
// Estructura del histograma
bpf_perf_event_output(ctx, &LATENCY_STATS, ..., &hist_data, ...)

// Buckets típicos (nanosegundos):
// 0-100ns     → Ultra-fast (mismo NUMA)
// 100ns-1µs   → Fast (memoria local)
// 1µs-10µs    → Normal (stack TCP)
// 10µs-100µs  → Alto (context switch)
// 100µs-1ms   → Muy alto (I/O wait)
// 1ms+        → Crítico (timeout)
```

### Métricas KProbes

| Métrica | Tipo | Descripción |
|---|---|---|
| `ebpf_kprobe_hit_count_total` | Counter | Veces que los kprobes fueron activados |
| `network_latency_p50_milliseconds` | Gauge | Latencia en percentil 50 |
| `network_latency_p99_milliseconds` | Gauge | Latencia en percentil 99 |
| `network_latency_max_milliseconds` | Gauge | Latencia máxima registrada |
| `network_latency_avg_milliseconds` | Gauge | Latencia promedio |

---

## 3. Ring Buffer (ringbuf.rs)

**Archivo**: `ebpf-node/ebpf-node-ebpf/src/programs/ringbuf.rs`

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
    pub src_ip: u32,           // IP de origen (network byte order)
    pub dst_ip: u32,           // IP de destino
    pub src_port: u16,         // Puerto de origen
    pub dst_port: u16,         // Puerto de destino
    pub protocol: u8,          // Protocolo (6=TCP, 17=UDP)
    pub packet_len: u32,       // Longitud del paquete
    pub event_type: u8,        // Tipo: RX/TX/DROP/ACCEPT
    pub padding: u8,
}
```

### Buffers

| Buffer | Tamaño | Propósito | Estado |
|---|---|---|---|
| `LATENCY_RINGBUF` | 1MB | Eventos de latencia de paquetes | Usado |
| `PACKET_RINGBUF` | 1MB | Eventos de paquetes (RX/TX/DROP) | En desarrollo |

> **Nota**: Ringbuf está comentado temporalmente debido a issues con el verifier de eBPF. Se reactivará cuando se resuelvan las restricciones del verifier.

---

## 4. Maps del Kernel (maps.rs)

**Archivo**: `ebpf-node/ebpf-node-ebpf/src/programs/maps.rs`

### Definiciones

```rust
// Whitelist: LPM Trie — bloquea todo LO QUE NO ESTÁ listado
#[map(name = "NODES_WHITELIST")]
pub static mut NODES_WHITELIST: LpmMap<IPv4Prefix, u32> = ...;

// Blacklist: LPM Trie — bloquea lo que ESTÁ listado
#[map(name = "NODES_BLACKLIST")]
pub static mut NODES_BLACKLIST: LpmMap<IPv4Prefix, u32> = ...;

// Histograma de latencias
#[map(name = "LATENCY_STATS")]
pub static mut LATENCY_STATS: PerfEventMap = ...;

// Timestamps de inicio (skb → start_time)
#[map(name = "START_TIMES")]
pub static mut START_TIMES: Hashmap<u64, u64> = ...;

// Ring buffers
#[map(name = "LATENCY_RINGBUF")]
pub static mut LATENCY_RINGBUF: RingBuf<LatencyEvent> = ...;

#[map(name = "PACKET_RINGBUF")]
pub static mut PACKET_RINGBUF: RingBuf<PacketEvent> = ...;
```

### Tipos de Mapas

| Mapa | Tipo eBPF | Clave | Valor | Uso |
|---|---|---|---|---|
| `NODES_WHITELIST` | `BPF_MAP_TYPE_LPM_TRIE` | `LpmPrefix<Ipv4Addr>` | `u32` (drop flag) | Filtrado XDP |
| `NODES_BLACKLIST` | `BPF_MAP_TYPE_LPM_TRIE` | `LpmPrefix<Ipv4Addr>` | `u32` (drop flag) | Filtrado XDP |
| `LATENCY_STATS` | `BPF_MAP_TYPE_PERF_EVENT_ARRAY` | — | `hist_data` | Histograma de latencias |
| `START_TIMES` | `BPF_MAP_TYPE_HASH` | `u64` (skb ptr) | `u64` (nanosec) | KProbe timing |

---

## Ciclo de Vida de un Programa eBPF

```
┌─────────────────────────────────────────────────────────────────┐
│  USER-SPACE (ebpf-node/src/ebpf/)                              │
│                                                                 │
│  1. loader.rs                                                  │
│     ┌─────────────────────────────────────────────────────┐     │
│     │ load_ebpf_programs()                                 │     │
│     │  ─────────────────────                               │     │
│     │  a) Compile eBPF: cargo build --target bpfel-unknown │     │
│     │  b) Read ELF binary (.o file)                        │     │
│     │  c) Create Aya instance                              │     │
│     │  d) Load programs into kernel                        │     │
│     │  e) Attach XDP to network interface                  │     │
│     │  f) Attach KProbes to netif_receive_skb, napi_consume│     │
│     └─────────────────────────────────────────────────────┘     │
│                              │                                  │
│  2. hot_reload.rs                                             │
│     ┌─────────────────────────────────────────────────────┐     │
│     │ EbpfHotReloadManager                                 │     │
│     │  ─────────────────────                               │     │
│     │  watch: Cargo.toml changes (file system)             │     │
│     │  on_change:                                         │     │
│     │    a) Detach all programs                            │     │
│     │    b) Recompile (cargo build)                        │     │
│     │    c) Load new ELF                                   │     │
│     │    d) Re-attach to interfaces                        │     │
│     │    e) Update metrics (hot_reload_success/failure)    │     │
│     └─────────────────────────────────────────────────────┘     │
│                                                                 │
│  3. programs.rs (management)                                    │
│     ┌─────────────────────────────────────────────────────┐     │
│     │ list_programs() / attach_program() /                 │     │
│     │ detach_program() / reload_program()                  │     │
│     └─────────────────────────────────────────────────────┘     │
└─────────────────────────────────────────────────────────────────┘
                              │
                              │ syscalls (bpf(), perf_event_open)
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│  KERNEL SPACE                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ eBPF VM (Verifier validates → JIT compiles → executes)   │   │
│  │                                                          │   │
│  │  XDP: intercepts packets at NIC driver level             │   │
│  │  KProbes: intercepts kernel function entry/exit          │   │
│  │  Maps: shared data structures (kernel ↔ user)            │   │
│  │  Ringbuf: zero-copy event buffer                         │   │
│  └──────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
```

---

## Dependencias eBPF

| Dependencia | Versión | Propósito |
|---|---|---|
| `aya-ebpf` | 0.1.0 | Macros eBPF (no_std) |
| `aya-ebpf-macros` | 0.1.0 | Procedimiento de macros |
| `no_std` | — | Runtime sin libc (requerido para eBPF) |

### Target de Compilación

```toml
# .cargo/config.toml
[target.bpfel-unknownunknown]
rustflags = [
    "-C", "relocation-model=pic",
    "-C", "link-arg=-Tbpf_linker_script.ld"
]
```

---

## Referencias

- [ADR-003: eBPF for Security](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/003-ebpf-for-security.md)
- [XDP Documentation](https://docs.kernel.org/networking/xdp.html)
- [Aya Documentation](https://aya-rs.dev/)
- [eBPF Map Types](https://docs.kernel.org/bpf/map.html)
- [Kernel Self-Protection Project: KProbes](https://www.kernel.org/doc/html/latest/bpf/kprobe.html)
