use crate::color_util::{average_opaque_color, mix_color, multiply_color};
use crate::hytale_assets::block_fluid::BlockFluid;
use crate::hytale_assets::block_type::BlockType;
use crate::hytale_assets::merge_with_parent;
use crate::hytale_assets::server_item::ServerItem;
use crate::hytale_assets::texture_def::TextureDef;
use foldhash::{HashMap, HashMapExt};
use hex_color::HexColor;
use image::{ImageFormat, ImageReader, Rgba, RgbaImage};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufReader, Cursor, Read};
use std::sync::{Arc, LazyLock};
use tracing::{error, info, warn};
use zip::ZipArchive;
use zip::result::ZipError;

pub static TRANSPARENT_IMAGE: LazyLock<RgbaImage> =
    LazyLock::new(|| RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0])));

pub static BLOCK_TEXTURES: LazyLock<BlockData> = LazyLock::new(|| {
    let assets_dir =
        std::env::var("HYTALE_ASSETS_PATH").expect("env var HYTALE_ASSETS_PATH is not set");
    BlockData::from_assets_zip_path(&assets_dir).expect("failed to load assets file")
});

pub struct BlockData {
    blocks: HashMap<Arc<str>, ExtractedBlockData>,
}

#[derive(Clone)]
struct ExtractedBlockData {
    colour: Rgba<u8>,
    texture: Arc<RgbaImage>,
    biome_tint_percent: Option<f32>,
    tint: Option<Rgba<u8>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Migration {
    direct_migrations: HashMap<Box<str>, Box<str>>,
}

impl BlockData {
    pub fn get_color(&self, block_id: &str, biome_tint: i32) -> Rgba<u8> {
        if block_id == "Empty" {
            return Rgba([0, 0, 0, 255]);
        }
        let original_block_id = block_id;
        // quick and dirty cracked block support
        // let block_id = block_id.strip_suffix("_Cracked").unwrap_or(block_id);
        let Some(block) = self.blocks.get(block_id) else {
            warn!("Block not found: {block_id}. Original block id: {original_block_id}.");
            return Rgba([255, 0, 255, 255]);
        };
        let mut colour = block.colour;
        if let Some(tint_percent) = block.biome_tint_percent {
            let [b, g, r, _] = biome_tint.to_le_bytes();
            let biome_tint = Rgba([r, g, b, 255]);
            let tint = if let Some(tint) = block.tint {
                mix_color(tint, biome_tint, tint_percent)
            } else {
                biome_tint
            };
            return multiply_color(colour, tint);
        }
        if let Some(tint) = block.tint {
            colour = multiply_color(colour, tint);
        }
        colour
    }

    pub fn get_texture(&self, block_id: &str) -> Option<&RgbaImage> {
        if block_id == "Empty" {
            return Some(&TRANSPARENT_IMAGE);
        }
        self.blocks.get(block_id).map(|t| t.texture.as_ref())
    }

    pub fn get_tint(&self, block_id: &str, biome_tint: i32) -> Option<Rgba<u8>> {
        if block_id.starts_with("Water") {
            return Some(Rgba([25, 124, 206, 255]));
        }
        let block = self.blocks.get(block_id)?;
        if let Some(tint_percent) = block.biome_tint_percent {
            let [b, g, r, _] = biome_tint.to_le_bytes();
            let biome_tint = Rgba([r, g, b, 255]);
            let tint = if let Some(tint) = block.tint {
                mix_color(tint, biome_tint, tint_percent)
            } else {
                biome_tint
            };
            return Some(tint);
        }
        self.blocks.get(block_id).and_then(|t| t.tint)
    }

    pub fn from_assets_zip_path(assets_path: &str) -> Result<Self, ExtractBlockError> {
        let mut archive = match fs::File::open(assets_path)
            .map_err(ZipError::from)
            .and_then(ZipArchive::new)
        {
            Ok(archive) => archive,
            Err(e) => {
                eprintln!("Error: unable to open archive {:?}: {e}", assets_path);
                return Err(e.into());
            }
        };

        let mut migrations = BTreeMap::<u32, Migration>::new();
        let mut blocks = HashMap::new();

        let mut some_files_failed = false;

        let mut item_json_files: HashMap<String, usize> = HashMap::new();
        let mut fluid_json_files: HashMap<String, usize> = HashMap::new();

        for i in 0..archive.len() {
            let file = match archive.by_index(i) {
                Ok(file) => file,
                Err(e) => {
                    error!("Error: unable to open file {i} in archive: {e}");
                    some_files_failed = true;
                    continue;
                }
            };
            let out_path = match file.enclosed_name() {
                Some(path) => path,
                None => {
                    error!(
                        "Error: unable to extract file {:?} because it has an invalid path.",
                        file.name()
                    );
                    some_files_failed = true;
                    continue;
                }
            };
            let comment = file.comment();
            if !comment.is_empty() {
                info!("File {i} comment: {comment:?}");
            }
            if file.is_dir() {
                continue;
            } else if let Some((p, file_name)) = out_path.parent().zip(out_path.file_name())
                && file_name.to_string_lossy().ends_with(".json")
            {
                if p.starts_with("Server/Item/Items") {
                    if p.starts_with("Server/Item/Items/Armor") {
                        continue;
                    }
                    item_json_files.insert(
                        file_name
                            .to_string_lossy()
                            .trim_end_matches(".json")
                            .to_string(),
                        i,
                    );
                }
                if p.starts_with("Server/Item/Block/Fluids") {
                    fluid_json_files.insert(
                        file_name
                            .to_string_lossy()
                            .trim_end_matches(".json")
                            .to_string(),
                        i,
                    );
                }
                if p.starts_with("Server/Item/Block/Migrations") {
                    let buf_reader = BufReader::new(file);
                    let migration: Migration = match serde_json::from_reader(buf_reader) {
                        Ok(migration) => migration,
                        Err(err) => {
                            error!("Failed to deserialize migration file {i}: {err:?}");
                            some_files_failed = true;
                            continue;
                        }
                    };
                    let n = match file_name
                        .to_string_lossy()
                        .trim_end_matches(".json")
                        .parse::<u32>()
                    {
                        Ok(n) => n,
                        Err(err) => {
                            error!(
                                "Failed to parse migration number from file name {file_name:?}: {err:?}"
                            );
                            some_files_failed = true;
                            continue;
                        }
                    };
                    migrations.insert(n, migration);
                }
            }
        }

        item_json_files
            .get("Rock_Stone_Cobble_Corner")
            .expect("missing Rock_Stone_Cobble_Corner");

        let mut block_states = None;
        for (block_id, &i, is_fluid) in item_json_files
            .iter()
            .map(|(k, v)| (k, v, false))
            .chain(fluid_json_files.iter().map(|(k, v)| (k, v, true)))
        {
            let (texture_defs, tint_up, biome_tint_percent) = if is_fluid {
                let block_fluid =
                    match extract_block_fluid_textures(&mut archive, i, &fluid_json_files) {
                        Ok(block_fluid) => block_fluid,
                        Err(err) => {
                            error!(
                                "Failed to extract block fluid textures from {:?}: {err}",
                                block_id
                            );
                            continue;
                        }
                    };
                (block_fluid, None, None)
            } else {
                let block_type = match extract_block_type(&mut archive, i, &item_json_files) {
                    Ok(block_type) => block_type,
                    Err(err) => {
                        error!("Failed to extract block type from {:?}: {err}", block_id);
                        continue;
                    }
                };
                block_states = block_type.get_state().cloned();
                match block_type {
                    BlockType::Cube(c) => (c.textures, c.tint_up, c.biome_tint_up.or(c.biome_tint)),
                    BlockType::CubeWithModel(c) => {
                        (c.textures, c.tint_up, c.biome_tint_up.or(c.biome_tint))
                    }
                    BlockType::Model(m) => (
                        m.custom_model_texture,
                        None,
                        m.biome_tint_up.or(m.biome_tint),
                    ),
                }
            };

            let biome_tint_percent = biome_tint_percent.map(|p| p as f32 / 100.);

            let block_id: Arc<str> = block_id.to_string().into();

            let tint = if let Some(tint) = tint_up.as_ref().and_then(|t| t.first()) {
                match HexColor::parse(tint) {
                    Ok(HexColor { r, g, b, a }) => Some(Rgba([r, g, b, a])),
                    Err(err) => {
                        error!("Failed to parse hex color: {err}");
                        None
                    }
                }
            } else {
                None
            };

            let mut texture_path = None;
            for texture in texture_defs {
                match texture {
                    TextureDef::Single { texture, .. } => {
                        texture_path = Some(texture);
                    }
                    TextureDef::UpDownSides { up, .. } => {
                        texture_path = Some(up);
                    }
                    TextureDef::All { all, .. } => {
                        texture_path = Some(all);
                    }
                    TextureDef::SidesUpDown { up_down, .. }
                    | TextureDef::UpDownNESW { up_down, .. } => {
                        texture_path = Some(up_down);
                    }
                    TextureDef::Empty {} => continue,
                }
            }
            let Some(texture_path) = texture_path else {
                warn!("No texture path found for block {block_id}");
                continue;
            };
            let texture_path = format!("Common/{texture_path}");
            let Ok(mut file) = archive.by_path(&texture_path) else {
                error!("Failed to get texture by path: {texture_path}");
                continue;
            };

            let mut out_bytes = Vec::new();
            match file.read_to_end(&mut out_bytes) {
                Ok(_) => {
                    let img =
                        match ImageReader::with_format(Cursor::new(out_bytes), ImageFormat::Png)
                            .decode()
                        {
                            Ok(img) => img.into_rgba8(),
                            Err(err) => {
                                error!("Failed to decode image {texture_path}: {err:?}");
                                some_files_failed = true;
                                continue;
                            }
                        };
                    let img = Arc::new(img);
                    info!("Extracted block texture: {block_id}");
                    let colour = average_opaque_color(&img);
                    blocks.insert(
                        block_id.clone(),
                        ExtractedBlockData {
                            colour,
                            texture: img.clone(),
                            biome_tint_percent,
                            tint,
                        },
                    );

                    if let Some(state) = &block_states {
                        for id in state.definitions.keys() {
                            let id: Arc<str> = format!("*{block_id}_State_Definitions_{id}").into();
                            blocks.insert(
                                id,
                                ExtractedBlockData {
                                    colour,
                                    texture: img.clone(),
                                    biome_tint_percent,
                                    tint,
                                },
                            );
                        }
                    }
                }
                Err(err) => {
                    error!("Failed to read image {texture_path}: {err:?}");
                }
            }
        }

        if some_files_failed {
            return Err(ExtractBlockError::SomeFilesFailed);
        }

        for (n, migration) in migrations.into_iter().rev() {
            info!("Applying migration {n}");
            for (old_id, new_id) in migration.direct_migrations {
                let old_id: Arc<str> = old_id.into();
                let new_id: Arc<str> = new_id.into();
                let Some(new_block) = blocks.get(&new_id) else {
                    error!("Failed to find block {new_id} for migration");
                    continue;
                };
                blocks.insert(old_id, new_block.clone());
            }
        }

        Ok(BlockData { blocks })
    }
}

fn extract_merge_parent_json(
    archive: &mut ZipArchive<fs::File>,
    index: usize,
    json_files: &HashMap<String, usize>,
) -> Result<Value, ExtractBlockError> {
    let mut file = archive.by_index(index)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    drop(file);
    let mut item = serde_json::from_slice::<Value>(&bytes)?;
    let mut parent = item
        .get("Parent")
        .and_then(|p| p.as_str())
        .and_then(|id| json_files.get(id).copied());

    while let Some(i) = parent {
        let mut file = archive.by_index(i)?;
        bytes.clear();
        file.read_to_end(&mut bytes)?;
        let parent_item = serde_json::from_slice::<Value>(&bytes)?;

        parent = parent_item
            .get("Parent")
            .and_then(|p| p.as_str())
            .and_then(|id| match json_files.get(id) {
                Some(i) => Some(*i),
                None => {
                    error!("Failed to find parent: {id}");
                    None
                }
            });
        merge_with_parent(&mut item, parent_item);
    }

    Ok(item)
}

fn extract_block_type(
    archive: &mut ZipArchive<fs::File>,
    index: usize,
    item_json_files: &HashMap<String, usize>,
) -> Result<BlockType, ExtractBlockError> {
    let item = extract_merge_parent_json(archive, index, item_json_files)?;

    let item = serde_json::from_value::<ServerItem>(item)?;

    if let Some(block_type) = item.block_type {
        return Ok(block_type);
    };

    Err(ExtractBlockError::BlockTypeNotFound)
}

fn extract_block_fluid_textures(
    archive: &mut ZipArchive<fs::File>,
    index: usize,
    fluid_json_files: &HashMap<String, usize>,
) -> Result<Vec<TextureDef>, ExtractBlockError> {
    let block_fluid = extract_merge_parent_json(archive, index, fluid_json_files)?;

    Ok(serde_json::from_value::<BlockFluid>(block_fluid)?.textures)
}

#[derive(thiserror::Error, Debug)]
pub enum ExtractBlockError {
    #[error(transparent)]
    IoError(#[from] std::io::Error),
    #[error(transparent)]
    ZipError(#[from] ZipError),
    #[error(transparent)]
    SerdeJsonError(#[from] serde_json::Error),
    #[error("Failed to get block type")]
    BlockTypeNotFound,
    #[error("Some files failed")]
    SomeFilesFailed,
}
