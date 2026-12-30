//! 가로수, 숲, 가로등, 전봇대, 신호등, 버스 정류장 같은 거리 시설.
use crate::{data::*, mesh::*, roads::*, util::*};

#[derive(Default)]
pub struct PropMesh {
    /// 정점 색으로 칠하는 단단한 물체 (a=금속성).
    pub solid: MeshBuf,
    /// 스캔 재질을 입힌 전각 (landmarks.rs의 Shape::mono와 같은 꼴)
    pub mono: MeshBuf,
    /// 잎 (uv=잎 판, 색 rgb=색조, a=난수).
    pub leaf: MeshBuf,
    /// 밤에 빛나는 등: 색 r=종류(0 가로등 0.25 빨강 0.5 노랑 0.75 초록 1 간판형) g=신호 위상 b=방향 묶음.
    pub glow: MeshBuf,
    /// 가로등 위치 (실제 조명용).
    pub lamps: Vec<V3>,
    /// 그물로만 그린 기둥 자리 (부딪힘)
    pub masts: Vec<V3>,
    /// 같은 모양을 되풀이해 세우는 것들
    pub inst: Vec<Inst>,
    /// 숲 속 나무 자리: 가까이 가면 정밀한 나무로 바꿔 세운다
    pub wild: Vec<Inst>,
    /// 전선 (법선=바깥쪽, uv.x=굵기)
    pub wire: MeshBuf,
    /// 표지판과 글자 (signs.rs)
    pub signs: MeshBuf,
    pub letters: MeshBuf,
    /// 세워 둔 차
    pub cars: Vec<crate::parked::Car>,
}
impl PropMesh {
    pub fn put(&mut self, name: &str, at: V3, dir: V2) {
        let i = THINGS.iter().position(|t| t.0 == name).unwrap_or_else(|| panic!("모르는 거리 시설: {name}"));
        self.inst.push(Inst { id: TREES + i as u16, at, dir, scale: 1.0, tag: 0 });
    }
    /// 새로 더한 꼭짓점의 uv를 비운다: solid의 uv는 무늬 자리가 아니라 재질 갈래와 가려진 정도다 (prop.wesl)
    fn plain(&mut self, from: usize) {
        self.solid.uv[from..].fill([0.0; 2]);
    }
    pub fn block(&mut self, c: V3, d: V2, hx: f32, hz: f32, h: f32, col: [f32; 4]) {
        let from = self.solid.pos.len();
        self.solid.block(c, d, hx, hz, h, col);
        self.plain(from);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn block2(&mut self, c: V3, d: V2, hx: f32, hz: f32, h: f32, side: [f32; 4], top: [f32; 4], bottom: bool) {
        let from = self.solid.pos.len();
        self.solid.block2(c, d, hx, hz, h, side, top, bottom);
        self.plain(from);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn tube(&mut self, a: V3, b: V3, r0: f32, r1: f32, n: u32, col: [f32; 4], cap: bool) {
        let from = self.solid.pos.len();
        self.solid.tube(a, b, r0, r1, n, col, cap);
        self.plain(from);
    }
}
/// 되풀이해 세우는 물건 하나. 나무는 id=수종*VARIANTS+모양, 거리 시설은 TREES부터.
#[derive(Clone, Copy, Debug)]
pub struct Inst {
    pub id: u16,
    pub at: V3,
    /// 모델의 +x가 향하는 방향
    pub dir: V2,
    pub scale: f32,
    pub tag: u32,
}
pub const TREES: u16 = (crate::trees::KINDS * crate::trees::VARIANTS) as u16;
/// 거리 시설 모형의 이름 (models/street.bin)과 보이는 거리(m). 차례가 곧 번호다. 출입구는 모양(tools/entrances.py)과 타일 색으로 부른다.
pub const THINGS: &[(&str, f32)] = &[
    ("lamp_hi", 620.0), ("lamp_lo", 420.0), ("sig3", 380.0), ("sig4", 380.0), ("walksig", 160.0), ("shelter_s", 320.0), ("shelter_l", 340.0), ("shelter_c", 420.0), ("stop_pole", 180.0),
    ("exit_end", 60.0), ("exit_Gw", 420.0), ("exit_Gb", 420.0), ("exit_Gy", 420.0), ("exit_Cw", 380.0), ("exit_Cy", 380.0), ("exit_Cb", 380.0), ("exit_Ck", 380.0), ("exit_Vw", 380.0), ("exit_Vb", 380.0), ("exit_Vy", 380.0), ("exit_Vt", 380.0), ("exit_Fw", 380.0), ("exit_Fb", 380.0), ("exit_Fy", 380.0), ("exit_Ft", 380.0), ("exit_Ow", 240.0), ("exit_Oy", 240.0), ("exit_Ob", 240.0), ("exit_Ok", 240.0), ("exit_Ot", 240.0),
    ("exit_sign", 240.0), ("exit_mast", 240.0), ("bike", 90.0), ("dock", 90.0), ("bike_sign", 160.0), ("moto0", 130.0), ("moto1", 130.0), ("moto2", 130.0), ("moto3", 130.0), ("moto_plain", 130.0),
    ("bollard", 110.0), ("bollard_g", 110.0), ("hydrant", 110.0), ("bins", 130.0), ("cabinet", 190.0), ("cabinet_s", 170.0), ("bench_g", 130.0), ("bench_w", 130.0), ("planter", 160.0), ("planter_r", 130.0),
    ("kiosk", 240.0), ("stall", 240.0), ("shade_o", 260.0), ("fence", 200.0), ("post", 150.0), ("cone", 110.0), ("cctv", 200.0), ("phone", 200.0), ("pole", 330.0), ("pole_t", 330.0), ("yi", 1600.0), ("sejong", 1300.0),
    ("yew_pot", 420.0), ("flower_box", 220.0), ("trough0", 260.0), ("trough1", 260.0), ("trough2", 260.0), ("myrtle", 420.0), ("banner_arm", 160.0), ("hut", 700.0),
];
thread_local! {
    /// 숲에 빽빽이 심는 나무는 타일 메시에 합친다
    static WILD: Vec<MeshBuf> = (0..crate::trees::KINDS).flat_map(|k| (0..crate::trees::VARIANTS as u32).map(move |v| crate::trees::grow(k, v, 2))).collect();
}

const GREY: [f32; 4] = [0.42, 0.44, 0.45, 0.6];

/// 신호 주기(초)와 교차로별 시작 시각. 교통 계산과 화면이 함께 쓴다.
/// 한 방향의 차례 52초: 직진 30, 노랑 3, 모두 빨강 2, 좌회전 화살표 12, 노랑 2, 모두 빨강 3. 이어서 다른 방향.
/// glow.wesl의 신호등 불빛도 같은 숫자를 쓴다.
pub const CYCLE: f32 = 104.0;
pub fn signal_phase(node: u32) -> f32 {
    // 위쪽 자리가 교차로 묶음 번호다: 한 교차로의 여러 점은 같은 신호로 움직인다
    ((node >> 6).wrapping_mul(2_654_435_761) >> 24) as f32 / 256.0
}
/// 0 빨강 1 노랑 2 초록
pub fn signal_state(node: u32, axis: u32, time: f64) -> u8 {
    let t = signal_time(node, axis, time);
    if t < 30.0 { 2 } else if t < 33.0 { 1 } else { 0 }
}
/// 이 방향의 차례가 시작된 뒤 흐른 시간 (초)
pub fn signal_time(node: u32, axis: u32, time: f64) -> f32 {
    ((time / CYCLE as f64) as f32 + signal_phase(node) + 0.5 * axis as f32).rem_euclid(1.0) * CYCLE
}
/// 좌회전 화살표가 켜졌는지
pub fn signal_left(node: u32, axis: u32, time: f64) -> bool {
    (35.0..47.0).contains(&signal_time(node, axis, time))
}
/// 첫 차로가 좌회전만 하는 길인지: 이런 길은 화살표가 켜질 때만 좌회전한다 (road.wesl의 노면 화살표와 같은 차로)
pub fn left_only(k: u8, lanes_dir: u32, bus: bool) -> bool {
    k <= 4 && lanes_dir >= 3 + bus as u32
}

pub struct Ctx<'a> {
    pub w: &'a World,
    pub t: &'a TileData,
    pub o: V2,
    /// 이미 무언가 선 자리 (8 m 칸마다 자리와 반지름)
    busy: std::cell::RefCell<std::collections::HashMap<(i32, i32), Vec<(V2, f32)>>>,
    /// 땅 위 차도의 토막 (16 m 칸마다 시작, 끝, 반폭)
    pub lanes: Lanes,
    /// 타일 안의 건널목 (street::zebras)
    pub zebras: Vec<Point>,
}
/// 차도가 차지한 자리. 물건이 차도로 나오지 않게 재는 데 쓴다.
#[derive(Default)]
pub struct Lanes(std::collections::HashMap<(i32, i32), Vec<(V2, V2, f32)>>, std::collections::HashMap<(i32, i32), Vec<std::sync::Arc<Vec<V2>>>>);
impl Lanes {
    pub fn new(w: &World, t: &TileData) -> Self {
        let mut lanes: std::collections::HashMap<(i32, i32), Vec<(V2, V2, f32)>> = Default::default();
        let o = t.origin();
        // 높이 뜬 다리 밑과 굴 위는 비어 있다
        let low = |a: V2, b: V2, y: f32| y.is_nan() || (y - w.height(o[0] + (a[0] + b[0]) * 0.5, o[1] + (a[1] + b[1]) * 0.5)).abs() < 4.4;
        let mut put = |a: V2, b: V2, h: f32| {
            let f = |v: f32| (v / 16.0).floor() as i32;
            for i in f(a[0].min(b[0]) - h - 2.0)..=f(a[0].max(b[0]) + h + 2.0) {
                for j in f(a[1].min(b[1]) - h - 2.0)..=f(a[1].max(b[1]) + h + 2.0) {
                    lanes.entry((i, j)).or_default().push((a, b, h));
                }
            }
        };
        for e in t.edges.iter().filter(|e| e.k <= 7 && !e.low()) {
            for i in 1..e.pts.len() {
                let (p, q) = (e.pts[i - 1], e.pts[i]);
                let pit = e.vflags[i - 1] & crate::roads::OPEN != 0;
                let deep = e.vflags[i - 1] & e.vflags[i] & 2 != 0 && !pit;
                let h = e.wide[i - 1].max(e.wide[i]) * 0.5;
                // 긴 구간은 나누어 본다: 굴 어귀에서는 덮인 땅이 얇아 노면이 곧 땅이다
                let n = (len([q[0] - p[0], q[2] - p[2]]) / 12.0).ceil().max(1.0) as i32;
                for k in 0..n {
                    let at = |t: f32| [lerp(p[0], q[0], t), lerp(p[2], q[2], t)];
                    let (a, b, y) = (at(k as f32 / n as f32), at((k + 1) as f32 / n as f32), lerp(p[1], q[1], (k as f32 + 0.5) / n as f32));
                    if (!deep || y > w.height(o[0] + (a[0] + b[0]) * 0.5, o[1] + (a[1] + b[1]) * 0.5) - 2.6) && (pit || low(a, b, y)) { put(a, b, if pit { h + 0.5 } else { h }) }
                }
            }
        }
        for (a, b, h, y) in &t.beside {
            let n = (len(sub(*b, *a)) / 12.0).ceil().max(1.0) as i32;
            for k in 0..n {
                let at = |t: f32| [lerp(a[0], b[0], t), lerp(a[1], b[1], t)];
                let (a, b) = (at(k as f32 / n as f32), at((k + 1) as f32 / n as f32));
                if low(a, b, *y) { put(a, b, *h) }
            }
        }
        // 둥글린 모퉁이도 차도다
        let mut bend: std::collections::HashMap<(i32, i32), Vec<std::sync::Arc<Vec<V2>>>> = Default::default();
        for (_, p) in &t.corners {
            let Some(ring) = p.rings.first() else { continue };
            let (a, b) = crate::collide::bounds(ring);
            let ring = std::sync::Arc::new(ring.clone());
            let f = |v: f32| (v / 16.0).floor() as i32;
            for i in f(a[0] - 2.0)..=f(b[0] + 2.0) {
                for j in f(a[1] - 2.0)..=f(b[1] + 2.0) {
                    bend.entry((i, j)).or_default().push(ring.clone());
                }
            }
        }
        Self(lanes, bend)
    }
    /// 이 점이 어떤 차도 가장자리에서 얼마나 바깥인지(m). 차도 안이면 음수, 2 m 넘게 떨어지면 2.
    pub fn kerb(&self, p: V2) -> f32 {
        let cell = ((p[0] / 16.0).floor() as i32, (p[1] / 16.0).floor() as i32);
        let near = self.1.get(&cell).map_or(2.0, |v| {
            v.iter().fold(2.0f32, |m, q| {
                let d = (0..q.len()).map(|i| len(sub(closest(q[i], q[(i + 1) % q.len()], p).0, p))).fold(2.0, f32::min);
                m.min(if inside(q, p) { -d } else { d })
            })
        });
        self.0.get(&cell).map_or(near, |v| {
            v.iter().fold(near, |m, (a, b, h)| {
                let d = sub(*b, *a);
                let t = (dot(sub(p, *a), d) / dot(d, d).max(1e-4)).clamp(0.0, 1.0);
                m.min(len(sub(p, add(*a, mul(d, t)))) - h)
            })
        })
    }
    /// 벽 위의 점에서 바깥(out)으로 차도까지 빈 거리(m), 많아야 most
    pub fn room(&self, p: V2, out: V2, most: f32) -> f32 {
        let mut s = 0.0;
        while s < most && self.kerb(add(p, mul(out, s + 0.1))) > 0.0 { s += 0.1 }
        s.min(most)
    }
}

impl<'a> Ctx<'a> {
    pub fn new(w: &'a World, t: &'a TileData, roads: bool) -> Self {
        Self { w, t, o: t.origin(), busy: Default::default(), lanes: if roads { Lanes::new(w, t) } else { Lanes::default() }, zebras: if roads { crate::street::zebras(w, t) } else { vec![] } }
    }
    /// 이 점이 어떤 차도 가장자리에서 얼마나 바깥인지(m). 차도 안이면 음수, 2 m 넘게 떨어지면 2.
    pub fn kerb(&self, p: V2) -> f32 {
        self.lanes.kerb(p)
    }
    /// 차도 안에 걸린 자리를 바깥쪽(out)으로 옮긴다. 자리가 없으면 None.
    pub fn off_road(&self, p: V2, out: V2, gap: f32) -> Option<V2> {
        (0..16).map(|k| add(p, mul(out, k as f32 * 0.5))).find(|q| self.kerb(*q) >= gap && self.cover(*q) & 32 == 0).filter(|q| self.inside(*q) && self.cover(*q) & 128 == 0)
    }
    /// 높이 y의 노면 안쪽(가장자리에서 gap 넘게)인지
    pub fn on_deck(&self, p: V2, y: f32, gap: f32) -> bool {
        let hit = |a: V2, b: V2, ha: f32, hb: f32, v: f32| {
            let (q, t) = closest(a, b, p);
            (v - y).abs() < 2.0 && len(sub(q, p)) < lerp(ha, hb, t) - gap
        };
        self.t.edges.iter().filter(|e| e.k <= 7).any(|e| (1..e.pts.len()).any(|i| {
            let (a, b) = (e.pts[i - 1], e.pts[i]);
            let v = if a[1].is_nan() || b[1].is_nan() { self.y(p) } else { (a[1] + b[1]) * 0.5 };
            hit([a[0], a[2]], [b[0], b[2]], e.wide[i - 1] * 0.5, e.wide[i] * 0.5, v)
        })) || self.t.beside.iter().any(|q| hit(q.0, q.1, q.2, q.2, if q.3.is_nan() { self.y(p) } else { q.3 })) || self.on_fill(p, y, gap)
    }
    /// 뜬 교차로의 모퉁이를 메운 면 위인지
    fn on_fill(&self, p: V2, y: f32, gap: f32) -> bool {
        self.t.fills.iter().any(|f| f.at(p, -gap).is_some_and(|v| (v.0 - y).abs() < 2.0))
    }
    /// 바닥 y에 선 높이 h의 물건이 위로 지나는 길(고가, 철길, 육교)을 뚫고 올라오는지
    pub fn pokes(&self, p: V2, y: f32, h: f32) -> bool {
        let hit = |a: V2, b: V2, w: f32, v: f32| v > y + 1.6 && v < y + h + 1.6 && len(sub(closest(a, b, p).0, p)) < w + 0.5;
        self.t.edges.iter().filter(|e| e.k <= 9).any(|e| (1..e.pts.len()).any(|i| {
            let (a, b) = (e.pts[i - 1], e.pts[i]);
            !a[1].is_nan() && !b[1].is_nan() && hit([a[0], a[2]], [b[0], b[2]], e.wide[i - 1].max(e.wide[i]) * 0.5, a[1].max(b[1]))
        })) || self.t.beside.iter().any(|q| !q.3.is_nan() && hit(q.0, q.1, q.2, q.3))
    }
    /// 같은 높이의 다른 길 위인지
    fn decked(&self, p: V2, y: f32, own: &Edge) -> bool {
        let hit = |a: V2, b: V2, h: f32, v: f32| (v - y).abs() < 2.4 && len(sub(closest(a, b, p).0, p)) < h - 0.05;
        self.t.edges.iter().filter(|e| e.k <= 7 && !std::ptr::eq(*e, own)).any(|e| (1..e.pts.len()).any(|i| {
            let (a, b) = (e.pts[i - 1], e.pts[i]);
            let v = if a[1].is_nan() || b[1].is_nan() { self.y(p) } else { (a[1] + b[1]) * 0.5 };
            hit([a[0], a[2]], [b[0], b[2]], e.wide[i - 1].max(e.wide[i]) * 0.5, v)
        })) || self.t.beside.iter().any(|q| hit(q.0, q.1, q.2, if q.3.is_nan() { self.y(p) } else { q.3 })) || self.on_fill(p, y, 0.0)
    }
    pub fn y(&self, p: V2) -> f32 {
        self.w.height(self.o[0] + p[0], self.o[1] + p[1])
    }
    pub fn inside(&self, p: V2) -> bool {
        p[0] >= 0.0 && p[1] >= 0.0 && p[0] < TILE && p[1] < TILE
    }
    pub fn cover(&self, p: V2) -> u8 {
        if self.inside(p) { self.t.cover_at(p[0], p[1]) } else { 255 }
    }
    /// 건널목의 줄이 보도와 만나는 자리인지: 나무나 가로등이 사람 길을 막지 않게 비워 둔다
    pub fn on_zebra(&self, p: V2) -> bool {
        self.zebras.iter().any(|z| {
            let (v, d) = (sub(p, [z.x, z.z]), [z.ang.cos(), z.ang.sin()]);
            dot(v, d).abs() < 3.1 && dot(v, right(d)).abs() < z.par as f32 * 0.5 + 4.5
        })
    }
    pub fn free(&self, p: V2, r: f32) -> bool {
        let b = self.busy.borrow();
        let (i, j) = ((p[0] / 8.0).floor() as i32, (p[1] / 8.0).floor() as i32);
        (-1..=1).all(|a| (-1..=1).all(|c| b.get(&(i + a, j + c)).is_none_or(|v| v.iter().all(|(q, s)| len(sub(*q, p)) > r + s))))
    }
    pub fn take(&self, p: V2, r: f32) {
        self.busy.borrow_mut().entry(((p[0] / 8.0).floor() as i32, (p[1] / 8.0).floor() as i32)).or_default().push((p, r));
    }
    /// 가까이에 가게가 있는지.
    pub fn shops(&self, p: V2) -> bool {
        self.t.buildings.iter().any(|b| !b.shops.is_empty() && len(sub(b.pts[0], p)) < 32.0)
    }
}

/// detail: 거리 시설까지, 아니면 나무만 성글게.
pub fn build(w: &World, t: &TileData, detail: bool) -> PropMesh {
    let mut m = PropMesh::default();
    let c = Ctx::new(w, t, true);
    let mut rng = Rng::new((t.tx as i64 * 7919 + t.tz as i64 * 104_729) as u64);
    if detail {
        crate::street::fixed(&c, &mut m);
        crate::yard::build(&c, &mut m, &mut rng);
    }
    crate::yard::green(&c, &mut m, &mut rng, detail);
    if detail {
        crate::yard::rail(&c, &mut m);
    }
    streets(&c, &mut m, &mut rng, detail);
    greens(&c, &mut m, &mut rng, detail);
    woods(&c, &mut m, &mut rng, detail);
    crate::brook::green(w, t, &mut m, detail);
    for p in &t.points {
        let q = [p.x, p.z];
        if !c.inside(q) {
            continue;
        }
        match p.t {
            5 if c.cover(q) & (128 | 32) == 0 => tree(&c, &mut m, q, rng.range(6.0, 10.0), [0, 0, 1, 2, 0, 3][rng.below(6) as usize], &mut rng, detail),
            6 => pylon(&c, &mut m, q, p.ang),
            4 if detail => crate::street::bikes(&c, &mut m, p),
            7 if detail && c.cover(q) & 160 == 0 && c.free(q, 0.8) => {
                c.take(q, 0.9);
                m.put("bench_w", [q[0], c.y(q) + 0.12, q[1]], [p.ang.cos(), p.ang.sin()]);
            }
            _ => {}
        }
    }
    crate::parked::build(&c, &mut m, detail);
    if detail {
        crate::street::loose(&c, &mut m, &mut rng);
        // 어떤 까닭으로든 차도 안에 놓인 것은 치운다
        const KEEP_OUT: [&str; 28] = ["walksig", "post", "bollard", "bollard_g", "moto0", "moto1", "moto2", "moto3", "moto_plain", "bins", "cone", "cabinet", "cabinet_s", "bench_g", "bench_w", "planter", "planter_r", "kiosk", "stall", "hydrant", "cctv", "phone", "dock", "bike", "shade_o", "lamp_hi", "lamp_lo", "banner_arm"];
        let out: Vec<bool> = THINGS.iter().map(|t| KEEP_OUT.contains(&t.0)).collect();
        // 보행 신호등은 차도 끝에서 반 걸음 물러선다
        for i in m.inst.iter_mut().filter(|i| (i.id as usize).checked_sub(TREES as usize).is_some_and(|k| THINGS[k].0 == "walksig")) {
            let p = [i.at[0], i.at[2]];
            if c.kerb(p) < 0.55 && (i.at[1] - c.y(p)).abs() < 2.0 && let Some(q) = (1..=8).flat_map(|r| (0..12).map(move |a| (r as f32 * 0.25, a as f32 * std::f32::consts::TAU / 12.0))).map(|(r, a)| add(p, [a.cos() * r, a.sin() * r])).find(|q| c.kerb(*q) > 0.6 && c.cover(*q) & 128 == 0) {
                i.at = [q[0], i.at[1] + c.y(q) - c.y(p), q[1]];
            }
        }
        m.inst.retain(|i| {
            let p = [i.at[0], i.at[2]];
            let k = (i.id as usize).checked_sub(TREES as usize);
            let name = k.map_or("", |k| THINGS[k].0);
            if name == "walksig" && (i.at[1] - c.y(p)).abs() < 2.0 { return c.kerb(p) > 0.3 }
            if k.is_none() { return i.at[1] > c.y(p) + 2.0 || c.kerb(p) > -0.4 }
            if k.is_some_and(|k| !out[k]) { return true }
            // 다리 위: 같은 높이의 노면 안에 선 것을 치운다
            if name == "walksig" { return true }
            if (i.at[1] - c.y(p)).abs() > 0.8 && c.on_deck(p, i.at[1], 0.0) { return false }
            if (i.at[1] - c.y(p)).abs() > 2.0 { return true }
            c.kerb(p) > if name.starts_with("moto") { -0.35 } else if name.starts_with("lamp") { 0.28 } else { 0.0 }
        });
    }
    m
}

/// 나무를 심지 않는 트인 잔디: 광화문광장 육조마당, 서울광장, 열린송현녹지광장, 숭례문 앞 (가운데와 반지름)
const LAWNS: [[f32; 3]; 4] = [[4484.0, -3790.0, 46.0], [4613.0, -5465.0, 48.0], [4719.0, -4455.0, 62.0], [5037.0, -5696.0, 125.0]];
fn greens(c: &Ctx, m: &mut PropMesh, rng: &mut Rng, detail: bool) {
    // 8 m 격자마다 지표 종류에 맞는 확률로 심는다
    let n = 64;
    // 궁궐 뜰은 오래된 나무로 빽빽하다
    let walks = paths(c);
    let court = c.t.buildings.iter().filter(|b| b.kind == 9 && b.height > 3.7).count() > 12;
    for j in 0..n {
        for i in 0..n {
            let p = [(i as f32 + rng.f()) * 8.0, (j as f32 + rng.f()) * 8.0];
            let v = c.cover(p);
            let (a, h, r) = (rng.f(), rng.f(), rng.f());
            let q = add(c.o, p);
            // 광화문광장 한가운데는 동상과 북악산이 한눈에 보이게 비어 있다
            let axis = q[1] > -5480.0 && q[1] < -4955.0 && (q[0] - 4627.0 - (q[1] + 5048.0) * 0.010).abs() < 15.0;
            if v & (128 | 32) != 0 || axis || LAWNS.iter().any(|l| len(sub(q, [l[0], l[1]])) < l[2]) {
                continue;
            }
            let (prob, h0, h1, kind) = match v & 31 {
                1 if court => (0.36, 7.0, 13.0, if r < 0.42 { 3 } else if r < 0.5 { 1 } else { 0 }),
                1 => (0.18, 5.0, 10.0, if r < 0.25 { 3 } else if r < 0.5 { 1 } else { 0 }),
                7 => (0.32, 5.0, 10.5, if r < 0.4 { 3 } else { 0 }),
                17 => (0.03, 5.0, 8.0, 0),
                0 => (0.022, 4.0, 7.5, 0),
                _ => (0.0, 1.0, 1.0, 0),
            };
            if a < prob && !on_path(&walks, p, 1.6) && clear(c, p, 2.5) && c.w.runway_at(c.o[0] + p[0], c.o[1] + p[1]).is_none() && !near_runway(c, p) {
                tree(c, m, p, lerp(h0, h1, h), kind, rng, detail);
            }
        }
    }
}
/// 숲: 나무 갓이 서로 맞닿게 6 m마다 한 그루. 수종은 무리 지어 바뀐다.
fn woods(c: &Ctx, m: &mut PropMesh, rng: &mut Rng, detail: bool) {
    let n = 86;
    let walks = paths(c);
    let s = crate::data::TILE / n as f32;
    for j in 0..n {
        for i in 0..n {
            let p = [(i as f32 + rng.range(0.1, 0.9)) * s, (j as f32 + rng.range(0.1, 0.9)) * s];
            let (a, h, r) = (rng.f(), rng.f(), rng.f());
            let v = c.cover(p);
            if v & 31 != 2 || v & (128 | 32) != 0 || a > 0.94 || on_path(&walks, p, 0.9) || !clear(c, p, 2.0) || c.w.runway_at(c.o[0] + p[0], c.o[1] + p[1]).is_some() || near_runway(c, p) {
                continue;
            }
            // 소나무가 많은 자락과 참나무가 많은 자락
            let q = add(c.o, p);
            let pine = 0.36 + 0.34 * ((q[0] / 61.0).sin() * (q[1] / 47.0 + 1.3).sin() + 0.5 * (q[0] / 23.0 + q[1] / 31.0).sin());
            let kind = if r < pine { 3 } else if r > 0.93 { 1 } else { 0 };
            tree(c, m, p, lerp(7.5, 14.0, h * h * 0.5 + h * 0.5), kind, rng, detail);
        }
    }
}
/// 사람 길(산책로, 데크, 육교)의 토막들: 나무가 길 한가운데를 뚫고 서지 않게 비운다
fn paths(c: &Ctx) -> Vec<(V2, V2, f32)> {
    c.t.edges.iter().filter(|e| e.k == 9).flat_map(|e| (1..e.pts.len()).map(move |i| ([e.pts[i - 1][0], e.pts[i - 1][2]], [e.pts[i][0], e.pts[i][2]], e.wide[i - 1].max(e.wide[i]) * 0.5))).collect()
}
fn on_path(v: &[(V2, V2, f32)], p: V2, gap: f32) -> bool {
    v.iter().any(|(a, b, h)| len(sub(closest(*a, *b, p).0, p)) < h + gap)
}
fn near_runway(c: &Ctx, p: V2) -> bool {
    let q = add(c.o, p);
    c.w.meta.runways.iter().any(|r| {
        let d = norm(sub(r.b, r.a));
        let (k, _) = closest(sub(r.a, mul(d, 220.0)), add(r.b, mul(d, 220.0)), q);
        len(sub(k, q)) < if r.w < 40.0 { 38.0 } else { 160.0 }
    })
}
fn clear(c: &Ctx, p: V2, r: f32) -> bool {
    [[r, 0.0], [-r, 0.0], [0.0, r], [0.0, -r]].iter().all(|d| {
        let q = add(p, *d);
        !c.inside(q) || c.cover(q) & (128 | 32) == 0
    })
}

/// kind 0 느티나무 1 벚나무 2 은행나무 3 소나무
pub fn tree(c: &Ctx, m: &mut PropMesh, p: V2, h: f32, kind: u8, rng: &mut Rng, detail: bool) {
    if c.w.brook.as_ref().is_some_and(|b| b.inside(c.o[0] + p[0], c.o[1] + p[1]) || b.mouth(c.o[0] + p[0], c.o[1] + p[1])) {
        return;
    }
    // 물가에 바짝 붙은 나무는 물 위에 선 것처럼 보인다
    if [[1.7, 0.0], [-1.7, 0.0], [0.0, 1.7], [0.0, -1.7]].iter().any(|d| c.cover(add(p, *d)) & 191 == 4) {
        return;
    }
    let wood = c.cover(p) & 31 == 2;
    if !wood {
        if !c.free(p, 0.9) || detail && c.kerb(p) < 0.3 {
            return;
        }
        c.take(p, 0.7);
    }
    let y = c.y(p);
    // 고가 밑에서는 노면을 뚫고 자라지 않는다
    if c.pokes(p, y, h) {
        return;
    }
    let scale = h / crate::trees::HEIGHT;
    let v = rng.below(crate::trees::VARIANTS as u32) as usize;
    let (yaw, seed) = (rng.f() * std::f32::consts::TAU, rng.f());
    let (sn, cs) = yaw.sin_cos();
    let id = kind as usize * crate::trees::VARIANTS + v;
    if detail && !wood {
        m.inst.push(Inst { id: id as u16, at: [p[0], y, p[1]], dir: [cs, sn], scale, tag: 1 + (seed * 254.0) as u32 });
    } else if detail {
        m.wild.push(Inst { id: id as u16, at: [p[0], y, p[1]], dir: [cs, sn], scale, tag: 257 + (seed * 254.0) as u32 });
        WILD.with(|w| {
            let (t, b) = (&w[id], m.leaf.pos.len() as u32);
            for i in 0..t.pos.len() {
                let (q, n, mut k) = (t.pos[i], t.nor[i], t.col[i]);
                // 숲 속 나무는 가로등 빛을 받지 않는다
                (k[0], k[3]) = (k[0] + 0.075, seed);
                m.leaf.v([p[0] + (q[0] * cs - q[2] * sn) * scale, y + q[1] * scale, p[1] + (q[0] * sn + q[2] * cs) * scale], [n[0] * cs - n[2] * sn, n[1], n[0] * sn + n[2] * cs], t.uv[i], k);
            }
            m.leaf.idx.extend(t.idx.iter().map(|i| i + b));
        });
    } else {
        let (u, r) = match kind { 3 => (0.5, 0.30), 2 => (0.25, 0.38), _ => (0.75, 0.42) };
        for k in 0..2 {
            let a = yaw + k as f32 * 1.57;
            let d = [a.cos(), a.sin()];
            let w = h * r * 1.15;
            let b = m.leaf.pos.len() as u32;
            for (s, yy, uu, vv, up) in [(-1.0, y - 0.1, u, 1.0, 0.1), (1.0, y - 0.1, u + 0.25, 1.0, 0.1), (1.0, y + h, u + 0.25, 0.5, 1.0), (-1.0, y + h, u, 0.5, 1.0)] {
                let nr = norm3([d[0] * s * 0.6, 0.35 + up * 0.8, d[1] * s * 0.6]);
                m.leaf.v([p[0] + d[0] * w * s, yy, p[1] + d[1] * w * s], nr, [uu, vv], [(kind as f32 + if wood { 0.82 } else { 0.35 }) / 4.0, 1.0, up, seed]);
            }
            m.leaf.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        }
    }
}

/// 따로 세운 나무들을 멀리서 볼 때: 그림 석 장짜리 간이 나무를 한 메시로 모은다.
pub fn cards(list: &[Inst]) -> MeshBuf {
    let mut m = MeshBuf::default();
    WILD.with(|w| {
        for i in list.iter().filter(|i| i.id < TREES) {
            let (t, b) = (&w[i.id as usize], m.pos.len() as u32);
            let ([cs, sn], s, seed) = (i.dir, i.scale, ((i.tag & 255) as f32 - 1.0) / 254.0);
            for k in 0..t.pos.len() {
                let (q, n, c) = (t.pos[k], t.nor[k], t.col[k]);
                m.v([i.at[0] + (q[0] * cs - q[2] * sn) * s, i.at[1] + q[1] * s, i.at[2] + (q[0] * sn + q[2] * cs) * s], [n[0] * cs - n[2] * sn, n[1], n[0] * sn + n[2] * cs], t.uv[k], [c[0], c[1], c[2], seed]);
            }
            m.idx.extend(t.idx.iter().map(|i| i + b));
        }
    });
    m
}

fn streets(c: &Ctx, m: &mut PropMesh, rng: &mut Rng, detail: bool) {
    let mut lit: Vec<V2> = vec![];
    for e in c.t.edges.iter().filter(|e| !e.low()) {
        if e.k > 7 || e.k == 0 {
            continue;
        }
        let rb = ribbon(c.w, c.o, e, 6.0);
        if rb.len() < 2 {
            continue;
        }
        let total = rb[rb.len() - 1].s;
        let at = |s: f32| -> (V2, V2, f32, bool, u8) {
            let i = rb.partition_point(|r| r.s < s).clamp(1, rb.len() - 1);
            let (a, b) = (rb[i - 1], rb[i]);
            let t = ((s - a.s) / (b.s - a.s).max(1e-3)).clamp(0.0, 1.0);
            (add(a.p, mul(sub(b.p, a.p), t)), norm(sub(b.p, a.p)), lerp(a.y, b.y, t), a.on_ground && b.on_ground, (a.vf | b.vf) & !2 | (crate::roads::bored(&a, &b) as u8) << 1)
        };
        let half = e.width * 0.5;
        let kind = crate::trees::street_kind(c.w.name(e.name));
        let major = (1..=5).contains(&e.k) && half > 2.6;
        if major {
            let step = 7.6;
            let mut s = e.trim[0] + 6.0;
            while s < total - e.trim[1] - 5.0 {
                let (p, d, _, ground, _) = at(s);
                let half = half_at(&rb, s);
                if ground && e.k > 1 {
                    for side in [-1.0f32, 1.0] {
                        if side < 0.0 && e.oneway() {
                            continue;
                        }
                        // 지표 칸이 2 m라서 심는 자리보다 조금 안쪽을 보고 보도인지 가린다
                        let at = |o: f32| add(p, mul(right(d), side * (half + o)));
                        let walk = |q: V2| c.inside(q) && c.cover(q) & 160 == 0 && matches!(c.cover(q) & 31, 6 | 9 | 12);
                        // 넓은 보도와 광장 가에는 안쪽에 한 줄 더 선다
                        let back = at(7.0 + 1.6 * rng.f());
                        if e.k <= 3 && !c.on_zebra(back) && walk(back) && walk(at(9.6)) && walk(at(5.4)) && rng.chance(0.55) {
                            tree(c, m, back, rng.range(7.0, 10.5), 0, rng, detail);
                        }
                        let q = at(1.55);
                        if c.inside(q) && c.cover(q) & 128 == 0 && walk(at(2.3)) && !c.on_zebra(q) {
                            tree(c, m, q, match (kind, e.k <= 3) { (2, true) => rng.range(10.5, 14.5), (2, _) => rng.range(8.5, 12.0), (_, true) => rng.range(9.0, 12.5), _ => rng.range(7.0, 10.0) }, kind, rng, detail);
                        }
                    }
                }
                s += step;
            }
        }
        if !detail {
            continue;
        }
        // 집과 가게가 늘어선 좁은 길에는 가로등 대신 등을 단 전봇대와 전선이 이어진다
        let wired = major && total > 24.0 && strung(c, e);
        if wired {
            poles(c, m, e, &at, &rb, total, rng);
        }
        if major {
            let step = 32.0;
            let mut s = step * 0.35;
            let mut alt = 1.0f32;
            while s < total && !wired {
                let (p, d, y, ground, vf) = at(s);
                let half = half_at(&rb, s);
                let side = if e.oneway() { 1.0 } else { alt };
                let mut q = add(p, mul(right(d), side * (half + if ground { 0.7 } else { 0.26 })));
                // 곁길이나 넓어진 차로 안에는 세우지 않는다
                if ground {
                    match c.off_road(q, mul(right(d), side), 0.6) {
                        Some(k) => q = k,
                        None => {
                            alt = -alt;
                            s += step * 0.5;
                            continue;
                        }
                    }
                }
                // 다리 위에서 갈라지고 만나는 길의 차로 안에도 세우지 않는다
                if !ground && c.decked(q, y, e) {
                    s += step * 0.5;
                    continue;
                }
                let v = c.cover(q);
                if ground && c.on_zebra(q) {
                    s += 4.0;
                    continue;
                }
                // 만나는 두 길의 가로등이 한 모퉁이에 나란히 서지 않게 한다
                if lit.iter().any(|l| len(sub(*l, q)) < 8.0) {
                    alt = -alt;
                    s += step * 0.5;
                    continue;
                }
                if c.inside(q) && vf & 2 == 0 && !c.pokes(q, if ground { c.y(q) } else { y }, if e.k <= 3 { 9.7 } else { 7.2 }) && (!ground || (v & (128 | 32) == 0) || half > 5.0 && v & 128 == 0) {
                    c.take(q, 0.8);
                    lit.push(q);
                    // 다리에서는 상판 옆으로 내민 콘크리트 받침대 위에 세운다
                    if !ground {
                        m.block2([q[0], y - 0.45, q[1]], d, 0.30, 0.24, 1.37, [0.40, 0.395, 0.375, 0.0], [0.43, 0.425, 0.405, 0.0], true);
                    }
                    lamp(m, [q[0], if ground { c.y(q) + 0.05 } else { y + 0.92 }, q[1]], mul(right(d), -side), if e.k <= 3 { 9.5 } else { 7.0 });
                    let street = crate::signs::hash(c.w.name(e.name));
                    if ground && (2..=3).contains(&e.k) && e.name != 0 && (street >> 9) % 10 < 7 && c.t.buildings.iter().any(|b| !b.shops.is_empty() && len(sub(b.pts[0], q)) < 60.0) {
                        banner(c, m, [q[0], c.y(q) + 0.05, q[1]], d, street >> 3);
                    }
                }
                alt = -alt;
                s += step;
            }
            for end in [0usize, 1] {
                if e.signal(end) && (!e.oneway() || end == 1) && total > 14.0 {
                    signal_post(c, m, e, end, &at, total, half_at(&rb, if end == 0 { e.trim[0] } else { total - e.trim[1] }));
                }
            }
        } else if (e.k == 6 || e.k == 7 && half < 3.6 && strung(c, e)) && total > 24.0 && !e.bridge() && !e.tunnel() {
            poles(c, m, e, &at, &rb, total, rng);
        }
    }
}

/// 멀리서 점으로만 보일 가로등 자리. 등급이 높을수록 성글게 고른다.
pub fn lamp_points(w: &World, t: &TileData, lod: u8) -> Vec<V3> {
    let step = if lod < 2 { 32.0 } else { 64.0 };
    let top = if lod < 2 { 5 } else { 4 };
    along(w, t, step, step * 0.35, |e| (1..=top).contains(&e.k) && e.width > 5.2, |e, i, h| {
        let side = if e.oneway() || i % 2 == 0 { 1.0 } else { -1.0 };
        (side * (h - 1.3), if e.k <= 3 { 9.7 } else { 7.2 })
    })
}
/// 유도로 양옆의 푸른 등.
pub fn taxi_points(w: &World, t: &TileData, step: f32) -> Vec<V3> {
    let mut v = along(w, t, step, 0.0, |e| e.k == 10, |_, _, h| (h + 0.6, 0.35));
    v.extend(along(w, t, step, 0.0, |e| e.k == 10, |_, _, h| (-h - 0.6, 0.35)));
    // 활주로나 다른 유도로 위에는 두지 않는다
    v.retain(|p| w.runway_at(t.origin()[0] + p[0], t.origin()[1] + p[2]).is_none() && [(0.0, 3.0), (3.0, 0.0), (0.0, -3.0), (-3.0, 0.0)].iter().filter(|q| t.cover_at((p[0] + q.0).clamp(0.0, 511.9), (p[2] + q.1).clamp(0.0, 511.9)) & 32 != 0).count() < 3);
    v
}
fn along(w: &World, t: &TileData, step: f32, first: f32, pick: impl Fn(&Edge) -> bool, side: impl Fn(&Edge, usize, f32) -> (f32, f32)) -> Vec<V3> {
    let c = Ctx::new(w, t, false);
    let mut out = vec![];
    for e in t.edges.iter().filter(|e| pick(e)) {
        let rb = ribbon(w, c.o, e, 12.0);
        let (mut s, mut i, mut k) = (first, 1, 0);
        while i < rb.len() {
            let (a, b) = (rb[i - 1], rb[i]);
            if s > b.s {
                i += 1;
                continue;
            }
            let u = ((s - a.s) / (b.s - a.s).max(1e-3)).clamp(0.0, 1.0);
            let (off, up) = side(e, k, lerp(a.half, b.half, u));
            let q = add(add(a.p, mul(sub(b.p, a.p), u)), mul(right(norm(sub(b.p, a.p))), off));
            if c.inside(q) && !crate::roads::bored(&a, &b) {
                out.push([q[0], lerp(a.y, b.y, u) + up, q[1]]);
            }
            s += step;
            k += 1;
        }
    }
    out
}
fn lamp(m: &mut PropMesh, p: V3, inward: V2, h: f32) {
    let (id, y, reach) = if h > 8.0 { ("lamp_hi", 9.5, 2.44) } else { ("lamp_lo", 6.6, 1.54) };
    m.put(id, p, [-inward[1], inward[0]]);
    m.lamps.push([p[0] + inward[0] * reach, p[1] + y, p[2] + inward[1] * reach]);
}

/// 큰길 가로등에 단 천 배너 한 쌍. 길마다 빛깔과 글귀가 같다. 앞뒤로 보인다.
fn banner(c: &Ctx, m: &mut PropMesh, p: V3, d: V2, street: u32) {
    const SETS: [([u8; 3], [u8; 3], u8, &str); 8] = [
        ([214, 30, 86], [250, 196, 40], 1, "책읽는서울"), ([20, 128, 190], [240, 240, 236], 1, "걷기좋은길"), ([238, 118, 24], [30, 96, 60], 1, "꽃피는거리"), ([26, 140, 92], [244, 214, 60], 1, "숨쉬는도시"),
        ([112, 48, 160], [240, 110, 150], 1, "빛나는서울"), ([236, 190, 30], [28, 60, 130], 0, "함께걷는길"), ([24, 60, 150], [226, 60, 48], 1, "문화의거리"), ([206, 34, 40], [246, 244, 236], 1, "축제의계절"),
    ];
    let (a, b, ink, text) = SETS[(street as usize) % SETS.len()];
    m.put("banner_arm", p, right(d));
    for s in [-1.0f32, 1.0] {
        let (top, low) = if s > 0.0 { (a, b) } else { (b, a) };
        for f in [-1.0f32, 1.0] {
            let out = mul(d, f);
            let q = add([p[0], p[2]], add(mul(right(d), 0.43 * s), mul(out, 0.018)));
            let face = |y: f32| crate::signs::Face { at: [q[0], p[1] + y, q[1]], right: mul(right(d), -f), out };
            let k = |bg: [u8; 3], ink: u8| crate::signs::Ink { bg, ink, font: 0, glow: crate::signs::DARK, seed: 0.3 };
            crate::signs::plate(&mut m.signs, &c.w.glyphs, face(4.26), 0.66, 1.40, 0.0, 0.2, "", k(top, ink));
            crate::signs::plate(&mut m.signs, &c.w.glyphs, face(3.31), 0.66, 0.50, 0.0, 0.17, "서울", k(low, if low[1] > 180 { 0 } else { 1 }));
            let ink = if top[1] > 180 { 0 } else { ink };
            for (i, ch) in text.chars().enumerate() {
                crate::signs::letters(&mut m.letters, &c.w.glyphs, face(4.78 - i as f32 * 0.26), 0.24, &ch.to_string(), k(top, ink), 0.006, 1);
            }
        }
    }
}

type At<'a> = dyn Fn(f32) -> (V2, V2, f32, bool, u8) + 'a;

fn signal_post(c: &Ctx, m: &mut PropMesh, e: &Edge, end: usize, at: &At, total: f32, half: f32) {
    // 정지선 옆에 기둥을 세우고 차로 위로 팔을 뻗는다 (진행 방향 오른쪽)
    let s = if end == 1 { total - e.trim[1] + 0.5 } else { e.trim[0] - 0.5 };
    let (p, d, y, ground, vf) = at(s.clamp(0.5, total - 0.5));
    if vf & 2 != 0 {
        return;
    }
    let d = if end == 1 { d } else { mul(d, -1.0) };
    let mut q = add(p, mul(right(d), half + 0.6));
    if ground {
        // 둥글린 모퉁이나 곁길 안에는 세우지 않는다: 조금 뒤로 물러서서도 찾아본다
        let Some(k) = [0.9f32, 0.4].into_iter().find_map(|g| [0.0f32, 3.0, 6.0].into_iter().find_map(|b| c.off_road(sub(q, mul(d, b)), right(d), g))) else { return };
        q = k;
    } else {
        // 땅에서 뜬 교차로: 넓어진 모퉁이와 곁길의 노면 밖으로 물러선다
        // (다리로 적혔어도 땅에 붙어 있으면 난간이 없으니 차도 밖에 세운다)
        let gap = -0.35;
        let Some(k) = [0.0f32, 2.0, 4.0, 6.0].into_iter().find_map(|b| (0..14).map(|o| add(sub(q, mul(d, b)), mul(right(d), o as f32 * 0.5))).find(|v| !c.on_deck(*v, y, gap) && ((c.y(*v) - y).abs() > 1.2 || c.kerb(*v) > 0.35))) else { return };
        q = k;
    }
    if !c.inside(q) || c.cover(q) & 128 != 0 {
        return;
    }
    let y = if ground { c.y(q) } else { y };
    if c.pokes(q, y, 6.4) { return }
    crate::street::signal_post(c, m, e, end, q, d, y);
}
pub fn disc(m: &mut MeshBuf, c: V3, r: V2, rad: f32, col: [f32; 4]) {
    // r=보는 사람의 오른쪽
    let n = [-r[1], 0.0, r[0]];
    let b = m.v(c, n, [0.0; 2], col);
    for i in 0..=10 {
        let (s, k) = (i as f32 / 10.0 * std::f32::consts::TAU).sin_cos();
        m.v([c[0] + r[0] * k * rad, c[1] + s * rad, c[2] + r[1] * k * rad], n, [k, s], col);
    }
    for i in 0..10 {
        m.idx.extend([b, b + 1 + i, b + 2 + i]);
    }
}

/// 골목 전봇대와 늘어진 전선.
fn poles(c: &Ctx, m: &mut PropMesh, e: &Edge, at: &At, rb: &[Rib], total: f32, rng: &mut Rng) {
    let side = if e.a % 2 == 0 { 1.0 } else { -1.0 };
    let n = (total / 34.0).floor().max(1.0) as i32;
    let mut prev: Option<(V3, V2)> = None;
    let home = side;
    for i in 0..=n {
        let s0 = (total / n as f32 * i as f32).clamp(4.0, total - 4.0);
        // 문 앞이나 건물에 막히면 앞뒤로 조금씩, 그래도 안 되면 맞은편에서 자리를 찾는다
        let spot = |s: f32, side: f32| -> Option<(V2, V2, V2)> {
            let (p, d, _, ground, _) = at(s);
            if !ground || near_major(c, p, if e.k >= 6 { 4 } else { 3 }) {
                return None;
            }
            let r = right(d);
            let half = half_at(rb, s);
            // 차 한 대 폭의 골목에서는 꺾이는 안쪽과 길 끝에 세우지 않는다: 차가 돌며 긁는 자리다
            if half < 2.6 {
                let turn = dot(at((s + 6.0).min(total)).1, right(at((s - 6.0).max(0.0)).1));
                if !(6.5..=total - 6.5).contains(&s) || turn * side > 0.10 || turn.abs() > 0.45 {
                    return None;
                }
            }
            // 좁은 골목에서는 차가 지나게 담장에 바짝 붙인다
            let mut q = add(p, mul(r, side * (half - if e.k < 6 { -0.45 } else if e.k == 7 { -0.10 } else if half < 2.0 { 0.05 } else { 0.25 })));
            if half < 2.4 && c.cover(q) & 128 != 0 || c.pokes(q, c.y(p), 11.0) || !c.free(q, 0.5) || e.k < 6 && c.on_zebra(q) {
                return None;
            }
            if !c.inside(q) || c.cover(q) & 128 != 0 {
                q = add(p, mul(r, side * (half - 0.9)));
                if e.k < 6 || !c.inside(q) || c.cover(q) & 128 != 0 {
                    return None;
                }
            }
            // 네거리 한가운데나 다른 골목 안에는 서지 않는다
            (if e.k < 6 { c.kerb(q) >= 0.35 && c.cover(q) & 32 == 0 } else { c.kerb(q) >= if e.k == 7 { 0.0 } else { -0.30 } }).then_some((q, r, d))
        };
        let found = [home, -home].into_iter().find_map(|k| [0.0f32, 3.0, -3.0, 6.0, -6.0, 9.0, -9.0].into_iter().filter(|o| (4.0..=total - 4.0).contains(&(s0 + o))).find_map(|o| spot(s0 + o, k).map(|v| (v, k))));
        let Some(((q, r, d), side)) = found else {
            prev = None;
            continue;
        };
        let y = c.y(q);
        let top = [q[0], y + 10.5, q[1]];
        m.put(if rng.chance(0.4) { "pole_t" } else { "pole" }, [q[0], y, q[1]], r);
        c.take(q, 0.7);
        if i % 2 == 0 {
            let inw = mul(r, -side);
            let h = [q[0] + inw[0] * 0.9, y + 5.6, q[1] + inw[1] * 0.9];
            m.tube([q[0], y + 5.4, q[1]], h, 0.03, 0.03, 4, GREY, false);
            m.block([h[0], h[1], h[2]], inw, 0.2, 0.1, 0.08, GREY);
            let k = right(inw);
            let g = |a: f32, b: f32| [h[0] + inw[0] * a + k[0] * b, h[1] - 0.01, h[2] + inw[1] * a + k[1] * b];
            m.glow.quad([g(-0.18, -0.08), g(0.18, -0.08), g(0.18, 0.08), g(-0.18, 0.08)], [[0.0; 2]; 4], [0.0, 0.0, 0.0, 1.0]);
            m.lamps.push([h[0], h[1] - 0.1, h[2]]);
        }
        if let Some((pt, pr)) = prev {
            for (off, h, sag, k) in [(-0.87, -0.18, 0.55, 0.008), (0.0, -0.18, 0.6, 0.008), (0.87, -0.18, 0.55, 0.008), (-0.70, -0.93, 0.7, 0.009), (0.70, -0.93, 0.75, 0.009), (0.12, -3.6, 0.8, 0.022), (0.16, -3.9, 0.95, 0.030), (-0.14, -4.15, 1.1, 0.016), (0.18, -4.3, 0.85, 0.012)] {
                let a = [pt[0] + pr[0] * off, pt[1] + h, pt[2] + pr[1] * off];
                let b = [top[0] + r[0] * off, top[1] + h, top[2] + r[1] * off];
                wire(&mut m.wire, a, b, sag, k);
            }
        }
        // 집으로 들어가는 인입선
        for _ in 0..rng.below(3) {
            let at = add(q, add(mul(r, side * rng.range(3.0, 6.0)), mul(d, rng.range(-7.0, 7.0))));
            if let Some(b) = c.t.buildings.iter().find(|b| b.kind < 4 && inside(&b.pts, at)) {
                let h = (b.base + b.lift + b.height * 0.8).min(y + 8.0);
                wire(&mut m.wire, [q[0], y + 9.2 - rng.f(), q[1]], [at[0], h, at[1]], 0.5, 0.010);
            }
        }
        prev = Some((top, r));
    }
}
/// 늘어진 전선. 멀어도 끊겨 보이지 않게 셰이더가 화소 폭만큼 넓히고 그만큼 옅게 한다 (wire.wesl).
fn wire(m: &mut MeshBuf, a: V3, b: V3, sag: f32, r: f32) {
    let k = 8;
    let at = |t: f32| [lerp(a[0], b[0], t), lerp(a[1], b[1], t) - sag * 4.0 * t * (1.0 - t), lerp(a[2], b[2], t)];
    let base = m.pos.len() as u32;
    for i in 0..=k {
        let t = i as f32 / k as f32;
        let d = norm3(sub3(at(t + 0.01), at(t - 0.01)));
        for s in [-1.0f32, 1.0] {
            m.v(at(t), d, [r, s], [0.02, 0.02, 0.022, 1.0]);
        }
    }
    for i in 0..k as u32 {
        let q = base + i * 2;
        m.idx.extend([q, q + 1, q + 3, q, q + 3, q + 2]);
    }
}

fn pylon(c: &Ctx, m: &mut PropMesh, p: V2, ang: f32) {
    let y = c.y(p);
    let d = [ang.cos(), ang.sin()];
    let r = right(d);
    let h = 42.0;
    let q = |a: f32, b: f32, y1: f32| [p[0] + d[0] * a + r[0] * b, y + y1, p[1] + d[1] * a + r[1] * b];
    for (a, b) in [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)] {
        m.tube(q(a * 3.2, b * 3.2, -1.0), q(a * 0.7, b * 0.7, h * 0.72), 0.14, 0.1, 4, GREY, false);
        m.tube(q(a * 0.7, b * 0.7, h * 0.72), q(0.0, 0.0, h), 0.1, 0.06, 4, GREY, false);
        for k in 0..5 {
            let (t0, t1) = (k as f32 / 5.0, (k + 1) as f32 / 5.0);
            let w = |t: f32| lerp(3.2, 0.7, t);
            let (a2, b2) = (-b, a);
            m.tube(q(a * w(t0), b * w(t0), t0 * h * 0.72), q(a2 * w(t1), b2 * w(t1), t1 * h * 0.72), 0.05, 0.05, 3, GREY, false);
        }
    }
    for k in 0..3 {
        let hh = h * (0.7 + 0.1 * k as f32);
        m.tube(q(0.0, -5.5 + k as f32, hh), q(0.0, 5.5 - k as f32, hh), 0.12, 0.12, 4, GREY, false);
    }
}

/// 큰길과 그 보도 위인지.
/// 전선이 걸린 길인지: 차로가 좁고, 둘레에 아파트나 사옥보다 낮은 상가와 집이 훨씬 많다
fn strung(c: &Ctx, e: &Edge) -> bool {
    if !(4..=7).contains(&e.k) || e.width > 10.5 || e.bridge() || e.tunnel() {
        return false;
    }
    let p = e.pts[e.pts.len() / 2];
    let (mut low, mut tall) = (0, 0);
    for b in c.t.buildings.iter().filter(|b| len(sub(b.pts[0], [p[0], p[2]])) < 50.0) {
        match b.kind {
            0..=2 => low += 1,
            3..=5 | 10 => tall += 1,
            _ => {}
        }
    }
    low >= 5 && low >= tall * 3
}
fn near_major(c: &Ctx, p: V2, top: u8) -> bool {
    c.t.edges.iter().any(|e| (1..=top).contains(&e.k) && !e.tunnel() && e.pts.windows(2).any(|s| len(sub(closest([s[0][0], s[0][2]], [s[1][0], s[1][2]], p).0, p)) < e.width * 0.5 + 6.0))
}
