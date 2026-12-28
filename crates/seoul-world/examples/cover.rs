//! 어느 네모 안의 지표 종류를 글자로 찍는다: -- x0 z0 x1 z1 [칸]
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let w = seoul_world::data::World::load(std::path::Path::new("assets/world")).unwrap();
    let s = a.get(4).copied().unwrap_or(2.0);
    let mut tiles = std::collections::HashMap::new();
    let mut z = a[1];
    while z < a[3] {
        let mut l = format!("{z:8.0} ");
        let mut x = a[0];
        while x < a[2] {
            let (tx, tz) = ((x / 512.0).floor() as i32, (z / 512.0).floor() as i32);
            let t = tiles.entry((tx, tz)).or_insert_with(|| w.tile(tx, tz).unwrap());
            let v = t.cover_at(x - tx as f32 * 512.0, z - tz as f32 * 512.0);
            l.push(if v & 128 != 0 { '#' } else if v & 32 != 0 { '=' } else { char::from_digit((v & 31) as u32, 32).unwrap() });
            x += s;
        }
        println!("{l}");
        z += s;
    }
}
