use fast_qr::QRBuilder;

fn main() {
    let qr = QRBuilder::new("fast_qr bench").build().unwrap();
    // only encode, as the Blood program it is compared with does
    std::process::exit((std::hint::black_box(qr.size) as u8 & 0) as i32);
}
