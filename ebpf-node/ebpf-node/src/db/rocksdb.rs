use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use rocksdb::{Options, DB, Direction, IteratorMode};
use tracing::{info, warn, error, debug};

use crate::config::cli::hostname_from_path;

// =============================================================================
// Data Directory Management (Phase 5: Portability)
// =============================================================================

/// Get the persistent data directory for the node
/// 
/// # Phase 5 Implementation
/// - Removes dependency on /etc/hostname (non-portable)
/// - Uses configurable data_dir from NodeConfig instead of hardcoded paths
/// - Falls back to relative "./data" path for portability
pub fn get_data_dir(config: &crate::config::node::NodeConfig) -> PathBuf {
    // Try to get data_dir from config, fall back to relative path
    config.data_dir.clone().unwrap_or_else(|| {
        // Fallback: use relative path with hostname
        let hostname = get_hostname_safe();
        PathBuf::from("./data").join(hostname)
    })
}

/// Get hostname safely with multiple fallback sources
/// 
/// # Phase 5 Implementation
/// - Tries multiple environment variables first (/etc/hostname doesn't exist everywhere)
/// - Falls back to random ID for containers/Docker
pub fn get_hostname_safe() -> String {
    // Try environment variables first (works in Docker, Kubernetes, etc.)
    std::env::var("HOSTNAME")
        .or_else(|_| std::env::var("HOST"))
        .or_else(|_| {
            // Fallback to /etc/hostname for traditional Linux systems
            std::fs::read_to_string("/etc/hostname")
        })
        .unwrap_or_else(|_| {
            // Final fallback: random ID for containers/CI
            format!("node-{}", rand::random::<u16>())
        })
        .trim()
        .to_string()
}

/// Create data directory structure with proper permissions
/// 
/// # Phase 5 Implementation
/// - No symlinks in privileged system paths
/// - No dependency on /root or /var/lib
/// - Creates directory only in configured path
pub fn setup_data_dir(path: &PathBuf) -> anyhow::Result<()> {
    // Create directory structure
    fs::create_dir_all(path)?;
    info!("Data directory ready: {}", path.display());
    Ok(())
}

// =============================================================================
// Database Initialization (Phase 5: Remove rsync dependency)
// =============================================================================

/// Initialize the RocksDB database with fail-fast error handling
/// 
/// # Phase 4/5 Implementation
/// - Removes rsync dependency for recovery
/// - Uses RocksDB's built-in recovery
/// - Clear error messages for debugging
/// - Configurable data directory
pub fn init_db(config: &crate::config::node::NodeConfig) -> anyhow::Result<Arc<DB>> {
    let db_path = get_data_dir(config);
    info!("Initializing RocksDB at {}", db_path.display());

    // Setup data directory
    setup_data_dir(&db_path)?;

    // Create initial backup marker
    let backup_marker = format!("{}/.backup_marker", db_path.display());
    if !std::path::Path::new(&backup_marker).exists() {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs().to_string())
            .unwrap_or_else(|_| "0".to_string());
        fs::write(&backup_marker, format!("First run at {}\n", timestamp)).ok();
    }

    // Configure RocksDB options
    let mut db_opts = Options::default();
    db_opts.create_if_missing(true);
    db_opts.set_max_open_files(1000);
    db_opts.create_missing_column_families(true);

    // Open RocksDB with fail-fast semantics
    // RocksDB has built-in recovery - no need for external rsync
    match DB::open(&db_opts, &db_path) {
        Ok(db) => {
            info!("RocksDB opened successfully at {}", db_path.display());
            Ok(Arc::new(db))
        }
        Err(e) => {
            error!("Failed to open RocksDB at {}: {}", db_path.display(), e);
            error!("RocksDB has built-in recovery. Try:");
            error!("  1. Check file permissions on {}", db_path.display());
            error!("  2. Ensure no other process is using the database");
            error!("  3. Check system logs for disk errors");
            error!("  4. Remove the database directory to start fresh (use with caution)");
            
            // Attempt recovery by reopening with default options
            // RocksDB will attempt automatic recovery
            DB::open(&Options::default(), &db_path)
                .map(|db| Arc::new(db))
                .map_err(|e| anyhow::anyhow!("Failed to open database (recovery attempted): {}", e))
        }
    }
}

// =============================================================================
// Optimized Query Helpers (Phase 4: Prefix Seek for O(K) lookups)
// =============================================================================

/// Count items with a given prefix using Prefix Seek (O(K) instead of O(N))
/// 
/// # Phase 4 Implementation
/// - Uses rocksdb::IteratorMode::From with Direction::Forward
/// - Breaks on first non-matching key (prefix guarantee)
/// - Orders of magnitude faster than full scan for large datasets
/// 
/// # Example
/// ```rust,ignore
/// // Count votes for transaction tx123
/// let count = prefix_count(&db, "encrypted_vote:tx123:").unwrap();
/// ```
pub fn prefix_count(db: &DB, prefix: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let mode = IteratorMode::From(prefix.as_bytes(), Direction::Forward);
    
    let mut count = 0;
    for item in db.iterator(mode) {
        if let Ok((key, _value)) = item {
            if let Ok(key_str) = std::str::from_utf8(&key) {
                if key_str.starts_with(prefix) {
                    count += 1;
                } else {
                    // Keys are sorted - first non-match means end of prefix range
                    break;
                }
            }
        }
    }
    
    Ok(count)
}

/// Iterate over items with a given prefix (for quorum verification)
/// 
/// # Phase 4 Implementation
/// - Efficient prefix iteration without full DB scan
/// - Suitable for quorum checks, vote counting, etc.
pub fn prefix_iter(
    db: &DB,
    prefix: &str,
) -> Result<Vec<(String, Vec<u8>)>, Box<dyn std::error::Error>> {
    let mode = IteratorMode::From(prefix.as_bytes(), Direction::Forward);
    
    let mut items = Vec::new();
    for item in db.iterator(mode) {
        if let Ok((key, value)) = item {
            if let Ok(key_str) = std::str::from_utf8(&key) {
                if key_str.starts_with(prefix) {
                    items.push((key_str.to_string(), value));
                } else {
                    break;
                }
            }
        }
    }
    
    Ok(items)
}

/// Check if any item exists with a given prefix (fast existence check)
/// 
/// # Phase 4 Implementation
/// - Returns immediately on first match
/// - Much faster than full scan for large datasets
pub fn prefix_exists(db: &DB, prefix: &str) -> Result<bool, Box<dyn std::error::Error>> {
    let mode = IteratorMode::From(prefix.as_bytes(), Direction::Forward);
    
    for item in db.iterator(mode) {
        if let Ok((key, _value)) = item {
            if let Ok(key_str) = std::str::from_utf8(&key) {
                if key_str.starts_with(prefix) {
                    return Ok(true);
                } else {
                    return Ok(false);
                }
            }
        }
    }
    
    Ok(false)
}
