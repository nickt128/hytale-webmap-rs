#![allow(unused)]
use crate::hytale_assets::texture_def::TextureDef;
use serde::Deserialize;

#[derive(Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct StateDefinition {
    custom_model: Option<Box<str>>,
    custom_model_texture: Option<Vec<TextureDef>>,
}
