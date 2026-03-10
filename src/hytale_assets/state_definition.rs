#![allow(unused)]
use serde::Deserialize;
use crate::hytale_assets::texture_def::TextureDef;

#[derive(Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct StateDefinition {
    custom_model: Option<Box<str>>,
    custom_model_texture: Option<Vec<TextureDef>>,
}
