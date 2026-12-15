use crate::chunk_store::{ChunkColumnSection, ChunkStore};
use rocksdb::{ColumnFamilyDescriptor, DB, Options};
use std::path::Path;
use thiserror::Error;

/// Read-only access to Hytale's RocksDB chunk store.
///
/// `chunks` keys are `(x: i32 BE, z: i32 BE)`.
/// `sections` keys are `(x: i32 BE, section_y: i32 BE, z: i32 BE)`.
/// Values are BSON.
pub struct RocksDbChunkStorageProvider {
    db: DB,
}

impl RocksDbChunkStorageProvider {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        // Hytale drops unused legacy column families. The webmap only needs
        // these three.
        let descriptors = ["default", "chunks", "sections"]
            .into_iter()
            .map(|name| ColumnFamilyDescriptor::new(name, Options::default()))
            .collect::<Vec<_>>();
        let db = DB::open_cf_descriptors_read_only(&Options::default(), path, descriptors, false)?;
        Ok(Self { db })
    }

    pub fn get_chunk(&self, x: i32, z: i32) -> Result<Option<ChunkStore>, StoreError> {
        let Some(value) = self.get("chunks", &chunk_key(x, z))? else {
            return Ok(None);
        };
        Ok(Some(bson::de::deserialize_from_slice(&value)?))
    }

    pub fn get_section(
        &self,
        x: i32,
        z: i32,
        y: i32,
    ) -> Result<Option<ChunkColumnSection>, StoreError> {
        let mut key = Vec::with_capacity(12);
        key.extend_from_slice(&x.to_be_bytes());
        key.extend_from_slice(&y.to_be_bytes());
        key.extend_from_slice(&z.to_be_bytes());
        let Some(value) = self.get("sections", &key)? else {
            return Ok(None);
        };
        Ok(Some(bson::de::deserialize_from_slice(&value)?))
    }

    fn get(&self, family: &str, key: &[u8]) -> Result<Option<Vec<u8>>, StoreError> {
        let handle = self
            .db
            .cf_handle(family)
            .ok_or_else(|| StoreError::MissingColumnFamily(family.into()))?;
        Ok(self.db.get_cf(&handle, key)?)
    }
}

pub fn chunk_key(x: i32, z: i32) -> [u8; 8] {
    let mut key = [0; 8];
    key[..4].copy_from_slice(&x.to_be_bytes());
    key[4..].copy_from_slice(&z.to_be_bytes());
    key
}

#[derive(Error, Debug)]
pub enum StoreError {
    #[error(transparent)]
    RocksDb(#[from] rocksdb::Error),
    #[error(transparent)]
    Bson(#[from] bson::error::Error),
    #[error("missing column family: {0}")]
    MissingColumnFamily(String),
}
