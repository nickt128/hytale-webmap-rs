# Hytale Webmap

NOTE: Work in progress. It works, but non-block voxels aren't rendered correctly.
It's 90% done, just need to do the other 90%. There already is a cpu renderer for hytale blockymodels
in the model-rendering branch, but I haven't gotten around to finishing it. I've gotten too busy with other things, but I might get back to it one day.
Open to pull requests.

A High-Performance Hytale Map Renderer and Web Viewer. Reads hytale chunks directly without
the need for a server. No pre-rendering meaning no extra space is used.

<video src="https://github.com/user-attachments/assets/464044ce-1268-4316-a7d2-7be1343168ec"></video>

## Development
To build and run the server on linux/bash run:

```bash
export HYTALE_CHUNKS_PATH="/path/to/world/db"
export HYTALE_ASSETS_PATH="/path/to/Assets.zip"
cargo run # add --release for better runtime performance
```

Or create a `.env` file with the same variables in your working directory.
