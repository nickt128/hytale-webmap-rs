# Hytale `region.bin`

Each region.bin file is what hytale calls an IndexedStorageFile. The files start with a 32 byte header.
The first 20 bytes of the IndexedStorageFile is the magic string "HytaleIndexedStorage".

Then
 - `version`: big-endian 32-bit integer
 - `blob_count`: big-endian 32-bit integer
 - `segment_size`: big-endian 32-bit integer

Then
 - `blob_indexes`: an array of `blob_count` big-endian 32-bit integers

The rest is the "storage" of the actual data.

To retrieve the "blob" for a chunk column you need to
take the chunk x and chunk z and convert it to a region index:

```java
int regionX = x >> 5;
int regionZ = z >> 5;
int localX = x & 31;
int localZ = z & 31;
long index = ((long)localX << 32) | (localZ & 0xFFFF_FFFFL);
```

Index into `blob_indexes` with this `index`.

This will give you the `first_segment_index`.

If `first_segment_index` is zero then there's no blob data stored for the chunk column.
Otherwise

`(first_segment_index - 1) * segment_size + HEADER_SIZE + (blob_count * 4)`
is the byte offset in the file where the blob starts.

Each blob starts with a blob header containing:
 - `src_length`: big-endian 32-bit integer
 - `compressed_length`: big-endian 32-bit integer

After that there is `compressed_length` of zstd compressed bytes.
Use a zstd library to decompress this and you get a BSON document.
This BSON document contains all the data for the chunk column. Not just the voxels. The voxels themselves
are in the `Components.ChunkColumn.Sections` array. The first entry in `Sections` is the lowest chunk (y = 0). Each entry of Sections looks something like this:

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
 - `block_migration_version`: big-endian 32-bit int (equals 10 last time I checked)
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

The ticking blocks are both the `tickingBlocks` and `tickingWaitAdjacentBlocks` bitset combined with an or operation.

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
