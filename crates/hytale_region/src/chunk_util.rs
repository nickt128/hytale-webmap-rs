pub const CHUNK_SIZE: usize = 32 * 32 * 32;

pub fn index_chunk(x: i32, z: i32) -> i64 {
    ((x as i64) << 32) | ((z as i64) & 0xFFFF_FFFF)
}

pub fn index_column(x: i32, z: i32) -> i32 {
   (z & 31) << 5 | x & 31
}


pub fn index_block(x: i32, y: i32, z: i32) -> usize {
    ((y & 31) << 10 | (z & 31) << 5 | x & 31) as usize
}
