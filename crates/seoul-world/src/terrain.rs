//! 지형 높이. 16 m 격자를 이차 B-스플라인으로 이어 꺾이는 금이 없는 곡면으로 쓴다.
use crate::{data::*, roads::ROAD_LIFT, util::*};

/// 이웃 타일의 길이 이 타일의 땅을 누를 수 있는 거리 (가장 성긴 격자 한 칸)
const REACH: f32 = 17.0;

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
    /// 지형 높이. 길가는 노면에 맞추어 고른 땅이다. 상세 지도 밖에서는 원경 지형을 쓴다.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        self.hills(x, z) + self.verge(x, z)
    }
    /// 길가를 노면에 맞추느라 옮긴 높이
    pub fn verge(&self, x: f32, z: f32) -> f32 {
        const N: i32 = 128;
        let m = &self.meta;
        let (u, v) = (x / 4.0 - (m.tx0 * N) as f32, z / 4.0 - (m.tz0 * N) as f32);
        let (w, h) = (m.tx1 - m.tx0, m.tz1 - m.tz0);
        if self.verge.0.is_empty() || u < 0.0 || v < 0.0 || u >= (w * N) as f32 || v >= (h * N) as f32 { return 0.0 }
        let (i, j) = (u as i32, v as i32);
        let slab = |i: i32, j: i32| if i / N < w && j / N < h { self.verge.0[(j / N * w + i / N) as usize] } else { u32::MAX };
        let at = |i: i32, j: i32| match slab(i, j) {
            u32::MAX => 0.0,
            k => self.verge.1[k as usize * (N * N) as usize + (j % N * N + i % N) as usize] as f32,
        };
        // 타일 안쪽이면 묶음을 한 번만 본다
        if i % N + 1 < N && j % N + 1 < N && slab(i, j) == u32::MAX { return 0.0 }
        let (a, b) = (u - i as f32, v - j as f32);
        0.005 * lerp(lerp(at(i, j), at(i + 1, j), a), lerp(at(i, j + 1), at(i + 1, j + 1), a), b)
    }
    /// 16 m 격자의 지형만 (멀리서 보는 성긴 땅은 이것으로 그린다)
    pub fn hills(&self, x: f32, z: f32) -> f32 {
        if !self.in_bounds(x, z) {
            return self.far_height(x, z);
        }
        let u = (x - self.meta.tx0 as f32 * TILE) / CELL;
        let v = (z - self.meta.tz0 as f32 * TILE) / CELL;
        // 가장 가까운 격자점을 가운데에 둔 아홉 점
        let (i, j) = (u.round(), v.round());
        let k = |t: f32| [0.5 * (0.5 - t) * (0.5 - t), 0.75 - t * t, 0.5 * (0.5 + t) * (0.5 + t)];
        let (a, b) = (k(u - i), k(v - j));
        let (i, j, nx) = (i as i32, j as i32, self.meta.nx);
        if i > 0 && j > 0 && i + 1 < nx as i32 && j + 1 < self.meta.nz as i32 {
            let o = (j as usize - 1) * nx + i as usize - 1;
            let row = |q: usize| { let h = &self.heights[o + q * nx..o + q * nx + 3]; h[0] * a[0] + h[1] * a[1] + h[2] * a[2] };
            return row(0) * b[0] + row(1) * b[1] + row(2) * b[2];
        }
        (0..9).map(|q| self.node(i + q % 3 - 1, j + q / 3 - 1) * a[(q % 3) as usize] * b[(q / 3) as usize]).sum()
    }
    pub fn normal(&self, x: f32, z: f32) -> V3 {
        let e = 4.0;
        norm3([self.height(x - e, z) - self.height(x + e, z), 2.0 * e, self.height(x, z - e) - self.height(x, z + e)])
    }
    /// 이 타일의 길 가운데 이웃 타일의 땅에도 걸치는 것들 (타일 테두리에서 REACH 안으로 드는 것까지). 한 번 센 것은 적어 둔다
    fn rims(&self, tx: i32, tz: i32) -> std::sync::Arc<Vec<Edge>> {
        if let Some(v) = self.rims.lock().unwrap().get(&(tx, tz)) { return v.clone() }
        let list = self.tile(tx, tz).map_or(vec![], |t| t.edges.into_iter().filter(|e| e.k <= 7 && !e.low() && e.pts.iter().zip(&e.wide).any(|(p, w)| {
            let r = w * 0.5 + REACH;
            p[0].min(p[2]).min(TILE - p[0]).min(TILE - p[2]) < r
        })).collect());
        let list = std::sync::Arc::new(list);
        self.rims.lock().unwrap().insert((tx, tz), list.clone());
        list
    }
    /// 타일 땅의 (n+1)² 격자점 높이. 길 밑과 바로 옆의 땅은 노면보다 낮게 눌러 길 위로 비치지 않게 한다.
    /// 이웃 타일에서 넘어온 길도 함께 본다: 그러지 않으면 타일 테두리마다 땅이 차도를 덮는다
    pub fn graded(&self, t: &TileData, n: usize) -> Vec<f32> {
        let (o, s, k) = (t.origin(), TILE / n as f32, n + 1);
        let y = |x: f32, z: f32| if n < 64 { self.hills(x, z) } else { self.height(x, z) };
        let mut h: Vec<f32> = (0..k * k).map(|q| y(o[0] + (q % k) as f32 * s, o[1] + (q / k) as f32 * s)).collect();
        if n < 32 {
            return h;
        }
        let raw = h.clone();
        self.press_roads(&t.edges, [0.0; 2], o, n, &raw, &mut h);
        for (i, j) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
            self.press_roads(&self.rims(t.tx + i, t.tz + j), [i as f32 * TILE, j as f32 * TILE], o, n, &raw, &mut h);
        }
        h
    }
    /// 이 타일의 땅에서 도려낼 지하차도의 트인 자리들 (타일 좌표). 이웃 타일에 적힌 길도 함께 본다. maxk: 이 급까지의 길만
    pub fn pits(&self, t: &TileData, maxk: u8) -> Vec<[V2; 4]> {
        let o = t.origin();
        let mut out: Vec<[V2; 4]> = t.edges.iter().filter(|e| e.k <= maxk).flat_map(|e| crate::roads::pits(self, o, e)).collect();
        for (i, j) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
            let d = [i as f32 * TILE, j as f32 * TILE];
            for e in self.rims(t.tx + i, t.tz + j).iter().filter(|e| e.k <= maxk) {
                out.extend(crate::roads::pits(self, add(o, d), e).into_iter().map(|q| q.map(|p| add(p, d))));
            }
        }
        out.retain(|q| { let (a, b) = crate::collide::bounds(q); a[0] < TILE && a[1] < TILE && b[0] > 0.0 && b[1] > 0.0 });
        out
    }
    /// 길 edges(타일에서 d만큼 옮긴 좌표)에 맞추어 격자점을 누른다
    fn press_roads(&self, edges: &[Edge], d: V2, o: V2, n: usize, raw: &[f32], h: &mut [f32]) {
        let (s, k) = (TILE / n as f32, n + 1);
        for e in edges.iter().filter(|e| e.k <= 7 && !e.low()) {
            for i in 1..e.pts.len() {
                let (a, b) = (e.pts[i - 1], e.pts[i]);
                let vf = e.vflags[i - 1] | e.vflags[i];
                if a[1].is_nan() && b[1].is_nan() || crate::roads::dug(e.vflags[i - 1], e.vflags[i]) {
                    continue;
                }
                let (p, q) = ([a[0] + d[0], a[2] + d[1]], [b[0] + d[0], b[2] + d[1]]);
                let w = e.wide[i - 1].max(e.wide[i]) * 0.5 + s.max(3.0);
                let (lo, hi) = ([p[0].min(q[0]) - w, p[1].min(q[1]) - w], [p[0].max(q[0]) + w, p[1].max(q[1]) + w]);
                if hi[0] < 0.0 || hi[1] < 0.0 || lo[0] > TILE || lo[1] > TILE { continue }
                let at = |p: V2, y: f32| if y.is_nan() { self.height(o[0] + p[0], o[1] + p[1]) + ROAD_LIFT } else { y };
                let (ya, yb) = (at(p, a[1]), at(q, b[1]));
                let cam = crate::roads::CAMBER[e.k as usize];
                // 다리로 적힌 자리는 땅에 묻힌 곳만 누른다
                let deep = if vf & 1 != 0 { 8.0 } else { 14.0 };
                let f = |v: f32| ((v / s).ceil().max(0.0) as usize).min(n + 1);
                for z in f(lo[1])..f(hi[1] + s).min(k) {
                    for x in f(lo[0])..f(hi[0] + s).min(k) {
                        let v = [x as f32 * s, z as f32 * s];
                        let (c, t) = closest(p, q, v);
                        let half = lerp(e.wide[i - 1], e.wide[i], t) * 0.5;
                        let (off, r) = (sub(v, c), len(sub(v, c)));
                        let out = r - half;
                        let (y, g) = (lerp(ya, yb, t), raw[z * k + x]);
                        if y > g + 0.45 + cam * half || y < g - deep {
                            continue;
                        }
                        // 노면은 가로로 한도까지만 기운다. 그 노면보다 낮게 누른다
                        let edge = y + (g - y).clamp(-cam * (half + out).clamp(0.0, half), 0.0);
                        let at = &mut h[z * k + x];
                        if out <= 2.6 {
                            *at = at.min(lerp(edge - 0.24, g, ((out + 0.4) / 3.0).clamp(0.0, 1.0)));
                        }
                        // 노면에 걸친 칸의 바깥 귀퉁이가 높으면 그 칸의 땅이 노면을 뚫고 올라온다
                        let m = out / r.max(0.01);
                        if out > 0.0 && (off[0] * m).abs() < s && (off[1] * m).abs() < s {
                            *at = at.min(edge - 0.03);
                        }
                    }
                }
            }
        }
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
