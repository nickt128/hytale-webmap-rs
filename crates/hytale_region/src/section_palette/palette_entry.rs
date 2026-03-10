use std::sync::Arc;

#[derive(Clone)]
pub struct PaletteEntry {
    pub external_id: Arc<str>,
    pub count: u16,
}
