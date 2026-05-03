# P2P Networking Module

Networking P2P basado en libp2p: Gossipsub para broadcast, Kademlia DHT para discovery, QUIC/TCP para transporte.

---

## Arquitectura P2P

```
┌──────────────────────────────────────────────────────────────────────┐
│                       LIBP2P SWARM                                   │
│                                                                      │
│  ┌──────────────────┐    ┌──────────────────┐    ┌───────────────┐  │
│  │  Transport Layer │    │  Multiplex Layer │    │   Security    │  │
│  │                  │    │                  │    │   Layer       │  │
│  │  ┌────────────┐  │    │  ┌────────────┐  │    │               │  │
│  │  │ TCP        │  │    │  │ yamux      │  │    │  ┌─────────┐  │  │
│  │  │ (50000)    │  │    │  │ (multi)    │  │    │  │ Noise   │  │  │
│  │  └────────────┘  │    │  └────────────┘  │    │  │ (PSK)   │  │  │
│  │  ┌────────────┐  │    │  ┌────────────┐  │    │  └─────────┘  │  │
│  │  │ QUIC       │  │    │  │ mplex      │  │    │  ┌─────────┐  │  │
│  │  │ (50001)    │  │    │  │ (multi)    │  │    │  │ mDNS    │  │  │
│  │  └────────────┘  │    │  └────────────┘  │    │  │ (local) │  │  │
│  │  ┌────────────┐  │    │                  │    │  └─────────┘  │  │
│  │  │ mDNS       │  │    │                  │    │               │  │
│  │  │ (5353/UDP) │  │    │                  │    │               │  │
│  │  └────────────┘  │    │                  │    │               │  │
│  └──────────────────┘    └──────────────────┘    └───────────────┘  │
│                                                                      │
│  ┌──────────────────────────────────────────────────────────────┐   │
│  │                    Protocol Layer                            │   │
│  │                                                              │   │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │   │
│  │  │ Gossipsub    │  │ Kademlia     │  │ Request-Resp     │  │   │
│  │  │ 1.1          │  │ DHT          │  │ Sync Protocol    │  │   │
│  │  │              │  │              │  │                  │  │   │
│  │  │ Topic:       │  │ Protocol:    │  │ Protocol:        │  │   │
│  │  │ consensus/   │  │ /ebpf-       │  │ /ebpf-           │  │   │
│  │  │ 1.0.0        │  │ blockchain/  │  │ blockchain/      │  │   │
│  │  │              │  │ kad/1.0.0    │  │ sync/1.0.0       │  │   │
│  │  │ Broadcast:   │  │ Discovery:   │  │ Block/State      │  │   │
│  │  │ blocks,      │  │ routing      │  │ sync             │  │   │
│  │  │ votes,       │  │ table        │  │                  │  │   │
│  │  │ events       │  │              │  │                  │  │   │
│  │  └──────────────┘  └──────────────┘  └──────────────────┘  │   │
│  │                                                              │   │
│  │  ┌──────────────────────────────────────────────────────┐   │   │
│  │  │ Identify Protocol                                    │   │   │
│  │  │ · Node public key · Supported protocols · Agent ver  │   │   │
│  │  └──────────────────────────────────────────────────────┘   │   │
│  └──────────────────────────────────────────────────────────────┘   │
│                                                                      │
│  ┌──────────────────────────────────────────────────────────────┐   │
│  │                    Event Loop (Tokio)                        │   │
│  │                                                              │   │
│  │  while running {                                             │   │
│  │    select! {                                                 │   │
│  │      Gossipsub message → handle_block/vote/event            │   │
│  │      Kademlia find_node → bootstrap / discovery             │   │
│  │      Sync request → respond_with_block/state                │   │
│  │      Peer connected/disconnected → update metrics           │   │
│  │      Idle timeout (120s) → disconnect                       │   │
│  │    }                                                         │   │
│  │  }                                                           │   │
│  └──────────────────────────────────────────────────────────────┘   │
└──────────────────────────────────────────────────────────────────────┘
```

---

## Transport Layer

### Configuración de Transportes

```
TCP (50000)
├── Encrypted: Noise (Pre-Shared Key)
├── Multiplexed: yamux
├── Idle timeout: 120s
└── Max connections: unlimited

QUIC (50001)
├── Encrypted: TLS 1.3 (inherente)
├── Multiplexed: nativo QUIC
├── Connection migration: sí
└── 0-RTT resumption: sí

mDNS (5353/UDP)
├── Local network discovery
├── TTL: 1s heartbeat
└── Max peers per discovery: 16
```

### Protocol Stack por Transporte

```
TCP Stack:                    QUIC Stack:
┌─────────────────┐          ┌─────────────────┐
│ Noise (PSK)     │          │ TLS 1.3         │
├─────────────────┤          ├─────────────────┤
│ yamux           │          │ QUIC streams    │
├─────────────────┤          ├─────────────────┤
│ Gossipsub       │          │ Gossipsub       │
│ Kademlia        │          │ Kademlia        │
│ Sync Protocol   │          │ Sync Protocol   │
└─────────────────┘          └─────────────────┘
```

---

## Gossipsub 1.1

### Topic Configuration

```rust
// Consensus topic — broadcast de bloques y votos
const CONSENSUS_TOPIC: &str = "/ebpf-blockchain/consensus/1.0.0";

// Subscription
swarm.subscribe(&CONSENSUS_TOPIC).unwrap();
```

### Gossipsub Parameters

| Parámetro | Valor | Descripción |
|---|---|---|
| **Gossip degree (D)** | 6 | Target de peers para gossip |
| **Mesh degree (D_lo)** | 4 | Mínimo de peers en mesh |
| **Mesh degree (D_hi)** | 8 | Máximo de peers en mesh |
| **Gossip history (G)** | 2 | Historial de mensajes a mantener |
| **Heartbeat interval** | 1s | Frecuencia de mantenimiento del mesh |
| **Invalid message threshold** | 5 | Descartar peer tras 5 msgs inválidos |

### Mensajes Gossipsub

| Tipo | Payload | Descripción |
|---|---|---|
| **BlockProposal** | `Block` | Bloque propuesto por validador |
| **Vote** | `SignedVote` | Voto firmado del validador |
| **SlashingEvent** | `SlashingEvent` | Evento de slashing |
| **PeerEvent** | `PeerInfo` | Conexión/desconexión de peer |

### Flujo de Broadcast

```
Validator propone bloque (height H)
        │
        ▼
1. Firmar bloque con Ed25519
        │
        ▼
2. Publish en Gossipsub topic
   swarm.publish(CONSENSUS_TOPIC, block_bytes)
        │
        ▼
3. Mesh peers reciben (latencia ~1-5ms)
        │
        ▼
4. Mesh peers re-broadcast (fan-out)
        │
        ▼
5. Todos los validadores reciben en <100ms
        │
        ▼
6. Cada validador verifica y responde con Vote
```

---

## Kademlia DHT

### Configuración

```rust
// Protocol personalizado
const KAD_PROTOCOL: ProtocolName =
    ProtocolName::from("/ebpf-blockchain/kad/1.0.0");

// Routing table configuration
kademlia::Config::default()
    .set_kbucket_insertions(KbucketInsertions::OnConnected)
    .set_replication_interval(Some(Duration::from_secs(300)))
    .set_proof_of_work(ProofOfWork::none())
```

### Funcionalidades

| Función | Descripción | Uso en el sistema |
|---|---|---|
| **Peer Discovery** | Buscar peers por ID | Bootstrap inicial del swarm |
| **Routing Table** | Tabla de enrutamiento K-buckets | Mantener conocimiento de la topología |
| **Content Lookup** | Buscar keys en la DHT | Sync de bloques entre nodos |
| **Replication** | Replicación periódica de buckets | Mantener routing table actualizada |

### Bootstrap Process

```
1. Leer bootstrap_peers de CLI args
   --bootstrap-peer /dns4/node1/tcp/50000/p2p/...

2. Insertar en Kademlia routing table
   kad.add_address(&peer_id, &multiaddr)

3. Dial cada bootstrap peer
   swarm.dial(peer_address)?

4. Cuando conectado, obtener routing table
   kad.get_closest_peers(&key)

5. Expandir routing table con peers descubiertos
   identify → peer store → kad
```

---

## Sync Protocol (Request-Response)

### Protocolo

```
Protocol: /ebpf-blockchain/sync/1.0.0

Request types:
  BlockRequest { height: u64 } → Response: BlockResponse { block: Option<Block> }
  StateRequest { checkpoint: u64 } → Response: StateResponse { data: Vec<u8> }
  PeersRequest { } → Response: PeersResponse { peers: Vec<PeerInfo> }
```

### Flujo de Sincronización

```
Nuevo nodo se une a la red
        │
        ▼
1. Bootstrap con peer conocido (Kademlia + Gossipsub)
        │
        ▼
2. Solicitar último bloque conocido
   Request: BlockRequest { height: latest }
        │
        ▼
3. Peer responde con BlockResponse
        │
        ▼
4. Si height < expected → solicitar bloque anterior
   Request: BlockRequest { height: current - 1 }
        │
        ▼
5. Repetir hasta alcanzar genesis
        │
        ▼
6. Verificar toda la chain (hashes encadenados)
        │
        ▼
7. Sincronización completa → operar en tiempo real
```

---

## Event Loop

```rust
// Ubicado en: ebpf-node/src/p2p/event_loop.rs

async fn run_event_loop(mut swarm: Swarm) {
    loop {
        tokio::select! {
            // 1. Mensajes de Gossipsub (bloques, votos, eventos)
            msg = swarm.next_gossip() => {
                match msg.message {
                    BlockProposal → handle_block_proposal(msg.data),
                    Vote → handle_vote(msg.data),
                    SlashingEvent → handle_slashing(msg.data),
                }
            }
            
            // 2. Eventos de Kademlia (discovery, routing)
            event = swarm.next_kad_event() => {
                match event {
                    FoundProvider → add_peer_to_store(),
                    RoutingUpdated → update_metrics(),
                }
            }
            
            // 3. Request-Response (sync de bloques)
            resp = swarm.next_response() => {
                match resp {
                    BlockResponse → store_block(resp.data),
                    StateResponse → restore_state(resp.data),
                }
            }
            
            // 4. Eventos de peers
            peer = swarm.next_peer_event() => {
                match peer {
                    Connected → record_peer(peer.info),
                    Disconnected → remove_peer(peer.id),
                }
            }
            
            // 5. Timeout de conexión idle
            timeout = tokio::time::sleep(Duration::from_secs(120)) => {
                disconnect_idle_peers();
            }
        }
    }
}
```

---

## Peer Management

### Peer Store (RocksDB-backed)

```
Key format: peer_addr:{peer_id}
Value: Multiaddr + last_seen + reputation

Key format: peer_info:{peer_id}
Value: PublicKey + agent_version + protocols[]

Key format: whitelist_peer:{peer_id}
Value: 1 (peer explícitamente permitido)
```

### Peer Reputation

| Estado | Score | Acción |
|---|---|---|
| **Healthy** | > 0 | Peer normal, incluye en mesh |
| **Warning** | 0-50 | Observación, reducción de gossip |
| **Suspicious** | 50-100 | Reducción de conexiones |
| **Malicious** | > 100 | Blacklist automática (XDP) |

### Conexiones por IP (Anti-Sybil)

```
Máximo 3 conexiones por IP:

ip_conn:{ip}:{peer_id} → 1

Si ip_conn:192.168.2.230:peerA = 1
Si ip_conn:192.168.2.230:peerB = 1
Si ip_conn:192.168.2.230:peerC = 1
ip_conn:192.168.2.230:peerD = RECHAZADO
```

---

## Métricas P2P

| Métrica | Tipo | Descripción |
|---|---|---|
| `p2p_peers_connected` | Gauge | Peers conectados actualmente |
| `p2p_connections_total` | Counter | Conexiones totales abiertas |
| `p2p_connections_closed_total` | Counter | Conexiones totales cerradas |
| `p2p_messages_received_total` | Counter | Mensajes recibidos por tipo |
| `p2p_messages_sent_total` | Counter | Mensajes enviados por tipo |
| `p2p_peers_identified_total` | Counter | Peers identificados (identify protocol) |
| `p2p_bandwidth_bytes_total` | Counter | Bytes transmitidos |
| `p2p_swarm_dial_errors_total` | Counter | Errores de dial |

---

## Referencias

- [ADR-005: libp2p Networking](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/005-libp2p-networking.md)
- [swarm.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/p2p/swarm.rs)
- [behaviour.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/p2p/behaviour.rs)
- [sync.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/p2p/sync.rs)
- [event_loop.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/p2p/event_loop.rs)
- [libp2p Documentation](https://docs.libp2p.io/)
- [Gossipsub 1.1 Specification](https://github.com/libp2p/specs/blob/master/pubsub/gossipsub/gossipsub-v1.1.md)
