use std::fs::File;
use rkyv::rancor;
use rkyv::rend::i32_be;
use rkyv::{Archive, Deserialize, Portable};
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use byteorder::{BigEndian, ReadBytesExt};

const MAGIC_BYTES: &[u8] = b"HytaleIndexedStorage";
const MAGIC_OFFSET: u64 = 0;
const HEADER_LENGTH: u64 = size_of::<RawIndexedStorageHeader>() as u64;

#[derive(Clone)]
pub struct IndexedStorageFile {
    file: Arc<Mutex<File>>,
    header: IndexedStorageHeader,
}

impl IndexedStorageFile {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<IndexedStorageFile, IndexedStorageError> {
        let mut file = std::fs::OpenOptions::new().read(true).open(path)?;
        let header = Self::read_header(&mut file)?;

        if header.magic_bytes != MAGIC_BYTES {
            return Err(IndexedStorageError::InvalidMagicBytes);
        }
        let header: IndexedStorageHeader = header.into();

        Ok(IndexedStorageFile {
            file: Arc::new(Mutex::new(file)),
            header,
        })
    }

    fn lock(&'_ self) -> LockedIndexStorageFile<'_> {
        let file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
        LockedIndexStorageFile {
            file,
            header: &self.header,
        }
    }

    pub fn read_blob(&self, blob_index: i32) -> Result<Option<Box<[u8]>>, ReadBlobError> {
        if blob_index >= self.header.blob_count {
            return Err(ReadBlobError::BlobIndexOutOfBounds {
                blob_index,
                blob_count: self.header.blob_count,
            });
        }
        self.lock().read_blob(blob_index)
    }

    fn read_header(file: &mut File) -> Result<RawIndexedStorageHeader, IndexedStorageError> {
        let mut header_data = [0u8; HEADER_LENGTH as usize];
        file.seek(SeekFrom::Start(MAGIC_OFFSET))?;
        file.read_exact(&mut header_data[..])?;
        let header = rkyv::from_bytes::<RawIndexedStorageHeader, rancor::Error>(&header_data[..])?;
        Ok(header)
    }

    pub fn header(&self) -> &IndexedStorageHeader {
        &self.header
    }
}

struct LockedIndexStorageFile<'a> {
    file: MutexGuard<'a, File>,
    header: &'a IndexedStorageHeader,
}

impl LockedIndexStorageFile<'_> {
    fn read_blob(&mut self, blob_index: i32) -> Result<Option<Box<[u8]>>, ReadBlobError> {
        let Some(BlobHeader {
            src_length,
            compressed_length: _compressed_length,
        }) = self.read_blob_header(blob_index)?
        else {
            return Ok(None);
        };

        let output = Box::new_uninit_slice(src_length as usize);
        let mut output: Box<[u8]> = unsafe { output.assume_init() };

        // read_blob_header already seeked to start of compressed data so we don't need to seek here.
        let mut buff_reader = BufReader::new(&mut *self.file);

        let mut decoder = zstd::stream::read::Decoder::new(&mut buff_reader)?;

        decoder.read_exact(output.as_mut())?;

        Ok(Some(output))
    }

    fn read_first_segment_index(&mut self, blob_index: i32) -> Result<i32, ReadBlobError> {
        let blob_index_offset = (size_of::<i32>() * (blob_index as usize)) as u64;
        let seek_from = SeekFrom::Start(HEADER_LENGTH + blob_index_offset);
        self.file.seek(seek_from)?;
        Ok(self.file.read_i32::<BigEndian>()?)
    }

    fn read_blob_header(
        &mut self,
        blob_index: i32,
    ) -> Result<Option<BlobHeader>, ReadBlobError> {
        let first_segment_index = self.read_first_segment_index(blob_index)?;
        if first_segment_index == 0 {
            return Ok(None);
        }
        let mut blob_header_data = [0u8; size_of::<RawBlobHeader>()];

        self.file
            .seek(SeekFrom::Start(
                self.header.segment_position(first_segment_index),
            ))?;

        self.file.read_exact(&mut blob_header_data[..])?;

        Ok(Some(
            rkyv::from_bytes::<RawBlobHeader, rancor::Error>(&blob_header_data)?.into(),
        ))
    }
}

#[derive(Archive, Deserialize, Portable, Debug)]
#[repr(C)]
pub struct RawIndexedStorageHeader {
    magic_bytes: [u8; 20],
    version: i32_be,
    blob_count: i32_be,
    segment_size: i32_be,
}

#[derive(Debug, Clone)]
pub struct IndexedStorageHeader {
    version: i32,
    blob_count: i32,
    segment_size: i32,
}

impl From<RawIndexedStorageHeader> for IndexedStorageHeader {
    fn from(header: RawIndexedStorageHeader) -> Self {
        Self {
            version: header.version.to_native(),
            blob_count: header.blob_count.to_native(),
            segment_size: header.segment_size.to_native(),
        }
    }
}

#[allow(unused)]
impl IndexedStorageHeader {
    fn segment_position(&self, segment_index: i32) -> u64 {
        self.segment_offset(segment_index) + self.segment_base() as u64
    }

    fn segment_offset(&self, segment_index: i32) -> u64 {
        (segment_index - 1) as u64 * self.segment_size as u64
    }

    fn segment_base(&self) -> usize {
        size_of::<RawIndexedStorageHeader>() + self.blob_count as usize * size_of::<i32>()
    }

    fn required_segments(&self, data_length: usize) -> usize {
        let segment_size = self.segment_size as usize;
        data_length.div_ceil(segment_size)
    }

    pub fn version(&self) -> i32 {
        self.version
    }
}

#[derive(Archive, Deserialize, Portable, Debug)]
#[repr(C)]
pub struct RawBlobHeader {
    src_length: i32_be,
    compressed_length: i32_be,
}

pub struct BlobHeader {
    src_length: i32,
    compressed_length: i32,
}

impl From<RawBlobHeader> for BlobHeader {
    fn from(value: RawBlobHeader) -> Self {
        BlobHeader {
            src_length: value.src_length.to_native(),
            compressed_length: value.compressed_length.to_native(),
        }
    }
}

#[derive(thiserror::Error, Debug)]
pub enum IndexedStorageError {
    #[error(transparent)]
    IoError(#[from] std::io::Error),
    #[error("rkyv error: {0}")]
    RkyvError(#[from] rancor::Error),
    #[error("Invalid magic bytes")]
    InvalidMagicBytes,
}

#[derive(thiserror::Error, Debug)]
pub enum ReadBlobError {
    #[error(transparent)]
    IoError(#[from] std::io::Error),
    #[error("rkyv error: {0}")]
    RkyvError(#[from] rancor::Error),
    #[error("Failed to decompress blob. Compressed length mismatch.")]
    CompressedLengthMismatch,
    #[error("Blob index (is {blob_index}) should be < len (is {blob_count})")]
    BlobIndexOutOfBounds { blob_index: i32, blob_count: i32 },
}
