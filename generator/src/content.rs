//! Everything the site says about the crates. Text is inline Markdown (`code`, **bold**,
//! [links](url)); code is shown as written. Facts come from each crate's README and docs.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Compression,
    Images,
    Media,
}

impl Category {
    pub const ALL: [Category; 3] = [Category::Compression, Category::Images, Category::Media];

    pub fn id(self) -> &'static str {
        match self {
            Category::Compression => "compression",
            Category::Images => "images",
            Category::Media => "audio-video",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Category::Compression => "Compression",
            Category::Images => "Images & textures",
            Category::Media => "Audio & video",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Category::Compression => "DEFLATE, zlib, gzip, .zip, Zstandard and ZFP.",
            Category::Images => "Image files, OpenEXR and GPU block compression.",
            Category::Media => "Ogg, Vorbis, Theora and the OPL3 FM chip.",
        }
    }
}

pub struct Upstream {
    pub name: &'static str,
    pub version: &'static str,
    pub by: &'static str,
    pub url: &'static str,
    pub language: &'static str,
}

#[allow(dead_code, reason = "TOML and shell snippets are supported for future pages")]
pub enum Lang {
    Rust,
    Toml,
    Shell,
}

pub struct Snippet {
    pub title: &'static str,
    pub lang: Lang,
    pub code: &'static str,
}

pub struct Table {
    pub caption: &'static str,
    pub head: &'static [&'static str],
    pub rows: &'static [&'static [&'static str]],
    /// Index of the row that is this crate, to light it.
    pub ours: Option<usize>,
    pub note: &'static str,
}

pub struct Crate {
    pub slug: &'static str,
    pub version: &'static str,
    pub category: Category,
    pub licence: &'static str,
    /// One line, for cards and the page's subtitle.
    pub tagline: &'static str,
    /// Shorter line for the card.
    pub card: &'static str,
    pub upstream: Upstream,
    pub overview: &'static [&'static str],
    pub highlights: &'static [(&'static str, &'static str)],
    pub features: &'static [(&'static str, bool, &'static str)],
    /// Sister crates it uses: (slug, optional, what for).
    pub deps: &'static [(&'static str, bool, &'static str)],
    pub quickstart: &'static [Snippet],
    /// What the port matches the original on.
    pub parity: &'static str,
    pub differences: &'static [&'static str],
    pub perf: &'static [Table],
    pub perf_notes: &'static [&'static str],
    pub verification: &'static [&'static str],
    pub scope: &'static [&'static str],
    pub docs: &'static [(&'static str, &'static str)],
}

const STD_DOCS: &[(&str, &str)] = &[
    ("Guide", "docs/guide.md"),
    ("Verification", "docs/verification.md"),
    ("Performance", "docs/performance.md"),
];

pub const CRATES: &[Crate] = &[
    // ------------------------------------------------------------------ compression
    Crate {
        slug: "libdeflate_nrp",
        version: "0.4.0",
        category: Category::Compression,
        licence: "MIT",
        tagline: "DEFLATE, zlib and gzip compression in pure, safe `#![no_std]` Rust, bit-identical to libdeflate.",
        card: "DEFLATE, zlib and gzip, bit-identical to libdeflate at levels 0 and 2–9, with near-optimal levels 10–12.",
        upstream: Upstream { name: "libdeflate", version: "1.26", by: "Eric Biggers", url: "https://github.com/ebiggers/libdeflate", language: "C" },
        overview: &[
            "libdeflate_nrp is a native Rust port of Eric Biggers's [libdeflate](https://github.com/ebiggers/libdeflate) v1.26. Its compressor produces the same streams as libdeflate, byte for byte, at levels 0 and 2 to 9, includes a fast hash-table matchfinder at level 1, and provides near-optimal iterative cost-model match parsing at levels 10 to 12. Its decompressor accepts and rejects the same streams libdeflate does.",
            "It is the DEFLATE engine under [openexr_nrp](../openexr_nrp/), where OpenEXR's DWA compression stores libdeflate's exact output, and the optional fast path of [stb_image_nrp](../stb_image_nrp/)'s PNG reader.",
        ],
        highlights: &[
            ("Bit-identical output", "Every stream at levels 0 and 2 to 9 matches libdeflate's at the same level, which matters for formats such as OpenEXR's DWA compression."),
            ("Near-optimal levels 10 to 12", "`Level::BEST` runs multi-pass forward dynamic programming over each block for maximum density."),
            ("Full RFC 1952 gzip headers", "`GzipHeader` emits and parses `MTIME`, `OS`, `XFL`, `FEXTRA`, `FNAME`, `FCOMMENT` and a verified 16-bit `FHCRC`."),
            ("Exact, zero-allocation decompression", "Valid streams decompress to the same bytes and damaged ones fail with the same error, using compact two-level inline tables."),
            ("Zero dependencies, `#![no_std]`", "`core` and `alloc` only; verified on `thumbv7em-none-eabihf` and `wasm32`."),
            ("No `unsafe` code", "Enforced by `#![forbid(unsafe_code)]`."),
        ],
        features: &[],
        deps: &[],
        quickstart: &[Snippet {
            title: "Compress, decompress, and write gzip metadata",
            lang: Lang::Rust,
            code: r#"use libdeflate_nrp::{
    Error, GzipHeader, Level, gzip_compress_with_header, gzip_decompress_with_header,
    zlib_compress, zlib_compress_bound, zlib_decompress,
};

let data = b"to be or not to be, that is the question; ".repeat(100);

let stream = zlib_compress(&data, Level::DEFAULT);
assert!(stream.len() <= zlib_compress_bound(data.len()));

let mut decompressed = vec![0; data.len()];
let result = zlib_decompress(&stream, &mut decompressed).unwrap();
assert_eq!(result.bytes_written, data.len());
assert_eq!(decompressed, data);

// Near-optimal compression with RFC 1952 gzip metadata and a 16-bit header CRC:
let header = GzipHeader {
    mtime: 1_700_000_000,
    os: 3,
    name: Some(b"hamlet.txt".to_vec()),
    header_crc: true,
    ..GzipHeader::default()
};
let gz = gzip_compress_with_header(&data, Level::BEST, &header);
let (res, parsed) = gzip_decompress_with_header(&gz, &mut decompressed).unwrap();
assert_eq!(res.bytes_written, data.len());
assert_eq!(parsed, header);

// An output buffer that is too small is reported, not overrun.
let mut short = vec![0; data.len() - 1];
assert_eq!(zlib_decompress(&stream, &mut short), Err(Error::InsufficientSpace));"#,
        }],
        parity: "The same compressed bytes at levels 0 and 2 to 9; the same decompressed bytes or the same error for every input.",
        differences: &[
            "**Written as idiomatic Rust**, not translated line by line; at levels 0 and 2 to 9, what it computes is byte-for-byte identical.",
            "**Levels 10 to 12 are its own.** They gather candidate matches in deep hash chains, rather than libdeflate's binary-tree matchfinder, and run iterative minimum-cost forward dynamic programming, so their output is dense but not libdeflate's.",
            "**Richer gzip headers.** Optional fields (`FEXTRA`, `FNAME`, `FCOMMENT`, `FHCRC`) are written and parsed, beyond libdeflate's minimal 10-byte gzip writer.",
            "**A safe fast loop.** Away from buffer ends the decompressor refills 64 bits at a time; near them it falls back to byte-by-byte refilling, so truncated and damaged streams fail exactly as libdeflate's do.",
            "**Not ported:** libdeflate's processor-specific SIMD and BMI2 assembly.",
        ],
        perf: &[Table {
            caption: "4 MiB of synthetic data, one core of a 2.1 GHz Intel Xeon, generic x86-64, megabytes of input a second.",
            head: &["Data", "Level", "Output size", "Compress", "Decompress"],
            rows: &[
                &["Text-like", "0", "100.0%", "2,190 MB/s", "2,360 MB/s"],
                &["Text-like", "2", "23.5%", "71 MB/s", "301 MB/s"],
                &["Text-like", "6", "20.2%", "35 MB/s", "406 MB/s"],
                &["Text-like", "9", "18.1%", "5 MB/s", "432 MB/s"],
                &["Binary-like", "2", "15.2%", "131 MB/s", "348 MB/s"],
                &["Binary-like", "6", "13.7%", "105 MB/s", "382 MB/s"],
                &["Binary-like", "9", "13.7%", "44 MB/s", "401 MB/s"],
            ],
            ours: None,
            note: "Levels 10 to 12 trade more compression time for output smaller than level 9's.",
        }],
        perf_notes: &[],
        verification: &[
            "libdeflate_nrp is checked against libdeflate itself. `compare/compare.sh` builds libdeflate from a checkout (OpenEXR 3.5's bundled copy works too) with a C program that prints a running hash of everything it produces, and runs it beside the same program written against the port. Both generate the same data from each seed, and their hashes must agree.",
        ],
        scope: &[
            "Raw DEFLATE, zlib and RFC 1952 gzip streams in both directions, with `GzipHeader` metadata, Adler-32 and CRC-32, reusable `Compressor` and `Decompressor`, slice-based `*_compress_into` and bounded `*_decompress_vec` helpers, at every level `0..=12`.",
            "For general-purpose streaming zlib where libdeflate's block format is not needed, [miniz_nrp](../miniz_nrp/) is the alternative.",
        ],
        docs: STD_DOCS,
    },
    Crate {
        slug: "miniz_nrp",
        version: "0.4.0",
        category: Category::Compression,
        licence: "MIT",
        tagline: "zlib, gzip, raw DEFLATE and `.zip` archives in pure, safe Rust, bit-identical to miniz.",
        card: "zlib, gzip, raw DEFLATE and .zip archives, bit-identical to miniz at every level and option.",
        upstream: Upstream { name: "miniz", version: "3.1.0", by: "Rich Geldreich", url: "https://github.com/richgel999/miniz", language: "C" },
        overview: &[
            "`miniz_nrp` is a native Rust port of the compressor and decompressor of Rich Geldreich's [miniz](https://github.com/richgel999/miniz) v3.1.0, together with `std::io` streaming adapters and a pure-Rust `.zip` archive reader and writer. Its compressor produces the same streams as miniz, byte for byte, at every level and with every option, and its decompressor accepts and rejects exactly the streams miniz does.",
            "tinyexr and stb both store miniz's output, so [tinyexr_nrp](../tinyexr_nrp/) and [stb_image_write_nrp](../stb_image_write_nrp/) use it to stay byte-for-byte with their originals.",
        ],
        highlights: &[
            ("Bit-identical output", "Every DEFLATE and zlib stream matches miniz's, for formats and tools that store or compare miniz's output."),
            ("Exact decompression", "Valid zlib, raw DEFLATE and gzip streams decompress to the same bytes; damaged, truncated or oversized ones fail for the same reason."),
            ("Streaming and zero-allocation APIs", "Incremental `Compressor` / `Decompressor`, `std::io` encoders and decoders, and buffer-reusing `compress_into`, `decompress_into` and `decompress_slice`."),
            ("Pure-Rust `.zip` archives", "`ZipReader` / `ZipWriter` in `#![no_std]` + `alloc`, streaming variants with `std`, CRC-32 checks, Zip64 metadata and Zip-Slip path sanitisation."),
            ("Zero dependencies, `#![no_std]` ready", "No C compiler, no build script; verified on `thumbv7em-none-eabihf` and `wasm32`."),
            ("No `unsafe` code", "Enforced across library, tests, examples and fuzz targets."),
        ],
        features: &[
            ("std", true, "`miniz_nrp::io` streaming adapters, `ZipError::Io`, `ZipStreamReader` and `ZipStreamWriter`. Turn off for `#![no_std]` + `alloc`."),
            ("zip", true, "`miniz_nrp::zip`, the `.zip` reader and writer. Works with or without `std`."),
        ],
        deps: &[],
        quickstart: &[
            Snippet {
                title: "zlib in one call",
                lang: Lang::Rust,
                code: r#"use miniz_nrp::{DecompressError, Level, compress, crc32, decompress};

let data = b"to be or not to be, that is the question; ".repeat(100);

let stream = compress(&data, Level::DEFAULT);
assert_eq!(decompress(&stream, data.len()).unwrap(), data);

// A limit that is too small is reported, not exceeded.
assert_eq!(
    decompress(&stream, data.len() - 1),
    Err(DecompressError::OutputTooLarge)
);

assert_eq!(crc32(b"123456789"), 0xCBF4_3926);"#,
            },
            Snippet {
                title: ".zip archives",
                lang: Lang::Rust,
                code: r#"use miniz_nrp::Level;
use miniz_nrp::zip::{ZipReader, ZipWriter};

let mut writer = ZipWriter::new();
writer.add_directory("docs").unwrap();
writer.add_file("docs/readme.txt", b"archived in safe Rust", Level::DEFAULT).unwrap();
let archive = writer.finish().unwrap();

let reader = ZipReader::new(&archive).unwrap();
let entry = reader.entry_by_name("docs/readme.txt").unwrap().1;
assert_eq!(entry.sanitized_name(), Some("docs/readme.txt"));
assert_eq!(reader.extract_by_name("docs/readme.txt", 1024).unwrap(), b"archived in safe Rust");"#,
            },
        ],
        parity: "The same DEFLATE and zlib bytes at every level and with every option; the same decompressed bytes or the same failure for every input.",
        differences: &[
            "**Output is collected, not written to a callback.** `Compressor` keeps its output until `take_output` takes it (or `compress_into` swaps in your `Vec<u8>`); the blocks are the ones miniz writes.",
            "**One-shot and incremental decompression are separate.** `decompress_with`, `decompress_into` and `decompress_slice` decode whole inputs without a 32 KiB ring window; `Decompressor` keeps one to pause and resume anywhere.",
            "**No status codes.** Errors are `Result`s: `DecompressError`, `AlreadyFinished` and `zip::ZipError` replace miniz's integers.",
            "**`TDEFL_NONDETERMINISTIC_PARSING_FLAG` is not offered**, since it lets output depend on uninitialised memory.",
            "**Additions:** the `.zip` reader and writer and the `std::io` adapters. miniz's C `z_stream` wrapper and PNG writer are not included.",
        ],
        perf: &[Table {
            caption: "4 MiB of synthetic data, one core of a 2.1 GHz Intel Xeon, generic x86-64.",
            head: &["Data", "Level", "Output size", "Compress", "Decompress"],
            rows: &[
                &["Text-like", "1", "25.4%", "98 MB/s", "281 MB/s"],
                &["Text-like", "6", "18.7%", "12 MB/s", "406 MB/s"],
                &["Text-like", "9", "17.9%", "4 MB/s", "437 MB/s"],
                &["Binary-like", "1", "15.6%", "137 MB/s", "457 MB/s"],
                &["Binary-like", "6", "13.6%", "55 MB/s", "552 MB/s"],
                &["Binary-like", "9", "13.7%", "35 MB/s", "561 MB/s"],
            ],
            ours: None,
            note: "Level 0 stays slow for a level that only stores, because miniz still passes every byte through its window and hash chains to decide where blocks end, and the port keeps that.",
        }],
        perf_notes: &[],
        verification: &[
            "miniz_nrp is checked against miniz itself: `compare/compare.sh` builds a C program against a checkout of miniz and the same program against the port, and both print a running hash of everything they produce from the same seeds. The data covers eight kinds and many sizes, every level, strategy and format, random options, and compression in one call and in pieces.",
        ],
        scope: &[
            "Raw DEFLATE (RFC 1951), zlib (RFC 1950) and gzip (RFC 1952) in both directions, preset dictionaries, `std::io` adapters, `.zip` archives (`Stored` and `Deflate`), and `const fn` Adler-32 and CRC-32.",
            "For formats that store libdeflate's exact output, such as OpenEXR's DWA, [libdeflate_nrp](../libdeflate_nrp/) is the counterpart.",
        ],
        docs: STD_DOCS,
    },
    Crate {
        slug: "zstd_nrp",
        version: "0.4.0",
        category: Category::Compression,
        licence: "BSD-3-Clause OR GPL-2.0-only",
        tagline: "Zstandard compression in pure, safe Rust, bit-identical to zstd.",
        card: "Zstandard frames bit-identical to zstd at every level, bounded-window streaming and dictionary training.",
        upstream: Upstream { name: "zstd", version: "1.5.7", by: "Meta, originally Yann Collet", url: "https://github.com/facebook/zstd", language: "C" },
        overview: &[
            "`zstd_nrp` is a native Rust port of [zstd](https://github.com/facebook/zstd) v1.5.7: its compressor, which produces the frames `ZSTD_compress` produces, byte for byte, at every level from the negative ones to 22; and its reference decoder, which reads any frame and refuses a damaged one with the original's message.",
            "On top of the port sit true bounded-window streaming (`StreamCompressor` and `StreamDecompressor` in `no_std` + `alloc`, `io::Encoder` and `io::Decoder` with `std`) and pure-Rust RFC 8878 dictionary training.",
        ],
        highlights: &[
            ("Bit-identical frames", "Every level, all nine strategies, block splitting, long-distance matching and the entropy coders, as zstd has them."),
            ("Bounded-window streaming", "Arbitrarily large multi-block, multi-frame inputs in `O(window_size)` memory, with incremental `XXH64` checksums and skippable frames, in `no_std` or behind `std::io`."),
            ("Dictionary training", "`Dictionary::train` and `Dictionary::from_samples` build RFC 8878 dictionaries that shrink small structured records."),
            ("Zero dependencies, no `unsafe`", "Core + `alloc` without default features; no C compiler, no build script."),
        ],
        features: &[("std", true, "`io::Encoder` and `io::Decoder` over `Write` and `Read`. Turn off for `#![no_std]` + `alloc`.")],
        deps: &[],
        quickstart: &[
            Snippet {
                title: "One frame",
                lang: Lang::Rust,
                code: r#"use zstd_nrp::{Level, compress, decompress, decompressed_size};

let data = b"to be or not to be, that is the question; ".repeat(100);

let frame = compress(&data, Level::DEFAULT).unwrap();
assert!(frame.len() < data.len() / 10);

// The frame records its size; decompress takes the most it may produce.
assert_eq!(decompressed_size(&frame).unwrap(), Some(data.len() as u64));
assert_eq!(decompress(&frame, data.len()).unwrap(), data);"#,
            },
            Snippet {
                title: "Bounded-window streaming (no_std + alloc)",
                lang: Lang::Rust,
                code: r#"use zstd_nrp::{CompressOptions, Level, StreamCompressor, StreamDecompressor};

let mut enc = StreamCompressor::with_options(
    CompressOptions::new(Level::DEFAULT).with_checksum(true),
);
let mut compressed = Vec::new();
for chunk in b"incremental bounded-window zstd streaming! ".repeat(500).chunks(1024) {
    enc.update(chunk, &mut compressed).unwrap();
}
enc.finish(&mut compressed).unwrap();

let mut dec = StreamDecompressor::new();
let mut output = Vec::new();
for packet in compressed.chunks(64) {
    dec.decompress_chunk(packet, &mut output).unwrap();
}
dec.finish().unwrap();
assert_eq!(output.len(), 43 * 500);"#,
            },
            Snippet {
                title: "Dictionaries for small records",
                lang: Lang::Rust,
                code: r##"use zstd_nrp::{Dictionary, Level, compress, compress_with_dict, decompress_with_dict};

let samples: Vec<Vec<u8>> = (0..64u32)
    .map(|i| format!(r#"{{"service":"auth","status":200,"req_id":{i},"ok":true}}"#).into_bytes())
    .collect();
let sample_slices: Vec<&[u8]> = samples.iter().map(Vec::as_slice).collect();

let dict = Dictionary::from_samples(&sample_slices, 4096).unwrap();
let record = br#"{"service":"auth","status":200,"req_id":999,"ok":true}"#;

let plain = compress(record, Level::DEFAULT).unwrap();
let with_dict = compress_with_dict(record, Level::DEFAULT, &dict).unwrap();
assert!(with_dict.len() < plain.len());
assert_eq!(decompress_with_dict(&with_dict, record.len(), &dict).unwrap(), record);"##,
            },
        ],
        parity: "The same frames as `ZSTD_compress` at every level; the reference decoder's output, or its error message, for every frame.",
        differences: &[
            "**The reference decoder.** zstd's library has a fast, assembly-tuned decoder; this crate ports the simpler reference decoder, with word-at-a-time backward bit reading, doubling match copies and a circular streaming window.",
            "**Output grows as it is written.** Both decoders allocate as bytes are decoded, so a large window or output limit costs nothing for a small frame.",
            "**No raw pointers.** Positions in the data stand for pointers, and the work areas zstd carves from one block of memory are fields and local arrays.",
            "**Not ported:** multithreaded frame compression.",
        ],
        perf: &[Table {
            caption: "4 MB each of synthetic data, one core of a 2.1 GHz Intel Xeon, generic x86-64, MB/s.",
            head: &["Data", "Level", "Ratio", "Compress", "Decompress"],
            rows: &[
                &["Text-like", "-5", "24.4%", "201", "165"],
                &["Text-like", "3", "21.3%", "253", "242"],
                &["Text-like", "19", "15.1%", "1.3", "372"],
                &["Binary-like", "-5", "19.4%", "410", "399"],
                &["Binary-like", "3", "16.2%", "220", "351"],
                &["Binary-like", "19", "13.6%", "1.9", "474"],
            ],
            ours: None,
            note: "",
        }],
        perf_notes: &[],
        verification: &[
            "zstd_nrp is checked against zstd itself. `compare/compare.sh` builds zstd v1.5.7, without assembly and without threads, with C programs that print a running hash of what they produce, and runs them beside the port: frames of every kind made by zstd's library are decoded by both, and the same data is compressed by both at every level.",
        ],
        scope: &[
            "One-shot and reusable-context compression, RFC 8878 dictionary training, frame and multi-frame decompression, bounded-window `no_std` streaming and `std::io` streaming.",
        ],
        docs: STD_DOCS,
    },
    Crate {
        slug: "zfp_nrp",
        version: "0.4.0",
        category: Category::Compression,
        licence: "BSD-3-Clause",
        tagline: "ZFP compression of floating-point and integer blocks and fields in pure, safe `#![no_std]` Rust.",
        card: "ZFP for 1D–4D float and integer blocks and whole fields, bit-identical to zfp for 2D f32.",
        upstream: Upstream { name: "zfp", version: "1.0.1", by: "Lawrence Livermore National Laboratory", url: "https://github.com/LLNL/zfp", language: "C" },
        overview: &[
            "`zfp_nrp` is a native Rust port of the block and field coder of the [zfp](https://github.com/LLNL/zfp) library v1.0.1. It compresses 1D to 4D blocks of `f32`, 1D to 3D blocks of `f64`, 1D to 3D blocks of `i32`, 2D blocks of `i64`, and strided 2D and 3D `f32` fields, at a fixed rate, a fixed precision, a fixed error tolerance, or losslessly in reversible mode.",
            "It is the ZFP compression tinyexr adds with `TINYEXR_USE_ZFP`, under [tinyexr_nrp](../tinyexr_nrp/).",
        ],
        highlights: &[
            ("Bit-identical 2D `f32`", "Every 2D `f32` lossy block matches zfp's bit for bit in fixed-rate, fixed-precision, fixed-accuracy and default modes."),
            ("Every shape and type", "`f32` 1D–4D, `f64` 1D–3D, `i32` 1D–3D and `i64` 2D blocks, plus strided 2D and 3D fields with partial-block padding."),
            ("Self-describing streams", "`.zfp` headers with `compress_field_3d_with_header` and `decompress_field_3d_with_header`."),
            ("Zero dependencies, `#![no_std]` + `alloc`", "Verified on `thumbv7em-none-eabihf` and `wasm32-unknown-unknown`."),
        ],
        features: &[],
        deps: &[],
        quickstart: &[
            Snippet {
                title: "2D f32 blocks at a fixed rate",
                lang: Lang::Rust,
                code: r#"use zfp_nrp::{Block, Settings};

// Eight bits per value: every 4 × 4 block takes exactly 128 bits (16 bytes).
let settings = Settings::fixed_rate(8.0);
let blocks: [Block; 2] = [
    core::array::from_fn(|k| k as f32 * 0.25),
    core::array::from_fn(|k| (k as f32).sqrt()),
];

let bytes = settings.compress(&blocks);
assert_eq!(bytes.len(), 32);

let decoded = settings.try_decompress(&bytes, blocks.len()).unwrap();
for (block, decoded) in blocks.iter().zip(&decoded) {
    assert!(block.iter().zip(decoded).all(|(a, b)| (a - b).abs() < 0.05));
}"#,
            },
            Snippet {
                title: "A self-describing 3D volume",
                lang: Lang::Rust,
                code: r#"use zfp_nrp::{
    Dimensions, Settings, compress_field_3d_with_header, decompress_field_3d_with_header,
};

let (nx, ny, nz) = (17, 13, 9); // Non-multiples of 4 are padded automatically.
let volume: Vec<f32> = (0..nx * ny * nz)
    .map(|i| ((i as f32) * 0.05).sin() * 10.0)
    .collect();

let settings = Settings::fixed_accuracy(1e-3);
let stream = compress_field_3d_with_header(&settings, &volume, nx, ny, nz).unwrap();

let (header, restored) = decompress_field_3d_with_header(&stream).unwrap();
assert_eq!(header.dimensions, Dimensions::D3(nx, ny, nz));
assert!(volume.iter().zip(&restored).all(|(a, b)| (a - b).abs() <= 1e-3));"#,
            },
        ],
        parity: "Bit for bit on 2D `f32` lossy blocks in every mode, checked against zfp and against recorded golden streams.",
        differences: &[
            "**Settings and stream are separate.** zfp's `zfp_stream` bundles parameters with a mutable stream pointer; here `Settings` is `Copy` and passed beside a `BitStream` or `BitReader`.",
            "**Safe past the end of a stream.** Reading past the end yields zero bits rather than reading out of bounds, and `try_decompress*` and `decompress_field_*` report `Error::InputTooShort`.",
            "**The same answer on every processor.** Out-of-range float-to-integer conversions and `NaN` quantisation behave as on x86-64, on ARM and WebAssembly too.",
        ],
        perf: &[Table {
            caption: "200,000 2D f32 blocks (12.8 MB) of smooth data, one core of a 2.1 GHz Intel Xeon.",
            head: &["Mode", "Encode", "Decode"],
            rows: &[
                &["Fixed rate, 8 bits a value", "169 MB/s", "215 MB/s"],
                &["Fixed precision, 20 bit planes", "159 MB/s", "195 MB/s"],
                &["Fixed accuracy, 10⁻³", "152 MB/s", "168 MB/s"],
            ],
            ours: None,
            note: "Bit planes are transposed with 64-bit SWAR butterflies, and runs of zero bits are written in one operation.",
        }],
        perf_notes: &[],
        verification: &[
            "zfp_nrp is checked against zfp itself: `compare/compare.sh` builds zfp 1.0.1 from a checkout with a C program that prints a running hash of everything it produces, runs the same program written against the port, and compares. The settings cover every mode, including zero, negative, huge, infinite and NaN rates and tolerances.",
        ],
        scope: &[
            "The block and field coder: the formats above, `BitStream` / `BitReader` access one block at a time, and `.zfp` headers. zfp's compressed-array C++ classes are not part of it.",
        ],
        docs: STD_DOCS,
    },
    // ------------------------------------------------------------------ images
    Crate {
        slug: "stb_image_nrp",
        version: "0.4.0",
        category: Category::Images,
        licence: "MIT OR Unlicense",
        tagline: "Image file readers in pure, safe Rust, bit-identical to `stb_image.h`.",
        card: "PNG, BMP, JPEG, GIF, TGA, PSD, PNM, HDR and PIC readers: the same pixels and refusals as stb_image.h.",
        upstream: Upstream { name: "stb_image.h", version: "2.32", by: "Sean Barrett", url: "https://github.com/nothings/stb", language: "C (single header)" },
        overview: &[
            "stb_image_nrp is a native Rust port of every reader of Sean Barrett's [`stb_image.h`](https://github.com/nothings/stb) v2.32: PNG, BMP, JPEG, GIF, TGA, PSD, PNM, HDR and PIC. It produces the pixels the original produces, and refuses the files the original refuses, with the same reason, damaged files included.",
        ],
        highlights: &[
            ("The same pixels", "At 8 and 16 bits a channel and as floats, with any number of channels requested, and every frame of an animated GIF with its delay."),
            ("The same refusals", "A damaged file is read as the original reads it, or refused with the original's reason, categorised by `ErrorKind`."),
            ("Rich header metadata", "Format, size, EXIF orientation, colour space, transfer function, chromaticities and ICC profile, without decoding pixels."),
            ("`#![no_std]` ready", "No dependencies by default; the optional `fast-zlib` feature speeds up valid PNGs with libdeflate_nrp."),
        ],
        features: &[
            ("std", true, "Reading from `std::io::Read` streams and file paths. Turn off for `#![no_std]` + `alloc`."),
            ("fast-zlib", false, "Decompresses valid PNG `IDAT` data with [libdeflate_nrp](../libdeflate_nrp/); iPhone PNGs and damaged streams fall back to stb's own decoder, so pixels and errors are unchanged."),
        ],
        deps: &[("libdeflate_nrp", true, "`fast-zlib` PNG decoding")],
        quickstart: &[Snippet {
            title: "Inspect, then load",
            lang: Lang::Rust,
            code: r#"use stb_image_nrp::{
    Channels, ImageFormat, LoadOptions, TransferFunction, color_space, info, load,
};

// A PPM file of 2 by 1 pixels: one red, one blue.
let file = b"P6\n2 1\n255\n\xff\x00\x00\x00\x00\xff";

let header = info(file).unwrap();
assert_eq!((header.format, header.width, header.height), (ImageFormat::Pnm, 2, 1));
assert_eq!(color_space(file).unwrap().transfer, TransferFunction::Unknown);

// Read as RGBA (None keeps the file's channels).
let image = load(file, Some(Channels::Rgba), &LoadOptions::default()).unwrap();
assert_eq!(image.channels_in_file, Channels::Rgb);
assert_eq!(image.as_bytes(), [255, 0, 0, 255, 0, 0, 255, 255]);

// A damaged file is refused with the original's reason.
assert!(load(&file[..12], None, &LoadOptions::default()).is_err());"#,
        }],
        parity: "The same pixels, or the same refusal and reason, for every file, damaged files included.",
        differences: &[
            "**Settings per call.** The original's global settings are a `LoadOptions` passed to each call, so threads can read with different settings.",
            "**The plain C code path.** The port is of the original built with `STBI_NO_SIMD`, whose JPEG reader gives the same pixels on every processor; its SSE2 and NEON paths differ on some damaged files.",
            "**No uninitialised memory.** Where a damaged file leads the original to read memory it has not written, the port reads zeros.",
            "**Positive heights for top-down BMPs.** The original's `stbi_info` reports a negative height for them while its loader reports a positive one; `info` reports the positive height.",
        ],
        perf: &[Table {
            caption: "A photograph-like 1024 by 768 RGB image, one core of a 2.1 GHz Intel Xeon, megapixels a second.",
            head: &["Format", "Read"],
            rows: &[&["PNG", "74.3"], &["JPEG, quality 90", "109"], &["JPEG, quality 95", "68.2"], &["BMP", "363"]],
            ours: None,
            note: "Above quality 90 the JPEG keeps chroma at full resolution, which doubles the blocks to decode.",
        }],
        perf_notes: &[],
        verification: &[
            "stb_image_nrp is checked against `stb_image.h` itself, built with every reader, its plain C path, zero-filled memory and wrapping overflow so that a damaged file has one answer. `compare/compare.sh` runs it beside the port over the same synthetic files from each seed, and both print a running hash of the pixels each file is read as, or of the reason it is refused.",
        ],
        scope: &[
            "PNG (1 to 16 bits, palette, interlacing, `sRGB`, `gAMA`, `cHRM`, `iCCP`, `eXIf`), BMP (1 to 32 bits, without RLE), JPEG (baseline and progressive, EXIF and ICC), GIF (every frame), TGA, PSD (merged RGB image), PNM, Radiance HDR and Softimage PIC.",
            "The PNG reader's zlib decoder is available on its own as the `zlib` module.",
        ],
        docs: STD_DOCS,
    },
    Crate {
        slug: "stb_image_write_nrp",
        version: "0.4.0",
        category: Category::Images,
        licence: "MIT OR Unlicense",
        tagline: "PNG, BMP, TGA, HDR and JPEG writers in pure, safe `#![no_std]` Rust, bit-identical to `stb_image_write.h`.",
        card: "All five stb_image_write.h writers, byte for byte, plus a 16-bit PNG writer.",
        upstream: Upstream { name: "stb_image_write.h", version: "1.18", by: "Sean Barrett", url: "https://github.com/nothings/stb", language: "C (single header)" },
        overview: &[
            "`stb_image_write_nrp` is a native Rust port of all five writers of Sean Barrett's [`stb_image_write.h`](https://github.com/nothings/stb) v1.18 (PNG, BMP, TGA, Radiance HDR and JPEG), plus a standards-compliant 16-bit big-endian PNG writer. Every 8-bit and HDR writer produces the same file as the original, byte for byte, for the same image and settings.",
        ],
        highlights: &[
            ("Bit-identical files", "The PNG writer with its per-row filter choice and its own small zlib, BMP, uncompressed and RLE TGA, RLE Radiance `.hdr`, and the baseline JPEG writer after `jo_jpeg.cpp`, with its floating-point arithmetic in the original's order."),
            ("16-bit PNG", "`Image16` and `write_png_16`, which the original does not have."),
            ("Checked once, written cleanly", "`Image`, `Image16` and `HdrImage` validate size, channels, stride and buffer when made, with 32- and 64-bit overflow checks."),
            ("Buffer reuse and streaming", "`write_*`, `write_*_into` to reuse a `Vec<u8>`, and `write_*_to` any `std::io::Write`."),
        ],
        features: &[
            ("std", true, "`write_*_to` over `std::io::Write`. Turn off for `#![no_std]` + `alloc`."),
            ("miniz", false, "Smaller PNGs, compressed with [miniz_nrp](../miniz_nrp/)."),
            ("libdeflate", false, "Smaller PNGs, compressed with [libdeflate_nrp](../libdeflate_nrp/)."),
        ],
        deps: &[("miniz_nrp", true, "`miniz` PNG compression"), ("libdeflate_nrp", true, "`libdeflate` PNG compression")],
        quickstart: &[Snippet {
            title: "Every format from one image",
            lang: Lang::Rust,
            code: r##"use stb_image_write_nrp::{
    Channels, HdrImage, Image, Image16, WriteOptions, write_bmp, write_hdr, write_jpg, write_png,
    write_png_16, write_tga,
};

// A gradient, 64 by 32 pixels of RGB.
let (width, height) = (64, 32);
let pixels: Vec<u8> = (0..width * height)
    .flat_map(|i| [(i % width * 4) as u8, (i / width * 8) as u8, 128])
    .collect();
let image = Image::new(&pixels, width, height, Channels::Rgb).unwrap();
let options = WriteOptions::default();

let png = write_png(&image, &options);
let bmp = write_bmp(&image, &options);
let tga = write_tga(&image, &options);
let jpg = write_jpg(&image, 90, &options);
assert_eq!(&jpg[..2], &[0xFF, 0xD8]);

let pixels_16 = [0u16, 32_768, 65_535, 65_535, 16_384, 0];
let image_16 = Image16::new(&pixels_16, 2, 1, Channels::Rgb).unwrap();
let png_16 = write_png_16(&image_16, &options);
assert_eq!(png_16[24], 16); // IHDR bit depth

let hdr_pixels = [1.0f32, 0.5, 0.25, 2.0, 1.0, 0.5];
let hdr_image = HdrImage::new(&hdr_pixels, 2, 1, Channels::Rgb).unwrap();
assert!(write_hdr(&hdr_image, &options).starts_with(b"#?RADIANCE\n"));"##,
        }],
        parity: "The same file, byte for byte, from every 8-bit and HDR writer for the same image and settings.",
        differences: &[
            "**Settings are passed to each call**, not kept in globals, so threads can write with different settings.",
            "**Images are validated up front.** The original writes nothing (or, for BMP, a header with no pixels) for an invalid size and trusts the buffer's length; here such an `Image` cannot be made, and `try_write_jpg` / `try_write_tga` also check their 65,535-pixel limits.",
            "**Files are returned as bytes or written to `std::io::Write`**, rather than passed through a C callback or file path.",
            "**Addition:** the 16-bit PNG writer.",
        ],
        perf: &[Table {
            caption: "A photograph-like 1024 by 768 image, one core of a 2.1 GHz Intel Xeon, megapixels a second.",
            head: &["Format", "RGB", "RGBA"],
            rows: &[&["PNG", "11.5", "11.2"], &["BMP", "719", "684"], &["JPEG, quality 90", "71.5", "71.2"], &["JPEG, quality 95", "43.8", "43.9"]],
            ours: None,
            note: "PNG is the slowest by far, as in the original: every row is filtered five ways.",
        }],
        perf_notes: &[],
        verification: &[
            "stb_image_write_nrp is checked against `stb_image_write.h` itself, built with floating-point contraction disabled so the C compiler does not fuse the JPEG writer's multiplies and adds. `compare/compare.sh` runs it beside the port, with gcc or clang, over the same synthetic images from each seed, and compares a running hash of every file written.",
        ],
        scope: &[
            "PNG (8 or 16 bits a channel), BMP (24 bits, or 32 with alpha), TGA (8 bits a channel, 1 to 4 channels, raw or RLE), Radiance `.hdr` and baseline JPEG, to `Vec<u8>` or any `std::io::Write`.",
        ],
        docs: STD_DOCS,
    },
    Crate {
        slug: "tinyexr_nrp",
        version: "0.5.0",
        category: Category::Images,
        licence: "BSD-3-Clause",
        tagline: "OpenEXR files read and written in pure, safe Rust, bit-identical to tinyexr.",
        card: "OpenEXR files byte for byte as tinyexr writes them, every compression including DWAA, DWAB and ZFP.",
        upstream: Upstream { name: "tinyexr", version: "3.4.0", by: "Syoyo Fujita", url: "https://github.com/syoyo/tinyexr", language: "C++ (single header)" },
        overview: &[
            "tinyexr_nrp is a native Rust port of Syoyo Fujita's [tinyexr](https://github.com/syoyo/tinyexr) v3.4.0. It writes the `.exr` files tinyexr writes, byte for byte, reads the values tinyexr reads, and refuses the files tinyexr refuses, with the same code and message.",
            "It also reads and writes DWAA and DWAB, which tinyexr does not support, as OpenEXR does, through [openexr_nrp](../openexr_nrp/).",
        ],
        highlights: &[
            ("Every compression", "None, RLE, ZIPS, ZIP, PIZ, PXR24, B44 and B44A as tinyexr has them; DWAA and DWAB as OpenEXR 3.5 has them; and ZFP as tinyexr adds it."),
            ("Every layout, whole or streamed", "Scanlines and tiles with mip and rip levels, multi-part files, deep images, and `ScanlineReader` / `TileReader` for bands and tiles on demand."),
            ("Threads when wanted, `no_std` when needed", "`*_parallel` loaders and savers write byte-for-byte the same files; without default features it builds for `no_std + alloc`."),
            ("Damaged files refused safely", "Where tinyexr would read past the end of a damaged file, tinyexr_nrp refuses it."),
        ],
        features: &[
            ("std", true, "File and stream helpers and the deterministic multi-threaded `*_parallel` codecs."),
            ("dwa", true, "DWAA and DWAB compression, through [openexr_nrp](../openexr_nrp/)."),
            ("zfp", true, "tinyexr's ZFP compression, through [zfp_nrp](../zfp_nrp/)."),
        ],
        deps: &[("miniz_nrp", false, "zlib for ZIP and PXR24"), ("openexr_nrp", false, "DWA and shared codecs"), ("zfp_nrp", true, "`zfp` compression")],
        quickstart: &[Snippet {
            title: "Save, load, and stream a band of rows",
            lang: Lang::Rust,
            code: r#"use tinyexr_nrp::{ScanlineReader, load_rgba, save_floats};

// An image of 16 by 16 pixels of RGBA floats.
let (width, height) = (16, 16);
let rgba: Vec<f32> = (0..width * height * 4).map(|i| i as f32 / 64.0).collect();

// Saved as floats (true would store halves), as tinyexr's SaveEXRToMemory writes it.
let file = save_floats(&rgba, width, height, 4, false).unwrap();
assert_eq!(&file[..4], &[0x76, 0x2f, 0x31, 0x01]);

// Read back as RGBA floats, or stream just a horizontal row window on demand.
let image = load_rgba(&file).unwrap();
assert_eq!(image.data, rgba);

let mut reader = ScanlineReader::new(&file).unwrap();
let band = reader.read_rows(4, 6).unwrap();
assert_eq!((band.width, band.row_count), (16, 6));"#,
        }],
        parity: "The same `.exr` files, byte for byte, from the `_as_tinyexr` functions; the same values or the same error code and message when reading.",
        differences: &[
            "**Blocks that do not come out smaller.** The format stores a block raw when compressing does not shrink it; tinyexr does so for RLE, ZIP and PIZ but not for PXR24, B44 and B44A, so other readers misread some of its files. The port follows the format; the `_as_tinyexr` functions do as tinyexr does.",
            "**DWAA and DWAB**, which tinyexr refuses, are read and written as OpenEXR does.",
            "**Damaged files that stop tinyexr, or have it read past the end, are refused.** For multi-part and deep files the port reads past the end as zeros and as ones, and answers only where both agree, which is then tinyexr's answer whatever its memory holds.",
            "**What the writer is handed is checked** where tinyexr trusts it, and ZFP that tinyexr cannot write correctly is refused with an error of the port's own.",
        ],
        perf: &[Table {
            caption: "A photograph-like 1024 by 768 half-float RGBA image, one core of a 2.1 GHz Intel Xeon, megapixels a second.",
            head: &["Compression", "Save", "Load"],
            rows: &[
                &["None", "695", "1,062"],
                &["RLE", "67.1", "129"],
                &["ZIP", "8.6", "28.2"],
                &["PIZ", "18.1", "18.7"],
                &["B44", "58.7", "99.4"],
                &["DWAA", "15.4", "27.6"],
            ],
            ours: None,
            note: "Scratch buffers for PIZ, zlib and DWA are reused across chunks rather than allocated per block.",
        }],
        perf_notes: &[],
        verification: &[
            "tinyexr_nrp is checked against tinyexr v3.4.0 itself, built without threads, with miniz for ZIP and with `TINYEXR_USE_ZFP` against zfp 1.0.1, zero-filled memory and wrapping overflow. `compare/compare.sh` runs it beside the port's `_as_tinyexr` functions over the same synthetic images and files, and compares their output byte for byte.",
        ],
        scope: &[
            "`.exr` files of one part and of several, scanlines and tiles, mip and rip levels, deep images, halves, floats and 32-bit integers, every compression above, read from and written to memory or, with `std`, files and streams.",
        ],
        docs: STD_DOCS,
    },
    Crate {
        slug: "openexr_nrp",
        version: "0.4.0",
        category: Category::Images,
        licence: "BSD-3-Clause",
        tagline: "OpenEXR's DWAA/DWAB and core stateless codecs in pure, safe `#![no_std]` Rust, bit-identical to OpenEXRCore.",
        card: "DWAA, DWAB and OpenEXRCore's half, RLE, ZIP and Huffman codecs, identical on every processor.",
        upstream: Upstream { name: "OpenEXRCore", version: "3.5.4", by: "Academy Software Foundation, DreamWorks Animation", url: "https://github.com/AcademySoftwareFoundation/openexr", language: "C" },
        overview: &[
            "`openexr_nrp` is a native `#![no_std]` Rust port of DWAA and DWAB, DreamWorks Animation's lossy compressions for `.exr` files, together with OpenEXRCore's stateless `half`, `rle`, `zip` and `huf` codecs, as OpenEXRCore, the C core of [OpenEXR](https://github.com/AcademySoftwareFoundation/openexr) v3.5.4, implements them.",
            "It compresses and decompresses a block of an image's lines at a time, producing OpenEXRCore's blocks byte for byte as OpenEXRCore makes them on x86-64, whatever machine it runs on. [tinyexr_nrp](../tinyexr_nrp/) reads and writes whole `.exr` files through it.",
        ],
        highlights: &[
            ("Bit-identical blocks", "Channel classification, Y'CbCr conversion, the DCT, quantisation, and the RLE, zlib and Huffman coding all match OpenEXRCore with AVX and F16C, NaN payloads included."),
            ("Exact decompression", "Every block, intact or damaged, decompresses to what OpenEXRCore makes of it, or fails with the same error."),
            ("Portable", "The SIMD arithmetic is reproduced in plain Rust, so blocks are the same on every platform; OpenEXRCore's own differ on machines without AVX and F16C."),
            ("Modular", "Crates that only need `half`, `rle`, `zip` and `huf` can leave out `dwa` and its perceptual tables."),
        ],
        features: &[("dwa", true, "DWAA and DWAB and their perceptual lookup tables.")],
        deps: &[("libdeflate_nrp", false, "zlib streams, levels 0 to 12")],
        quickstart: &[Snippet {
            title: "Compress a block with DWA",
            lang: Lang::Rust,
            code: r#"use openexr_nrp::PixelType;
use openexr_nrp::dwa::{AcCompression, Channel, DEFAULT_LEVEL, compress, decompress_chunk};

// Three half-float channels, in the order of their names, as a file stores them.
let channels: Vec<Channel> = ["B", "G", "R"]
    .iter()
    .map(|&name| Channel { name, pixel_type: PixelType::Half, linear: false })
    .collect();

// A block of 16 lines of 16 pixels: each line holds each channel's values in turn.
let (width, lines) = (16, 16);
let mut raw = Vec::new();
for y in 0..lines {
    for c in 0..3 {
        for x in 0..width {
            let half = 0x3400u16 + (x * 32 + y * 16 + c * 64) as u16;
            raw.extend_from_slice(&half.to_le_bytes());
        }
    }
}

// OpenEXR's default level, 45.0.
let block = compress(&raw, &channels, width, lines, DEFAULT_LEVEL, AcCompression::Huffman).unwrap();
assert!(block.len() < raw.len());

// Back again, close to the original: DWA is lossy.
let mut back = vec![0u8; raw.len()];
decompress_chunk(&block, &channels, width, lines, &mut back).unwrap();"#,
        }],
        parity: "The same blocks, byte for byte, as OpenEXRCore makes on x86-64 with AVX and F16C, on any machine; the same decompressed pixels or error for every block.",
        differences: &[
            "**A block at a time.** Blocks are given as bytes with a list of channels, rather than through OpenEXRCore's encode and decode pipelines and chunk tables.",
            "**The same arithmetic everywhere.** OpenEXRCore picks its code by processor, and its AVX/F16C path rounds and handles NaNs differently from its scalar code; this crate always reproduces the AVX/F16C results.",
            "**Fixed lookup tables.** OpenEXRCore builds its perceptual tables with the C library's `powf` and `logf`; this crate embeds the tables glibc produces.",
        ],
        perf: &[Table {
            caption: "A 1024 by 512 image of half-float ABGR and a float Z, one core of a 2.1 GHz Intel Xeon, megapixels a second.",
            head: &["Compression", "Compress", "Decompress", "Size"],
            rows: &[&["DWAA", "11.8", "26.4", "2.1% of raw"], &["DWAB", "14.2", "26.6", "1.5% of raw"]],
            ours: None,
            note: "",
        }],
        perf_notes: &[],
        verification: &[
            "`openexr_nrp` is checked against OpenEXRCore itself: `compare/compare.sh` builds a C program against a CMake build of OpenEXR v3.5.4 and runs it beside the same program written against the port, over the same synthetic blocks of one to many channels of halves, floats and integers, and compares a running hash of everything they produce.",
        ],
        scope: &[
            "DWAA and DWAB blocks, with reusable `dwa::Context` state and per-channel subsampling, plus OpenEXRCore's stateless `half`, `rle`, `zip` and `huf` codecs. Reading and writing `.exr` headers and chunk tables is [tinyexr_nrp](../tinyexr_nrp/)'s work.",
        ],
        docs: STD_DOCS,
    },
    Crate {
        slug: "rustbcx",
        version: "0.9.0",
        category: Category::Images,
        licence: "Apache-2.0",
        tagline: "Deterministic BC1–BC7 GPU texture compression in pure, safe Rust.",
        card: "BC1–BC7 and BC6H texture compression, bit-identical to bc7enc_rdo and friends, to .dds, .ktx and .ktx2.",
        upstream: Upstream { name: "bc7enc_rdo", version: "and related encoders", by: "Richard Geldreich, with Binomial, Intel and others", url: "https://github.com/richgel999/bc7enc_rdo", language: "C++ and ISPC" },
        overview: &[
            "rustbcx encodes and decodes block-compressed and uncompressed GPU textures, from single blocks to complete mipmapped textures in `.dds`, `.ktx` and `.ktx2` containers, sourced from image files of every common kind or raw pixels.",
            "Its codecs are faithful ports of established C++ and ISPC libraries, principally Richard Geldreich's [bc7enc_rdo](https://github.com/richgel999/bc7enc_rdo), and reproduce their output exactly with no external toolchain. It is the crate the rest of the foundry grew out of: its image codecs and supercompression became the `_nrp` crates.",
        ],
        highlights: &[
            ("Bit-identical output", "Every block matches its reference encoder byte for byte."),
            ("Complete format coverage", "BC1 to BC5 (unsigned and signed), BC7, signed and unsigned BC6H, 3D unit-normal BC5, and uncompressed `Rgba8`, `Srgba8`, `Bgra8`, `Rgba16F`, `R8` and `Rg8`."),
            ("Whole textures", "Mipmapped 2D textures, arrays, cube maps and volumes, sRGB, alpha-weighted and normal-map downsampling, and alpha-coverage preservation."),
            ("No C++ build, no ISPC", "Its only dependencies are its sister `_nrp` ports; without default features it is a dependency-free `#![no_std]` crate."),
        ],
        features: &[
            ("std", true, "Multithreading, file helpers and `std::io` streaming."),
            ("dds", true, "`.dds` reading and writing."),
            ("ktx", true, "`.ktx` and `.ktx2` reading and writing."),
            ("zlib", true, "zlib supercompression for `.ktx2`, through [miniz_nrp](../miniz_nrp/)."),
            ("zstd", true, "Zstandard supercompression for `.ktx2`, through [zstd_nrp](../zstd_nrp/)."),
            ("image-io", true, "`.png`, `.bmp`, `.jpg`, `.tga`, `.hdr` and more, through the stb ports."),
            ("exr", true, "`.exr` through [tinyexr_nrp](../tinyexr_nrp/)."),
            ("nightly-simd", false, "The hottest `bc7e` loop with `std::simd`, on a nightly compiler. The blocks are the same."),
        ],
        deps: &[
            ("stb_image_nrp", true, "`image-io` reading"),
            ("stb_image_write_nrp", true, "`image-io` writing"),
            ("tinyexr_nrp", true, "`exr`"),
            ("miniz_nrp", true, "`zlib` for `.ktx2`"),
            ("zstd_nrp", true, "`zstd` for `.ktx2`"),
        ],
        quickstart: &[Snippet {
            title: "An image to a mipmapped .dds",
            lang: Lang::Rust,
            code: r#"use rustbcx::image::Image;
use rustbcx::rdo_bc_encoder::{BlockFormat, RdoBcParams};
use rustbcx::texture::{self, Texture};

// An image is a width, a height, and RGBA bytes in rows from the top.
let (width, height) = (64u32, 48u32);
let rgba: Vec<u8> = (0..width * height)
    .flat_map(|i| [(i % width * 4) as u8, (i / width * 5) as u8, 128, 255])
    .collect();
let image = Image::from_rgba8(width, height, &rgba).unwrap();

let mut params = RdoBcParams::new();
params.format = BlockFormat::Bc7; // or Bc1, Bc2, Bc3, Bc4, Bc5
params.bc7_uber_level = 3;        // 0 is fastest, 6 best

// Packed on all the machine's cores, every mip level down to one pixel.
let texture = texture::compress(&image, &params, true).unwrap();
assert_eq!(texture.levels.len(), 7);

// The file's ending says which kind to write: .dds, .ktx or .ktx2.
let path = std::env::temp_dir().join("rustbcx-example.dds");
texture.save(&path).unwrap();
assert_eq!(Texture::load(&path).unwrap(), texture);"#,
        }],
        parity: "The same block, byte for byte, as each reference encoder; containers that other tools read and write.",
        differences: &[
            "**No hand-written SIMD by default.** Stable Rust has no SIMD without `unsafe`, and the crate has none; its speed comes from every core and from loops the compiler vectorises. On one core, the ISPC originals built for AVX2 are faster.",
            "**Zstandard frames are written whole**, without a dictionary or checksum, at every level; frames of every kind can be read.",
            "**No BasisLZ**, the third `.ktx2` supercompression, which is specific to Basis Universal's ETC1S.",
            "**x86 float-to-integer behaviour everywhere.** Where an original converts a float that does not fit, the ports return what x86 returns on every processor, so output is identical everywhere; the originals would differ elsewhere.",
        ],
        perf: &[Table {
            caption: "A 512 × 512 image (16,384 blocks) on a two-core x86-64 machine, thousands of blocks a second.",
            head: &["Configuration", "One thread", "Two threads"],
            rows: &[
                &["BC1, level 5", "3,160", "5,000"],
                &["BC3, level 10", "136", "290"],
                &["BC5", "113", "192"],
                &["BC7, `bc7enc`, uber 0", "169", "310"],
                &["BC7, `bc7e`, `ultrafast`", "302", "551"],
                &["BC7, `bc7e`, `slowest`", "8.2", "15"],
                &["BC6H, `veryfast`", "1,200", "1,890"],
            ],
            ours: None,
            note: "",
        }],
        perf_notes: &[
            "On one thread of the same machine, `bc7e` takes about 80% of the time of the strict SSE2 build of `bc7e.ispc`, and about 20% longer than its AVX2 fast-math build. BC6H takes about 50% longer than the strict SSE2 build of Intel's encoder, which processes four blocks at a time.",
        ],
        verification: &[
            "The repository includes a harness that compares each port with its original directly: `compare/compare.sh` builds the originals, runs synthetic blocks, images and files through both, and confirms that the results are identical byte for byte. Golden tests pin the output, and container files are checked against other tools.",
        ],
        scope: &[
            "`rgbcx` (BC1, BC3, BC4, BC5), `bc2`, `bc7enc`, `bc7e` and `bc7decomp` (BC7), `bc6h` and `bc6h_enc` (BC6H, after bcdec, Intel's ISPC Texture Compressor and DirectXTex), rate-distortion optimisation (`ert`, `rdo_bc_encoder`), and `image`, `texture`, `dds` and `ktx`.",
            "`.exr` channels are taken as sampled at every pixel, as tinyexr takes them; deep images are read but not written.",
        ],
        docs: &[
            ("Examples", "docs/examples.md"),
            ("Guide", "docs/guide.md"),
            ("Behaviour", "docs/behaviour.md"),
            ("Verification", "docs/verification.md"),
            ("Performance", "docs/performance.md"),
            ("Credits", "docs/credits.md"),
        ],
    },
    // ------------------------------------------------------------------ audio & video
    Crate {
        slug: "ogg_nrp",
        version: "0.3.0",
        category: Category::Media,
        licence: "BSD-3-Clause",
        tagline: "The Ogg container in pure, safe Rust, byte for byte as libogg.",
        card: "Ogg pages, packets and bit packers byte for byte as libogg, with multiplexing and seeking.",
        upstream: Upstream { name: "libogg", version: "1.3.5", by: "Xiph.Org Foundation", url: "https://github.com/xiph/ogg", language: "C" },
        overview: &[
            "ogg_nrp is a native Rust port of [libogg](https://github.com/xiph/ogg) 1.3.5, the container of Vorbis, Theora, Opus and FLAC streams. It finds the pages in a file and gives each stream's packets, puts packets into pages, multiplexes and demultiplexes multi-stream files, seeks by granule position, and has the bit packers a codec reads and writes its packets with.",
            "[theora_nrp](../theora_nrp/) reads its packets with it, and [rustb-vorbis](../rustb-vorbis/) can.",
        ],
        highlights: &[
            ("Byte-for-byte output", "Every page, packet and return value matches libogg's, in both directions, damaged input included."),
            ("Everything libogg has, and more", "`SyncState`, `StreamState` and the bit packers, plus `OggMuxer`, `OggDemuxer` and binary-search seeking by granule."),
            ("libogg's names", "The functions keep their names without the `ogg_` prefix, as methods, and return what libogg returns, so its documentation reads for this crate too."),
            ("Zero dependencies, `#![no_std]` ready", "Framing, bit packing, muxing and demuxing work in `no_std` + `alloc`."),
        ],
        features: &[("std", true, "The `seek` module and `std::io` helpers. Turn off for `#![no_std]` + `alloc`.")],
        deps: &[],
        quickstart: &[
            Snippet {
                title: "Pages to packets",
                lang: Lang::Rust,
                code: r#"use ogg_nrp::{StreamState, SyncState};

fn packets(file: &[u8]) -> Vec<Vec<u8>> {
    let mut sync = SyncState::new();
    sync.write(file);
    let mut stream: Option<StreamState> = None;
    let mut found = Vec::new();
    loop {
        let (got, page) = sync.pageout();
        if got == 0 {
            break; // no more whole pages
        }
        let Some(page) = page else { continue }; // bytes skipped to the next page
        let stream = stream.get_or_insert_with(|| StreamState::new(page.serialno()));
        if stream.pagein(&page) != 0 {
            continue; // a page of another stream
        }
        loop {
            match stream.packetout() {
                (0, None) => break, // no more whole packets on this page
                (1, Some(packet)) => found.push(packet.packet.to_vec()),
                _ => {} // -1: a hole before the next packet; keep reading
            }
        }
    }
    found
}"#,
            },
            Snippet {
                title: "Multiplex, seek, demultiplex",
                lang: Lang::Rust,
                code: r#"use ogg_nrp::{OggDemuxer, OggMuxer, OggSeeker, Packet};
use std::io::Cursor;

let mut muxer = OggMuxer::new();
muxer.add_stream(1).unwrap(); // video
muxer.add_stream(2).unwrap(); // audio
muxer.submit_header_packet(1, b"\x80theora-id").unwrap();
muxer.submit_header_packet(2, b"\x01vorbis-id").unwrap();
muxer.flush_headers();

let mut v_pkt = Packet::new(b"video-frame-1");
v_pkt.granulepos = 1;
v_pkt.e_o_s = 1;
muxer.submit_packet(1, &v_pkt, 40_000).unwrap();

let mut bytes = Vec::new();
for page in muxer.finish() {
    page.write_to(&mut bytes).unwrap();
}

// Bisect to a target timestamp:
let mut seeker = OggSeeker::new(Cursor::new(&bytes));
let hit = seeker
    .bisect_to_granule(1, 40_000, |gp| (gp >= 0).then_some(gp as u64 * 40_000))
    .unwrap();
assert_eq!(hit.granulepos, Some(1));

// And back into packets:
let mut demuxer = OggDemuxer::new();
demuxer.write(&bytes);
demuxer.mark_eof();
while let Some((serial, packet)) = demuxer.next_packet() {
    let _ = (serial, packet);
}"#,
            },
        ],
        parity: "Every page, packet and return value, in both directions, damaged input included.",
        differences: &[
            "**Borrowed, not pointed to.** A page or packet the C library returns as pointers into its buffers is a pair of slices borrowed from the state, good until the next call, and the compiler holds you to it.",
            "**Nothing to free.** `ogg_stream_destroy`, `ogg_sync_destroy` and `ogg_packet_clear` have no counterpart; `clear` still leaves a state that refuses every call, as in C.",
            "**A page number is never negative** (the C library's `long` where it has 64 bits).",
            "**Hand-built pages are checked.** `StreamState::pagein` refuses a page whose lengths disagree with its segment table, where the C library would read past its end.",
            "**Additions:** `OggDemuxer`, `OggMuxer` and `seek` build on `SyncState` and `StreamState` without changing any low-level framing.",
        ],
        perf: &[],
        perf_notes: &[],
        verification: &[
            "ogg_nrp is checked against libogg itself: `compare/compare.sh` builds a C program against libogg 1.3.5 and runs it beside the same program written against the port. Both make the same input from each seed (the bit packers in both orders with values of every width, packets of every awkward size, damaged and truncated pages) and everything they give back is compared byte for byte.",
        ],
        scope: &["Everything in libogg: sync, stream and page state, packets, and the LSB- and MSB-first bit packers, plus multiplexing, demultiplexing and seeking."],
        docs: &[("Guide", "docs/guide.md"), ("Verification", "docs/verification.md")],
    },
    Crate {
        slug: "rustb-vorbis",
        version: "0.3.0",
        category: Category::Media,
        licence: "MIT OR Unlicense",
        tagline: "A pure-Rust Ogg Vorbis decoder with stb_vorbis's exact output, and faster.",
        card: "Ogg Vorbis decoded sample for sample as stb_vorbis, 9 to 18% faster than its best C build.",
        upstream: Upstream { name: "stb_vorbis", version: "1.22", by: "Sean Barrett", url: "https://github.com/nothings/stb/blob/master/stb_vorbis.c", language: "C (single file)" },
        overview: &[
            "rustb-vorbis is a pure-Rust Ogg Vorbis decoder, ported from Sean Barrett's [stb_vorbis](https://github.com/nothings/stb/blob/master/stb_vorbis.c) 1.22. Its goal is simple: decode Ogg Vorbis exactly the way stb_vorbis does, in safe Rust, with nothing else to install.",
            "Rust already has good Vorbis decoders, notably [lewton](https://crates.io/crates/lewton) and [Symphonia](https://crates.io/crates/symphonia); if you want one inside a wider audio library, one of those is probably the better choice. rustb-vorbis is for moving a C or C++ project that uses stb_vorbis to Rust without its audio changing, or for a small decoder with no dependencies at all.",
        ],
        highlights: &[
            ("Bit-identical output", "It follows stb_vorbis function by function and keeps its floating-point operations in the same order, so the samples are the same, as floats and as 16-bit integers."),
            ("Faster than the C", "9 to 18% less time than the fastest gcc or clang build of stb_vorbis measured, from safer code, not different arithmetic."),
            ("Every interface, and more", "From memory, from disk, pushed piece by piece, or raw demuxed packets; Floor 1 and legacy Floor 0 streams."),
            ("`#![no_std]` + `alloc`", "Bare-metal and WebAssembly builds use pure-Rust maths within 1 ULP, keeping seeking and every decoder."),
        ],
        features: &[
            ("std", true, "File and `std::io::{Read, Seek}` APIs, with `std` maths for stb_vorbis's exact output."),
            ("ogg", false, "[ogg_nrp](../ogg_nrp/) integration: `VorbisHeaderUnpacker` and `decode_ogg_packet`, with or without `std`."),
        ],
        deps: &[("ogg_nrp", true, "`ogg` packet integration")],
        quickstart: &[
            Snippet {
                title: "A whole file in one call",
                lang: Lang::Rust,
                code: r#"let file = std::fs::read("sound.ogg")?;
let (channels, sample_rate, samples) = rustb_vorbis::decode_memory(&file)?;
// `samples` holds interleaved 16-bit samples."#,
            },
            Snippet {
                title: "A little at a time",
                lang: Lang::Rust,
                code: r#"use rustb_vorbis::Vorbis;

let file = std::fs::read("sound.ogg")?;
let mut vorbis = Vorbis::open(&file)?;
let info = vorbis.info();

let mut buffer = vec![0i16; 4096 * info.channels];
loop {
    let frames = vorbis.get_samples_short_interleaved(info.channels, &mut buffer);
    if frames == 0 {
        break; // end of the stream
    }
    // buffer[..frames * info.channels] is ready to play or write out
}

vorbis.seek(44_100)?; // the next sample read is sample 44,100"#,
            },
        ],
        parity: "The same samples, to the bit, as floats and as 16-bit integers, with every floating-point operation in stb_vorbis's order.",
        differences: &[
            "**Only the first logical stream** is decoded by `Vorbis` and `VorbisPush`, as in stb_vorbis; for multi-stream files use `VorbisPacketDecoder` with ogg_nrp.",
            "**Page checksums** are checked when seeking or resyncing but not during normal decoding, as in stb_vorbis.",
            "**An empty page** is read when the file is in memory but taken for the end when read from disk; the port keeps this quirk.",
            "**Additions:** raw packet decoding (`VorbisPacketDecoder`), Floor 0 support and `#![no_std]` builds.",
        ],
        perf: &[Table {
            caption: "Six minutes of sound (three one-minute files, decoded twice each), 2.1 GHz Xeon, best of 50 runs.",
            head: &["Decoder", "16-bit samples", "Float frames", "From disk", "Instructions"],
            rows: &[
                &["rustb-vorbis", "0.222 s", "0.225 s", "0.230 s", "5.37 billion"],
                &["stb_vorbis, clang 18 `-O3`", "0.270 s", "0.246 s", "0.280 s", "7.07 billion"],
                &["stb_vorbis, clang 18 `-O2`", "0.274 s", "0.262 s", "0.304 s", "7.17 billion"],
                &["stb_vorbis, gcc 13 `-O3`", "0.301 s", "0.272 s", "0.312 s", "7.04 billion"],
                &["stb_vorbis, gcc 13 `-O2`", "0.337 s", "0.298 s", "0.348 s", "7.65 billion"],
            ],
            ours: Some(0),
            note: "About 1,600 times as fast as the sound plays. Times vary by several percent between runs; instruction counts are from callgrind.",
        }],
        perf_notes: &[
            "The gain does not come from `unsafe` code or different arithmetic. It comes from the code around it: loops over slices the compiler can see are in range, 16-bit samples converted several at a time, a tight residue loop, one table lookup per Huffman codeword where stb_vorbis uses two, and no allocation per packet.",
        ],
        verification: &[
            "`compare/dump.c` runs stb_vorbis over a folder of files and prints the result of every function it has: each way of reading samples, down-mixing, seeks to samples and frames, files on disk read whole and in sections, and the push API fed in pieces down to one byte. `examples/dump.rs` does the same with the crate, and `compare/compare.sh` confirms the output matches byte for byte.",
            "**23,622 sounds from three commercial games** decode identically from memory, from disk and through the push API: 2,350,638 lines of results with no differences. **142 synthetic sounds** (1 to 8 channels, 8 to 96 kHz, every libvorbis quality) match in all three builds of stb_vorbis. Of **3,600 randomly damaged files**, 3,598 match and stb_vorbis crashed on the other two; the port panicked on none.",
            "stb_vorbis builds its tables from π, which it takes from `M_PI` with gcc and clang but from a `float` of its own with Microsoft's compiler; the crate can be built to match either.",
        ],
        scope: &["Ogg Vorbis I decoding: whole files, files read as needed with seeking, pushed streams, and raw packets."],
        docs: &[("README", "README.md")],
    },
    Crate {
        slug: "theora_nrp",
        version: "0.3.0",
        category: Category::Media,
        licence: "BSD-3-Clause",
        tagline: "A Theora video decoder in pure, safe Rust, picture for picture as libtheora.",
        card: "Theora video picture for picture as libtheora, about 30% faster than its plain C, with .ogv playback and seeking.",
        upstream: Upstream { name: "libtheora", version: "1.1.1 (libtheoradec)", by: "Xiph.Org Foundation", url: "https://github.com/xiph/theora", language: "C" },
        overview: &[
            "theora_nrp is a native Rust port of the decoder of [libtheora](https://github.com/xiph/theora) 1.1.1, `libtheoradec`: the video codec of Ogg files (`.ogv`), which many games of the 2000s played their films in.",
            "It reads a stream's headers, decodes its frames into Y'CbCr or RGB, RGBA and BGRA pictures, seeks to any frame or timestamp, and filters frames as libtheora's post-processing does. Its packets come from [ogg_nrp](../ogg_nrp/).",
        ],
        highlights: &[
            ("Byte-for-byte pictures", "Every plane of every frame matches libtheora's, at all eight post-processing levels, damaged streams included."),
            ("Turnkey `.ogv` playback", "`OgvReader` opens any `Read`, keeps interleaved Vorbis and Opus packets, reports duration and frame count, and seeks by two-pass Ogg bisection."),
            ("BT.601 and BT.709", "`ColorMatrix` converts 4:2:0, 4:2:2 and 4:4:4 pictures straight to RGB, RGBA or BGRA."),
            ("Faster than libtheora's C", "About 30% less time on a game's video."),
        ],
        features: &[("std", true, "`OgvReader` over files and `std::io::Read`. Turn off for `#![no_std]` + `alloc`.")],
        deps: &[("ogg_nrp", false, "Ogg pages and packets")],
        quickstart: &[Snippet {
            title: "Play and seek an .ogv file",
            lang: Lang::Rust,
            code: r#"use theora_nrp::{ColorMatrix, OgvReadError, OgvReader};

fn play_and_seek(path: &str) -> Result<(), OgvReadError> {
    let mut reader = OgvReader::open_filename(path)?;
    let (width, height) = reader.picture_dimensions();
    let matrix = ColorMatrix::for_info(reader.info());
    let stride = width as usize * 4;
    let mut rgba = vec![0u8; stride * height as usize];

    if let Some(duration) = reader.duration_seconds()? {
        // Jump halfway through the video via two-pass Ogg keyframe bisection:
        reader.seek_to_time(duration * 0.5)?;
    }

    while let Some(frame) = reader.next_video_frame()? {
        frame.picture_rgba_with_matrix(&mut rgba, stride, matrix)?;
        // `rgba` now holds `width x height` packed RGBA pixels.
    }
    Ok(())
}"#,
        }],
        parity: "Every plane of every frame, at all eight post-processing levels, damaged streams included.",
        differences: &[
            "**Borrowed planes.** A picture's planes are slices borrowed from the decoder, good until the next packet, where the C library hands out pointers into its buffers.",
            "**Nothing to free** (`th_decode_free`, `th_setup_free`), and `th_decode_ctl`'s requests are methods of their own.",
            "**No stale memory.** Before the first packet, `ycbcr_out` gives a picture of zeros, where the C library gives whatever its memory holds.",
            "**Bug-for-bug where it shows.** libtheora indexes the wrong quantisation tables when working out its deringing filter's strength; so does this crate, or pictures at post-processing level 3 and up would differ.",
            "**Not ported:** libtheora's x86 assembly for the inverse DCT, loop filter and block copies.",
        ],
        perf: &[Table {
            caption: "A game's 640 by 368 video, 235 frames, every picture hashed, one core.",
            head: &["Decoder", "Time"],
            rows: &[&["theora_nrp", "0.37 s"], &["libtheora, plain C, `-O2`", "0.52 s"]],
            ours: Some(0),
            note: "About 635 frames a second at that size. libtheora's x86 assembly is left out of this comparison.",
        }],
        perf_notes: &[],
        verification: &[
            "theora_nrp is checked against libtheora itself: `compare/compare.sh` builds libtheora's decoder (its plain C) and libogg, and both decode the same videos at each of the eight post-processing levels, with the level changed and the position set on the way, and then with their packets damaged in as many ways as there are seeds. What each makes of every frame is compared.",
        ],
        scope: &["Theora's first version: 4:2:0, 4:2:2 and 4:4:4, frames of any size the format allows, post-processing levels 0 to 7, `.ogv` demuxing and seeking."],
        docs: STD_DOCS,
    },
    Crate {
        slug: "opal_nrp",
        version: "0.3.0",
        category: Category::Media,
        licence: "MIT",
        tagline: "The OPL3 FM synthesis chip of the AdLib and Sound Blaster cards, in pure, safe Rust.",
        card: "The Yamaha OPL3 sample for sample as opal, with DRO, IMF, HSC, CMF, RAD and VGM players.",
        upstream: Upstream { name: "opal", version: "3.0.0", by: "Bitdancer", url: "https://github.com/RealBitdancer/opal", language: "C" },
        overview: &[
            "opal_nrp is a native Rust port of [opal](https://github.com/RealBitdancer/opal) 3.0.0 by Bitdancer, an emulation of the Yamaha YMF262 (OPL3), with its OPL2 compatibility mode. These chips made the music and sound effects of most DOS games.",
            "Write the chip's registers as a game of the time did, and take stereo samples at your game's own rate.",
        ],
        highlights: &[
            ("Sample-for-sample output", "Every sample matches opal's, and through opal that of [Nuked-OPL3](https://github.com/nukeykt/Nuked-OPL3), at any output rate."),
            ("The whole chip", "Two- and four-operator FM, all eight waveforms, tremolo and vibrato, the rhythm instruments with their noise, the timers and the status register."),
            ("Music files", "`music::Player` plays DRO, IMF and WLF, HSC, CMF, RAD v1.0 and v2.1, and VGM, with seeking, rewinding and loop limits."),
            ("Fast", "39 times real time on one core with all 18 channels sounding, quicker than opal built by gcc or clang."),
        ],
        features: &[("vgz", false, "Compressed `.vgz` logs, through [miniz_nrp](../miniz_nrp/).")],
        deps: &[("miniz_nrp", true, "`vgz` files")],
        quickstart: &[
            Snippet {
                title: "Program the chip",
                lang: Lang::Rust,
                code: r#"use opal_nrp::Opal;

let mut chip = Opal::new(48_000);
chip.write(0x20, 0x01); // channel 0's modulator: frequency multiple 1
chip.write(0x40, 0x10); //   a little attenuation
chip.write(0x60, 0xF0); //   the fastest attack
chip.write(0x23, 0x01); // channel 0's carrier: frequency multiple 1
chip.write(0x63, 0xF0); //   the fastest attack
chip.write(0xA0, 0x44); // channel 0: frequency number 580, with block 4 440 Hz
chip.write(0xB0, 0x32); //   key on, block 4, the number's top bits

let mut buffer = [0f32; 2 * 480]; // 10 ms of stereo, left then right
chip.fill_f32(&mut buffer);"#,
            },
            Snippet {
                title: "Play a music file",
                lang: Lang::Rust,
                code: r#"use opal_nrp::music::Player;

let song = std::fs::read("theme.dro").unwrap();
let mut player = Player::new("theme.dro", song, 48_000).unwrap();
let mut buffer = [0i16; 2 * 1024];
while !player.is_finished() {
    player.fill(&mut buffer);
}"#,
            },
        ],
        parity: "Every sample, at any output rate, for any sequence of register writes and every supported music file.",
        differences: &[
            "**Read-only inspection.** opal exposes mutable channel and operator fields for visualisers; opal_nrp keeps its invariants private and offers snapshots through `channel_state`, `operator_state`, `register` and `registers`.",
            "**Routing is worked out when registers are written**, not at every sample, which is where its speed comes from.",
            "**Sample rates are `u32`.** 0 still selects the chip's own rate; opal's negative rates, which also do, cannot be given.",
            "**The players are a module.** opal keeps its format readers in an example player; here they are `music::Player`, adding DRO v2.0, CMF, RAD, VGM and VGZ.",
            "**Additions:** `#![no_std]`, `fill_f32`, `fill_planar_f32`, per-channel muting and save states (`to_bytes` / `from_bytes`).",
        ],
        perf: &[Table {
            caption: "A minute of sound at 48 kHz with all 18 channels sounding, one core of a 2.1 GHz Intel Xeon, best of five.",
            head: &["Build", "Time", "Instructions"],
            rows: &[
                &["opal_nrp", "1.54 s", "27.2 billion"],
                &["opal, gcc 13 `-O2`", "2.01 s", "31.9 billion"],
                &["opal, clang 18 `-O3`", "2.05 s", "34.6 billion"],
                &["opal, gcc 13 `-O3`", "2.12 s", "32.7 billion"],
            ],
            ours: Some(0),
            note: "23 to 27% less time than opal, and the sum of the samples is the same.",
        }],
        perf_notes: &[],
        verification: &[
            "opal_nrp is checked against opal itself: `compare/compare.sh` builds opal's core and its player's format readers from a checkout and runs them beside the port, comparing a running hash of every sample: register programs, each on a chip of its own at rates from 2 kHz upward; made-up music files of every format; and the seven HSC tracks in opal's `music` folder, each played for a minute.",
        ],
        scope: &["The YMF262 in OPL3 and OPL2 modes, and players for DOSBox DRO (v0.1 and v2.0), id Software IMF and WLF, HSC-Tracker, CMF, RAD v1.0 and v2.1, and VGM/VGZ."],
        docs: STD_DOCS,
    },
];

#[cfg(test)]
pub fn find(slug: &str) -> &'static Crate {
    CRATES.iter().find(|c| c.slug == slug).unwrap_or_else(|| panic!("no crate {slug}"))
}
