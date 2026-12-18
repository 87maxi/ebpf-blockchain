//! Malicious message handler module
//! Handles rejection of malicious or attack messages

use std::net::Ipv4Addr;

use aya::maps::lpm_trie::Key;
use aya::Ebpf;
use tracing::{info, warn};

/// Handle malicious messages by blocking the sender IP
pub fn handle_malicious_message(
    _swarm: &mut aya::Swarm<MyBehaviour>,
    ebpf: &mut Ebpf,
    sender: &str,
) {
    warn!(
        "Malicious message detected from peer {}. Blocking IP.",
        sender
    );

    // Block a sample IP (in production, this would be the actual sender IP)
    let ip_to_block = Ipv4Addr::new(1, 2, 3, 4);
    let ip_u32 = u32::from_be_bytes(ip_to_block.octets());
    let key = Key::new(32, ip_u32);

    if let Some(map) = ebpf.map_mut("NODES_BLACKLIST") {
        if let Ok(mut blacklist) = aya::maps::LpmTrie::<_, u32, u32>::try_from(map) {
            if let Err(e) = blacklist.insert(&key, &1u32, 0) {
                warn!("Failed to block IP: {}", e);
            } else {
                info!("IP {} blocked in reactive blacklist", ip_to_block);
            }
        } else {
            error!("Failed to convert NODES_BLACKLIST to LpmTrie");
        }
    }
}
