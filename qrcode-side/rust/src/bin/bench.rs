//! The qrcode side of `../../benchmark-qrcode`.
//!
//! `bench <op> <input-hex> <ecl> <version> <mode> <scale> <iterations>`
//!
//! `-auto` ops use qrcode's default API (it picks mixed-mode segments);
//! `-pinned` ops write one segment in the given mode, as bqr does.
//! Version 0 lets `enc-auto` choose.
use std::hint::black_box;
use std::io::Cursor;
use std::time::Instant;

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ImageFormat, Luma, Rgba};
use qrcode::bits::Bits;
use qrcode::optimize::{Parser, Segment};
use qrcode::render::svg;
use qrcode::{EcLevel, QrCode, QrResult, Version};

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn auto(data: &[u8], ecl: EcLevel, version: i16) -> QrResult<QrCode> {
    if version == 0 {
        QrCode::with_error_correction_level(data, ecl)
    } else {
        QrCode::with_version(data, Version::Normal(version), ecl)
    }
}

fn pinned(data: &[u8], ecl: EcLevel, version: i16, mode: &str) -> QrResult<QrCode> {
    let mut bits = Bits::new(Version::Normal(version));
    match mode {
        "N" => bits.push_numeric_data(data)?,
        "A" => bits.push_alphanumeric_data(data)?,
        _ => bits.push_byte_data(data)?,
    }
    bits.push_terminator(ecl)?;
    QrCode::with_bits(bits, ecl)
}

fn png(code: &QrCode, scale: u32) -> Vec<u8> {
    let img = code.render::<Luma<u8>>().module_dimensions(scale, scale).build();
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png).unwrap();
    out.into_inner()
}

fn svg_text(code: &QrCode, scale: u32) -> String {
    code.render::<svg::Color>().module_dimensions(scale, scale).build()
}

fn run<T>(n: u64, mut f: impl FnMut() -> T) {
    for _ in 0..n / 10 + 1 {
        black_box(f());
    }
    let start = Instant::now();
    for _ in 0..n {
        black_box(f());
    }
    println!("{}", start.elapsed().as_nanos());
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let op = a[0].as_str();
    let data = hex(&a[1]);
    let ecl = match a[2].as_str() {
        "L" => EcLevel::L,
        "M" => EcLevel::M,
        "Q" => EcLevel::Q,
        _ => EcLevel::H,
    };
    let version: i16 = a[3].parse().unwrap();
    let mode = a[4].as_str();
    let scale: u32 = a[5].parse().unwrap();
    // `dump` and `write` take a path where the timed ops take a count.
    let last = a[6].as_str();
    let make = || {
        if op.ends_with("-auto") {
            auto(&data, ecl, version)
        } else {
            pinned(&data, ecl, version, mode)
        }
        .expect("qrcode encode")
    };
    let code = make();
    let n = || last.parse::<u64>().unwrap();
    match op {
        "dump-auto" | "dump-pinned" => {
            let v = match code.version() {
                Version::Normal(v) => v,
                Version::Micro(_) => panic!("micro code"),
            };
            let bits: String = code.to_colors().iter().map(|c| if *c == qrcode::Color::Dark { '1' } else { '0' }).collect();
            let segments: Vec<Segment> = Parser::new(&data).optimize(Version::Normal(v)).collect();
            let plan: Vec<String> = segments.iter().map(|s| format!("{:?}:{}", s.mode, s.end - s.begin)).collect();
            println!("{v} {} {bits} {}", code.width(), plan.join(","));
        }
        "enc-auto" | "enc-pinned" => run(n(), || {
            let bytes = black_box(data.as_slice());
            if op == "enc-auto" { auto(bytes, ecl, version) } else { pinned(bytes, ecl, version, mode) }
        }),
        "svg" => run(n(), || svg_text(black_box(&code), scale)),
        "pixmap" => run(n(), || black_box(&code).render::<Rgba<u8>>().module_dimensions(scale, scale).build()),
        "png" => run(n(), || png(black_box(&code), scale)),
        "write-svg" => std::fs::write(last, svg_text(&code, scale)).unwrap(),
        "write-png" => std::fs::write(last, png(&code, scale)).unwrap(),
        "write-png-best" => {
            // the smaller of the two filter choices: on these pictures no filter often wins
            let img = code.render::<Luma<u8>>().module_dimensions(scale, scale).build();
            let smallest = [FilterType::Adaptive, FilterType::NoFilter]
                .into_iter()
                .map(|filter| {
                    let mut out = Vec::new();
                    img.write_with_encoder(PngEncoder::new_with_quality(&mut out, CompressionType::Best, filter)).unwrap();
                    out
                })
                .min_by_key(Vec::len)
                .unwrap();
            std::fs::write(last, smallest).unwrap();
        }
        _ => panic!("unknown op {op}"),
    }
}
