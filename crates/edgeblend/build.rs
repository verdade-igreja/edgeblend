//! Draws the app icon (no binary asset in the repo) and embeds it in the exe as icon
//! resource 1: Explorer, the Start menu shortcut and the tray icon use it. The same art is
//! written as raw RGBA for the panel window's title bar / taskbar icon.

use std::path::PathBuf;

/// Sizes in the .ico. Windows picks the closest one per DPI.
const ICO_SIZES: [u32; 9] = [16, 20, 24, 32, 40, 48, 64, 128, 256];
/// Size of the raw RGBA copy handed to the panel window (must match `main.rs`).
const WINDOW_ICON_SIZE: u32 = 128;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    std::fs::write(out.join("icon.rgba"), render(WINDOW_ICON_SIZE)).unwrap();
    let ico = out.join("edgeblend.ico");
    std::fs::write(&ico, ico_file()).unwrap();

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico.to_str().unwrap());
        if let Err(e) = res.compile() {
            // Not fatal: the app still runs, with the stock icon in Explorer and the tray.
            println!("cargo:warning=could not embed the icon resource (is the Windows SDK installed?): {e}");
        }
    }
}

// ---- art ------------------------------------------------------------------------------

/// Straight-alpha RGBA, top-down, `size` x `size`.
fn render(size: u32) -> Vec<u8> {
    const SS: u32 = 4; // supersampling per axis
    let mut px = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let mut acc = [0.0f32; 4]; // premultiplied
            for sy in 0..SS {
                for sx in 0..SS {
                    let u = (x as f32 + (sx as f32 + 0.5) / SS as f32) / size as f32;
                    let v = (y as f32 + (sy as f32 + 0.5) / SS as f32) / size as f32;
                    let [r, g, b, a] = sample(u, v);
                    acc[0] += r * a;
                    acc[1] += g * a;
                    acc[2] += b * a;
                    acc[3] += a;
                }
            }
            let n = (SS * SS) as f32;
            let a = acc[3] / n;
            let un = |c: f32| if a > 0.0 { (c / n / a).clamp(0.0, 1.0) } else { 0.0 };
            for c in [un(acc[0]), un(acc[1]), un(acc[2]), a] {
                px.push((c * 255.0 + 0.5) as u8);
            }
        }
    }
    px
}

/// The icon at (u, v) in [0,1]²: a dark rounded tile with three projector images side by
/// side whose edges overlap and add up brighter, as on a blended wall.
fn sample(u: f32, v: f32) -> [f32; 4] {
    if !in_round_rect(u, v, 0.02, 0.02, 0.98, 0.98, 0.22) {
        return [0.0; 4];
    }
    // Tile: deep slate, a little lighter at the top.
    let t = v;
    let mut c = [0.10 + 0.05 * (1.0 - t), 0.13 + 0.06 * (1.0 - t), 0.20 + 0.07 * (1.0 - t)];

    // Three panels, each overlapping the next; light adds where they meet.
    let panels: [(f32, f32, [f32; 3]); 3] = [
        (0.10, 0.46, [0.20, 0.45, 1.00]), // blue
        (0.32, 0.68, [0.10, 0.80, 0.85]), // teal
        (0.54, 0.90, [0.62, 0.36, 1.00]), // violet
    ];
    let (top, bottom) = (0.24, 0.76);
    let mut light = [0.0f32; 3];
    let mut hits = 0;
    for (x0, x1, col) in panels {
        if in_round_rect(u, v, x0, top, x1, bottom, 0.035) {
            hits += 1;
            let shade = 0.78 + 0.22 * (1.0 - (v - top) / (bottom - top)); // soft top highlight
            for i in 0..3 {
                light[i] += col[i] * 0.72 * shade;
            }
        }
    }
    if hits > 0 {
        c = light;
        if hits > 1 {
            // Overlap zones glow toward white.
            for ch in &mut c {
                *ch = *ch * 0.85 + 0.25;
            }
        }
    }
    [c[0].min(1.0), c[1].min(1.0), c[2].min(1.0), 1.0]
}

fn in_round_rect(u: f32, v: f32, x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> bool {
    if u < x0 || u > x1 || v < y0 || v > y1 {
        return false;
    }
    let cx = u.clamp(x0 + r, x1 - r);
    let cy = v.clamp(y0 + r, y1 - r);
    (u - cx).powi(2) + (v - cy).powi(2) <= r * r
}

// ---- .ico -----------------------------------------------------------------------------

/// Multi-size .ico with 32-bit BMP entries (alpha channel, empty AND mask).
fn ico_file() -> Vec<u8> {
    let images: Vec<(u32, Vec<u8>)> = ICO_SIZES.iter().map(|&s| (s, bmp_entry(s))).collect();
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type: icon
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * images.len() as u32;
    for (size, data) in &images {
        let dim = if *size >= 256 { 0 } else { *size as u8 };
        out.extend_from_slice(&[dim, dim, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bpp
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in images {
        out.extend_from_slice(&data);
    }
    out
}

fn bmp_entry(size: u32) -> Vec<u8> {
    let rgba = render(size);
    let mask_row = size.div_ceil(32) * 4;
    let mut out = Vec::new();
    // BITMAPINFOHEADER; height is doubled (XOR image + AND mask).
    for v in [40u32, size, size * 2] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    for v in [0u32, size * size * 4 + mask_row * size, 0, 0, 0, 0] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    // BGRA, bottom-up.
    for y in (0..size).rev() {
        for x in 0..size {
            let i = ((y * size + x) * 4) as usize;
            out.extend_from_slice(&[rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
        }
    }
    out.extend(std::iter::repeat_n(0u8, (mask_row * size) as usize));
    out
}
