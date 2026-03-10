mod block_data;
mod color_util;
mod world_reader;
mod hytale_assets;

use crate::block_data::BLOCK_TEXTURES;
use crate::world_reader::WorldMapReader;
use hytale_region::region_file::RegionFile;
use ntex::web;
use serde_json::json;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use tracing::error;

pub static CHUNKS_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    let path =
        std::env::var("HYTALE_CHUNKS_PATH").unwrap_or("universe/worlds/default/chunks".into());
    let path = Path::new(&path);
    if !path.exists() {
        error!("Chunks path {} does not exist", path.display());
    }

    path.into()
});

#[ntex::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    // read block textures
    let _ = *BLOCK_TEXTURES;
    let _ = *CHUNKS_PATH;
    web::HttpServer::new(|| {
        web::App::new()
            .service(index)
            .service(test)
            .service(echo)
            .service(get_tile)
            .route("/hey", web::get().to(manual_hello))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}

#[web::get("/")]
async fn index() -> impl web::Responder {
    let mut html = match std::fs::File::open("index.html") {
        Ok(f) => f,
        Err(err) => {
            error!("Failed to open index.html file: {err:?}");
            return web::HttpResponse::InternalServerError().finish();
        }
    };

    let mut output_html = String::new();
    html.read_to_string(&mut output_html).ok();

    web::HttpResponse::Ok()
        .header("Content-Type", "text/html")
        .body(output_html)
}

#[web::get("/tiles/{z}/{x}/{y}.png")]
async fn get_tile(coords: web::types::Path<(i32, i32, i32)>) -> impl web::Responder {
    let (z, x, y) = coords.into_inner();
    let is_cancelled = Arc::new(());
    let is_cancelled_weak = Arc::downgrade(&is_cancelled);
    let image = ntex::rt::spawn_blocking(move || {
        WorldMapReader::get_tile(z, x, y, is_cancelled_weak)
    })
    .await
    .expect("Failed to await spawn_blocking");
    drop(is_cancelled);
    let mut bytes: Vec<u8> = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
        .expect("failed to encode image");

    let mut response = web::HttpResponse::Ok();
    response.header("Content-Type", "image/png");

    #[cfg(not(feature = "dev"))]
    response.header("Cache-Control", "public, max-age=3600, immutable");

    response.body(bytes)
}

#[web::get("/test")]
async fn test() -> impl web::Responder {
    let chunks_path = std::env::var("HYTALE_CHUNKS_PATH").expect("HYTALE_CHUNKS_PATH not set");
    let region_file =
        RegionFile::open(Path::new(&chunks_path).join(RegionFile::filename_from_coords(0, 0)));
    let region_file = match region_file {
        Ok(indexed_storage) => indexed_storage,
        Err(error) => {
            error!("failed to open region_file: {error}");
            return web::HttpResponse::InternalServerError().finish();
        }
    };
    let blob = match region_file.get_chunk_column(1) {
        Ok(blob) => blob,
        Err(error) => {
            error!("failed to read blob: {error}");
            return web::HttpResponse::InternalServerError().finish();
        }
    };

    let chunk_column = match blob {
        Some(blob) => blob,
        None => {
            error!("blob not found in storage");
            return web::HttpResponse::InternalServerError().finish();
        }
    };

    let chunks_len = chunk_column.components.chunk_column.sections.len();

    if let Some(first_chunk) = chunk_column.components.chunk_column.sections.first() {
        let block = &first_chunk.components.block;
        return web::HttpResponse::Ok().json(&json!({
            "version": block.version,
            "block_migration_version": block.data.block_migration_version,
            "chunks": chunks_len,
        }));
    }

    web::HttpResponse::Ok().json(&json!({
        "chunks_len": chunks_len,
    }))

    // web::HttpResponse::Ok().body(format!(
    //     "read header: {header:?}\nread blob with len: {:?}",
    //     blob.as_ref().map(|b| b.len())
    // ))
}

#[web::post("/echo")]
async fn echo(req_body: String) -> impl web::Responder {
    web::HttpResponse::Ok().body(req_body)
}

async fn manual_hello() -> impl web::Responder {
    web::HttpResponse::Ok().body("Hey there!")
}
