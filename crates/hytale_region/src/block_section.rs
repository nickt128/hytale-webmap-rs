use crate::section_palette::SectionPalette;
use bit_set::BitSet;
use byteorder::{BigEndian, ReadBytesExt};
use serde::de::Visitor;
use serde::{Deserialize, Deserializer};
use std::io::Cursor;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BlockSection {
    pub version: i32,
    #[serde(deserialize_with = "deserialize_block_section_data")]
    pub data: BlockSectionData,
}

impl Default for BlockSection {
    fn default() -> Self {
        Self {
            version: 6,
            data: Default::default(),
        }
    }
}

pub struct BlockSectionData {
    pub block_migration_version: i32,
    pub chunk_section: SectionPalette,
    pub combined_ticking_block: Option<CombinedTickingBlock>,
}

impl Default for BlockSectionData {
    fn default() -> Self {
        Self {
            block_migration_version: 10,
            chunk_section: SectionPalette::EmptySectionPalette,
            combined_ticking_block: None,
        }
    }
}

type BE = BigEndian;

impl BlockSectionData {
    pub fn deserialize<R: ReadBytesExt>(data: &mut R) -> Result<Self, std::io::Error> {
        let block_migration_version = data.read_i32::<BE>()?;
        let chunk_section = SectionPalette::deserialize(data)?;

        let combined_ticking_block = if !chunk_section.is_empty() {
            let combined_ticking_block_count = data.read_u16::<BE>()?;
            let bitset_len = data.read_u16::<BE>()?;
            let mut buffer = unsafe {
                Box::new_uninit_slice(bitset_len as usize * size_of::<u64>()).assume_init()
            };
            for chunk in buffer.as_chunks_mut::<{ size_of::<u64>() }>().0 {
                let long = data.read_u64::<BE>()?;
                chunk.copy_from_slice(&long.to_le_bytes());
            }
            Some(CombinedTickingBlock {
                combined_ticking_block_count,
                combined_ticking_block: BitSet::from_bytes(&buffer),
            })
        } else {
            None
        };

        Ok(BlockSectionData {
            block_migration_version,
            chunk_section,
            combined_ticking_block,
        })
    }
}

pub struct CombinedTickingBlock {
    pub combined_ticking_block_count: u16,
    pub combined_ticking_block: BitSet,
}

fn deserialize_block_section_data<'de, D>(deserializer: D) -> Result<BlockSectionData, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_bytes(BlockSectionDataVisitor)
}

struct BlockSectionDataVisitor;

impl<'de> Visitor<'de> for BlockSectionDataVisitor {
    type Value = BlockSectionData;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("bytes")
    }

    fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        BlockSectionData::deserialize(&mut Cursor::new(v)).map_err(|err| E::custom(err))
    }
}
