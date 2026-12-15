#![allow(unused)]
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum TextureDef {
    Single {
        #[serde(rename = "Texture")]
        texture: String,
        #[serde(rename = "Weight")]
        weight: Option<i64>,
    },
    UpDownSides {
        #[serde(rename = "Down")]
        down: String,
        #[serde(rename = "Sides")]
        sides: String,
        #[serde(rename = "Up")]
        up: String,
        #[serde(rename = "Weight")]
        weight: Option<i64>,
    },
    All {
        #[serde(rename = "All")]
        all: String,
        #[serde(rename = "Weight")]
        weight: Option<i64>,
    },
    SidesUpDown {
        #[serde(rename = "Sides")]
        sides: String,
        #[serde(rename = "UpDown")]
        up_down: String,
        #[serde(rename = "Weight")]
        weight: Option<i64>,
    },
    UpDownNESW {
        #[serde(rename = "West")]
        west: String,
        #[serde(rename = "South")]
        south: String,
        #[serde(rename = "UpDown")]
        up_down: String,
        #[serde(rename = "North")]
        north: String,
        #[serde(rename = "East")]
        east: String,
        #[serde(rename = "Weight")]
        weight: Option<i64>,
    },
    Empty {},
}
