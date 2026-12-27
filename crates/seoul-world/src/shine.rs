//! 밤거리의 빛 지도: 간판, 가게 창, 가로등이 땅과 벽에 뿌리는 빛을 2 m 칸마다 미리 더해 둔다.
use crate::{data::TILE, util::*};

/// 한 타일의 칸 수와, 이웃 타일로 번지는 몫을 담는 가장자리 칸 수.
pub const CELLS: usize = 256;
pub const EDGE: usize = 12;
pub const WIDE: usize = CELLS + EDGE * 2;
/// 바이트 255가 뜻하는 조도 (흰 간판 밝기를 1로 한 값).
pub const TOP: f32 = 4.0;

/// 빛을 내는 면 하나.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    /// 타일 안의 자리와 땅에서 잰 높이
    pub p: V2,
    pub y: f32,
    /// 비추는 쪽. 0이면 사방
    pub n: V2,
    /// 색 x 밝기 x 넓이(m²)
    pub rgb: [f32; 3],
}
/// 간판 색(sRGB 0~255)을 빛의 세기로.
pub fn linear(c: [u8; 3]) -> [f32; 3] {
    c.map(|v| (v as f32 / 255.0).powf(2.2))
}
pub fn pack(e: f32) -> u8 {
    ((e / TOP).clamp(0.0, 1.0).sqrt() * 255.0 + 0.5) as u8
}
pub fn unpack(b: u8) -> f32 {
    (b as f32 / 255.0).powi(2) * TOP
}

/// WIDE x WIDE 칸의 rgb.
pub fn raster(list: &[Light]) -> Vec<u8> {
    let cell = TILE / CELLS as f32;
    let mut e = vec![[0.0f32; 3]; WIDE * WIDE];
    for l in list {
        // 높이 단 등일수록 넓게 퍼진다
        let reach = (13.0 + l.y * 1.3).min(EDGE as f32 * cell);
        let r = (reach / cell).ceil() as i32;
        let (cx, cz) = (l.p[0] / cell + EDGE as f32, l.p[1] / cell + EDGE as f32);
        let soft = 4.0 + (l.y * 0.55).powi(2);
        for j in (cz as i32 - r).max(0)..(cz as i32 + r + 1).min(WIDE as i32) {
            for i in (cx as i32 - r).max(0)..(cx as i32 + r + 1).min(WIDE as i32) {
                let (dx, dz) = ((i as f32 + 0.5 - cx) * cell, (j as f32 + 0.5 - cz) * cell);
                let d2 = dx * dx + dz * dz;
                let edge = 1.0 - d2 / (reach * reach);
                if edge <= 0.0 {
                    continue;
                }
                let face = if l.n == [0.0; 2] { 1.0 } else { ((dx * l.n[0] + dz * l.n[1]) / (d2 + 1.0).sqrt() * 0.85 + 0.22).max(0.0) };
                let k = face * edge * edge / (d2 + soft);
                let q = &mut e[j as usize * WIDE + i as usize];
                for (a, b) in q.iter_mut().zip(l.rgb) {
                    *a += b * k;
                }
            }
        }
    }
    e.iter().flat_map(|q| q.map(pack)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_sign_lights_the_pavement_in_front_of_it() {
        let at = |v: &[u8], x: f32, z: f32| unpack(v[(((z / 2.0) as usize + EDGE) * WIDE + (x / 2.0) as usize + EDGE) * 3]);
        let v = raster(&[Light { p: [100.0, 100.0], y: 3.0, n: [0.0, 1.0], rgb: [8.0, 4.0, 0.0] }]);
        assert!(at(&v, 100.0, 103.0) > 0.3 && at(&v, 100.0, 103.0) > at(&v, 100.0, 109.0) * 2.0);
        assert!(at(&v, 100.0, 103.0) > at(&v, 100.0, 96.0) * 3.0);
        assert!(at(&v, 100.0, 122.0) == 0.0 && v.len() == WIDE * WIDE * 3);
    }
}
