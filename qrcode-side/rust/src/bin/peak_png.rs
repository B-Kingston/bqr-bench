//! Peak memory of one task, and nothing else in the program: the counterpart of
//! `peak_png` in ../../../conform/peak.blood. Arguments: scale, count.
use image::{ImageFormat, Luma};
use qrcode::bits::Bits;
use qrcode::{EcLevel, QrCode, Version};
use std::hint::black_box;
use std::io::Cursor;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let scale: u32 = a[0].parse().unwrap();
    let mut bits = Bits::new(Version::Normal(40));
    bits.push_byte_data(b"fast_qr bench").unwrap();
    bits.push_terminator(EcLevel::M).unwrap();
    let code = QrCode::with_bits(bits, EcLevel::M).unwrap();
    for _ in 0..a[1].parse::<u64>().unwrap() {
        let img = black_box(&code).render::<Luma<u8>>().module_dimensions(scale, scale).build();
        let mut out = Cursor::new(Vec::new());
        img.write_to(&mut out, ImageFormat::Png).unwrap();
        black_box(out);
    }
}
