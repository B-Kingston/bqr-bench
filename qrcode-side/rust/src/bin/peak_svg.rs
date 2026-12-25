//! Peak memory of one task, and nothing else in the program: the counterpart of
//! `peak_svg` in ../../../conform/peak.blood. Arguments: scale, count.
use qrcode::render::svg;
use qrcode::bits::Bits;
use qrcode::{EcLevel, QrCode, Version};
use std::hint::black_box;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let scale: u32 = a[0].parse().unwrap();
    let mut bits = Bits::new(Version::Normal(40));
    bits.push_byte_data(b"fast_qr bench").unwrap();
    bits.push_terminator(EcLevel::M).unwrap();
    let code = QrCode::with_bits(bits, EcLevel::M).unwrap();
    for _ in 0..a[1].parse::<u64>().unwrap() {
        black_box(black_box(&code).render::<svg::Color>().module_dimensions(scale, scale).build());
    }
}
