//! 둘레의 거리 시설과 지표 갈래: posts -- x z 반경
use seoul_world::{data::*, props};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    for q in a.chunks_exact(3) {
        let (x, z, r) = (q[0], q[1], q[2]);
        let k = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
        let t = w.tile(k.0, k.1).unwrap();
        let o = t.origin();
        println!("== {x} {z}: 지표 {}", t.cover_at(x - o[0], z - o[1]));
        for i in props::build(&w, &t, true).inst {
            let p = [o[0] + i.at[0], o[1] + i.at[2]];
            let d = (p[0] - x).hypot(p[1] - z);
            if d < r {
                let n = (i.id as usize).checked_sub(props::TREES as usize).map_or("나무", |k| props::THINGS[k].0);
                let e = t.edges.iter().map(|e| e.pts.windows(2).map(|s| {
                    let (a, b) = ([s[0][0], s[0][2]], [s[1][0], s[1][2]]);
                    let (d, l) = ([b[0] - a[0], b[1] - a[1]], (b[0] - a[0]).hypot(b[1] - a[1]).max(0.01));
                    let t = (((i.at[0] - a[0]) * d[0] + (i.at[2] - a[1]) * d[1]) / l / l).clamp(0.0, 1.0);
                    (i.at[0] - a[0] - d[0] * t).hypot(i.at[2] - a[1] - d[1] * t)
                }).fold(f32::MAX, f32::min) - e.width * 0.5).fold(f32::MAX, f32::min);
                println!("  {n} ({:.1}, {:.1}) 거리 {d:.1} 길 가장자리에서 {e:.2}", p[0], p[1]);
            }
        }
    }
}
