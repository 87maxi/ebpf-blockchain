# P2P Networking Module

Networking P2P basado en libp2p 0.54: Gossipsub 1.1 para broadcast, Kademlia DHT para discovery, QUIC/TCP para transporte, protocol Request-Response para sync.

---

## Arquitectura P2P

```mermaid
graph TB
    subgraph Swarm["LIBP2P SWARM"]
        direction TB

        subgraph Transport["Transport Layer"]
            T1["TCP (50000)<br/>Idle: 120s"]
            T2["QUIC (50001)<br/>0-RTT resumption"]
            T3["mDNS (5353/UDP)<br/>TTL: 1s HB"]
        end

        subgraph Security["Security Layer"]
            S1["Noise (PSK)"]
            S2["TLS 1.3<br/>(inherente)"]
        end

        subgraph Multiplex["Multiplex Layer"]
            M1["yamux"]
        end

        subgraph Identify["Identify Protocol"]
            I1["Node pubkey"]
            I2["Protocols list"]
            I3["Agent version"]
            I4["Listen addrs"]
        end

        subgraph Protocols["Protocol Layer"]
            P1["Gossipsub 1.1<br/>Topic: /ebpf-blockchain/consensus/1.0.0<br/>D:6 D_lo:4 D_hi:8<br/>HB: 1s"]
            P2["Kademlia DHT<br/>Protocol: /ebpf-blockchain/kad/1.0.0<br/>kad::Config<br/>Replication: 300s"]
            P3["Sync Protocol<br/>Protocol: /ebpf-blockchain/sync/1.0.0<br/>SyncReq / SyncResp"]
        end

        subgraph EventLoop["Event Loop (Tokio)"]
            EL1["Gossipsub msg → handle_vote/tx_proposal"]
            EL2["Kademlia event → bootstrap / discovery"]
            EL3["Sync response → handle_sync_response"]
            EL4["Peer connected → register_peer + sybil check"]
            EL5["Peer disconnected → unregister_peer"]
            EL6["rpc channel → handle_tx_proposal"]
            EL7["consensus timeout → cleanup stale votes"]
            EL8["idle timeout → disconnect peers"]
        end
    end

    Transport --> Security
    Security --> Multiplex
    Multiplex --> Identify
    Identify --> Protocols
    Protocols --> EventLoop
```

---

## Transport Layer

### Configuración (p2p/swarm.rs)

```rust
// Transport: TCP + QUIC + TLS + Noise
let transport = async_std::task::spawn(async move {
    let tcp = libp2p::tcp::async_std::Transport::new(libp2p::tcp::Config::default());
    let noise = libp2p::noise::Config::new(&keypair).unwrap();
    let quic = libp2p::quic::Config::new(&keypair);
    
    tcp.and_then(move |mux, peer| {
        let noise = noise.clone();
        async move {
            libp2p::swarm::NetworkBehaviour::dial(...)
        }
    })
    .or_transport(quic)
});
```

### Protocol Stack por Transporte

| Capa | TCP Stack | QUIC Stack |
|---|---|---|
| **Encryption** | Noise (PSK) | TLS 1.3 (inherente) |
| **Multiplexing** | yamux | QUIC streams (nativo) |
| **Protocols** | Gossipsub + Kad + Sync | Gossipsub + Kad + Sync |

---

## Gossipsub 1.1

### Configuración (p2p/behaviour.rs)

```rust
let gossipsub = gossipsub::Behaviour::new(
    gossipsub::MessageAuthenticity::Signed(keypair.clone().into()),
    gossipsub::Config::default()
        .with_gossip_degree(6)    // D: target gossip peers
        .with_mesh_degree(4)      // D_lo: min mesh peers
        .with_mesh_degree_high(8) // D_hi: max mesh peers
        .with_gossip_history(2)   // G: gossip history
        .with_heartbeat_interval(Duration::from_secs(1)),
);
```

### Topics

| Topic | Protocolo | Mensajes |
|---|---|---|
| `/ebpf-blockchain/consensus/1.0.0` | Gossipsub | BlockProposal, SignedVote, SlashingEvent |

### Mensajes Gossipsub

| Tipo | Payload | Descripción |
|---|---|---|
| **SignedVote** | `SignedVote` | Vote con firma Ed25519 (formato nuevo) |
| **TxProposal** | `Transaction` | Propuesta de transacción |
| **Vote** | `Vote { tx_id, peer_id }` | Voto simple (formato legacy) |
| **SlashingEvent** | `SlashingEvent` | Evento de slashing |

### Flujo de Broadcast

```mermaid
sequenceDiagram
    participant V as Validator
    participant Mesh as Mesh Peers (~6)
    participant All as All Validators

    V->>V: 1. Validar TxProposal<br/>(nonce + timestamp + dedup)
    V->>V: 2. Crear SignedVote + firmar Ed25519
    V->>Mesh: 3. gossipsub.publish(topic, payload)
    Note over V,Mesh: ~1-5ms

    Mesh->>Mesh: 4. Recibe mensaje
    Mesh->>All: 5. Re-broadcast (fan-out)

    Note over All: <100ms total
    All->>All: 7. Verifica firma → Cuenta voto → Quorum 2/3
```

---

## Kademlia DHT

### Configuración

```rust
let kademlia = kademlia::Behaviour::new(
    keypair.public().to_peer_id(),
    kademlia::Config::default()
        .set_protocol(vec![ProtocolName::from("/ebpf-blockchain/kad/1.0.0")])
        .set_kbucket_insertions(kademlia::OnConnected::Yes)
        .set_replication_interval(Some(Duration::from_secs(300))),
);
```

### Bootstrap Process (main.rs)

```rust
// 1. Agregar bootstrap peers a routing table
for addr in &bootstrap_peers {
    if let Some(peer_id) = extract_peer_id(addr) {
        swarm.behaviour_mut().kademlia.add_address(&peer_id, addr.clone());
    }
}

// 2. Dial bootstrap peers con retry
for addr in &bootstrap_peers {
    for attempt in 1..=connection_retries {
        match swarm.dial(addr.clone()) {
            Ok(_) => break,
            Err(e) if attempt < retries => sleep(retry_interval).await,
            Err(_) => warn!("Max retries"),
        }
    }
}

// 3. Reconnect to saved peers
for (peer_id, addr) in &saved_peers {
    swarm.dial(addr.clone()).ok();
}
```

---

## Sync Protocol (Request-Response)

### Configuración (p2p/sync.rs)

```rust
let protocol: ProtocolName =
    ProtocolName::from("/ebpf-blockchain/sync/1.0.0");

let request_response = request_response::Behaviour::new(
    vec![request_response::Config {
        protocol_names: vec![protocol.clone()],
        in_channel_size: 32,
        out_channel_size: 32,
        request_timeout: Duration::from_secs(30),
    }],
    handler,
);
```

### Protocolo

```mermaid
flowchart LR
    subgraph sync["Sync Protocol"]
        direction TB
        Req["Request: SyncRequest"]
        Resp["Response: SyncResponse { transactions: Vec<Transaction> }"]
        Proto["Protocol: /ebpf-blockchain/sync/1.0.0"]
    end

    Req --> Resp
    style Req fill:#2196f3,color:#fff
    style Resp fill:#4caf50,color:#fff
```

---

## Event Loop (856 líneas)

### Ubicado en: `p2p/event_loop.rs`

```rust
pub async fn run(
    mut swarm: Swarm<MyBehaviour>,
    node_state: Arc<NodeState>,
    mut rx_rpc: mpsc::Receiver<Transaction>,
    ebpf: &mut aya::Ebpf,
) -> anyhow::Result<()> {
    loop {
        tokio::select! {
            // 1. Gossipsub messages
            Some(event) = swarm.next_behaviour_event() => {
                match event {
                    MyBehaviourEvent::Gossipsub(gossipsub::Event::Message { message, propagation_source, message_id }) => {
                        handle_gossip_message_inner(
                            &mut swarm, message, propagation_source,
                            &node_state, &topic, ebpf,
                        ).await;
                    }
                    // 2. Peer events
                    MyBehaviourEvent::Identify(identify::Event::Message { peer_id, ... }) => { ... }
                    MyBehaviourEvent::Swarm(SwarmEvent::NewListener...) => { ... }
                    MyBehaviourEvent::Swarm(SwarmEvent::Connected { peer_id, ... }) => { ... }
                    MyBehaviourEvent::Swarm(SwarmEvent::Disconnected { peer_id, ... }) => { ... }
                }
            }
            
            // 3. RPC channel (transactions from API)
            Some(tx) = rx_rpc.recv() => {
                handle_tx_proposal(&mut swarm, tx, ..., &node_state, &topic).await;
            }
            
            // 4. Consensus timeout
            _ = tokio::time::sleep(Duration::from_secs(CONSENSUS_ROUND_TIMEOUT_SECS)) => {
                check_consensus_timeout(&node_state, &tx_id);
            }
        }
    }
}
```

### Handlers de Mensajes

```rust
fn handle_gossip_message_inner(swarm, message, propagation_source, ...) {
    // 1. Try SignedVote first (new format with Ed2v219)
    if let Ok(signed_vote) = serde_json::from_slice::<SignedVote>(&message.data) {
        handle_signed_vote(...).await;  // Verify Ed25519 → handle_vote()
    }
    // 2. Try legacy NetworkMessage
    else if let Ok(net_msg) = serde_json::from_slice::<NetworkMessage>(&message.data) {
        match net_msg {
            NetworkMessage::TxProposal(tx) => handle_tx_proposal(...).await,
            NetworkMessage::Vote { tx_id, peer_id } => handle_vote(...).await,
        }
    }
    // 3. Malicious message detection
    else if message.data.starts_with(b"ATTACK") {
        handle_malicious_message(swarm, ebpf, &sender).await;
    }
}
```

### Consensus Timeout (30s)

```rust
fn check_consensus_timeout(node_state, tx_id) -> bool {
    // Check if timeout marker exists and is older than 30s
    let timeout_key = format!("consensus_timeout:{}", tx_id);
    if let Ok(Some(timeout_bytes)) = node_state.db.get(timeout_key.as_bytes()) {
        let timeout_timestamp = u64::from_be_bytes(timeout_arr);
        let now = current_timestamp();
        
        if now.saturating_sub(timeout_timestamp) > CONSENSUS_ROUND_TIMEOUT_SECS {
            // Clean up stale vote data
            let keys_to_delete = db.iter().filter(|k| k.starts_with(&format!("votes:{}:", tx_id)));
            for key in keys_to_delete { db.delete(key); }
            
            return true;  // Reset vote tracking
        }
    }
    false
}
```

---

## Peer Management

### Peer Store (RocksDB-backed)

```
Key Format                    Value              Purpose
───────────────────────────────────────────────────────────────
peer_addr:{peer_id}           Multiaddr          Peer address
peer_info:{peer_id}           PeerInfo struct    Peer metadata
peer_reputation:{peer_id}     i32                Reputation score
ip_conn:{ip}:{peer_id}        u32                Sybil counter
whitelist_peer:{peer_id}      u32 (1)            Whitelisted peer
verifying_key:{peer_id}       [u8; 32]           Ed25519 public key
```

### Sybil Connection Limit

```
Max 3 connections per IP:
ip_conn:{192.168.2.230}:{peerA} = 1  ✓
ip_conn:{192.168.2.230}:{peerB} = 1  ✓
ip_conn:{192.168.2.230}:{peerC} = 1  ✓
ip_conn:{192.168.2.230}:{peerD} = REJECTED  ✗
```

---

## Métricas P2P

| Métrica | Tipo | Descripción |
|---|---|---|
| `ebpf_node_peers_connected` | IntGauge | Peers conectados (por status) |
| `ebpf_node_messages_received_total` | IntCounter | Mensajes recibidos (por tipo) |
| `ebpf_node_messages_sent_total` | IntCounter | Mensajes enviados total |
| `ebpf_node_messages_sent_by_type_total` | IntCounter | Mensajes enviados por tipo |
| `ebpf_node_bandwidth_sent_bytes_total` | IntCounter | Bytes enviados |
| `ebpf_node_bandwidth_received_bytes_total` | IntCounter | Bytes recibidos |
| `ebpf_node_swarm_dial_errors_total` | IntCounter | Errores de dial |
| `ebpf_node_gossip_packets_trace_total` | IntCounter | Packet trace por sender+type |

---

## Referencias

- [ADR-005: libp2p Networking](../adr/005-libp2p-networking.md)
- [swarm.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/p2p/swarm.rs)
- [behaviour.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/p2p/behaviour.rs)
- [event_loop.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/p2p/event_loop.rs)
- [sync.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/p2p/sync.rs)
- [libp2p Documentation](https://docs.libp2p.io/)
- [Gossipsub 1.1 Spec](https://github.com/libp2p/specs/blob/master/pubsub/gossipsub/gossipsub-v1.1.md)
