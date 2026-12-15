mod byte_section_palette;
mod half_byte_section_palette;
mod palette_entry;
mod short_section_palette;

use crate::chunk_util::CHUNK_SIZE;
pub use byte_section_palette::*;
use byteorder::ReadBytesExt;
pub use half_byte_section_palette::*;
pub use palette_entry::*;
pub use short_section_palette::*;
use std::io::ErrorKind;
use std::sync::LazyLock;

#[derive(Default)]
#[repr(u8)]
pub enum SectionPalette {
    #[default]
    EmptySectionPalette,
    HalfByteSectionPalette(HalfByteSectionPalette),
    ByteSectionPalette(ByteSectionPalette),
    ShortSectionPalette(ShortSectionPalette),
}

static EMPTY_PALETTE_ENTRY: LazyLock<PaletteEntry> = LazyLock::new(|| PaletteEntry {
    external_id: "Empty".into(),
    count: CHUNK_SIZE as u16,
});

impl SectionPalette {
    pub fn deserialize<R: ReadBytesExt>(data: &mut R) -> std::io::Result<Self> {
        let variant = data.read_u8()?;
        match variant {
            0 => Ok(Self::EmptySectionPalette),
            1 => Ok(Self::HalfByteSectionPalette(
                HalfByteSectionPalette::deserialize(data)?,
            )),
            2 => Ok(Self::ByteSectionPalette(ByteSectionPalette::deserialize(
                data,
            )?)),
            3 => Ok(Self::ShortSectionPalette(ShortSectionPalette::deserialize(
                data,
            )?)),
            v => Err(std::io::Error::new(
                ErrorKind::InvalidData,
                format!("Unknown palette variant: {v}"),
            )),
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Self::EmptySectionPalette)
    }

    pub fn get(&self, index: usize) -> &PaletteEntry {
        match self {
            SectionPalette::EmptySectionPalette => &EMPTY_PALETTE_ENTRY,
            SectionPalette::HalfByteSectionPalette(palette) => palette.get(index),
            SectionPalette::ByteSectionPalette(palette) => palette.get(index),
            SectionPalette::ShortSectionPalette(palette) => palette.get(index),
        }
    }
}
