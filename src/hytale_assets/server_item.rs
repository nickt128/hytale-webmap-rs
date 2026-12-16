#![allow(unused)]
use crate::hytale_assets::block_type::BlockType;
use crate::hytale_assets::texture_def::TextureDef;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ServerItem {
    pub parent: Option<String>,
    pub block_type: Option<BlockType>,
}
