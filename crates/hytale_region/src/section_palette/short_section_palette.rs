use byteorder::ReadBytesExt;
use crate::chunk_util::CHUNK_SIZE;
use crate::section_palette::PaletteEntry;
use foldhash::HashMap;
use byteorder::BigEndian as BE;

pub struct ShortSectionPalette {
    internal_to_external: HashMap<u16, PaletteEntry>,
    blocks: Box<[u16; CHUNK_SIZE]>,
}

impl ShortSectionPalette {
    pub fn get(&self, index: usize) -> &PaletteEntry {
        let key = self.blocks[index];
        &self.internal_to_external[&key]
    }

    pub fn deserialize<R: ReadBytesExt>(reader: &mut R) -> std::io::Result<Self> {
        let palette_length = reader.read_u16::<BE>()? as usize;

        let mut palette = Box::new_uninit_slice(palette_length);
        for entry in palette.iter_mut() {
            let key = reader.read_u16::<BE>()?;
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

        let mut blocks = Box::new_uninit_slice(CHUNK_SIZE);
        for entry in blocks.iter_mut() {
            entry.write(reader.read_u16::<BE>()?);
        }

        let blocks = unsafe { blocks.assume_init() };

        Ok(ShortSectionPalette {
            internal_to_external: HashMap::from_iter(palette.into_iter()),
            blocks: blocks.try_into().unwrap(),
        })
    }
}
