use std::io::Cursor;
use std::path::Path;
use hytale_indexed_storage::{IndexedStorageError, IndexedStorageFile, ReadBlobError};
use crate::chunk_column_store::ChunkColumnStore;

pub enum RegionFile {
    Exists {
        file: IndexedStorageFile,
    },
    Missing
}

impl RegionFile {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<RegionFile, IndexedStorageError> {
        let file = match IndexedStorageFile::open(path) {
            Ok(file) => file,
            Err(IndexedStorageError::IoError(io_error)) => {
                return if io_error.kind() == std::io::ErrorKind::NotFound {
                    Ok(RegionFile::Missing)
                } else {
                    Err(io_error.into())
                }
            }
            Err(err) => return Err(err)
        };

        Ok(RegionFile::Exists {
            file,
        })
    }

    // toFileName(int regionX, int regionZ)
    pub fn filename_from_coords(region_x: i32, region_z: i32) -> String {
        format!("{}.{}.region.bin", region_x, region_z)
    }

    pub async fn bson(&self, blob_index: i32) -> Result<Option<bson::Document>, BsonReadError> {
        let RegionFile::Exists { file } = self else {
            return Ok(None)
        };
        let Some(blob) = file.read_blob(blob_index)? else {
            return Ok(None)
        };

        Ok(Some(bson::Document::from_reader(Cursor::new(blob))?))
    }

    pub fn get_chunk_column(&self, blob_index: i32) -> Result<Option<ChunkColumnStore>, BsonReadError> {
        let RegionFile::Exists { file } = self else {
            return Ok(None)
        };
        let blob = file.read_blob(blob_index)?;
        if let Some(blob) = blob {
            return Ok(Some(bson::de::deserialize_from_slice(&blob)?));
        };
        Ok(None)
    }
}

#[derive(thiserror::Error, Debug)]
pub enum BsonReadError {
    #[error(transparent)]
    BsonError(#[from] bson::error::Error),
    #[error(transparent)]
    ReadBlobError(#[from] ReadBlobError),
}


#[derive(thiserror::Error, Debug)]
pub enum ChunkColumnReadError {
    #[error(transparent)]
    BsonError(#[from] bson::error::Error),
    #[error(transparent)]
    ReadBlobError(#[from] ReadBlobError),
}
