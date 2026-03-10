#![allow(unused)]

use foldhash::HashMap;
use crate::hytale_assets::texture_def::TextureDef;
use serde::Deserialize;
use crate::hytale_assets::state_definition::StateDefinition;

#[derive(Deserialize)]
#[serde(tag = "DrawType")]
pub enum BlockType {
    Cube(BlockTypeCube),
    CubeWithModel(BlockTypeCubeWithModel),
    Model(BlockTypeCustomModel),
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BlockTypeCubeWithModel {
    pub material: Option<Material>,
    pub textures: Vec<TextureDef>,
    pub custom_model_texture: Vec<TextureDef>,
    pub custom_model_scale: Option<f32>,
    pub tint_up: Option<Vec<String>>,
    pub biome_tint_up: Option<i32>,
    pub biome_tint: Option<i32>,
    pub state: Option<State>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BlockTypeCube {
    pub material: Option<Material>,
    pub textures: Vec<TextureDef>,
    pub tint_up: Option<Vec<String>>,
    pub biome_tint_up: Option<i32>,
    pub biome_tint: Option<i32>,
    pub state: Option<State>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BlockTypeCustomModel {
    pub material: Option<Material>,
    pub custom_model_texture: Vec<TextureDef>,
    pub custom_model_scale: Option<f32>,
    pub biome_tint_up: Option<i32>,
    pub biome_tint: Option<i32>,
    pub state: Option<State>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum Material {
    Solid,
    Empty,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct State {
    pub definitions: HashMap<Box<str>, StateDefinition>,
}

impl BlockType {
    pub fn get_state(&self) -> Option<&State> {
        match self {
            BlockType::Cube(c) => c.state.as_ref(),
            BlockType::CubeWithModel(c) => c.state.as_ref(),
            BlockType::Model(m) => m.state.as_ref(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialize() {
        let block_type: BlockType = serde_json::from_str(TEST_CUBE_JSON).unwrap();
        assert!(matches!(block_type, BlockType::Cube(_)));
        let block_type: BlockType = serde_json::from_str(TEST_CUBE_WITH_MODEL_JSON).unwrap();
        assert!(matches!(block_type, BlockType::CubeWithModel(_)));
        let block_type: BlockType = serde_json::from_str(TEST_MODEL_JSON).unwrap();
        assert!(matches!(block_type, BlockType::Model(_)));
    }

    static TEST_CUBE_JSON: &str = r###"{
    "DrawType": "Cube",
    "Material": "Solid",
    "HitboxType": "Full",
    "Flags": {},
    "VariantRotation": "Pipe",
    "Gathering": {
      "Breaking": {
        "GatherType": "Rocks"
      }
    },
    "BlockParticleSetId": "Stone",
    "Textures": [
      {
        "Weight": 1,
        "Sides": "BlockTextures/Bone_Side.png",
        "UpDown": "BlockTextures/Bone_Top.png"
      }
    ],
    "BlockSoundSetId": "Bone",
    "ParticleColor": "#dccd97"
  }"###;

    static TEST_CUBE_WITH_MODEL_JSON: &str = r###"{
    "Material": "Solid",
    "DrawType": "CubeWithModel",
    "CustomModel": "Resources/Ores/Ore_Large.blockymodel",
    "CustomModelTexture": [
      {
        "Texture": "Resources/Ores/Ore_Textures/Gold.png",
        "Weight": 1
      }
    ],
    "Group": "Stone",
    "Flags": {},
    "RandomRotation": "YawStep90",
    "Gathering": {
      "Breaking": {
        "GatherType": "Rocks",
        "DropList": {
          "Container": {
            "Type": "Multiple",
            "Containers": [
              {
                "Type": "Single",
                "Item": { "ItemId": "Ore_Gold" }
              },
              {
                "Type": "Single",
                "Item": { "ItemId": "Rock_Basalt_Cobble" }
              }
            ]
          }
        }
      }
    },
    "BlockParticleSetId": "Stone",
    "Textures": [
      {
        "Weight": 1,
        "All": "BlockTextures/Rock_Basalt.png"
      }
    ],
    "ParticleColor": "#636045",
    "BlockSoundSetId": "Ore"
    }"###;

    static TEST_MODEL_JSON: &str = r###"{
    "DrawType": "Model",
    "CustomModel": "Blocks/Structures/Tubes/Long.blockymodel",
    "CustomModelTexture": [
      {
        "Texture": "Blocks/Structures/Tubes/Corner_Textures/Bone.png",
        "Weight": 1
      }
    ],
    "VariantRotation": "Pipe",
    "Material": "Solid",
    "BlockSoundSetId": "Bone",
    "HitboxType": "Branch",
    "Opacity": "Transparent",
    "Flags": {},
    "Gathering": {
      "Breaking": {
        "GatherType": "Rocks",
        "DropList": "Empty"
      }
    },
    "BlockParticleSetId": "Stone",
    "MaxSupportDistance": 4,
    "Support": {
      "Down": [
        {
          "FaceType": "Full"
        },
        {
          "Support": "Ignored",
          "FaceType": "Branch"
        },
        {
          "Rotate": false,
          "FaceType": "Branch",
          "SelfFaceType": "Branch"
        }
      ],
      "Up": [
        {
          "FaceType": "Full"
        },
        {
          "FaceType": "Rope"
        }
      ],
      "CardinalDirections": [
        {
          "Rotate": false,
          "Support": "Ignored",
          "FaceType": "Branch",
          "SelfFaceType": "Branch"
        }
      ]
    },
    "Supporting": {
      "Down": [
        {
          "FaceType": "Branch"
        }
      ],
      "Up": [
        {
          "FaceType": "Branch"
        }
      ]
    },
    "ParticleColor": "#dccd97"
    }"###;
}
