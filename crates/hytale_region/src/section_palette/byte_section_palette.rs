use crate::chunk_util::CHUNK_SIZE;
use crate::section_palette::PaletteEntry;
use byteorder::{BigEndian as BE, ReadBytesExt};
use foldhash::HashMap;

pub struct ByteSectionPalette {
    internal_to_external: HashMap<u8, PaletteEntry>,
    blocks: Box<[u8; CHUNK_SIZE]>,
}

impl ByteSectionPalette {
    pub fn get(&self, index: usize) -> &PaletteEntry {
        let key = self.blocks[index];
        &self.internal_to_external[&key]
    }

    pub fn deserialize<R: ReadBytesExt>(reader: &mut R) -> std::io::Result<Self> {
        let palette = Self::read_u8_palette(reader)?;

        let mut blocks = unsafe { Box::new_uninit_slice(CHUNK_SIZE).assume_init() };
        reader.read_exact(&mut blocks)?;

        Ok(ByteSectionPalette {
            internal_to_external: HashMap::from_iter(palette),
            blocks: blocks.try_into().unwrap(),
        })
    }

    pub fn read_u8_palette<R: ReadBytesExt>(
        reader: &mut R,
    ) -> std::io::Result<HashMap<u8, PaletteEntry>> {
        let palette_length = reader.read_u16::<BE>()? as usize;

        let mut palette = Box::new_uninit_slice(palette_length);
        for entry in palette.iter_mut() {
            let key = reader.read_u8()?;
            let id_len = reader.read_u16::<BE>()?;
            let mut external_id = vec![0; id_len as usize];
            reader.read_exact(&mut external_id)?;
            let external_id = unsafe { str::from_utf8_unchecked(&external_id) };
            let count = reader.read_u16::<BE>()?;
            entry.write((
                key,
                PaletteEntry {
                    external_id: external_id.into(),
                    count,
                },
            ));
        }
        let palette = unsafe { palette.assume_init() };

        Ok(HashMap::from_iter(palette))
    }
}
