//! XDP program implementation

use core::mem;

use aya_ebpf::{bindings::xdp_action, macros::xdp, maps::lpm_trie::Key, programs::XdpContext};

// Import shared maps from the programs module
use crate::programs::maps::{NODES_BLACKLIST, NODES_WHITELIST};

// Define Ethernet header structure
#[repr(C)]
struct EthHdr {
    dst: [u8; 6],
    src: [u8; 6],
    ether_type: u16,
}

// Define IPv4 header structure
#[repr(C)]
struct Ipv4Hdr {
    version_ihl: u8,
    dscp_ecn: u8,
    total_length: u16,
    identification: u16,
    flags_fragment: u16,
    ttl: u8,
    protocol: u8,
    checksum: u16,
    src_addr: [u8; 4],
    dst_addr: [u8; 4],
}

// EtherType values
const ETHERTYPE_IP: u16 = 0x0800; // IPv4

#[xdp]
pub fn ebpf_node(ctx: XdpContext) -> u32 {
    match try_ebpf_node(ctx) {
        Ok(ret) => ret,
        Err(_) => xdp_action::XDP_ABORTED,
    }
}

#[inline(always)]
unsafe fn ptr_at<T>(ctx: &XdpContext, offset: usize) -> Result<*const T, ()> {
    let start = ctx.data();
    let end = ctx.data_end();
    let len = mem::size_of::<T>();

    if start + offset + len > end {
        return Err(());
    }

    Ok((start + offset) as *const T)
}

/// Convert [u8; 4] in network byte order (big-endian) to host u32
#[inline(always)]
fn bytes_to_u32(b: [u8; 4]) -> u32 {
    u32::from_be_bytes(b)
}

fn try_ebpf_node(ctx: XdpContext) -> Result<u32, ()> {
    let ethhdr: *const EthHdr = unsafe { ptr_at(&ctx, 0)? };
    let ether_type = unsafe { (*ethhdr).ether_type };
    match ether_type {
        ETHERTYPE_IP => {} // IPv4
        _ => return Ok(xdp_action::XDP_PASS),
    }

    let ipv4hdr: *const Ipv4Hdr = unsafe { ptr_at(&ctx, mem::size_of::<EthHdr>())? };
    let source_addr_bytes: [u8; 4] = unsafe { (*ipv4hdr).src_addr };
    // Convert from network byte order (big-endian) to host byte order
    let source_addr = bytes_to_u32(source_addr_bytes);

    // SECURITY: Whitelist XDP - Preventive filtering
    // First check if the source IP is in the blacklist (reactive - detected malicious)
    let blacklist_key = Key::<u32>::new(32, source_addr);
    if NODES_BLACKLIST.get(&blacklist_key).is_some() {
        // ⚠️ Ringbuf disabled - drop packet without event logging
        //       For real-time monitoring: implement PerfBuffer (kprobemap) for async events
        //       Status: PACKET_DROPPED_BLACKLIST_NO_EVENT_LOG
        return Ok(xdp_action::XDP_DROP);
    }

    // Then check if the source IP is in the whitelist (preventive - trusted)
    // If NOT in whitelist, drop the packet
    let whitelist_key = Key::<u32>::new(32, source_addr);
    if NODES_WHITELIST.get(&whitelist_key).is_none() {
        // IP not in whitelist - drop packet
        // ⚠️ Ringbuf disabled - drop packet without event logging
        //       Status: PACKET_DROPPED_NO_WHITELIST_NO_EVENT_LOG
        return Ok(xdp_action::XDP_DROP);
    }

    // IP is in whitelist and not in blacklist - allow
    // ⚠️ Ringbuf disabled - pass packet without event logging
    //       Status: PACKET_ALLOWED_NO_EVENT_LOG
    Ok(xdp_action::XDP_PASS)
}
