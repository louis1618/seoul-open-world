use seoul_world::{data::*, util::*};
fn main() {
    let w = World::load(std::path::Path::new("assets/world")).unwrap();
    let t = w.tile(10, -10).unwrap();
    let o = t.origin();
    for b in &t.buildings {
        let c = add(o, b.pts[0]);
        if (5330.0..5470.0).contains(&c[0]) && (-5010.0..-4890.0).contains(&c[1]) {
            println!("{:?} kind {} style {} h {:.0} shops {:?}", c, b.kind, b.style, b.height, b.shops.iter().map(|s| (&s.name, s.level)).collect::<Vec<_>>());
        }
    }
    println!("exits {:?}", t.exits.iter().map(|e| (&e.place.name, &e.place.no, add(o, e.p), e.d, e.roof, e.hole)).collect::<Vec<_>>());
    println!("stops {:?}", t.stops.iter().map(|e| (&e.name, add(o, e.p), e.form)).collect::<Vec<_>>());
}
