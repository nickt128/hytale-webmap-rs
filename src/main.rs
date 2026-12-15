mod block_data;
mod color_util;
mod hytale_assets;
mod world_reader;

use crate::block_data::BLOCK_TEXTURES;
use crate::world_reader::WorldMapReader;
use ntex::web;
use serde_json::json;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use tracing::error;

pub static CHUNKS_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    let path = std::env::var("HYTALE_CHUNKS_PATH").unwrap_or("universe/worlds/default/db".into());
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
    let image =
        ntex::rt::spawn_blocking(move || WorldMapReader::get_tile(z, x, y, is_cancelled_weak))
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
    let store = hytale_region::rocksdb_chunk_storage_provider::RocksDbChunkStorageProvider::open(
        &*CHUNKS_PATH,
    );
    let store = match store {
        Ok(store) => store,
        Err(error) => {
            error!("failed to open chunk store: {error}");
            return web::HttpResponse::InternalServerError().finish();
        }
    };
    match store.get_chunk(0, 0) {
        Ok(Some(_)) => {}
        Ok(None) => {
            error!("blob not found in storage");
            return web::HttpResponse::InternalServerError().finish();
        }
        Err(error) => {
            error!("failed to read chunk: {error}");
            return web::HttpResponse::InternalServerError().finish();
        }
    };

    let mut chunks_len = 0;
    let mut first_chunk = None;
    for y in 0..10 {
        if let Ok(Some(section)) = store.get_section(0, y, 0) {
            if first_chunk.is_none() {
                first_chunk = Some(section);
            }
            chunks_len += 1;
        }
    }

    if let Some(first_chunk) = first_chunk {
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
}

#[web::post("/echo")]
async fn echo(req_body: String) -> impl web::Responder {
    web::HttpResponse::Ok().body(req_body)
}

async fn manual_hello() -> impl web::Responder {
    web::HttpResponse::Ok().body("Hey there!")
}
