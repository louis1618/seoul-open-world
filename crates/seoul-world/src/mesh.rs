//! 삼각형 메시 버퍼와 기본 도형.
use crate::util::*;

#[derive(Default, Clone)]
pub struct MeshBuf {
    pub pos: Vec<V3>,
    pub nor: Vec<V3>,
    pub uv: Vec<V2>,
    pub uv1: Vec<V2>,
    pub col: Vec<[f32; 4]>,
    pub idx: Vec<u32>,
    /// uv1을 줄이지 않고 그대로 보낸다
    pub exact: bool,
}
impl MeshBuf {
    pub fn is_empty(&self) -> bool {
        self.idx.is_empty()
    }
    pub fn v(&mut self, p: V3, n: V3, uv: V2, c: [f32; 4]) -> u32 {
        self.pos.push(p);
        self.nor.push(n);
        self.uv.push(uv);
        self.col.push(c);
        self.pos.len() as u32 - 1
    }
    /// 바깥에서 볼 때 반시계 방향인 네 점.
    pub fn quad(&mut self, p: [V3; 4], uv: [V2; 4], c: [f32; 4]) {
        let n = norm3(cross3(sub3(p[1], p[0]), sub3(p[2], p[0])));
        self.quad_n(p, [n; 4], uv, c);
    }
    pub fn quad_n(&mut self, p: [V3; 4], n: [V3; 4], uv: [V2; 4], c: [f32; 4]) {
        let b = self.pos.len() as u32;
        for i in 0..4 {
            self.v(p[i], n[i], uv[i], c);
        }
        self.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    /// 밑면 중심 c, 긴 축 d, 반길이 hx(d 방향), 반너비 hz, 높이 h. 아랫면은 만들지 않는다.
    pub fn block(&mut self, c: V3, d: V2, hx: f32, hz: f32, h: f32, col: [f32; 4]) {
        self.block2(c, d, hx, hz, h, col, col, false);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn block2(&mut self, c: V3, d: V2, hx: f32, hz: f32, h: f32, side: [f32; 4], top: [f32; 4], bottom: bool) {
        let r = right(d);
        let p = |a: f32, b: f32, y: f32| [c[0] + d[0] * a * hx + r[0] * b * hz, c[1] + y, c[2] + d[1] * a * hx + r[1] * b * hz];
        let (w, l) = (hx * 2.0, hz * 2.0);
        let uv = |w: f32| [[-w / 2.0, 0.0], [w / 2.0, 0.0], [w / 2.0, h], [-w / 2.0, h]];
        self.quad([p(-1., 1., 0.), p(1., 1., 0.), p(1., 1., h), p(-1., 1., h)], uv(w), side);
        self.quad([p(1., -1., 0.), p(-1., -1., 0.), p(-1., -1., h), p(1., -1., h)], uv(w), side);
        self.quad([p(1., 1., 0.), p(1., -1., 0.), p(1., -1., h), p(1., 1., h)], uv(l), side);
        self.quad([p(-1., -1., 0.), p(-1., 1., 0.), p(-1., 1., h), p(-1., -1., h)], uv(l), side);
        let t = [[-hx, -hz], [hx, -hz], [hx, hz], [-hx, hz]];
        self.quad([p(-1., 1., h), p(1., 1., h), p(1., -1., h), p(-1., -1., h)], t, top);
        if bottom {
            self.quad([p(-1., -1., 0.), p(1., -1., 0.), p(1., 1., 0.), p(-1., 1., 0.)], t, side);
        }
    }
    /// a에서 b로 가는 기둥/관.
    pub fn tube(&mut self, a: V3, b: V3, r0: f32, r1: f32, n: u32, col: [f32; 4], cap: bool) {
        // 굵을수록 촘촘히 감는다. 각진 기둥은 n = 4에 반지름 0.5 m 이상으로 부른다
        let r = r0.max(r1);
        let n = if n == 4 && r >= 0.5 { 4 } else { n.max(if r >= 1.5 { 24 } else if r >= 0.5 { 16 } else if r >= 0.2 { 12 } else if r >= 0.04 { 8 } else { n }) };
        let ax = norm3(sub3(b, a));
        let up = if ax[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let s = norm3(cross3(up, ax));
        let t = cross3(ax, s);
        let base = self.pos.len() as u32;
        for i in 0..=n {
            let (sn, cs) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
            let nr = [s[0] * cs + t[0] * sn, s[1] * cs + t[1] * sn, s[2] * cs + t[2] * sn];
            let u = i as f32 / n as f32;
            self.v([a[0] + nr[0] * r0, a[1] + nr[1] * r0, a[2] + nr[2] * r0], nr, [u, 0.0], col);
            self.v([b[0] + nr[0] * r1, b[1] + nr[1] * r1, b[2] + nr[2] * r1], nr, [u, 1.0], col);
        }
        for i in 0..n {
            let k = base + i * 2;
            self.idx.extend([k, k + 2, k + 3, k, k + 3, k + 1]);
        }
        if cap {
            let c = self.v(b, ax, [0.5, 0.5], col);
            for i in 0..=n {
                let p = self.pos[(base + i * 2 + 1) as usize];
                self.v(p, ax, [0.5, 0.5], col);
            }
            for i in 0..n {
                self.idx.extend([c, c + 1 + i, c + 2 + i]);
            }
        }
    }
    /// 구멍이 있는 다각형을 위를 보는 면으로 채운다.
    pub fn polygon(&mut self, rings: &[Vec<V2>], y: impl Fn(V2) -> f32, col: [f32; 4]) {
        for t in triangulate(rings) {
            let b = self.pos.len() as u32;
            for p in t {
                self.v([p[0], y(p), p[1]], [0.0, 1.0, 0.0], p, col);
            }
            self.idx.extend([b, b + 1, b + 2]);
        }
    }
    /// 다각형을 땅의 높낮이대로 덮는다: 변이 `step`보다 짧아질 때까지 반씩 가른다. 맞닿은 삼각형은 같은 자리에서 갈리므로 틈이 없다.
    pub fn drape(&mut self, rings: &[Vec<V2>], step: f32, y: impl Fn(V2) -> f32, col: [f32; 4]) {
        let mut heap = triangulate(rings);
        while let Some(t) = heap.pop() {
            let l = [0, 1, 2].map(|i| len(sub(t[(i + 1) % 3], t[i])));
            let i = (0..3).max_by(|a, b| l[*a].total_cmp(&l[*b])).unwrap();
            if l[i] > step {
                let (a, b, c) = (t[i], t[(i + 1) % 3], t[(i + 2) % 3]);
                let m = mul(add(a, b), 0.5);
                heap.push([a, m, c]);
                heap.push([m, b, c]);
                continue;
            }
            let b = self.pos.len() as u32;
            for p in t {
                self.v([p[0], y(p), p[1]], [0.0, 1.0, 0.0], p, col);
            }
            self.idx.extend([b, b + 1, b + 2]);
        }
    }
    pub fn moved(mut self, d: V3) -> Self {
        for p in &mut self.pos {
            *p = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
        }
        self
    }
    /// 위에서 본 네모(가운데 c, 방향 d, 반크기 hx·hz) 안을 도려낸다.
    pub fn cut(&mut self, c: V2, d: V2, hx: f32, hz: f32) {
        let r = right(d);
        self.cut_by([(d, dot(c, d) + hx), (mul(d, -1.0), hx - dot(c, d)), (r, dot(c, r) + hz), (mul(r, -1.0), hz - dot(c, r))]);
    }
    /// 볼록한 네모 안을 도려낸다.
    pub fn cut4(&mut self, q: [V2; 4]) {
        let s = area(&q).signum();
        self.cut_by(std::array::from_fn(|i| {
            let d = norm(sub(q[(i + 1) % 4], q[i]));
            let n = mul([d[1], -d[0]], s);
            (n, dot(q[i], n))
        }));
    }
    pub fn cut3(&mut self, q: [V2; 3]) {
        let s = area(&q).signum();
        let k = |i: usize| {
            let n = mul(norm(sub(q[(i + 1) % 3], q[i])), s);
            let n = [n[1], -n[0]];
            (n, dot(q[i], n))
        };
        self.cut_by([k(0), k(1), k(2), k(2)]);
    }
    /// 네 반평면(바깥을 보는 법선 n, n·p의 한계)에 모두 드는 곳을 도려낸다.
    fn cut_by(&mut self, k: [(V2, f32); 4]) {
        #[derive(Clone, Copy)]
        struct P {
            f: [f32; 14],
            id: Option<u32>,
        }
        let two = !self.uv1.is_empty();
        let side = |f: &[f32; 14], i: usize| dot([f[0], f[2]], k[i].0) - k[i].1;
        let idx = std::mem::take(&mut self.idx);
        let mut out = Vec::with_capacity(idx.len());
        for t in idx.chunks_exact(3) {
            if (0..4).any(|i| t.iter().all(|v| { let p = self.pos[*v as usize]; dot([p[0], p[2]], k[i].0) - k[i].1 >= -1e-4 })) {
                out.extend_from_slice(t);
                continue;
            }
            let get = |i: u32| {
                let j = i as usize;
                let (p, n, u, c) = (self.pos[j], self.nor[j], self.uv[j], self.col[j]);
                let v = if two { self.uv1[j] } else { [0.0; 2] };
                P { f: [p[0], p[1], p[2], n[0], n[1], n[2], u[0], u[1], v[0], v[1], c[0], c[1], c[2], c[3]], id: Some(i) }
            };
            let mut poly: Vec<P> = t.iter().map(|i| get(*i)).collect();
            for k in 0..4 {
                let (mut far, mut near) = (vec![], vec![]);
                for i in 0..poly.len() {
                    let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                    let (sa, sb) = (side(&a.f, k), side(&b.f, k));
                    if sa >= 0.0 { far.push(a) } else { near.push(a) }
                    if (sa > 0.0 && sb < 0.0) || (sa < 0.0 && sb > 0.0) {
                        let u = sa / (sa - sb);
                        let m = P { f: std::array::from_fn(|i| lerp(a.f[i], b.f[i], u)), id: None };
                        far.push(m);
                        near.push(m);
                    }
                }
                if far.len() > 2 {
                    let ids: Vec<u32> = far
                        .iter()
                        .map(|v| v.id.unwrap_or_else(|| {
                            let f = v.f;
                            let i = self.v([f[0], f[1], f[2]], [f[3], f[4], f[5]], [f[6], f[7]], [f[10], f[11], f[12], f[13]]);
                            if two {
                                self.uv1.push([f[8], f[9]]);
                            }
                            i
                        }))
                        .collect();
                    for i in 1..ids.len() - 1 {
                        out.extend([ids[0], ids[i], ids[i + 1]]);
                    }
                }
                poly = near;
                if poly.len() < 3 {
                    break;
                }
            }
        }
        self.idx = out;
    }
    pub fn append(&mut self, o: &MeshBuf) {
        let b = self.pos.len() as u32;
        self.pos.extend_from_slice(&o.pos);
        self.nor.extend_from_slice(&o.nor);
        self.uv.extend_from_slice(&o.uv);
        self.uv1.extend_from_slice(&o.uv1);
        self.col.extend_from_slice(&o.col);
        self.idx.extend(o.idx.iter().map(|i| i + b));
    }
    /// 메시 전체가 올바른지 검사 (시험용).
    pub fn check(&self) -> Result<(), String> {
        let n = self.pos.len();
        if self.nor.len() != n || self.uv.len() != n || self.col.len() != n || (!self.uv1.is_empty() && self.uv1.len() != n) {
            return Err("속성 개수가 다름".into());
        }
        if self.idx.len() % 3 != 0 || self.idx.iter().any(|i| *i as usize >= n) {
            return Err("색인 오류".into());
        }
        if self.pos.iter().chain(&self.nor).any(|p| p.iter().any(|v| !v.is_finite())) || self.uv.iter().any(|p| p.iter().any(|v| !v.is_finite())) {
            return Err("숫자가 아닌 좌표".into());
        }
        Ok(())
    }
}

/// 위에서 볼 때 올바른(윗면이 앞면) 순서의 삼각형들.
pub fn triangulate(rings: &[Vec<V2>]) -> Vec<[V2; 3]> {
    if rings.is_empty() || rings[0].len() < 3 {
        return vec![];
    }
    let mut flat = Vec::new();
    let mut holes = Vec::new();
    for (i, r) in rings.iter().enumerate() {
        if i > 0 {
            holes.push(flat.len() / 2);
        }
        for p in r {
            flat.push(p[0]);
            flat.push(p[1]);
        }
    }
    let Ok(ix) = earcutr::earcut(&flat, &holes, 2) else { return vec![] };
    let g = |i: usize| [flat[i * 2], flat[i * 2 + 1]];
    ix.chunks_exact(3)
        .filter_map(|c| {
            let (a, b, d) = (g(c[0]), g(c[1]), g(c[2]));
            let s = (b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0]);
            if s.abs() < 1e-4 {
                None
            } else if s > 0.0 {
                Some([a, d, b])
            } else {
                Some([a, b, d])
            }
        })
        .collect()
}
