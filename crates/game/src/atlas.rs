//! 전체 지도 그림: 같은 자료에서 길, 물, 공원, 건물을 그려 낸다.
use seoul_world::{World, data::{TILE, TileData}};
use tiny_skia::*;

/// 지도 색. 밤에도 눈부시지 않은 짙은 바탕에 물과 숲만 색을 준다.
const LAND: [f32; 3] = [27.0, 33.0, 41.0];
const GRASS: [f32; 3] = [32.0, 50.0, 44.0];
const WOOD: [f32; 3] = [28.0, 48.0, 42.0];
const APRON: [f32; 3] = [44.0, 50.0, 60.0];
const WATER: (u8, u8, u8) = (30, 72, 104);

fn paint(r: u8, g: u8, b: u8, a: u8) -> Paint<'static> {
    let mut p = Paint { anti_alias: true, ..Default::default() };
    p.set_color_rgba8(r, g, b, a);
    p
}
fn ground(c: u8) -> [f32; 3] {
    match c & 31 {
        1 | 14 => GRASS,
        2 | 5 => WOOD,
        15 => APRON,
        _ => LAND,
    }
}
/// (x0,z0)에서 시작하는 size(m) 정사각형을 px×px로 그린다.
pub fn draw(w: &World, x0: f32, z0: f32, size: f32, px: u32) -> Pixmap {
    let k = px as f32 / size;
    let mut pm = Pixmap::new(px, px).unwrap();
    pm.fill(Color::from_rgba8(LAND[0] as u8, LAND[1] as u8, LAND[2] as u8, 255));
    let (a, b) = ((x0 / TILE).floor() as i32, ((x0 + size - 0.01) / TILE).floor() as i32);
    let (c, d) = ((z0 / TILE).floor() as i32, ((z0 + size - 0.01) / TILE).floor() as i32);
    let tiles: Vec<TileData> = (c..=d).flat_map(|z| (a..=b).map(move |x| (x, z))).filter_map(|(x, z)| w.tile(x, z)).collect();
    // 땅: 분류 격자를 부드럽게
    let find = |x: f32, z: f32| {
        let (tx, tz) = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
        tiles.iter().find(|t| t.tx == tx && t.tz == tz)
    };
    let cell = (2.0f32).max(1.0 / k);
    let data = pm.data_mut();
    let n = (size / cell).ceil() as usize + 2;
    let mut grid = vec![LAND; n * n];
    for j in 0..n {
        for i in 0..n {
            let (x, z) = (x0 + (i as f32 - 0.5) * cell, z0 + (j as f32 - 0.5) * cell);
            if let Some(t) = find(x, z) {
                let o = t.origin();
                grid[j * n + i] = ground(t.cover_at(x - o[0], z - o[1]));
            }
        }
    }
    for y in 0..px as usize {
        for x in 0..px as usize {
            let (u, v) = ((x as f32 + 0.5) / k / cell + 0.5, (y as f32 + 0.5) / k / cell + 0.5);
            let (i, j) = ((u as usize).min(n - 2), (v as usize).min(n - 2));
            let (f, g) = (u - i as f32, v - j as f32);
            for c in 0..3 {
                let m = |a: f32, b: f32, t: f32| a + (b - a) * t.clamp(0.0, 1.0);
                data[(y * px as usize + x) * 4 + c] = m(m(grid[j * n + i][c], grid[j * n + i + 1][c], f), m(grid[(j + 1) * n + i][c], grid[(j + 1) * n + i + 1][c], f), g) as u8;
            }
        }
    }
    let tf = |t: &TileData| { let o = t.origin(); Transform::from_translate(o[0] - x0, o[1] - z0).post_scale(k, k) };
    let ring = |pb: &mut PathBuilder, r: &[[f32; 2]]| {
        for (i, p) in r.iter().enumerate() {
            if i == 0 { pb.move_to(p[0], p[1]) } else { pb.line_to(p[0], p[1]) }
        }
        pb.close();
    };
    let water = paint(WATER.0, WATER.1, WATER.2, 255);
    for t in &tiles {
        for q in &t.waters {
            let mut pb = PathBuilder::new();
            q.poly.rings.iter().for_each(|r| ring(&mut pb, r));
            if let Some(p) = pb.finish() {
                pm.fill_path(&p, &water, FillRule::EvenOdd, tf(t), None);
                // 타일 이음매가 보이지 않게 가장자리를 살짝 덧칠한다
                pm.stroke_path(&p, &water, &Stroke { width: 0.7 / k, ..Default::default() }, tf(t), None);
            }
        }
    }
    if k >= 0.2 {
        let (low, high) = (paint(43, 51, 62, 255), paint(56, 66, 80, 255));
        for t in &tiles {
            for tall in [false, true] {
                let mut pb = PathBuilder::new();
                t.buildings.iter().filter(|b| (b.height > 45.0) == tall && b.lift < 3.0).for_each(|b| ring(&mut pb, &b.pts));
                if let Some(p) = pb.finish() {
                    pm.fill_path(&p, if tall { &high } else { &low }, FillRule::Winding, tf(t), None);
                }
            }
        }
    }
    // 길: 굴은 흐리게, 넓은 길일수록 밝고 위에
    let look = |k: u8| -> Option<(f32, f32, (u8, u8, u8))> {
        Some(match k {
            0 => (22.0, 2.6, (226, 176, 104)),
            1 => (20.0, 2.4, (214, 170, 108)),
            2 => (20.0, 1.9, (168, 178, 190)),
            3 => (13.0, 1.3, (128, 140, 154)),
            4 => (9.0, 0.9, (96, 107, 121)),
            5 => (6.0, 0.55, (78, 88, 101)),
            6 => (4.0, 0.0, (62, 71, 83)),
            7 => (4.0, 0.0, (62, 71, 83)),
            8 => (3.0, 0.9, (94, 84, 116)),
            10 => (16.0, 0.0, (74, 84, 98)),
            _ => return None,
        })
    };
    for under in [true, false] {
        for case in [true, false] {
            for kind in [10u8, 9, 7, 6, 8, 5, 4, 3, 2, 1, 0] {
                let Some((_, min, c)) = look(kind) else { continue };
                if min == 0.0 && k < 0.2 || k < 0.1 && kind > 4 && kind != 8 {
                    continue;
                }
                if case && (kind > 3 || k < 0.1) {
                    continue;
                }
                for t in &tiles {
                    for e in t.edges.iter().filter(|e| e.k == kind && e.tunnel() == under) {
                        let wide = if kind == 8 { 3.0 } else { e.width.min(40.0) };
                        let w = wide.max(min / k * if e.link() { 0.6 } else { 1.0 });
                        let mut pb = PathBuilder::new();
                        for (i, p) in e.pts.iter().enumerate() {
                            if i == 0 { pb.move_to(p[0], p[2]) } else { pb.line_to(p[0], p[2]) }
                        }
                        let Some(p) = pb.finish() else { continue };
                        let ink = if case { paint(20, 25, 32, 255) } else { paint(c.0, c.1, c.2, if under { 70 } else { 255 }) };
                        if case && under {
                            continue;
                        }
                        pm.stroke_path(&p, &ink, &Stroke { width: w + if case { 2.4 / k.min(1.0) * 0.7 } else { 0.0 }, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() }, tf(t), None);
                    }
                }
            }
        }
    }
    // 활주로
    for r in &w.meta.runways {
        let mut pb = PathBuilder::new();
        pb.move_to(r.a[0], r.a[1]);
        pb.line_to(r.b[0], r.b[1]);
        let t = Transform::from_translate(-x0, -z0).post_scale(k, k);
        if let Some(p) = pb.finish() {
            pm.stroke_path(&p, &paint(196, 204, 214, 255), &Stroke { width: r.w.max(3.0 / k), ..Default::default() }, t, None);
        }
    }
    for a in pm.data_mut().chunks_exact_mut(4) {
        a[3] = 255;
    }
    pm
}

/// 멀리서 볼 때 쓰는 한 장짜리 지도 (16m = 1픽셀). 배포 전에 한 번 구워 둔다.
pub fn bake(w: &World, out: &std::path::Path) {
    let m = &w.meta;
    let (nx, nz) = ((m.tx1 - m.tx0) as u32, (m.tz1 - m.tz0) as u32);
    let (iw, ih) = (nx * 32, nz * 32);
    let step = 8; // 한 번에 8×8 타일
    let jobs: Vec<(u32, u32)> = (0..nz.div_ceil(step)).flat_map(|z| (0..nx.div_ceil(step)).map(move |x| (x * step, z * step))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let img = std::sync::Mutex::new(image::RgbImage::new(iw, ih));
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let Some(&(x, z)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) else { break };
                // 두 배로 그려 줄이면 가는 길이 곱게 나온다
                let p = draw(w, (m.tx0 + x as i32) as f32 * TILE, (m.tz0 + z as i32) as f32 * TILE, step as f32 * TILE, step * 64);
                let mut o = img.lock().unwrap();
                for j in 0..step * 32 {
                    for i in 0..step * 32 {
                        let (a, b) = (x * 32 + i, z * 32 + j);
                        if a < iw && b < ih {
                            let mut c = [0u32; 3];
                            for (u, v) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                                let q = ((j * 2 + v) * step * 64 + i * 2 + u) as usize * 4;
                                (0..3).for_each(|k| c[k] += p.data()[q + k] as u32);
                            }
                            o.put_pixel(a, b, image::Rgb(c.map(|v| (v / 4) as u8)));
                        }
                    }
                }
            });
        }
    });
    let f = std::fs::File::create(out).unwrap();
    image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(f), 88).encode_image(&img.into_inner().unwrap()).unwrap();
}
