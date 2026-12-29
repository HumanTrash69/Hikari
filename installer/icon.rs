// Generate multi-resolution, antialiased BGRA icons and legacy transparency masks.
fn sun(n: usize) -> Vec<u8> {
    let mut b = Vec::new();
    let mut mask = vec![0u8; n.div_ceil(32) * 4 * n];
    for v in [
        40u32,
        n as u32,
        2 * n as u32,
        0x00200001,
        0,
        (n * n * 4 + mask.len()) as u32,
        0,
        0,
        0,
        0,
    ] {
        b.extend(v.to_le_bytes())
    }
    for j in 0..n {
        for i in 0..n {
            let mut alpha = 0u32;
            for a in 0..8 {
                for b in 0..8 {
                    let x = (i as f32 + (a as f32 + 0.5) / 8.) * 64. / n as f32 - 32.;
                    let y = (j as f32 + (b as f32 + 0.5) / 8.) * 64. / n as f32 - 32.;
                    let r = x.hypot(y);
                    let angle = y.atan2(x);
                    let theta =
                        (angle / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4;
                    let along = (x * theta.cos() + y * theta.sin()).clamp(22., 28.);
                    if r < 15.5 || (x - along * theta.cos()).hypot(y - along * theta.sin()) < 2.85 {
                        alpha += 1
                    }
                }
            }
            let t = j as f32 / n as f32;
            if alpha == 0 {
                mask[j * n.div_ceil(32) * 4 + i / 8] |= 128 >> (i % 8);
                b.extend([0; 4])
            } else {
                b.extend([
                    (28. + 76. * t) as u8,
                    (133. + 76. * t) as u8,
                    255,
                    ((alpha * 255 + 32) / 64) as u8,
                ])
            }
        }
    }
    b.extend(mask);
    b
}
fn main() {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    let sizes: &[usize] = if std::env::args().nth(1).as_deref() == Some("--store") {
        &[44, 50, 150, 300]
    } else {
        &[16, 20, 24, 32, 48, 64, 128, 256]
    };
    for &n in sizes {
        out.write_all(&sun(n)).unwrap();
    }
}
