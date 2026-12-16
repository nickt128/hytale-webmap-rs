# Hytale 0.8 chunk storage

Hytale 0.8 stores chunks in a RocksDB database at `<world>/db` instead of the
older `chunks/*.region.bin` indexed-storage files. The server's
`resources/ChunkStorage.json` selects `RocksDb`.

The database has nine column families:

| Column family         | Key length | Fixed prefix length |
| --------------------- | ---------: | ------------------: |
| `default`             |          — |                   0 |
| `chunks`              |          8 |                   8 |
| `sections`            |         12 |                  12 |
| `entity_members`      |         12 |                  12 |
| `entities`            |         16 |                  16 |
| `block_components`    |         12 |                  12 |
| `heightmap_nodes`     |         12 |                  12 |
| `heightmap_internals` |         13 |                  13 |
| `entity_sections`     |         12 |                  12 |

Keys are big-endian signed integers:

- `chunks`: `x`, `z` (chunk coordinates)
- `sections`: `x`, `section_y`, `z` (32-block vertical section)

Values are uncompressed BSON documents. Hytale drops unused legacy families, so
the reader opens only the three families it needs: `default`, `chunks`, and
`sections`. It opens the database read-only through the Rust `rocksdb` binding.

A `chunks` value contains the column-level components:

```text
Components.BlockChunk.Data
    u8 needsPhysics
    IntBytePalette tint (legacy height is absent in version 4+)

Components.HeightmapColumn.Heightmap.TopValues
    i32[1024], indexed by (localZ << 5) | localX
```

A `sections` value contains the components for one vertical section. The first
section is the lowest chunk (`y = 0`). Each section looks something like this:

```json
{
  "Components": {
    "ChunkSection": {},
    "BlockPhysics": {
      "Data": "BINARY"
    },
    "Fluid": {
      "Data": "BINARY"
    },
    "Block": {
      "Version": 6,
      "Data": "BINARY"
    }
  }
}
```

The actual block data/voxels are in the `Components.Block.Data`. This is a binary format which starts with:
 - `block_migration_version`: big-endian 32-bit int (equals 11 in Hytale 0.8.1)
 - `palette_type`: is a single byte enum where (Empty = 0, HalfByte = 1, Byte = 2, Short = 3)

If palette type is 0 (Empty) there will be no data after. Otherwise,
the palette is next starting with:
 - `palette_length`: big-endian 16-bit integer
 - `palette`: an array of tuples
   - for palette type 1 (HalfByte) and 2 (Byte) the tuples are `[byte key, String externalId, short count]`.
   - for palette type 3 (Short) the tuples are `[short key, String externalId, short count]`.

The `short`s are serialized in big-endian (I'm noticing a pattern).

You'll probably want to convert the palette to a HashMap for faster lookups.

The String in the tuples starts with a 16-bit unsigned length followed by the utf-8 data.

After the palette are the blocks. For palette type HalfByte the length in bytes is (32 * 32 * 32 / 2) = 16_384.
For palette type Byte it's double that (32 * 32 * 32). For palette type Short the length is (32 * 32 * 32 * 2) = 65_536.

This data is just an array of keys into the palette. To convert local block coords to an index into the data this is
how it's done in java:

```java
public static int indexBlock(int x, int y, int z) {
   return (y & 31) << 10 | (z & 31) << 5 | x & 31;
}
```

This is the java to get the key from the data if type is HalfByte
```java
public static byte getNibble(@Nonnull byte[] data, int idx) {
   int fieldIdx = idx >> 1;
   byte val = data[fieldIdx];
   int i = idx & 1;
   val = (byte)(val >> ((i ^ 1) << 2));
   return (byte)(val & 15);
}
```

After the first `palette` and `data` there's ticking block info:
 - `combined_ticking_block_count`: The number of blocks that need to be updated/checked each tick I assume.
 - `bitset_len`: The length of the serialized bitset to follow
 - `combined_ticking_block_bitset`: This is a bitset serailized as an array of 64-bit big-endian integers.

The count and len are both 16-bit big-endian integers. `combined_ticking_block_bitset` is `bitset_len` number of 64 bit big-endian integers. You can probably use these as unsigned integers in other languages. Java doesn't have unsigned integers.

The ticking blocks are both the `tickingBlocks` and `tickingWaitAdjacentBlocks` bitset combined with an or operation.

```java
if (paletteType != PaletteType.Empty) {
    BitSet combinedTickingBlock = (BitSet)this.tickingBlocks.clone();
    combinedTickingBlock.or(this.tickingWaitAdjacentBlocks);
    // 16-bit integer is writen in big-endian
    buf.writeShort(combinedTickingBlock.cardinality()); // the number of bits set to true in the BitSet.
    long[] data = combinedTickingBlock.toLongArray();
    // then length of the data array is written as a 16-bit big-endian
    buf.writeShort(data.length);

    // each long (64-bit integer is written) in big-endian
    for(long l : data) {
        buf.writeLong(l);
    }
}
```

Then there's two more `palette` and `data` combos back to back just like the first one:
 - `palette_type`: is a single byte enum where (Empty = 0, HalfByte = 1, Byte = 2, Short = 3)
 - `palette_length`: big-endian 16-bit integer
 - `palette`: an array of tuples
   - for palette type 1 (HalfByte) and 2 (Byte) the tuples are `[byte key, String externalId, short count]`.
   - for palette type 3 (Short) the tuples are `[short key, String externalId, short count]`.
 - `data`

The first one is called `fillerSection` and the second one is called `rotationSection`. Not sure what these are for.
Maybe the first one is for an extra layer allowing for one block to be in another block. `rotationSection` contains block rotation perhaps? I'm just guessing.

After that there's local light data.
 - `change_id`: unsigned 16-bit big-endian integer
 - `has_light`: a single byte 1 = true and 0 = false

If `has_light` is false that's it, but if `has_light` is true the light data follows:
 - `light_data_len`: unsigned 16-bit big-endian integer
 - `light_data`: `light_data_len` of bytes. A serialized octree. I have yet to look into the format/layout of this.

The serialization is defined in `com/hypixel/hytale/server/core/universe/world/chunk/section/ChunkLightData.java` of the decompiled HytaleServer.jar.

After local light data there is global light data in the same format.

Then:
 - `local_change_counter`: a 16-bit big-endian integer
 - `global_change_counter`: a 16-bit big-endian integer
