//! Peak memory of one task, and nothing else in the program: the counterpart of
//! `peak_png` in ../../../qrcode-side/conform/peak.blood, at one pixel a module.
//! Arguments: scale (must be 1), count.
use fast_qr::convert::image::ImageBuilder;
use fast_qr::{Mask, QRBuilder, Version, ECL};
use std::hint::black_box;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    assert_eq!(a[0], "1");
    let code = QRBuilder::new("fast_qr bench")
        .ecl(ECL::M)
        .version(Version::V40)
        .mask(Mask::HorizontalLines)
        .build()
        .unwrap();
    for _ in 0..a[1].parse::<u64>().unwrap() {
        black_box(ImageBuilder::default().to_bytes(black_box(&code)).unwrap());
    }
}
