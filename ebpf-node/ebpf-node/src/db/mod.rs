//! Database module - RocksDB storage
//!
//! Almacenamiento persistente usando RocksDB con column families:
//! - blocks: Bloques completos
//! - shreds: Shreds de datos
//! - transactions: Transacciones
//! - state: Estado de cuentas
//! - nullifiers: Nullifiers ZK
//! - metadata: Metadata del sistema

pub mod rocksdb;
pub mod backup;
pub mod column_families;

// Re-exports
pub use rocksdb::*;
pub use backup::*;
pub use column_families::*;
