use foldhash::HashMap;
use glam::{BVec2, Quat, Vec2, Vec3};
use serde::Deserialize;
use serde_repr::{Deserialize_repr, Serialize_repr};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockyModel {
    pub nodes: Vec<BlockyModelNode>,
    pub format: Option<String>,
    pub lod: Option<LodMode>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockyModelNode {
    pub id: String,
    pub name: String,
    #[serde(with = "xyz")]
    pub position: Vec3,
    #[serde(with = "xyzw_quat")]
    pub orientation: Quat,
    pub shape: Option<Shape>,
    #[serde(default)]
    pub children: Vec<BlockyModelNode>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum Shape {
    Box(BoxShape),
    None(EmptyShape),
    Quad(QuadShape),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoxShape {
    #[serde(with = "xyz")]
    pub offset: Vec3,
    #[serde(with = "xyz")]
    pub stretch: Vec3,
    pub texture_layout: HashMap<String, UvFace>,
    pub settings: BoxShapeSettings,
    pub unwrap_mode: UnwrapMode,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmptyShape {
    #[serde(with = "xyz")]
    pub offset: Vec3,
    #[serde(with = "xyz")]
    pub stretch: Vec3,
    pub texture_layout: HashMap<String, UvFace>,
    pub unwrap_mode: UnwrapMode,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuadShape {
    #[serde(with = "xyz")]
    pub offset: Vec3,
    #[serde(with = "xyz")]
    pub stretch: Vec3,
    pub texture_layout: HashMap<String, UvFace>,
    pub settings: QuadModelSettings,
    pub unwrap_mode: UnwrapMode,
    pub visible: bool,
    pub double_sided: bool,
    pub shading_mode: ShadingMode,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShadingMode {
    Flat,
    Standard,
    #[serde(rename = "fullbright")]
    FullBright,
    Reflective,
}

#[derive(Deserialize, Eq, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum ModelType {
    Box,
    None,
    Quad,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UnwrapMode {
    Custom,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuadModelSettings {
    // Dimensions of the cube
    #[serde(with = "xy")]
    pub size: Vec2,
    // For quads, the normal direction of the plane
    pub normal: QuadNormal,
}

#[derive(Deserialize)]
pub struct BoxShapeSettings {
    #[serde(with = "xyz")]
    pub size: Vec3,
    // Indicates that the node should be converted into a basic cube rather than a group containing a group
    pub is_static_box: Option<bool>,
}

#[derive(Deserialize)]
pub struct UvFace {
    #[serde(with = "xy")]
    pub offset: Vec2,
    #[serde(with = "b_xy")]
    pub mirror: BVec2,
    pub angle: UvRot,
}

#[derive(Serialize_repr, Deserialize_repr, PartialEq, Debug)]
#[repr(u16)]
pub enum UvRot {
    Zero = 0,
    Ninety = 90,
    OneEighty = 180,
    TwoSeventy = 270,
}

impl From<UvRot> for f32 {
    fn from(value: UvRot) -> Self {
        value as u16 as f32
    }
}

mod xyzw_quat {
    use glam::Quat;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Deserialize, Serialize)]
    struct Xyzw {
        x: f32,
        y: f32,
        z: f32,
        w: f32,
    }

    #[allow(unused)]
    pub fn serialize<S>(quat: &Quat, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let xyz = Xyzw {
            x: quat.x,
            y: quat.y,
            z: quat.z,
            w: quat.w,
        };
        xyz.serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Quat, D::Error>
    where
        D: Deserializer<'de>,
    {
        let v = Xyzw::deserialize(deserializer)?;
        Ok(Quat::from_xyzw(v.x, v.y, v.z, v.w))
    }
}

mod xyz {
    use glam::Vec3;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Deserialize, Serialize)]
    struct Xyz {
        x: f32,
        y: f32,
        z: f32,
    }

    #[allow(unused)]
    pub fn serialize<S>(vec3: &Vec3, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let xyz = Xyz {
            x: vec3.x,
            y: vec3.y,
            z: vec3.z,
        };
        xyz.serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec3, D::Error>
    where
        D: Deserializer<'de>,
    {
        let xyz = Xyz::deserialize(deserializer)?;
        Ok(Vec3::new(xyz.x, xyz.y, xyz.z))
    }
}

mod xy {
    use glam::Vec2;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Deserialize, Serialize)]
    struct Xy {
        x: f32,
        y: f32,
    }

    #[allow(unused)]
    pub fn serialize<S>(vec2: &Vec2, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let xy = Xy {
            x: vec2.x,
            y: vec2.y,
        };
        xy.serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec2, D::Error>
    where
        D: Deserializer<'de>,
    {
        let xy = Xy::deserialize(deserializer)?;
        Ok(Vec2::new(xy.x, xy.y))
    }
}

mod b_xy {
    use glam::BVec2;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Deserialize, Serialize)]
    struct BXy {
        x: bool,
        y: bool,
    }

    #[allow(unused)]
    pub fn serialize<S>(bvec2: &BVec2, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let b_xy = BXy {
            x: bvec2.x,
            y: bvec2.y,
        };

        b_xy.serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<BVec2, D::Error>
    where
        D: Deserializer<'de>,
    {
        let b_xy = BXy::deserialize(deserializer)?;
        Ok(BVec2::new(b_xy.x, b_xy.y))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LodMode {
    Auto,
    Billboard,
}

#[derive(Deserialize)]
pub enum QuadNormal {
    #[serde(rename = "+X")]
    PositiveX,
    #[serde(rename = "+Y")]
    PositiveY,
    #[serde(rename = "+Z")]
    PositiveZ,
    #[serde(rename = "-X")]
    NegativeX,
    #[serde(rename = "-Y")]
    NegativeY,
    #[serde(rename = "-Z")]
    NegativeZ,
}

#[cfg(test)]
mod tests {
    use super::*;

    static TEST_BLOCKY_MODEL1: &str = include_str!("Ball.blockymodel");
    static TEST_BLOCKY_MODEL2: &str = include_str!("Ore_Large.blockymodel");

    #[test]
    fn test_deserialize() {
        let blocky_model: BlockyModel =
            serde_json::from_str(TEST_BLOCKY_MODEL1).expect("Failed to deserialize blocky model");

        assert_eq!(blocky_model.nodes.len(), 3);

        assert!(matches!(blocky_model.nodes[0].shape, Some(Shape::Quad(_))));

        let blocky_model: BlockyModel =
            serde_json::from_str(TEST_BLOCKY_MODEL2).expect("Failed to deserialize blocky model");
        assert_eq!(blocky_model.nodes[0].children.len(), 6);
        assert!(matches!(
            blocky_model.nodes[0].children[0].shape,
            Some(Shape::Box(_))
        ));
    }
}
