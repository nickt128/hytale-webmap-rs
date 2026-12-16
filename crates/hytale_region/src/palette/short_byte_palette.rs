use crate::palette::bit_field_arr::BitFieldArr;
use byteorder::{LittleEndian, ReadBytesExt};

pub struct ShortBytePalette {
    pub keys: Box<[i16]>,
    pub array: BitFieldArr,
}

impl ShortBytePalette {
    pub fn get(&self, index: u32) -> i16 {
        let key = self.array.get(index);
        self.keys[key as usize]
    }

    pub fn deserialize<R: ReadBytesExt>(reader: &mut R) -> Result<Self, std::io::Error> {
        let keys_count = reader.read_u16::<LittleEndian>()? as usize;
        let mut keys = unsafe { Box::new_uninit_slice(keys_count).assume_init() };
        reader.read_i16_into::<LittleEndian>(&mut keys)?;
        let array_len = reader.read_u32::<LittleEndian>()? as usize;
        let mut array = unsafe { Box::new_uninit_slice(array_len).assume_init() };
        reader.read_exact(array.as_mut())?;
        Ok(Self {
            keys,
            array: BitFieldArr::from_array(10, 1024, array),
        })
    }
}
