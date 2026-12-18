//! P2P Event Loop
//!
//! Main event loop for the P2P node, handling:
//! - Swarm event processing
//! - Gossip messages
//! - RPC transactions
//! - Periodic maintenance tasks
//!
//! This module delegates message handling to specialized handlers in the
//! `handlers` and `consensus` modules for better modularity and testability.

use std::sync::Arc;
use std::time::Duration;

use libp2p::futures::StreamExt;
use libp2p::{gossipsub, identify, mdns, request_response, swarm::SwarmEvent, Swarm};
use tokio::sync::mpsc;

use crate::config::cli::get_ip_from_multiaddr;
use crate::config::node::{get_current_timestamp, NetworkMessage, NodeState};
use crate::metrics::prometheus::*;
use crate::p2p::behaviour::{MyBehaviour, MyBehaviourEvent};
use crate::p2p::swarm::GOSSIPSUB_TOPIC;

use tracing::{error, info, warn};

/// Run the main P2P event loop
///
/// This loop handles:
/// 1. Stats updates (periodic every 10s)
/// 2. RPC transactions
/// 3. Swarm events (gossip, peers, etc.)
/// 4. Periodic maintenance tasks
pub async fn run(
    mut swarm: Swarm<MyBehaviour>,
    node_state: Arc<NodeState>,
    mut rx_rpc: mpsc::Receiver<crate::config::node::Transaction>,
    ebpf: &mut aya::Ebpf,
) -> anyhow::Result<()> {
    let mut stats_interval = tokio::time::interval(Duration::from_secs(10));
    let mut peer_save_interval = tokio::time::interval(Duration::from_secs(60));
    let mut replay_cleanup_interval = tokio::time::interval(Duration::from_secs(3600));
    let mut sync_interval = tokio::time::interval(Duration::from_secs(30));
    let mut consensus_cleanup_interval = tokio::time::interval(Duration::from_secs(300));

    info!("Starting P2P event loop");

    loop {
        tokio::select! {
            _ = stats_interval.tick() => {
                update_stats_metrics(&node_state, ebpf);
                update_security_metrics(&node_state);
            }
            Some(tx) = rx_rpc.recv() => {
                handle_rpc_transaction(&mut swarm, tx).await;
            }
            event = tokio::time::sleep(Duration::from_millis(100)) => {
                match swarm.next().await {
                    Some(event) => handle_swarm_event(event, &mut swarm, &node_state, ebpf).await,
                    None => {
                        warn!("Swarm stream ended unexpectedly");
                        break;
                    }
                }
            }
            _ = peer_save_interval.tick() => {
                save_connected_peers(&swarm);
            }
            _ = sync_interval.tick() => {
                periodic_sync(&mut swarm, &node_state).await;
            }
            _ = consensus_cleanup_interval.tick() => {
                cleanup_stale_consensus_markers(&node_state);
            }
            _ = tokio::signal::ctrl_c() => {
                info!("Exiting...");
                break;
            }
        }
    }

    Ok(())
}

/// Update periodic statistics and metrics
fn update_stats_metrics(node_state: &NodeState, ebpf: &mut aya::Ebpf) {
    UPTIME.inc();

    // Update eBPF XDP metrics
    {
        let mut ebpf_maps = crate::ebpf::maps::EbpfMaps::new(ebpf);
        let processed = ebpf_maps.total_packets_processed();
        XDP_PACKETS_PROCESSED.set(processed);

        if let Some(dropped) = ebpf_maps.dropped_packets_count().into_option() {
            XDP_PACKETS_DROPPED.set(dropped);
        }

        if let Ok(latency_stats) = ebpf_maps.latency_stats() {
            for i in 0..64 {
                if let Ok(count) = latency_stats.get(&i, 0) {
                    LATENCY_BUCKETS
                        .with_label_values(&[&i.to_string()])
                        .set(count as i64);
                }
            }
        }

        if let Ok(bl_size) = ebpf_maps.blacklist_size() {
            XDP_BLACKLIST_SIZE.set(bl_size as i64);
        }
        if let Ok(wl_size) = ebpf_maps.whitelist_size() {
            XDP_WHITELIST_SIZE.set(wl_size as i64);
        }
    }

    // Update transaction queue size
    {
        let iter = node_state.db.iterator(rocksdb::IteratorMode::Start);
        let mut pending_count: i64 = 0;
        for item in iter.take(1000) {
            if let Ok((key, _)) = item {
                if let Ok(key_str) = String::from_utf8(key.to_vec()) {
                    if key_str.starts_with("consensus_timeout:") {
                        pending_count += 1;
                    }
                }
            }
        }
        TRANSACTION_QUEUE_SIZE.set(pending_count);
    }

    // Update system and peer metrics
    crate::metrics::system::update_system_metrics();
    VALIDATOR_COUNT.set(PEERS_CONNECTED.with_label_values(&["connected"]).get());

    // Eclipse attack detection
    {
        let (risk_score, prefixes, peers) = node_state.eclipse_protection.calculate_risk_score();
        if risk_score > 70.0 {
            warn!(
                event = "eclipse_warning",
                risk_score,
                unique_prefixes = prefixes,
                connected_peers = peers,
                "High eclipse attack risk - limited peer diversity detected"
            );
        }
    }
}

/// Update security threat metrics
fn update_security_metrics(node_state: &NodeState) {
    let sybil_attempts = SYBIL_ATTEMPTS_DETECTED.get();
    let slashing_count = SLASHING_EVENTS.get();
    let replay_rejections = TRANSACTIONS_REPLAY_REJECTED.get();
    let blacklist_sz = XDP_BLACKLIST_SIZE.get();
    let double_votes = DOUBLE_VOTE_ATTEMPTS.get();

    let threat: f64 = ((sybil_attempts as f64 * 15.0)
        + (slashing_count as f64 * 25.0)
        + (replay_rejections as f64 * 10.0)
        + ((blacklist_sz as f64) / 10.0)
        + (double_votes as f64 * 20.0))
        .min(100.0);

    SECURITY_THREAT_SCORE
        .with_label_values(&["default"])
        .set(threat);
    BLACKLIST_SIZE
        .with_label_values(&["default"])
        .set(blacklist_sz as f64);
}

/// Handle RPC transaction received from API
async fn handle_rpc_transaction(
    swarm: &mut Swarm<MyBehaviour>,
    tx: crate::config::node::Transaction,
) {
    info!(event = "rpc_tx_received", tx_id = %tx.id, data = %tx.data, "Received RPC Transaction");

    let msg = NetworkMessage::TxProposal(tx);
    if let Ok(payload) = serde_json::to_vec(&msg) {
        let payload_size = payload.len();
        if let Err(e) = swarm
            .behaviour_mut()
            .gossipsub
            .publish(gossipsub::IdentTopic::new(GOSSIPSUB_TOPIC), payload)
        {
            warn!("Failed to publish via RPC: {:?}", e);
        } else {
            MESSAGES_SENT.inc();
            MESSAGES_SENT_BY_TYPE.with_label_values(&["tx"]).inc();
            BANDWIDTH_SENT.inc_by(payload_size as u64);
            TRANSACTIONS_PROCESSED.inc();
            TRANSACTIONS_BY_TYPE.with_label_values(&["transfer"]).inc();
        }
    }
}

/// Handle swarm events (gossip, peers, etc.)
async fn handle_swarm_event(
    event: SwarmEvent<MyBehaviourEvent>,
    swarm: &mut Swarm<MyBehaviour>,
    node_state: &NodeState,
    ebpf: &mut aya::Ebpf,
) {
    match event {
        SwarmEvent::Behaviour(MyBehaviourEvent::Gossipsub(gossipsub::Event::Message {
            propagation_source,
            message_id: _,
            message,
        })) => {
            super::handlers::handle_gossip_message_inner(
                swarm,
                message,
                propagation_source,
                node_state,
                &gossipsub::IdentTopic::new(GOSSIPSUB_TOPIC),
                ebpf,
            )
            .await;
        }
        SwarmEvent::NewListenAddr { address, .. } => {
            info!("Listening on {:?}", address);
        }
        SwarmEvent::ConnectionEstablished { peer_id, .. } => {
            handle_connection_established(peer_id, node_state, swarm);
        }
        SwarmEvent::ConnectionClosed {
            peer_id,
            num_established,
            ..
        } => {
            handle_connection_closed(peer_id, node_state);
            info!("Peer connection closed. Remaining: {}", num_established);
        }
        SwarmEvent::IncomingConnection { send_back_addr, .. } => {
            if let Some(ip) = get_ip_from_multiaddr(&send_back_addr) {
                ebpf_debug!("Incoming connection from IP: {}", ip);
            }
        }
        SwarmEvent::Behaviour(MyBehaviourEvent::Mdns(mdns::Event::Discovered(list))) => {
            handle_mdns_discovered(list, swarm);
        }
        SwarmEvent::Behaviour(MyBehaviourEvent::Mdns(mdns::Event::Expired(list))) => {
            handle_mdns_expired(list, swarm);
        }
        SwarmEvent::Behaviour(MyBehaviourEvent::Identify(identify::Event::Received {
            peer_id,
            info,
            ..
        })) => {
            handle_identify_received(peer_id, info, node_state, swarm);
        }
        SwarmEvent::Behaviour(MyBehaviourEvent::Kademlia(kad_event)) => {
            swarm.behaviour_mut().on_kad_event(kad_event);
        }
        SwarmEvent::Behaviour(MyBehaviourEvent::Sync(request_response::Event::Message {
            peer,
            message,
            ..
        })) => {
            crate::p2p::sync::handle_sync_message(
                swarm,
                peer,
                message,
                &node_state.db,
                &node_state.tx_ws,
            )
            .await;
        }
        _ => {}
    }
}

/// Handle new connection established
fn handle_connection_established(
    peer_id: libp2p::PeerId,
    node_state: &NodeState,
    swarm: &mut Swarm<MyBehaviour>,
) {
    info!(event = "p2p_connected", peer = %peer_id, "New peer connected");
    PEERS_CONNECTED.with_label_values(&["connected"]).inc();
    P2P_CONNECTIONS_TOTAL.inc();

    if let Some(addr) = node_state.peer_store.get_peer(peer_id) {
        if let Some(ip) = get_ip_from_multiaddr(&addr) {
            let _ = node_state
                .sybil_protection
                .register_connection(peer_id, &ip);
            let _ = node_state.sybil_protection.check_ip_limit(peer_id, &ip);
            let _ = node_state
                .eclipse_protection
                .register_peer(peer_id, &ip.to_string());
        }
    }

    swarm.behaviour_mut().gossipsub.add_explicit_peer(&peer_id);
}

/// Handle connection closed
fn handle_connection_closed(peer_id: libp2p::PeerId, node_state: &NodeState) {
    PEERS_CONNECTED.with_label_values(&["connected"]).dec();
    P2P_CONNECTIONS_CLOSED.inc();

    if let Some(addr) = node_state.peer_store.get_peer(peer_id) {
        if let Some(ip) = get_ip_from_multiaddr(&addr) {
            let _ = node_state
                .sybil_protection
                .unregister_connection(peer_id, &ip);
            let _ = node_state.eclipse_protection.unregister_peer(peer_id);
        }
    }
}

/// Handle mDNS discovery
fn handle_mdns_discovered(
    list: Vec<(libp2p::PeerId, libp2p::Multiaddr)>,
    swarm: &mut Swarm<MyBehaviour>,
) {
    for (peer_id, multiaddr) in list {
        info!("mDNS discovered a new peer: {} at {}", peer_id, multiaddr);
        let _ =
            crate::config::node::PeerStore::save_peer(&node_state.peer_store, peer_id, &multiaddr);
        swarm.behaviour_mut().gossipsub.add_explicit_peer(&peer_id);
        if let Err(e) = swarm.dial(multiaddr.clone()) {
            warn!("Failed to dial mDNS discovered peer {}: {}", peer_id, e);
        }
    }
}

/// Handle mDNS expiration
fn handle_mdns_expired(
    list: Vec<(libp2p::PeerId, libp2p::Multiaddr)>,
    swarm: &mut Swarm<MyBehaviour>,
) {
    for (peer_id, _multiaddr) in list {
        info!("mDNS discovered peer has expired: {}", peer_id);
        swarm
            .behaviour_mut()
            .gossipsub
            .remove_explicit_peer(&peer_id);
    }
}

/// Handle identify event
fn handle_identify_received(
    peer_id: libp2p::PeerId,
    info: identify::Info,
    node_state: &NodeState,
    swarm: &mut Swarm<MyBehaviour>,
) {
    info!(event = "p2p_identified", peer = %peer_id, agent = %info.agent_version, "Peer identified");

    PEERS_IDENTIFIED.inc();
    for addr in info.listen_addrs {
        let _ = crate::config::node::PeerStore::save_peer(&node_state.peer_store, peer_id, &addr);
    }

    swarm
        .behaviour_mut()
        .sync
        .send_request(&peer_id, crate::config::node::SyncRequest);
}

/// Periodically save connected peers
fn save_connected_peers(swarm: &Swarm<MyBehaviour>) {
    let connected_peers: Vec<_> = swarm.connected_peers().cloned().collect();
    PEERS_SAVED.inc_by(connected_peers.len() as u64);
}

/// Periodic sync with all connected peers
async fn periodic_sync(swarm: &mut Swarm<MyBehaviour>, node_state: &NodeState) {
    info!("Periodic sync triggered");
    let connected_peers: Vec<_> = swarm.connected_peers().cloned().collect();
    for peer in connected_peers {
        let _ = swarm
            .behaviour_mut()
            .sync
            .send_request(&peer, crate::config::node::SyncRequest);
    }
}

/// Cleanup stale consensus timeout markers
fn cleanup_stale_consensus_markers(node_state: &NodeState) {
    info!("Cleaning up stale consensus timeout markers...");

    let timeout_secs = super::consensus::timeout::CONSENSUS_ROUND_TIMEOUT_SECS;
    let iter = node_state.db.iterator(rocksdb::IteratorMode::Start);
    let keys_to_delete: Vec<Vec<u8>> = iter
        .filter_map(|item| {
            item.ok().and_then(|(k, v)| {
                if let Ok(key_str) = String::from_utf8(k.to_vec()) {
                    if key_str.starts_with("consensus_timeout:") {
                        if let Ok(timeout_bytes) = <[u8; 8]>::try_from(v.to_vec()) {
                            let timeout_timestamp = u64::from_be_bytes(timeout_bytes);
                            let now = std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .map(|d| d.as_secs())
                                .unwrap_or(0);

                            if now.saturating_sub(timeout_timestamp) > timeout_secs {
                                return Some(k.to_vec());
                            }
                        }
                    }
                }
                None
            })
        })
        .collect();

    for key in &keys_to_delete {
        let _ = node_state.db.delete(key);
    }

    if !keys_to_delete.is_empty() {
        info!(
            "Cleaned up {} stale consensus timeout markers",
            keys_to_delete.len()
        );
    }
}

/// Debug macro for internal use
#[macro_export]
// #![allow(clippy::too_many_lines)]
// Renamed to avoid conflict with tracing::debug
macro_rules! ebpf_debug {
    ($($arg:tt)*) => {
        tracing::ebpf_debug!($($arg)*)
    };
}
