use crate::CHUNKS_PATH;
use crate::block_data::BLOCK_TEXTURES;
use crate::color_util::{blend_alpha, multiply_color};
use fast_image_resize::{ResizeAlg, ResizeOptions, Resizer};
use foldhash::HashMap;
use foldhash::fast::RandomState;
use glam::IVec2;
use hytale_region::chunk_column_store::ChunkColumnStore;
use hytale_region::chunk_util::{index_block, index_column};
use hytale_region::region_file::RegionFile;
use image::imageops::overlay;
use image::{ImageBuffer, Rgba, RgbaImage};
use std::sync::{LazyLock, Weak};
use std::time::Instant;
use tracing::{error, trace};

pub const TILE_SIZE: i32 = 256;
pub const MAX_ZOOM: u32 = 18;
pub const MAX_PIXELS_PER_BLOCK: f32 = 256.;

// 262_144
pub const MAP_SIZE: i32 = 2_i32.pow(MAX_ZOOM) / MAX_PIXELS_PER_BLOCK as i32 * TILE_SIZE;
pub const MIN_COORDS: i32 = -(MAP_SIZE / 2);

static PINK_IMAGE: LazyLock<RgbaImage> =
    LazyLock::new(|| RgbaImage::from_pixel(1, 1, Rgba([255, 0, 255, 255])));

#[derive(Default)]
pub struct WorldMapReader {}

impl WorldMapReader {
    pub fn get_tile(
        zoom: i32,
        x: i32,
        z: i32,
        is_cancelled: Weak<()>,
    ) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
        // the number of units/blocks per output tile pixel
        let blocks_per_pixel =
            2_i32.pow(MAX_ZOOM - zoom as u32) as f32 * (1. / MAX_PIXELS_PER_BLOCK);
        let mut chunk_reader = ChunkReader::new();

        let mut image = RgbaImage::new(TILE_SIZE as u32, TILE_SIZE as u32);
        if blocks_per_pixel < 1. {
            let resize_alg = if blocks_per_pixel < 1. / 32. {
                ResizeAlg::Nearest
            } else {
                ResizeAlg::default()
            };
            let mut resizer = Resizer::new();
            let start_x = (TILE_SIZE as f32 * blocks_per_pixel) as i32 * x + MIN_COORDS;
            let start_z = (TILE_SIZE as f32 * blocks_per_pixel) as i32 * z + MIN_COORDS;
            let pixels_per_block = (1. / blocks_per_pixel) as i32;
            for x_offset in 0..TILE_SIZE / pixels_per_block {
                for z_offset in 0..TILE_SIZE / pixels_per_block {
                    let x = start_x + x_offset;
                    let z = start_z + z_offset;

                    let BlockResult { block_id, y_level, biome_tint } = chunk_reader.get_block(x, z);

                    let texture = match BLOCK_TEXTURES.get_texture(block_id) {
                        Some(texture) => texture,
                        None => {
                            error!("Failed to find texture for block {}", block_id);
                            &PINK_IMAGE
                        }
                    };

                    let mut resized1 =
                        RgbaImage::new(pixels_per_block as u32, pixels_per_block as u32);
                    if let Err(err) = resizer.resize(
                        texture,
                        &mut resized1,
                        &ResizeOptions::new().resize_alg(resize_alg),
                    ) {
                        error!("Failed to resize texture: {:?}", err);
                        return image;
                    }
                    let tint = BLOCK_TEXTURES.get_tint(block_id, biome_tint);
                    if let Some(tint) = tint {
                        for pixel in resized1.pixels_mut() {
                            *pixel = multiply_color(*pixel, tint);
                        }
                    }

                    let fluid_id = chunk_reader.get_fluid_above(y_level, x, z);
                    if let Some((_, fluid_id)) = fluid_id {
                        let fluid_texture = match BLOCK_TEXTURES.get_texture(fluid_id) {
                            Some(texture) => texture,
                            None => {
                                error!("Failed to find texture for fluid {}", fluid_id);
                                &PINK_IMAGE
                            }
                        };
                        let mut resized =
                            RgbaImage::new(pixels_per_block as u32, pixels_per_block as u32);
                        if let Err(err) = resizer.resize(
                            fluid_texture,
                            &mut resized,
                            &ResizeOptions::new().resize_alg(resize_alg),
                        ) {
                            error!("Failed to resize texture: {:?}", err);
                            return image;
                        }
                        let tint = BLOCK_TEXTURES.get_tint(fluid_id, biome_tint);
                        if let Some(tint) = tint {
                            for pixel in resized.pixels_mut() {
                                *pixel = multiply_color(*pixel, tint);
                            }
                        }
                        overlay(
                            &mut resized1,
                            &resized,
                            0,
                            0,
                        );
                    }

                    overlay(
                        &mut image,
                        &resized1,
                        (x_offset * pixels_per_block) as i64,
                        (z_offset * pixels_per_block) as i64,
                    );
                }
            }
            return image;
        }

        let blocks_per_pixel = blocks_per_pixel as i32;
        let start_x = TILE_SIZE * blocks_per_pixel * x + MIN_COORDS;
        let start_z = TILE_SIZE * blocks_per_pixel * z + MIN_COORDS;

        let start_instant = Instant::now();

        for x1 in 0..TILE_SIZE {
            let x_offset = x1 * blocks_per_pixel;
            for z1 in 0..TILE_SIZE {
                if is_cancelled.strong_count() == 0 {
                    trace!("Task is cancelled, stopping tile generation");
                    return image;
                }
                let z_offset = z1 * blocks_per_pixel;
                let x = start_x + x_offset;
                let z = start_z + z_offset;

                let BlockResult {
                    block_id,
                    y_level,
                    biome_tint,
                } = chunk_reader.get_block(x, z);

                let colour = BLOCK_TEXTURES.get_color(block_id, biome_tint);

                let fluid_block_id = chunk_reader.get_fluid_above(y_level, x, z);

                if let Some((_, fluid_block_id)) = fluid_block_id {
                    let mut fluid_colour = BLOCK_TEXTURES.get_color(fluid_block_id, biome_tint);
                    if fluid_block_id.starts_with("Water") {
                        fluid_colour = multiply_color(fluid_colour, Rgba([25, 124, 206, 255]));
                    }
                    *image.get_pixel_mut(x1 as u32, z1 as u32) = blend_alpha(colour, fluid_colour);
                } else {
                    *image.get_pixel_mut(x1 as u32, z1 as u32) = colour;
                }
            }
        }

        drop(chunk_reader);

        trace!("Duration at zoom {zoom}: {:?}", start_instant.elapsed());

        image
    }
}

type LruCache<K, V> = lru::LruCache<K, V, RandomState>;
struct ChunkReader {
    regions: HashMap<IVec2, RegionFile>,
    chunks: LruCache<IVec2, Option<ChunkColumnStore>>,
}

impl Default for ChunkReader {
    fn default() -> Self {
        ChunkReader {
            regions: HashMap::default(),
            chunks: LruCache::with_hasher(257_usize.try_into().unwrap(), RandomState::default()),
        }
    }
}

impl ChunkReader {
    pub fn new() -> ChunkReader {
        ChunkReader::default()
    }

    /// Get the top solid block at the given coordinates
    pub fn get_block(&'_ mut self, x: i32, z: i32) -> BlockResult<'_> {
        let parsed_coords = ParsedCoords::parse(IVec2::new(x, z));
        let chunk = self.get_chunk(&parsed_coords);

        let Some(chunk) = chunk else {
            return BlockResult::default();
        };

        let index = index_column(parsed_coords.chunk_local.x, parsed_coords.chunk_local.y);
        let y = chunk.components.block_chunk.data.height.get(index as u32) as i32;
        let tint = chunk.components.block_chunk.data.tint.get(index as u32);
        let index_y = y >> 5;
        let chunk = chunk
            .components
            .chunk_column
            .sections
            .get(index_y as usize)
            .expect("Chunk index out of bounds");
        let index = index_block(x, y, z);
        let block_id = &chunk
            .components
            .block
            .data
            .chunk_section
            .get(index)
            .external_id;

        BlockResult {
            block_id,
            y_level: y,
            biome_tint: tint,
        }
    }

    pub fn get_fluid_above(&mut self, y: i32, x: i32, z: i32) -> Option<(i32, &str)> {
        let parsed_coords = ParsedCoords::parse(IVec2::new(x, z));
        let chunk_col = self
            .get_chunk(&parsed_coords)
            .map(|chunk_col| &chunk_col.components.chunk_column.sections)?;

        let mut search_y = 32 * 10 - 1;

        while search_y > y {
            let y_index = (search_y >> 5) as usize;
            let fluid_data = &chunk_col[y_index].components.fluid.data;
            if fluid_data.level_data.is_none() || fluid_data.type_palette.is_empty() {
                search_y -= 32;
                continue;
            }

            let block_index = index_block(x, search_y, z);

            let fluid_level = fluid_data.get_fluid_level(block_index);

            if fluid_level > 0 {
                let block_id = &*fluid_data.type_palette.get(block_index).external_id;
                return Some((search_y, block_id));
            }

            search_y -= 1;
        }

        None
    }

    pub fn get_chunk(&mut self, parsed_coords: &ParsedCoords) -> Option<&ChunkColumnStore> {
        if self.chunks.contains(&parsed_coords.chunk_coords) {
            return self
                .chunks
                .get(&parsed_coords.chunk_coords)
                .unwrap()
                .as_ref();
        }

        let region = self.get_region(parsed_coords);
        let chunk_col = region
            .get_chunk_column(index_column(
                parsed_coords.region_local.x,
                parsed_coords.region_local.y,
            ))
            .map_err(|err| {
                error!(
                    "Failed to deserialize chunk column for chunk {} and region {}: {err:?}",
                    parsed_coords.region_local, parsed_coords.region
                );
            })
            .ok()
            .flatten();
        self.chunks
            .get_or_insert(parsed_coords.chunk_coords, || chunk_col)
            .as_ref()
    }

    pub fn get_region(&mut self, parsed_coords: &ParsedCoords) -> &RegionFile {
        self.regions.entry(parsed_coords.region).or_insert_with(|| {
            let filename =
                RegionFile::filename_from_coords(parsed_coords.region.x, parsed_coords.region.y);
            let region_path = CHUNKS_PATH.join(&filename);
            let region_file = RegionFile::open(&region_path)
                .map_err(|err| {
                    error!("Failed to open region file: {:?}", err);
                })
                .ok();
            if let Some(region_file) = region_file {
                region_file
            } else {
                RegionFile::Missing
            }
        })
    }
}

pub struct BlockResult<'a> {
    pub block_id: &'a str,
    pub y_level: i32,
    pub biome_tint: i32,
}

impl Default for BlockResult<'_> {
    fn default() -> BlockResult<'static> {
        BlockResult {
            block_id: "Empty",
            y_level: 0,
            biome_tint: -1,
        }
    }
}

#[derive(Copy, Clone)]
pub struct ParsedCoords {
    // the region that contains these coords
    region: IVec2,
    chunk_coords: IVec2,
    // chunk coords in region local space
    region_local: IVec2,
    // coords in chunk local space
    chunk_local: IVec2,
}

impl ParsedCoords {
    pub fn parse(pos: IVec2) -> ParsedCoords {
        let chunk_coords = pos >> 5;
        let region = chunk_coords >> 5;
        let region_local = chunk_coords & 31;
        let chunk_local = pos & 31;

        ParsedCoords {
            region,
            chunk_coords,
            region_local,
            chunk_local,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coords_parser() {
        let parsed = ParsedCoords::parse(IVec2::new(1023, 1023));
        // one region is 1024x1024
        assert_eq!(parsed.region, IVec2::new(0, 0));
        assert_eq!(parsed.region_local, IVec2::new(31, 31));
        assert_eq!(parsed.chunk_local, IVec2::new(31, 31));

        let parsed = ParsedCoords::parse(IVec2::new(-1024, -1024));
        assert_eq!(parsed.region, IVec2::new(-1, -1));
        assert_eq!(parsed.region_local, IVec2::new(0, 0));
        assert_eq!(parsed.chunk_local, IVec2::new(0, 0));

        let parsed = ParsedCoords::parse(IVec2::new(1024, 1024));
        assert_eq!(parsed.region, IVec2::new(1, 1));
    }
}
