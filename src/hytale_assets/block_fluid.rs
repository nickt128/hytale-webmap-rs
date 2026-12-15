#![allow(unused)]
use crate::hytale_assets::texture_def::TextureDef;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(untagged)]
pub enum BlockFluidVariant {
    BlockFluid(BlockFluid),
    BlockFluidInherited(BlockFluidInherited),
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BlockFluid {
    pub opacity: Opacity,
    pub textures: Vec<TextureDef>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BlockFluidInherited {
    pub parent: Option<String>,
    pub textures: Option<Vec<TextureDef>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum Opacity {
    Transparent,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialize() {
        let block_fluid: BlockFluidVariant = serde_json::from_str(TEST_INHERITED_JSON).unwrap();
        assert!(matches!(
            block_fluid,
            BlockFluidVariant::BlockFluidInherited(_)
        ));
        let block_fluid: BlockFluidVariant = serde_json::from_str(TEST_BLOCK_FLUID_JSON).unwrap();
        assert!(matches!(block_fluid, BlockFluidVariant::BlockFluid(_)));
    }

    static TEST_INHERITED_JSON: &str = r###"{
        "Parent": "Lava_Source",
        "MaxFluidLevel": 8,
        "Ticker": {
            "CanDemote": true,
            "SupportedBy": "Lava_Source"
        }
    }"###;

    static TEST_BLOCK_FLUID_JSON: &str = r###"{
      "MaxFluidLevel": 1,
      "Effect": [
        "Lava"
      ],
      "Opacity": "Transparent",
      "Textures": [
        {
          "Weight": 1,
          "All": "BlockTextures/Fluid_Lava.png"
        }
      ],
      "BlockParticleSetId": "Lava",
      "ParticleColor": "#f94e11",
      "BlockSoundSetId": "Empty",
      "FluidFXId": "Lava",
      "Light": {
        "Color": "#e90"
      },
      "Interactions": {
        "Collision": {
          "Cooldown": {
            "Id": "BurnEffect",
            "Cooldown": 1
          },
          "Interactions": [
            {
              "Type": "Condition",
              "RequiredGameMode": "Adventure",
              "Next": {
                "Type": "ApplyEffect",
                "EffectId": {
                  "Duration": 1,
                  "OverlapBehavior": "Overwrite",
                  "ApplicationEffects": {
                    "HorizontalSpeedMultiplier": 0.5
                  }
                },
                "Next": {
                  "Type": "ApplyEffect",
                  "EffectId": "Burn"
                }
              }
            }
          ]
        }
      },
      "Ticker": {
        "CanDemote": false,
        "SpreadFluid": "Lava",
        "FlowRate": 4.0,
        "Collisions": {
          "Water": {
            "BlockToPlace": "Rock_Stone_Cobble",
            "SoundEvent": "SFX_Flame_Break"
          },
          "Water_Source": {
            "BlockToPlace": "Rock_Stone",
            "SoundEvent": "SFX_Flame_Break"
          }
        }
      }
    }"###;
}
