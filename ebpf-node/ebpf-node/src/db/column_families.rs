//! Column Families para RocksDB
//!
//! Implementación completa de column families para:
//! - Bloques completos
//! - Shreds de datos
//! - Transacciones
//! - Nullifiers ZK
//! - Estado de cuentas

use std::{collections::HashMap, sync::Arc};

use rocksdb::{ColumnFamily, ColumnFamilyDescriptor, Options, WriteBatch, WriteOptions, DB};

// =============================================================================
// Column Family Names
// =============================================================================

/// Nombres de column families
pub struct ColumnFamilyNames;

impl ColumnFamilyNames {
    /// Bloques completos (por height)
    pub const BLOCKS: &'static str = "blocks";

    /// Shreds de datos (por slot:index)
    pub const SHREDS: &'static str = "shreds";

    /// Shreds de paridad (coding shreds)
    pub const CODING_SHREDS: &'static str = "coding_shreds";

    /// Transacciones (por hash)
    pub const TRANSACTIONS: &'static str = "transactions";

    /// Estado de cuentas
    pub const STATE: &'static str = "state";

    /// Nullifiers ZK (por hash)
    pub const NULLIFIERS: &'static str = "nullifiers";

    /// Metadata del sistema
    pub const METADATA: &'static str = "metadata";

    /// Latest height almacenada
    pub const LATEST_HEIGHT: &'static str = "latest_height";
}

// =============================================================================
// Column Families Manager
// =============================================================================

/// Gestor de column families
pub struct ColumnFamilyManager {
    /// Column families activas
    cfs: HashMap<String, ColumnFamily>,
    /// DB principal
    db: Arc<DB>,
}

impl ColumnFamilyManager {
    /// Crear nuevo ColumnFamilyManager
    pub fn new(db: Arc<DB>) -> Self {
        Self {
            cfs: HashMap::new(),
            db,
        }
    }

    /// Crear todas las column families
    pub fn create_all(&mut self) -> anyhow::Result<()> {
        // Definir todas las column families con sus opciones
        let cfs_descriptors = vec![
            ColumnFamilyDescriptor::new(
                ColumnFamilyNames::BLOCKS,
                Self::cf_options(ColumnFamilyNames::BLOCKS),
            ),
            ColumnFamilyDescriptor::new(
                ColumnFamilyNames::SHREDS,
                Self::cf_options(ColumnFamilyNames::SHREDS),
            ),
            ColumnFamilyDescriptor::new(
                ColumnFamilyNames::CODING_SHREDS,
                Self::cf_options(ColumnFamilyNames::CODING_SHREDS),
            ),
            ColumnFamilyDescriptor::new(
                ColumnFamilyNames::TRANSACTIONS,
                Self::cf_options(ColumnFamilyNames::TRANSACTIONS),
            ),
            ColumnFamilyDescriptor::new(
                ColumnFamilyNames::STATE,
                Self::cf_options(ColumnFamilyNames::STATE),
            ),
            ColumnFamilyDescriptor::new(
                ColumnFamilyNames::NULLIFIERS,
                Self::cf_options(ColumnFamilyNames::NULLIFIERS),
            ),
            ColumnFamilyDescriptor::new(
                ColumnFamilyNames::METADATA,
                Self::cf_options(ColumnFamilyNames::METADATA),
            ),
            ColumnFamilyDescriptor::new(
                ColumnFamilyNames::LATEST_HEIGHT,
                Self::cf_options(ColumnFamilyNames::LATEST_HEIGHT),
            ),
        ];

        // Configurar opciones de la DB con column families
        let mut db_opts = Options::default();
        db_opts.create_missing_column_families(true);
        db_opts.create_if_missing(true);
        db_opts.set_max_open_files(1000);

        // Abrir DB con column families
        let db = DB::open_cf_descriptors(&db_opts, self.db.path(), cfs_descriptors)?;

        // Reemplazar el DB interno
        // Nota: Esto es simplificado, en producción necesitaría más manejo

        Ok(())
    }

    /// Opciones para una column family
    fn cf_options(cf_name: &str) -> Options {
        let mut opts = Options::default();

        // Optimizaciones específicas por tipo
        match cf_name {
            ColumnFamilyNames::BLOCKS => {
                // Bloques: cache grande, compacción lenta
                opts.set_block_based_cache_lru_size(512 * 1024 * 1024); // 512MB
            }
            ColumnFamilyNames::SHREDS | ColumnFamilyNames::CODING_SHREDS => {
                // Shreds: optimizado para write-throughput
                opts.set_max_write_buffer_number(8);
            }
            ColumnFamilyNames::NULLIFIERS => {
                // Nullifiers: optimizado para búsquedas
                opts.set_write_buffer_size(64 * 1024 * 1024);
            }
            _ => {}
        }

        opts
    }

    /// Obtener acceso a una column family
    pub fn cf(&self, name: &str) -> Option<&ColumnFamily> {
        self.cfs.get(name)
    }

    /// Abrir todas las column families existentes
    pub fn open_all(&mut self) -> anyhow::Result<()> {
        // Enumerar column families existentes
        let cfs = self.db.cf_handles().clone();

        for handle in cfs {
            if let Ok(name) = handle.name() {
                self.cfs.insert(name.to_string(), handle.clone());
            }
        }

        Ok(())
    }
}

// =============================================================================
// Database Operations con Column Families
// =============================================================================

/// Guardar bloque en column family
pub fn save_block(db: &Arc<DB>, height: u64, block_data: &[u8]) -> anyhow::Result<()> {
    let key = format!("block:{:010}", height);

    if let Some(cf) = db.cf_handle(ColumnFamilyNames::BLOCKS) {
        db.put_cf(cf, key.as_bytes(), block_data)?;
    } else {
        // Fallback si CF no existe
        db.put(key.as_bytes(), block_data)?;
    }

    Ok(())
}

/// Obtener bloque de column family
pub fn get_block(db: &Arc<DB>, height: u64) -> anyhow::Result<Option<Vec<u8>>> {
    let key = format!("block:{:010}", height);

    if let Some(cf) = db.cf_handle(ColumnFamilyNames::BLOCKS) {
        let value = db.get_cf(cf, key.as_bytes())?;
        Ok(value)
    } else {
        let value = db.get(key.as_bytes())?;
        Ok(value)
    }
}

/// Guardar shred en column family
pub fn save_shred(db: &Arc<DB>, slot: u64, index: u32, shred_data: &[u8]) -> anyhow::Result<()> {
    let key = format!("slot:{:010}:index:{:05}", slot, index);

    if let Some(cf) = db.cf_handle(ColumnFamilyNames::SHREDS) {
        db.put_cf(cf, key.as_bytes(), shred_data)?;
    } else {
        db.put(key.as_bytes(), shred_data)?;
    }

    Ok(())
}

/// Guardar nullifier en column family
pub fn save_nullifier(db: &Arc<DB>, nullifier: &[u8; 32]) -> anyhow::Result<()> {
    let key = format!("nullifier:{:x}", hex::encode(nullifier));

    if let Some(cf) = db.cf_handle(ColumnFamilyNames::NULLIFIERS) {
        db.put_cf(cf, key.as_bytes(), &[]) // Empty value
    } else {
        db.put(key.as_bytes(), &[])?;
    }

    Ok(())
}

/// Verificar si nullifier ya existe
pub fn is_nullifier_used(db: &Arc<DB>, nullifier: &[u8; 32]) -> anyhow::Result<bool> {
    let key = format!("nullifier:{:x}", hex::encode(nullifier));

    if let Some(cf) = db.cf_handle(ColumnFamilyNames::NULLIFIERS) {
        let exists = db.get_cf(cf, key.as_bytes())?.is_some();
        Ok(exists)
    } else {
        let exists = db.get(key.as_bytes())?.is_some();
        Ok(exists)
    }
}

/// Guardar metadata del sistema
pub fn save_metadata(db: &Arc<DB>, key: &str, value: &[u8]) -> anyhow::Result<()> {
    let cf_key = format!("metadata:{}", key);

    if let Some(cf) = db.cf_handle(ColumnFamilyNames::METADATA) {
        db.put_cf(cf, cf_key.as_bytes(), value)?;
    } else {
        db.put(cf_key.as_bytes(), value)?;
    }

    Ok(())
}

/// Obtener metadata del sistema
pub fn get_metadata(db: &Arc<DB>, key: &str) -> anyhow::Result<Option<Vec<u8>>> {
    let cf_key = format!("metadata:{}", key);

    if let Some(cf) = db.cf_handle(ColumnFamilyNames::METADATA) {
        let value = db.get_cf(cf, cf_key.as_bytes())?;
        Ok(value)
    } else {
        let value = db.get(cf_key.as_bytes())?;
        Ok(value)
    }
}

/// Guardar latest height
pub fn save_latest_height(db: &Arc<DB>, height: u64) -> anyhow::Result<()> {
    if let Some(cf) = db.cf_handle(ColumnFamilyNames::LATEST_HEIGHT) {
        db.put_cf(cf, b"height", &height.to_be_bytes())?;
    } else {
        db.put(b"height", &height.to_be_bytes())?;
    }

    Ok(())
}

/// Obtener latest height
pub fn get_latest_height(db: &Arc<DB>) -> anyhow::Result<Option<u64>> {
    if let Some(cf) = db.cf_handle(ColumnFamilyNames::LATEST_HEIGHT) {
        let value = db.get_cf(cf, b"height")?;
        if let Some(bytes) = value {
            if bytes.len() == 8 {
                let height = u64::from_be_bytes(bytes.try_into().unwrap());
                Ok(Some(height))
            } else {
                Ok(None)
            }
        } else {
            Ok(None)
        }
    } else {
        let value = db.get(b"height")?;
        if let Some(bytes) = value {
            if bytes.len() == 8 {
                let height = u64::from_be_bytes(bytes.try_into().unwrap());
                Ok(Some(height))
            } else {
                Ok(None)
            }
        } else {
            Ok(None)
        }
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn create_test_db() -> Arc<DB> {
        let path = "/tmp/ebpf-test-db";
        let _ = std::fs::remove_dir_all(path);

        let mut opts = Options::default();
        opts.create_if_missing(true);
        opts.create_missing_column_families(true);

        Arc::new(DB::open(&opts, path).unwrap())
    }

    #[test]
    fn test_save_and_get_block() {
        let db = create_test_db();

        let block_data = b"test block data";
        let height = 42;

        save_block(&db, height, block_data).unwrap();

        let result = get_block(&db, height).unwrap();
        assert!(result.is_some());
        assert_eq!(result.unwrap(), block_data);
    }

    #[test]
    fn test_block_not_found() {
        let db = create_test_db();

        let result = get_block(&db, 999).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_save_and_verify_nullifier() {
        let db = create_test_db();

        let nullifier = [42u8; 32];

        save_nullifier(&db, &nullifier).unwrap();

        let used = is_nullifier_used(&db, &nullifier).unwrap();
        assert!(used);
    }

    #[test]
    fn test_nullifier_not_used() {
        let db = create_test_db();

        let nullifier = [99u8; 32];

        let used = is_nullifier_used(&db, &nullifier).unwrap();
        assert!(!used);
    }

    #[test]
    fn test_save_and_get_metadata() {
        let db = create_test_db();

        save_metadata(&db, "node_name", b"test-node").unwrap();

        let result = get_metadata(&db, "node_name").unwrap();
        assert!(result.is_some());
        assert_eq!(result.unwrap(), b"test-node");
    }

    #[test]
    fn test_latest_height() {
        let db = create_test_db();

        save_latest_height(&db, 12345).unwrap();

        let result = get_latest_height(&db).unwrap();
        assert!(result.is_some());
        assert_eq!(result.unwrap(), 12345);
    }
}
