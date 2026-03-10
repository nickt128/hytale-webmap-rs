use crate::block_section::BlockSection;
use crate::palette::{IntBytePalette, ShortBytePalette};
use byteorder::ReadBytesExt;
use serde::de::Visitor;
use serde::{Deserialize, Deserializer};
use std::io::Cursor;
use crate::fluid_section::FluidSection;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ChunkColumnStore {
    pub components: ChunkColumnComponents,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ChunkColumnComponents {
    pub chunk_column: ChunkColumn,
    pub block_chunk: BlockChunk,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ChunkColumn {
    pub sections: Box<[ChunkColumnSection]>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ChunkColumnSection {
    pub components: SectionComponents,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
pub struct SectionComponents {
    pub fluid: FluidSection,
    pub block: BlockSection,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BlockChunk {
    pub version: i32,
    #[serde(deserialize_with = "deserialize_block_chunk_data")]
    pub data: BlockChunkData,
}

pub struct BlockChunkData {
    pub needs_physics: bool,
    pub height: ShortBytePalette,
    pub tint: IntBytePalette,
}

fn deserialize_block_chunk_data<'de, D>(deserializer: D) -> Result<BlockChunkData, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_bytes(BlockChunkDataVisitor)
}

struct BlockChunkDataVisitor;

impl<'de> Visitor<'de> for BlockChunkDataVisitor {
    type Value = BlockChunkData;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("bytes")
    }

    fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        let mut reader = Cursor::new(v);
        let needs_physics = reader.read_u8().map_err(serde::de::Error::custom)? != 0;
        let height =
            ShortBytePalette::deserialize(&mut reader).map_err(serde::de::Error::custom)?;
        let tint = IntBytePalette::deserialize(&mut reader).map_err(serde::de::Error::custom)?;
        Ok(BlockChunkData {
            needs_physics,
            height,
            tint,
        })
    }
}
