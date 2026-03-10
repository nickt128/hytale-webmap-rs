pub struct BitFieldArr {
    bits: u32,
    array: Box<[u8]>,
    #[allow(unused)]
    len: usize,
}

impl BitFieldArr {
    pub fn new(bits: u32, len: usize) -> Self {
        if bits == 0 {
            panic!("The number of bits must be greater than zero.");
        } else if len == 0 {
            panic!("The length must be greater than zero.");
        } else {
            Self {
                bits,
                array: vec![0; len * bits as usize / 8].into_boxed_slice(),
                len,
            }
        }
    }

    pub fn get(&self, index: u32) -> u32 {
        let mut bit_index = index * self.bits;
        let end_bit_index = (index + 1) * self.bits - 1;
        let end_arr_index = end_bit_index / 8;
        let mut value = 0u32;

        let mut i = 0;
        while i < self.bits {
            let arr_index = bit_index / 8;
            let start_bit = bit_index % 8;
            if arr_index <= end_arr_index && start_bit != 7 {
                let end_bit;
                if arr_index == end_arr_index {
                    end_bit = end_bit_index % 8;
                    if start_bit == end_bit {
                        value |= (self.array[arr_index as usize] as u32 >> start_bit & 1) << i;
                    } else if start_bit == 0 && end_bit == 7 {
                        value |= (self.array[arr_index as usize] as u32) << i;
                    } else {
                        let mask = (-1i32) as u32 >> (32 - (end_bit + 1 - start_bit));
                        value |= (self.array[arr_index as usize] as u32 >> start_bit & mask) << i;
                    }
                } else {
                    end_bit = 7;
                    if start_bit == 0 {
                        value |= (self.array[arr_index as usize] as u32) << i;
                    } else {
                        let mask = (-1i32) as u32 >> (32 - (end_bit + 1 - start_bit));
                        value |= (self.array[arr_index as usize] as u32 >> start_bit & mask) << i;
                    }
                }

                let inc = end_bit - start_bit;
                i += inc;
                bit_index += inc;
            } else {
                value |= (self.array[arr_index as usize] as u32 >> start_bit & 1) << i;
            }

            i += 1;
            bit_index += 1;
        }

        value
    }

    pub fn from_array(bits: u32, len: usize, array: Box<[u8]>) -> Self {
        assert_eq!(array.len(), len * bits as usize / 8);
        Self {
            bits,
            len,
            array,
        }
    }
}
