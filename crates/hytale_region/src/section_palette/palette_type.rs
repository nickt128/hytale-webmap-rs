use rkyv::{Archive, Deserialize};

#[derive(Archive, Deserialize)]
#[repr(u8)]
pub enum PaletteType {
    Empty,
    HalfByte,
    Byte,
    Short,
}
