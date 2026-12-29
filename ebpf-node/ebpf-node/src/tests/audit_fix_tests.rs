// ============================================================================
// TESTS PARA AUDITORÍA CRÍTICA - Fases 1-4
// ============================================================================
// Tests unitarios para validar las correcciones implementadas en la auditoría
// ============================================================================

#[cfg(test)]
mod port_configuration_tests {
    use crate::config::{
        get_port_from_env, DEFAULT_METRICS_PORT, DEFAULT_P2P_PORT, DEFAULT_RPC_PORT,
        DEFAULT_WS_PORT, METRICS_FALLBACK_PORT_SEQUENCE, RPC_FALLBACK_PORT_SEQUENCE,
    };

    #[test]
    fn test_default_ports_defined() {
        assert_eq!(DEFAULT_METRICS_PORT, 9090);
        assert_eq!(DEFAULT_RPC_PORT, 8080);
        assert_eq!(DEFAULT_WS_PORT, 9092);
        assert_eq!(DEFAULT_P2P_PORT, 50000);
    }

    #[test]
    fn test_fallback_ports_defined() {
        assert_eq!(METRICS_FALLBACK_PORTS, &[9091, 9092, 8080, 3000]);
        assert_eq!(RPC_FALLBACK_PORTS, &[9092, 8080, 3000, 8081]);
    }

    #[test]
    fn test_get_port_from_env_valid() {
        std::env::set_var("TEST_PORT", "3000");
        let port = get_port_from_env("TEST_PORT", 8080);
        assert_eq!(port, 3000);
        std::env::remove_var("TEST_PORT");
    }

    #[test]
    fn test_get_port_from_env_invalid() {
        std::env::set_var("TEST_PORT", "invalid");
        let port = get_port_from_env("TEST_PORT", 8080);
        assert_eq!(port, 8080); // Falls back to default
        std::env::remove_var("TEST_PORT");
    }

    #[test]
    fn test_get_port_from_env_not_set() {
        std::env::remove_var("TEST_PORT");
        let port = get_port_from_env("TEST_PORT", 9090);
        assert_eq!(port, 9090); // Uses default
    }

    #[test]
    fn test_get_port_from_env_zero() {
        std::env::set_var("TEST_PORT", "0");
        let port = get_port_from_env("TEST_PORT", 8080);
        assert_eq!(port, 0); // Accepts 0 as valid
        std::env::remove_var("TEST_PORT");
    }
}

#[cfg(test)]
mod sybil_protection_optimization_tests {
    use std::{net::Ipv4Addr, sync::Arc};

    use rocksdb::DB;
    use tempfile::TempDir;

    use crate::security::sybil::SybilProtection;

    fn create_test_db() -> Arc<DB> {
        let temp_dir = TempDir::new().unwrap();
        Arc::new(DB::open_default(temp_dir.path()).unwrap())
    }

    #[test]
    fn test_count_connections_per_ip_initial() {
        let db = create_test_db();
        let protection = SybilProtection::new(db, 3);

        let ip = Ipv4Addr::new(192, 168, 1, 1);
        let count = protection.count_connections_per_ip(&ip);
        assert_eq!(count, 0);
    }

    #[test]
    fn test_count_connections_per_ip_after_register() {
        let db = create_test_db();
        let protection = SybilProtection::new(db, 3);

        let ip = Ipv4Addr::new(192, 168, 1, 1);
        let peer_id_1 = libp2p::identity::PeerId::random();
        let peer_id_2 = libp2p::identity::PeerId::random();

        protection.register_connection(peer_id_1, &ip).unwrap();
        assert_eq!(protection.count_connections_per_ip(&ip), 1);

        protection.register_connection(peer_id_2, &ip).unwrap();
        assert_eq!(protection.count_connections_per_ip(&ip), 2);
    }

    #[test]
    fn test_count_connections_per_ip_after_unregister() {
        let db = create_test_db();
        let protection = SybilProtection::new(db, 3);

        let ip = Ipv4Addr::new(192, 168, 1, 1);
        let peer_id = libp2p::identity::PeerId::random();

        protection.register_connection(peer_id, &ip).unwrap();
        assert_eq!(protection.count_connections_per_ip(&ip), 1);

        protection.unregister_connection(peer_id, &ip).unwrap();
        assert_eq!(protection.count_connections_per_ip(&ip), 0);
    }

    #[test]
    fn test_count_connections_per_ip_multiple_ips() {
        let db = create_test_db();
        let protection = SybilProtection::new(db, 3);

        let ip_1 = Ipv4Addr::new(192, 168, 1, 1);
        let ip_2 = Ipv4Addr::new(192, 168, 1, 2);
        let peer_id = libp2p::identity::PeerId::random();

        protection.register_connection(peer_id, &ip_1).unwrap();

        assert_eq!(protection.count_connections_per_ip(&ip_1), 1);
        assert_eq!(protection.count_connections_per_ip(&ip_2), 0);
    }

    #[test]
    fn test_sybil_limit_exceeded() {
        let db = create_test_db();
        let protection = SybilProtection::new(db, 2);

        let ip = Ipv4Addr::new(192, 168, 1, 1);
        let peer_id_1 = libp2p::identity::PeerId::random();
        let peer_id_2 = libp2p::identity::PeerId::random();
        let peer_id_3 = libp2p::identity::PeerId::random();

        protection.register_connection(peer_id_1, &ip).unwrap();
        protection.register_connection(peer_id_2, &ip).unwrap();

        // Third connection should exceed limit
        let result = protection.check_ip_limit(peer_id_3, &ip);
        assert!(result.is_err());
    }

    #[test]
    fn test_whitelist_operations_optimized() {
        let db = create_test_db();
        let protection = SybilProtection::new(db, 3);

        let peer_id_1 = libp2p::identity::PeerId::random();
        let peer_id_2 = libp2p::identity::PeerId::random();
        let peer_id_3 = libp2p::identity::PeerId::random();

        // Initially empty
        assert_eq!(protection.get_whitelisted_peer_count(), 0);
        assert!(protection.get_whitelisted_peers().is_empty());

        // Add peers
        protection.add_to_whitelist(peer_id_1).unwrap();
        assert_eq!(protection.get_whitelisted_peer_count(), 1);
        assert_eq!(protection.get_whitelisted_peers().len(), 1);

        protection.add_to_whitelist(peer_id_2).unwrap();
        assert_eq!(protection.get_whitelisted_peer_count(), 2);

        protection.add_to_whitelist(peer_id_3).unwrap();
        assert_eq!(protection.get_whitelisted_peer_count(), 3);

        // Remove one peer
        protection.remove_from_whitelist(peer_id_2).unwrap();
        assert_eq!(protection.get_whitelisted_peer_count(), 2);

        let peers = protection.get_whitelisted_peers();
        assert!(peers.contains(&peer_id_1));
        assert!(!peers.contains(&peer_id_2));
        assert!(peers.contains(&peer_id_3));
    }
}

#[cfg(test)]
mod error_handling_tests {
    use std::time::SystemTime;

    use crate::config::{Transaction, NONCE_MAX_AGE_SECS};

    #[test]
    fn test_transaction_timestamp_validation() {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        // Valid transaction - recent timestamp
        let valid_tx = Transaction::new("tx-valid".to_string(), "data".to_string(), 1);
        assert!(valid_tx.is_timestamp_valid());

        // Invalid transaction - old timestamp
        let old_tx = Transaction {
            id: "tx-old".to_string(),
            hash: String::new(),
            data: "data".to_string(),
            nonce: 1,
            timestamp: now.saturating_sub(NONCE_MAX_AGE_SECS + 1),
        };
        assert!(!old_tx.is_timestamp_valid());
    }

    #[test]
    fn test_transaction_nonce_ordering() {
        let tx = Transaction::new("tx-test".to_string(), "data".to_string(), 5);
        assert_eq!(tx.nonce, 5);
        assert!(!tx.id.is_empty());
        assert!(!tx.data.is_empty());
        assert!(!tx.hash.is_empty());
    }

    #[test]
    fn test_transaction_hash_computation() {
        let tx1 = Transaction::new("tx-test".to_string(), "data".to_string(), 1);
        let tx2 = Transaction::new("tx-test".to_string(), "data".to_string(), 2);

        // Different nonces should produce different hashes
        assert_ne!(tx1.hash, tx2.hash);

        // Same inputs should produce same hash
        let tx3 = Transaction::new("tx-test".to_string(), "data".to_string(), 1);
        assert_eq!(tx1.hash, tx3.hash);
    }

    #[test]
    fn test_non_zero_timestamp_on_creation() {
        let tx = Transaction::new("tx-test".to_string(), "data".to_string(), 1);

        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        // Timestamp should be recent (within 1 second)
        let age = now.saturating_sub(tx.timestamp);
        assert!(age <= 1);
    }
}

#[cfg(test)]
mod security_constant_time_tests {
    use crate::security::{
        constant_time_compare, constant_time_compare_string, constant_time_compare_vec,
        validate_nonce_constant_time,
    };

    #[test]
    fn test_constant_time_compare_equal_values() {
        let a = b"secure_value".to_vec();
        let b = b"secure_value".to_vec();
        assert!(constant_time_compare(&a, &b));
    }

    #[test]
    fn test_constant_time_compare_different_values() {
        let a = b"secure_value".to_vec();
        let b = b"different".to_vec();
        assert!(!constant_time_compare(&a, &b));
    }

    #[test]
    fn test_constant_time_compare_same_length_different_content() {
        let a = b"abcd1234".to_vec();
        let b = b"abcd5678".to_vec();
        assert!(!constant_time_compare(&a, &b));
    }

    #[test]
    fn test_constant_time_compare_vec() {
        let a = vec![1u8, 2, 3, 4, 5];
        let b = vec![1u8, 2, 3, 4, 5];
        assert!(constant_time_compare_vec(&a, &b));

        let c = vec![1u8, 2, 3, 4, 6];
        assert!(!constant_time_compare_vec(&a, &c));
    }

    #[test]
    fn test_constant_time_compare_string() {
        assert!(constant_time_compare_string("token123", "token123"));
        assert!(!constant_time_compare_string("token123", "TOKEN123"));
        assert!(!constant_time_compare_string("token123", "token456"));
    }

    #[test]
    fn test_validate_nonce_constant_time_correct() {
        assert!(validate_nonce_constant_time(100, 100));
        assert!(validate_nonce_constant_time(0, 0));
        assert!(validate_nonce_constant_time(u64::MAX, u64::MAX));
    }

    #[test]
    fn test_validate_nonce_constant_time_incorrect() {
        assert!(!validate_nonce_constant_time(100, 101));
        assert!(!validate_nonce_constant_time(1, 0));
        assert!(!validate_nonce_constant_time(0, 1));
    }
}

#[cfg(test)]
mod optimization_benchmarks {
    use std::{net::Ipv4Addr, sync::Arc, time::Instant};

    use rocksdb::DB;
    use tempfile::TempDir;

    use crate::security::sybil::SybilProtection;

    fn create_test_db() -> Arc<DB> {
        let temp_dir = TempDir::new().unwrap();
        Arc::new(DB::open_default(temp_dir.path()).unwrap())
    }

    #[test]
    fn benchmark_count_connections_per_ip_small() {
        let db = create_test_db();
        let protection = SybilProtection::new(db, 100);
        let ip = Ipv4Addr::new(192, 168, 1, 1);

        // Register 100 connections
        for i in 0..100 {
            let peer_id = libp2p::identity::PeerId::random();
            protection.register_connection(peer_id, &ip).unwrap();
        }

        // Benchmark count operation
        let start = Instant::now();
        for _ in 0..1000 {
            let _ = protection.count_connections_per_ip(&ip);
        }
        let duration = start.elapsed();

        // Should be fast (O(1)) - less than 100ms for 1000 operations
        assert!(
            duration.as_millis() < 100,
            "count_connections_per_ip should be O(1), took: {:?}",
            duration
        );
    }

    #[test]
    fn benchmark_count_connections_per_ip_large() {
        let db = create_test_db();
        let protection = SybilProtection::new(db, 1000);
        let ip_1 = Ipv4Addr::new(192, 168, 1, 1);
        let ip_2 = Ipv4Addr::new(192, 168, 1, 2);

        // Register 1000 connections for ip_1
        for i in 0..1000 {
            let peer_id = libp2p::identity::PeerId::random();
            protection.register_connection(peer_id, &ip_1).unwrap();
        }

        // Benchmark count operation for ip_1
        let start = Instant::now();
        for _ in 0..100 {
            let count = protection.count_connections_per_ip(&ip_1);
            assert_eq!(count, 1000);
        }
        let duration = start.elapsed();

        // Should still be fast (O(1)) - less than 100ms for 100 operations
        assert!(
            duration.as_millis() < 100,
            "count_connections_per_ip should be O(1) even with 1000 connections, took: {:?}",
            duration
        );
    }

    #[test]
    fn benchmark_whitelist_operations() {
        let db = create_test_db();
        let protection = SybilProtection::new(db, 3);

        // Add 100 peers to whitelist
        let peer_ids: Vec<_> = (0..100)
            .map(|_| libp2p::identity::PeerId::random())
            .collect();

        for peer_id in &peer_ids {
            protection.add_to_whitelist(*peer_id).unwrap();
        }

        // Benchmark count operation
        let start = Instant::now();
        for _ in 0..1000 {
            let count = protection.get_whitelisted_peer_count();
            assert_eq!(count, 100);
        }
        let duration = start.elapsed();

        assert!(
            duration.as_millis() < 100,
            "get_whitelisted_peer_count should be O(1), took: {:?}",
            duration
        );

        // Benchmark get_peers operation
        let start = Instant::now();
        for _ in 0..100 {
            let peers = protection.get_whitelisted_peers();
            assert_eq!(peers.len(), 100);
        }
        let duration = start.elapsed();

        assert!(
            duration.as_millis() < 500,
            "get_whitelisted_peers should be O(1), took: {:?}",
            duration
        );
    }
}

#[cfg(test)]
mod constants_documentation_tests {
    #[test]
    fn test_port_constants_documented() {
        // These tests document what the constants represent
        assert_eq!(
            crate::config::DEFAULT_METRICS_PORT,
            9090,
            "Default Prometheus metrics server port"
        );

        assert_eq!(
            crate::config::DEFAULT_RPC_PORT,
            8080,
            "Default REST API / RPC server port"
        );

        assert_eq!(
            crate::config::DEFAULT_WS_PORT,
            9092,
            "Default WebSocket server port"
        );

        assert_eq!(
            crate::config::DEFAULT_P2P_PORT,
            50000,
            "Default P2P network communication port"
        );
    }

    #[test]
    fn test_fallback_ports_documented() {
        // Document fallback ports in order of preference
        assert_eq!(
            crate::config::METRICS_FALLBACK_PORT_SEQUENCE[0],
            9091,
            "First fallback for metrics server"
        );
        assert_eq!(
            crate::config::RPC_FALLBACK_PORT_SEQUENCE[0],
            9092,
            "First fallback for RPC server"
        );
    }
}
