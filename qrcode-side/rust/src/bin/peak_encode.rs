//! Peak memory of one task, and nothing else in the program: the counterpart of
//! `peak_encode` in ../../../conform/peak.blood. Arguments: scale, count.
use qrcode::{EcLevel, QrCode};
use std::hint::black_box;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let data = [b'a'; 2300];
    for _ in 0..a[1].parse::<u64>().unwrap() {
        black_box(QrCode::with_error_correction_level(black_box(&data), EcLevel::M).unwrap());
    }
}
