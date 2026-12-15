use crate::palette::bit_field_arr::BitFieldArr;
use byteorder::{LittleEndian as LE, ReadBytesExt};

pub struct IntBytePalette {
    pub keys: Box<[i32]>,
    pub array: BitFieldArr,
}

impl IntBytePalette {
    pub fn get(&self, index: u32) -> i32 {
        let key = self.array.get(index);
        self.keys[key as usize]
    }

    pub fn deserialize<R: ReadBytesExt>(reader: &mut R) -> Result<Self, std::io::Error> {
        let count = reader.read_u16::<LE>()? as usize;
        let mut keys = unsafe { Box::new_uninit_slice(count).assume_init() };
        reader.read_i32_into::<LE>(&mut keys)?;
        let array_len = reader.read_u32::<LE>()? as usize;
        let mut array = unsafe { Box::new_uninit_slice(array_len).assume_init() };
        reader.read_exact(&mut array)?;
        Ok(IntBytePalette {
            keys,
            array: BitFieldArr::from_array(10, 1024, array),
        })
    }
}
