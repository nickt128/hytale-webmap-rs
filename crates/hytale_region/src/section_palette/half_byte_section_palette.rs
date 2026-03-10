use byteorder::ReadBytesExt;
use foldhash::HashMap;
use crate::bit_util::get_nibble;
use crate::chunk_util::CHUNK_SIZE;
use crate::section_palette::{ByteSectionPalette, PaletteEntry};

pub struct HalfByteSectionPalette {
    internal_to_external: HashMap<u8, PaletteEntry>,
    // CHUNK_SIZE / 2 because half byte per voxel is used
    blocks: Box<[u8; CHUNK_SIZE / 2]>
}

impl HalfByteSectionPalette {
    pub fn get(&self, index: usize) -> &PaletteEntry {
        let key = get_nibble(&*self.blocks, index);
        &self.internal_to_external[&key]
    }

    pub fn deserialize<R: ReadBytesExt>(reader: &mut R) -> std::io::Result<Self> {
        let palette = ByteSectionPalette::read_u8_palette(reader)?;

        let mut blocks = unsafe { Box::new_uninit_slice(CHUNK_SIZE / 2).assume_init() };
        reader.read_exact(&mut blocks)?;

        Ok(HalfByteSectionPalette {
            internal_to_external: HashMap::from_iter(palette.into_iter()),
            blocks: blocks.try_into().unwrap(),
        })
    }
}
