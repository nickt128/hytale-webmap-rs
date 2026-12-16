use crate::block_section::BlockSection;
use crate::fluid_section::FluidSection;
use crate::palette::IntBytePalette;
use byteorder::ReadBytesExt;
use serde::de::Visitor;
use serde::{Deserialize, Deserializer};
use std::io::Cursor;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ChunkStore {
    pub components: ChunkColumnComponents,
    #[serde(skip)]
    pub sections: std::collections::BTreeMap<i32, ChunkColumnSection>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ChunkColumnComponents {
    pub block_chunk: BlockChunk,
    pub heightmap_column: HeightmapColumn,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct HeightmapColumn {
    pub heightmap: TreeHeightmap,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct TreeHeightmap {
    pub top_values: Vec<i32>,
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
    #[serde(deserialize_with = "deserialize_block_chunk_data")]
    pub data: BlockChunkData,
}

pub struct BlockChunkData {
    pub needs_physics: bool,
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
        let tint = IntBytePalette::deserialize(&mut reader).map_err(serde::de::Error::custom)?;
        Ok(BlockChunkData {
            needs_physics,
            tint,
        })
    }
}
