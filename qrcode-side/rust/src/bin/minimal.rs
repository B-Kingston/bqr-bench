//! The counterpart of bqr's `examples/minimal.blood`: encode, use the size.
use qrcode::{EcLevel, QrCode};
use std::hint::black_box;

fn main() {
    let Ok(code) = QrCode::with_error_correction_level(b"fast_qr bench", EcLevel::Q) else {
        std::process::exit(1);
    };
    std::process::exit((black_box(code.width()) as u8 & 0) as i32);
}
