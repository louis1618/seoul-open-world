fn main() {
    use seoul_world::trees::*;
    for k in 0..KINDS { for l in 0..3u8 { let v: Vec<usize> = (0..VARIANTS as u32).map(|v| grow(k, v, l).idx.len() / 3).collect(); println!("나무 {k} 단계 {l}: {v:?}"); } }
}
