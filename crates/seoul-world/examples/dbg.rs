use seoul_world::{data::*, util::*};
fn main() {
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    let a: Vec<f32> = std::env::args().skip(1).map(|a| a.parse().unwrap()).collect();
    let (x0, x1, z0, z1, st) = (a[0], a[1], a[2], a[3], a[4]);
    let mut tiles = std::collections::HashMap::new();
    let mut z = z0;
    while z < z1 {
        let mut s = String::new();
        let mut x = x0;
        while x < x1 {
            let k = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
            let t = tiles.entry(k).or_insert_with(|| w.tile(k.0, k.1).unwrap());
            let p = sub([x, z], t.origin());
            let c = t.cover_at(p[0], p[1]);
            let b = t.buildings.iter().position(|b| inside(&b.pts, p));
            s.push(if let Some(b) = b { (b'A' + (b % 26) as u8) as char } else if c & 128 != 0 { '#' } else if c & 32 != 0 { '.' } else { (b'0' + (c & 31).min(9)) as char });
            x += st;
        }
        println!("{:6} {}", z as i32, s);
        z += st * 1.0;
    }
    if a.len() > 5 { for t in tiles.values() { let o = t.origin(); for (i, b) in t.buildings.iter().enumerate() { let (c, d, hx, hz) = obb(&b.pts); let c = add(o, c); if c[0] > x0 && c[0] < x1 && c[1] > z0 && c[1] < z1 { println!("{i} {:?} d {:?} {:.0}x{:.0} kind {} style {} h {:.0} lift {:.0} base {:.1} shops {} marks {}", c, d, hx * 2.0, hz * 2.0, b.kind, b.style, b.height, b.lift, b.base, b.shops.len(), b.marks.len()); } } } }
}
