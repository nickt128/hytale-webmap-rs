pub fn get_nibble(data: &[u8], idx: usize) -> u8 {
    let field_idx = idx >> 1;
    let mut val = data[field_idx];
    let i = idx & 1;
    val >>= (i ^ 1) << 2;
    val & 15
}
