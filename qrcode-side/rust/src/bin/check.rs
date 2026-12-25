//! Validates output of either library with independent code (rqrr, resvg).
//!
//! `check matrix <size> <01 string>`, `check png <file>` or
//! `check svg <file> <pixel-width>`. Prints
//! `<version> <ecl> <mask> <data-hex> <width> <height> <sha256 of grey pixels>`.
use resvg::{tiny_skia, usvg};
use sha2::{Digest, Sha256};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (w, h, grey): (usize, usize, Vec<u8>) = match a[0].as_str() {
        "matrix" => {
            let size: usize = a[1].parse().unwrap();
            let side = size + 8;
            let mut g = vec![255u8; side * side];
            for (i, c) in a[2].bytes().enumerate() {
                if c == b'1' {
                    g[(i / size + 4) * side + i % size + 4] = 0;
                }
            }
            (side, side, g)
        }
        "png" => {
            let img = image::open(&a[1]).unwrap().into_luma8();
            (img.width() as usize, img.height() as usize, img.into_raw())
        }
        "svg" => {
            let text = std::fs::read(&a[1]).unwrap();
            let tree = usvg::Tree::from_data(&text, &usvg::Options::default()).unwrap();
            let side: u32 = a[2].parse().unwrap();
            let k = side as f32 / tree.size().width();
            let mut map = tiny_skia::Pixmap::new(side, side).unwrap();
            resvg::render(&tree, tiny_skia::Transform::from_scale(k, k), &mut map.as_mut());
            let g = map.pixels().iter().map(|p| p.red()).collect();
            (side as usize, side as usize, g)
        }
        other => panic!("unknown kind {other}"),
    };
    // rqrr needs a few pixels per module.
    let up = if w < 800 { 4 } else { 1 };
    let mut img = rqrr::PreparedImage::prepare_from_greyscale(w * up, h * up, |x, y| grey[(y / up) * w + x / up]);
    let grids = img.detect_grids();
    assert_eq!(grids.len(), 1, "rqrr found {} grids", grids.len());
    let mut data = Vec::new();
    let meta = grids[0].decode_to(&mut data).expect("rqrr decode");
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let ecl = ["M", "L", "H", "Q"][meta.ecc_level as usize];
    println!("{} {ecl} {} {} {w} {h} {}", meta.version.0, meta.mask, hex(&data), hex(&Sha256::digest(&grey)));
}
