//! 지형 높이. 물리와 화면이 같은 삼각형을 쓰도록 대각선 방향까지 맞춘다.
use crate::{data::*, util::*};

impl World {
    #[inline]
    pub fn node(&self, i: i32, j: i32) -> f32 {
        let i = i.clamp(0, self.meta.nx as i32 - 1) as usize;
        let j = j.clamp(0, self.meta.nz as i32 - 1) as usize;
        self.heights[j * self.meta.nx + i]
    }
    pub fn in_bounds(&self, x: f32, z: f32) -> bool {
        let m = &self.meta;
        x > m.tx0 as f32 * TILE && x < m.tx1 as f32 * TILE && z > m.tz0 as f32 * TILE && z < m.tz1 as f32 * TILE
    }
    /// 지형 높이. 상세 지도 밖에서는 원경 지형을 쓴다.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        if !self.in_bounds(x, z) {
            return self.far_height(x, z);
        }
        let u = (x - self.meta.tx0 as f32 * TILE) / CELL;
        let v = (z - self.meta.tz0 as f32 * TILE) / CELL;
        let (i, j) = (u.floor(), v.floor());
        let (fx, fz) = (u - i, v - j);
        let (i, j) = (i as i32, j as i32);
        // 대각선은 (i+1,j)–(i,j+1)
        if fx + fz <= 1.0 {
            let h = self.node(i, j);
            h + (self.node(i + 1, j) - h) * fx + (self.node(i, j + 1) - h) * fz
        } else {
            let h = self.node(i + 1, j + 1);
            h + (self.node(i, j + 1) - h) * (1.0 - fx) + (self.node(i + 1, j) - h) * (1.0 - fz)
        }
    }
    pub fn normal(&self, x: f32, z: f32) -> V3 {
        let e = 4.0;
        norm3([self.height(x - e, z) - self.height(x + e, z), 2.0 * e, self.height(x, z - e) - self.height(x, z + e)])
    }
    pub fn far_node(&self, i: i32, j: i32) -> f32 {
        let n = self.meta.far_n as i32;
        self.far[(j.clamp(0, n - 1) * n + i.clamp(0, n - 1)) as usize]
    }
    pub fn far_node_pos(&self, i: i32, j: i32) -> V2 {
        let r = self.meta.far_cell * (self.meta.far_n as f32 - 1.0) / 2.0;
        [i as f32 * self.meta.far_cell - r, j as f32 * self.meta.far_cell - r]
    }
    pub fn far_height(&self, x: f32, z: f32) -> f32 {
        let r = self.meta.far_cell * (self.meta.far_n as f32 - 1.0) / 2.0;
        let (u, v) = ((x + r) / self.meta.far_cell, (z + r) / self.meta.far_cell);
        let (i, j) = (u.floor(), v.floor());
        let (a, b) = (u - i, v - j);
        let (i, j) = (i as i32, j as i32);
        lerp(lerp(self.far_node(i, j), self.far_node(i + 1, j), a), lerp(self.far_node(i, j + 1), self.far_node(i + 1, j + 1), a), b).max(0.0)
    }
    /// 16 m 분류 격자의 값.
    pub fn cover16_at(&self, x: f32, z: f32) -> u8 {
        if !self.in_bounds(x, z) {
            return 0;
        }
        let w = (self.meta.tx1 - self.meta.tx0) as usize * 32;
        let i = ((x - self.meta.tx0 as f32 * TILE) / CELL) as usize;
        let j = ((z - self.meta.tz0 as f32 * TILE) / CELL) as usize;
        self.cover16[j * w + i]
    }
    pub fn runway_at(&self, x: f32, z: f32) -> Option<&Runway> {
        self.meta.runways.iter().find(|r| {
            let (p, t) = closest(r.a, r.b, [x, z]);
            t > 0.0 && t < 1.0 && len(sub([x, z], p)) < r.w * 0.5 + 3.0
        })
    }
}
