use crate::section_palette::SectionPalette;
use bit_set::BitSet;
use byteorder::ReadBytesExt;
use serde::de::Visitor;
use serde::{Deserialize, Deserializer};
use std::io::Cursor;

const LEVEL_DATA_SIZE: usize = 32 * 32 * 32 / 2;

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
pub struct FluidSection {
    #[serde(deserialize_with = "deserialize_fluid_section_data")]
    pub data: FluidSectionData,
}

#[derive(Default)]
pub struct FluidSectionData {
    pub type_palette: SectionPalette,
    pub level_data: Option<Box<[u8; LEVEL_DATA_SIZE]>>,
}

impl FluidSectionData {
    pub fn get_fluid_level(&self, index: usize) -> u8 {
        let Some(level_data) = &self.level_data else {
            return 0;
        };
        let byte_index = index >> 1;
        let byte_value = level_data[byte_index];
        byte_value >> ((index & 1) * 4) & 15
    }

    pub fn deserialize<R: ReadBytesExt>(data: &mut R) -> Result<Self, std::io::Error> {
        let type_palette = SectionPalette::deserialize(data)?;

        let has_level_data = data.read_u8()? != 0;
        let level_data = if has_level_data {
            let mut level_data = unsafe { Box::new_uninit_slice(LEVEL_DATA_SIZE).assume_init() };
            data.read_exact(&mut level_data)?;
            Some(
                level_data
                    .try_into()
                    .expect("level data is not LEVEL_DATA_SIZE bytes"),
            )
        } else {
            None
        };

        Ok(FluidSectionData {
            type_palette,
            level_data,
        })
    }
}

pub struct CombinedTickingBlock {
    pub combined_ticking_block_count: u16,
    pub combined_ticking_block: BitSet,
}

fn deserialize_fluid_section_data<'de, D>(deserializer: D) -> Result<FluidSectionData, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_bytes(FluidSectionDataVisitor)
}

struct FluidSectionDataVisitor;

impl<'de> Visitor<'de> for FluidSectionDataVisitor {
    type Value = FluidSectionData;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("bytes")
    }

    fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        FluidSectionData::deserialize(&mut Cursor::new(v)).map_err(|err| E::custom(err))
    }
}
