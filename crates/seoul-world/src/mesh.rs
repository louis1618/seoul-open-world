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
    /// 다각형을 가까운 점끼리 이은 세모로 덮고, 변의 가운데가 땅과 `tol`보다 어긋나는 자리에만 점을 더한다.
    pub fn settle(&mut self, rings: &[Vec<V2>], tol: f32, y: impl Fn(V2) -> f32, col: [f32; 4]) {
        let mut tin = Tin::new(triangulate(rings), y);
        tin.relax();
        for _ in 0..4 {
            if tin.refine(tol) == 0 { break }
            tin.relax();
        }
        for t in &tin.tris {
            let b = self.pos.len() as u32;
            for v in t {
                let p = tin.pts[*v as usize];
                self.v([p[0], tin.high[*v as usize], p[1]], [0.0, 1.0, 0.0], p, col);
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
    /// 고른 세모만 남긴 메시. 안 쓰는 꼭짓점은 버린다.
    pub fn pick(&self, on: impl Fn(&[u32]) -> bool) -> MeshBuf {
        self.sort(1, |t| on(t).then_some(0)).pop().unwrap()
    }
    /// 세모를 n개 묶음으로 나눈다.
    pub fn sort(&self, n: usize, to: impl Fn(&[u32]) -> Option<usize>) -> Vec<MeshBuf> {
        let mut out: Vec<MeshBuf> = (0..n).map(|_| MeshBuf { exact: self.exact, ..Default::default() }).collect();
        // 꼭짓점마다 (마지막으로 쓴 묶음, 그 안의 번호). 묶음 경계의 꼭짓점은 두 번 실릴 수 있다
        let mut at = vec![(u32::MAX, 0u32); self.pos.len()];
        for t in self.idx.chunks_exact(3) {
            let Some(k) = to(t) else { continue };
            let m = &mut out[k];
            for &i in t {
                let (i, s) = (i as usize, &mut at[i as usize]);
                if s.0 != k as u32 {
                    *s = (k as u32, m.pos.len() as u32);
                    m.pos.push(self.pos[i]);
                    m.nor.push(self.nor[i]);
                    m.uv.push(self.uv[i]);
                    if !self.uv1.is_empty() {
                        m.uv1.push(self.uv1[i]);
                    }
                    m.col.push(self.col[i]);
                }
                m.idx.push(s.1);
            }
        }
        out
    }
    /// 멀리서 볼 메시: 너비가 w(m)보다 좁은 세모를 뺀다. 그 거리에서는 한 화소도 되지 않는다.
    pub fn sieve(&self, w: f32) -> MeshBuf {
        self.pick(|t| {
            let p = [0, 1, 2].map(|i| self.pos[t[i] as usize]);
            let (a, b, c) = (sub3(p[1], p[0]), sub3(p[2], p[0]), sub3(p[2], p[1]));
            let l = |v: V3| v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
            // 가장 긴 변에서 맞은편 꼭짓점까지의 높이
            l(cross3(a, b)) > w * w * l(a).max(l(b)).max(l(c))
        })
    }
    /// 멀리서 볼 메시: g(m) 칸 안의 꼭짓점을 한 점으로 모은다. 둥글고 잘게 나뉜 모양도 구멍 없이 줄어든다.
    pub fn melt(&self, g: f32) -> MeshBuf {
        use std::collections::HashMap;
        let cell = |p: V3| p.map(|v| (v / g).round() as i32);
        let mut mid: HashMap<[i32; 3], (V3, f32)> = HashMap::new();
        for p in &self.pos {
            let q = mid.entry(cell(*p)).or_insert(([0.0; 3], 0.0));
            (q.0, q.1) = (add3(q.0, *p), q.1 + 1.0);
        }
        // 모인 점의 한가운데로 옮기되, 면의 방향과 색이 다르면 꼭짓점을 따로 둔다
        let mut id: HashMap<([i32; 3], [i8; 3], [u8; 4]), u32> = HashMap::new();
        let mut m = MeshBuf { exact: self.exact, ..Default::default() };
        let to: Vec<u32> = (0..self.pos.len()).map(|i| {
            let k = cell(self.pos[i]);
            *id.entry((k, self.nor[i].map(|v| (v * 1.6).round() as i8), self.col[i].map(|v| (v * 255.0) as u8))).or_insert_with(|| {
                let (p, n) = mid[&k];
                if !self.uv1.is_empty() {
                    m.uv1.push(self.uv1[i]);
                }
                m.v(p.map(|v| v / n), self.nor[i], self.uv[i], self.col[i])
            })
        }).collect();
        let mut seen = std::collections::HashSet::new();
        for t in self.idx.chunks_exact(3) {
            let c = [0, 1, 2].map(|i| cell(self.pos[t[i] as usize]));
            if c[0] == c[1] || c[1] == c[2] || c[0] == c[2] {
                continue;
            }
            let v = [0, 1, 2].map(|i| to[t[i] as usize]);
            let r = (0..3).min_by_key(|i| v[*i]).unwrap();
            if seen.insert([v[r], v[(r + 1) % 3], v[(r + 2) % 3]]) {
                m.idx.extend(v);
            }
        }
        m
    }
    pub fn area(&self) -> f32 {
        let l = |v: V3| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        self.idx.chunks_exact(3).map(|t| { let p = [0, 1, 2].map(|i| self.pos[t[i] as usize]); l(cross3(sub3(p[1], p[0]), sub3(p[2], p[0]))) * 0.5 }).sum()
    }
    /// 색마다 따로 뭉친다. 트러스나 난간처럼 가늘어서 뭉치면 사라지는 색은 덜 뭉쳐, 멀리서도 제 빛깔이 남는다.
    pub fn trim(&self, g: f32) -> MeshBuf {
        let hue = |i: u32| { let c = self.col[i as usize]; [0, 1, 2].map(|k| (c[k] * 24.0) as u8) };
        let mut hues: Vec<[u8; 3]> = self.idx.iter().step_by(3).map(|i| hue(*i)).collect();
        hues.sort_unstable();
        hues.dedup();
        let mut out = MeshBuf { exact: self.exact, ..Default::default() };
        for part in self.sort(hues.len(), |t| hues.binary_search(&hue(t[0])).ok()) {
            let least = part.area() * 0.72;
            let less = [1.0, 0.5, 0.25].into_iter().map(|k| part.melt(g * k)).find(|m| m.area() > least);
            out.append(&less.unwrap_or(part));
        }
        out
    }
    /// 네모난 조각의 가장자리에서 아래로 치마를 내려, 정밀도가 다른 이웃과의 틈을 막는다.
    pub fn hem(&mut self, lo: V2, hi: V2, deep: f32) {
        let n = self.idx.len();
        for t in 0..n / 3 {
            for e in 0..3 {
                let (i, j) = (self.idx[t * 3 + e] as usize, self.idx[t * 3 + (e + 1) % 3] as usize);
                let (a, b) = (self.pos[i], self.pos[j]);
                let on = |k: usize, v: f32| (a[k] - v).abs() < 1e-3 && (b[k] - v).abs() < 1e-3;
                if !(on(0, lo[0]) || on(0, hi[0]) || on(2, lo[1]) || on(2, hi[1])) {
                    continue;
                }
                let v = [(i, 0.0), (j, 0.0), (j, deep), (i, deep)].map(|(k, d)| self.v([self.pos[k][0], self.pos[k][1] - d, self.pos[k][2]], self.nor[k], self.uv[k], self.col[k]));
                // 위에서 볼 때 시계 반대 방향인 세모의 변이므로 바깥은 늘 오른쪽이다
                self.idx.extend([v[0], v[2], v[1], v[0], v[3], v[2]]);
            }
        }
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

/// 이웃을 아는 세모 그물. 모든 세모는 같은 쪽으로 돈다.
struct Tin<F> {
    pts: Vec<V2>,
    high: Vec<f32>,
    tris: Vec<[u32; 3]>,
    /// 변(점 번호 작은 쪽부터)의 양쪽 세모
    side: std::collections::HashMap<(u32, u32), [u32; 2]>,
    y: F,
}
const NONE: u32 = u32::MAX;
impl<F: Fn(V2) -> f32> Tin<F> {
    fn new(list: Vec<[V2; 3]>, y: F) -> Self {
        let mut at = std::collections::HashMap::new();
        let (mut pts, mut tris) = (vec![], Vec::with_capacity(list.len()));
        for t in list {
            let q = t.map(|p| *at.entry(p.map(f32::to_bits)).or_insert_with(|| { pts.push(p); pts.len() as u32 - 1 }));
            tris.push(q);
        }
        let high = pts.iter().map(|p| y(*p)).collect();
        let mut s = Tin { pts, high, tris, side: Default::default(), y };
        for i in 0..s.tris.len() {
            for (a, b) in edges(s.tris[i]) { s.join(a, b, i as u32); }
        }
        s
    }
    fn join(&mut self, a: u32, b: u32, t: u32) {
        let e = self.side.entry((a.min(b), a.max(b))).or_insert([NONE; 2]);
        // 셋 이상이 한 변에 모인 자리(겹친 구멍)는 건드리지 않게 비워 둔다
        if e[0] == NONE { e[0] = t } else if e[1] == NONE { e[1] = t } else { e[1] = NONE - 1 }
    }
    fn swap(&mut self, a: u32, b: u32, from: u32, to: u32) {
        if let Some(e) = self.side.get_mut(&(a.min(b), a.max(b))) { for v in e { if *v == from { *v = to; return } } }
    }
    fn turn(&self, a: u32, b: u32, c: u32) -> f32 {
        let (a, b, c) = (self.pts[a as usize], self.pts[b as usize], self.pts[c as usize]);
        cross(sub(b, a), sub(c, a))
    }
    /// 변 하나를 사이에 둔 두 세모: (변의 두 점, 마주 보는 두 점, 두 세모). 테두리면 없다.
    fn pair(&self, e: (u32, u32)) -> Option<([u32; 4], [u32; 2])> {
        let s = *self.side.get(&e)?;
        if s[1] >= NONE - 1 || s[0] >= NONE - 1 { return None }
        let (t, r) = (self.tris[s[0] as usize], self.tris[s[1] as usize]);
        let i = (0..3).find(|i| t[*i] != e.0 && t[*i] != e.1)?;
        let d = *r.iter().find(|v| **v != e.0 && **v != e.1)?;
        // t = (c, a, b) 차례로 돈다
        Some(([t[(i + 1) % 3], t[(i + 2) % 3], t[i], d], s))
    }
    /// 가까운 점끼리 이어지도록 마주 보는 변을 바꾼다 (들로네)
    fn relax(&mut self) {
        let mut todo: Vec<(u32, u32)> = self.side.iter().filter(|e| e.1[1] != NONE).map(|e| *e.0).collect();
        todo.sort_unstable();
        let mut left = todo.len() * 12 + 64;
        while let Some(e) = todo.pop() {
            if left == 0 { break }
            left -= 1;
            let Some(([a, b, c, d], [t, r])) = self.pair(e) else { continue };
            let v = |i: u32| self.pts[i as usize];
            // 마주 보는 두 각의 합이 180도를 넘으면 바꾼다
            let (p, q) = ((sub(v(a), v(c)), sub(v(b), v(c))), (sub(v(a), v(d)), sub(v(b), v(d))));
            let (cp, cq) = (dot(p.0, p.1) as f64, dot(q.0, q.1) as f64);
            let (sp, sq) = (cross(p.0, p.1).abs() as f64, cross(q.0, q.1).abs() as f64);
            if sp * cq + cp * sq > -1e-6 * (1.0 + sp * sq) { continue }
            // 새 세모 (c, a, d), (c, d, b)도 같은 쪽으로 돌아야 한다
            let s = self.turn(c, a, b).signum();
            if self.turn(c, a, d) * s < 1e-3 || self.turn(c, d, b) * s < 1e-3 { continue }
            let n = (c.min(d), c.max(d));
            if self.side.contains_key(&n) { continue }
            self.tris[t as usize] = [c, a, d];
            self.tris[r as usize] = [c, d, b];
            self.side.remove(&e);
            self.side.insert(n, [t, r]);
            self.swap(a, d, r, t);
            self.swap(b, c, t, r);
            todo.extend([(a.min(c), a.max(c)), (b.min(c), b.max(c)), (a.min(d), a.max(d)), (b.min(d), b.max(d))]);
        }
    }
    /// 땅과 어긋난 안쪽 변의 가운데에 점을 놓는다. 놓은 점의 수.
    fn refine(&mut self, tol: f32) -> usize {
        let mut bad: Vec<(f32, (u32, u32))> = self.side.iter().filter(|e| e.1[1] < NONE - 1).filter_map(|(e, _)| {
            let (a, b) = (e.0 as usize, e.1 as usize);
            let (p, q) = (self.pts[a], self.pts[b]);
            let l = len(sub(q, p));
            if l < 3.0 { return None }
            let n = if l > 16.0 { 5 } else if l > 6.0 { 3 } else { 1 };
            (1..=n).any(|i| { let f = i as f32 / (n + 1) as f32; ((self.y)(add(p, mul(sub(q, p), f))) - lerp(self.high[a], self.high[b], f)).abs() > tol }).then_some((l, *e))
        }).collect();
        bad.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut used = vec![false; self.tris.len()];
        let mut n = 0;
        for (_, e) in bad {
            let Some(([a, b, c, d], [t, r])) = self.pair(e) else { continue };
            // 한 번에 한 세모는 한 번만 가른다
            if [t, r].iter().any(|v| used.get(*v as usize).is_none_or(|u| *u)) { continue }
            used[t as usize] = true;
            used[r as usize] = true;
            let p = mul(add(self.pts[a as usize], self.pts[b as usize]), 0.5);
            let m = self.pts.len() as u32;
            self.pts.push(p);
            self.high.push((self.y)(p));
            // (c,a,b) → (c,a,m), (c,m,b) / (d,b,a) → (d,m,a), (d,b,m)
            let (t2, r2) = (self.tris.len() as u32, self.tris.len() as u32 + 1);
            self.tris[t as usize] = [c, a, m];
            self.tris[r as usize] = [d, m, a];
            self.tris.push([c, m, b]);
            self.tris.push([d, b, m]);
            self.side.remove(&e);
            self.side.insert((a, m), [t, r]);
            self.side.insert((b, m), [t2, r2]);
            self.side.insert((c, m), [t, t2]);
            self.side.insert((d, m), [r, r2]);
            self.swap(b, c, t, t2);
            self.swap(b, d, r, r2);
            n += 1;
        }
        n
    }
}
fn edges(t: [u32; 3]) -> [(u32, u32); 3] {
    [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]
}
