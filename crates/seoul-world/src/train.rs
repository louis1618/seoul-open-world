//! 전동차: 스테인리스 겉, 안의 긴 의자와 손잡이, 화면, 문짝. 칸 하나의 가운데가 원점이고 앞이 -z, 레일 윗면이 y=0.
use crate::{depot::*, mesh::*, metro::PLAT, util::*};

/// 차체 반너비, 바닥, 안벽, 안 천장
pub const WIDTH: f32 = 1.56;
pub const FLOOR: f32 = PLAT + 0.02;
pub const INNER: f32 = 1.42;
pub const CEILING: f32 = FLOOR + 2.14;
/// 문의 반너비와 높이
pub const DOOR: f32 = 0.66;
pub const DOOR_H: f32 = 1.88;
/// 칸 사이 통로의 반너비
pub const GANGWAY: f32 = 0.62;
/// 의자 앞끝까지의 거리 (가운데에서)
pub const SEAT_X: f32 = 0.95;

pub struct Car {
    pub body: MeshBuf,
    pub glass: MeshBuf,
    /// 오른쪽(+x) 문 가운데 앞으로 열리는 짝과 뒤로 열리는 짝: 단단한 것과 유리. 왼쪽 문은 돌려서 쓴다
    pub leaf: [[MeshBuf; 2]; 2],
}
struct W {
    p: Pen,
}
impl W {
    fn new() -> W {
        let mut p = Pen::new([0.0; 2], [0.0, -1.0]);
        p.top = CEILING;
        W { p }
    }
    /// x-y 단면의 선을 z0~z1로 늘인다. face는 보이는 쪽
    fn run(&mut self, line: &[V2], z0: f32, z1: f32, face: impl Fn(V2) -> V3, col: [f32; 4]) {
        let mut u = 0.0;
        for w in line.windows(2) {
            let l = len(sub(w[1], w[0]));
            let m = mul(add(w[0], w[1]), 0.5);
            let q = [[w[0][0], w[0][1], z0], [w[0][0], w[0][1], z1], [w[1][0], w[1][1], z1], [w[1][0], w[1][1], z0]];
            self.p.quad(q, [[z0, u], [z1, u], [z1, u + l], [z0, u + l]], face(m), col);
            u += l;
        }
    }
    /// 평평한 판 (x 고정): z0~z1, y0~y1
    fn side(&mut self, x: f32, z0: f32, z1: f32, y0: f32, y1: f32, out: f32, col: [f32; 4]) {
        if z1 - z0 < 1e-3 || y1 - y0 < 1e-3 {
            return;
        }
        self.p.quad([[x, y0, z0], [x, y0, z1], [x, y1, z1], [x, y1, z0]], [[z0, y0], [z1, y0], [z1, y1], [z0, y1]], [out, 0.0, 0.0], col);
    }
    /// z를 보는 판
    fn end(&mut self, z: f32, x0: f32, x1: f32, y0: f32, y1: f32, out: f32, col: [f32; 4]) {
        if (x1 - x0).abs() < 1e-3 || y1 - y0 < 1e-3 {
            return;
        }
        self.p.quad([[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]], [[x0, y0], [x1, y0], [x1, y1], [x0, y1]], [0.0, 0.0, out], col);
    }
    fn flat(&mut self, x0: f32, x1: f32, z0: f32, z1: f32, y: f32, up: f32, col: [f32; 4]) {
        self.p.quad([[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]], [[z0, x0], [z0, x1], [z1, x1], [z1, x0]], [0.0, up, 0.0], col);
    }
    fn cube(&mut self, c: V3, h: V3, col: [f32; 4]) {
        self.p.cube([c[0], c[2]], [1.0, 0.0], c[1] - h[1], h[0], h[2], h[1] * 2.0, col);
    }
    fn tube(&mut self, a: V3, b: V3, r: f32, col: [f32; 4]) {
        self.p.tube(a, b, r, if r > 0.03 { 12 } else { 8 }, col);
    }
    /// 여러 점을 잇는 휜 관
    fn bend(&mut self, q: &[V3], r: f32, n: u32, col: [f32; 4]) {
        // 꺾이는 데가 벌어지지 않게 토막을 조금씩 겹친다
        for (i, w) in q.windows(2).enumerate() {
            let d = mul3(norm3(sub3(w[1], w[0])), r * 0.42);
            let (a, b) = (if i > 0 { sub3(w[0], d) } else { w[0] }, if i + 2 < q.len() { sub3(w[1], mul3(d, -1.0)) } else { w[1] });
            self.p.tube(a, b, r, n, col);
        }
    }
}
/// 지하철 손잡이 하나: 띠와 세모난 고리
fn strap(w: &mut W, x: f32, y: f32, z: f32) {
    let (band, ring) = (c(RUBBER, 205, 206, 204), c(PAINT, 236, 236, 232));
    w.cube([x, y - 0.012, z], [0.026, 0.028, 0.017], c(PAINT, 90, 92, 96));
    w.cube([x, y - 0.13, z], [0.004, 0.10, 0.012], band);
    let t = y - 0.23;
    let q = [[x, t, z], [x, t - 0.035, z - 0.030], [x, t - 0.115, z - 0.062], [x, t - 0.128, z - 0.045], [x, t - 0.128, z + 0.045], [x, t - 0.115, z + 0.062], [x, t - 0.035, z + 0.030], [x, t, z]];
    w.bend(&q, 0.0095, 6, ring);
}
/// 의자 한 줄: 사람 하나마다 오목한 판. s=+1이면 오른쪽 벽
fn seats(w: &mut W, s: f32, z0: f32, z1: f32, cloth: [u8; 3], back: [u8; 3]) {
    let n = ((z1 - z0) / 0.445).round().max(1.0) as i32;
    let k = (z1 - z0) / n as f32;
    // 앉는 면과 등받이의 단면 (x는 벽에서 잰 거리)
    let sec: [V2; 9] = [[0.47, 0.335], [0.475, 0.385], [0.455, 0.418], [0.36, 0.432], [0.20, 0.420], [0.125, 0.432], [0.098, 0.50], [0.072, 0.72], [0.058, 0.90]];
    let col = tint(SEAT, cloth);
    for i in 0..n {
        let (a, b) = (z0 + k * i as f32 + 0.008, z0 + k * (i + 1) as f32 - 0.008);
        // 가운데가 조금 꺼진 모양을 네 쪽으로
        let dip = |t: f32| (1.0 - (2.0 * t - 1.0).powi(4)) * 0.014;
        let m = 6;
        for j in 0..m {
            let (t0, t1) = (j as f32 / m as f32, (j + 1) as f32 / m as f32);
            let (za, zb) = (lerp(a, b, t0), lerp(a, b, t1));
            for q in sec.windows(2) {
                let f = |p: V2, z: f32, t: f32| -> V3 {
                    let d = if p[0] > 0.13 { [0.0, -dip(t)] } else { [-dip(t), 0.0] };
                    [s * (INNER - p[0] - d[0]), FLOOR + p[1] + d[1], z]
                };
                let v = [f(q[0], za, t0), f(q[0], zb, t1), f(q[1], zb, t1), f(q[1], za, t0)];
                w.p.quad(v, [[za, q[0][0] + q[0][1]], [zb, q[0][0] + q[0][1]], [zb, q[1][0] + q[1][1]], [za, q[1][0] + q[1][1]]], [-s, 0.8, 0.0], col);
            }
        }
    }
    // 등받이 위 덮개, 의자 밑 난방 상자
    let trim = tint(PAINT, back);
    w.cube([s * (INNER - 0.035), FLOOR + 0.915, (z0 + z1) * 0.5], [0.035, 0.016, (z1 - z0) * 0.5], trim);
    w.side(s * (INNER - 0.40), z0, z1, FLOOR + 0.10, FLOOR + 0.35, -s, c(STEEL, 1, 0, 0));
    w.flat(s * (INNER - 0.47), s * (INNER - 0.05), z0, z1, FLOOR + 0.335, -1.0, trim);
    for z in [z0, z1] {
        let o = if z == z0 { -1.0 } else { 1.0 };
        // 옆 가림판: 아래는 막히고 위는 유리
        w.cube([s * (INNER - 0.255), FLOOR + 0.52, z + o * 0.018], [0.245, 0.36, 0.012], c(PANEL, 214, 216, 216));
        let x = s * (INNER - 0.50);
        let q = [[x, FLOOR + 0.16, z + o * 0.018], [x, FLOOR + 1.34, z + o * 0.018], [s * (INNER - 0.44), FLOOR + 1.48, z + o * 0.018], [s * (INNER - 0.02), FLOOR + 1.52, z + o * 0.018]];
        w.bend(&q, 0.0165, 10, c(STEEL, 0, 0, 0));
    }
}

/// 문짝 한 장 (문 가운데에서 z0~z1): 안팎 면과 창
fn leaf(z0: f32, z1: f32) -> [MeshBuf; 2] {
    let (mut w, mut g) = (W::new(), W::new());
    let (x0, x1) = (INNER + 0.035, WIDTH - 0.030);
    let (y0, y1) = (FLOOR, FLOOR + DOOR_H);
    let (wa, wb, ya, yb) = (z0 + 0.105, z1 - 0.105, FLOOR + 0.78, FLOOR + 1.64);
    let (inn, out) = (c(STEEL, 1, 0, 0), c(BODY, 0, 0, 0));
    for (x, f, col) in [(x0, -1.0, inn), (x1, 1.0, out)] {
        w.side(x, z0, z1, y0, ya, f, col);
        w.side(x, z0, z1, yb, y1, f, col);
        w.side(x, z0, wa, ya, yb, f, col);
        w.side(x, wb, z1, ya, yb, f, col);
    }
    for z in [z0, z1] {
        w.end(z, x0, x1, y0, y1, if z == z0 { -1.0 } else { 1.0 }, c(RUBBER, 24, 24, 26));
    }
    // 창틀 고무
    for (a, b, c0, d) in [(wa, wb, ya, ya + 0.014), (wa, wb, yb - 0.014, yb), (wa, wa + 0.014, ya, yb), (wb - 0.014, wb, ya, yb)] {
        w.cube([(x0 + x1) * 0.5, (c0 + d) * 0.5, (a + b) * 0.5], [(x1 - x0) * 0.5 + 0.003, (d - c0) * 0.5, (b - a) * 0.5], c(RUBBER, 22, 22, 24));
    }
    g.side((x0 + x1) * 0.5, wa, wb, ya, yb, -1.0, c(GLASS, 0, 0, 0));
    [w.p.m, g.p.m]
}

/// 칸 하나. cab이면 앞(-z)에 운전실이 있다. seat는 의자 빛깔
pub fn car(length: f32, cab: bool, cloth: [u8; 3], priority: [u8; 3]) -> Car {
    let (mut w, mut g) = (W::new(), W::new());
    let e = length * 0.5 - 0.26;
    let ds = doors(length);
    let nose = if cab { e - 1.55 } else { e };
    let shell = c(BODY, 0, 0, 0);
    let stripe = c(BODY, 2, 0, 0);
    let white = c(PANEL, 232, 233, 231);
    let grey = c(PANEL, 196, 199, 201);
    let (sill, head) = (FLOOR + 0.86, FLOOR + 1.80);
    // ---- 옆면: 문과 문 사이마다 창
    let mut cuts: Vec<(f32, f32, bool)> = vec![];
    let mut at = -nose;
    for d in &ds {
        cuts.push((at, d - DOOR, false));
        cuts.push((d - DOOR, d + DOOR, true));
        at = d + DOOR;
    }
    cuts.push((at, e, false));
    let low = PLAT - 0.16;
    for s in [-1.0f32, 1.0] {
        for (a, b, door) in &cuts {
            let (a, b) = (*a, *b);
            if *door {
                // 문틀과 문 위
                w.side(s * WIDTH, a, b, low, FLOOR - 0.005, s, shell);
                w.side(s * WIDTH, a, b, FLOOR + DOOR_H, 2.98, s, shell);
                w.side(s * INNER, a, b, FLOOR + DOOR_H, FLOOR + 1.97, -s, grey);
                for z in [a, b] {
                    w.end(z, s * (INNER - 0.002), s * (WIDTH + 0.002), FLOOR, FLOOR + DOOR_H, if z == a { 1.0 } else { -1.0 }, c(STEEL, 1, 0, 0));
                }
                w.flat(s * (INNER - 0.01), s * WIDTH, a, b, FLOOR + DOOR_H, -1.0, c(STEEL, 1, 0, 0));
                w.flat(s * (INNER - 0.16), s * (WIDTH + 0.035), a, b, FLOOR + 0.004, 1.0, c(STEEL, 0, 0, 0));
                w.flat(s * (INNER - 0.44), s * (INNER - 0.16), a, b, FLOOR + 0.003, 1.0, c(TACT, 1, 0, 0));
                // 문 양옆 손잡이 기둥
                for z in [a - 0.075, b + 0.075] {
                    w.bend(&[[s * (INNER - 0.005), FLOOR + 0.70, z], [s * (INNER - 0.075), FLOOR + 0.76, z], [s * (INNER - 0.075), FLOOR + 1.55, z], [s * (INNER - 0.005), FLOOR + 1.61, z]], 0.015, 8, c(STEEL, 0, 0, 0));
                }
                // 문 위: 노선도와 화면 (앞쪽으로 기운 판)
                let (y0, y1) = (FLOOR + 1.90, FLOOR + 2.09);
                let q = [[s * (INNER - 0.012), y0, a + 0.02], [s * (INNER - 0.012), y0, b - 0.02], [s * (INNER - 0.085), y1, b - 0.02], [s * (INNER - 0.085), y1, a + 0.02]];
                let uv = if s > 0.0 { [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]] } else { [[1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0]] };
                w.p.quad(q, uv, [-s, -0.3, 0.0], c(SCREEN, 0, 0, 0));
                continue;
            }
            let l = b - a;
            let (wa, wb) = if l > 2.6 { (a + 0.42, b - 0.42) } else { (a + l * 0.5 - 0.40, a + l * 0.5 + 0.40) };
            // 겉: 창 아래 노선 빛깔 띠, 창 위 띠
            for (y0, y1, col) in [(low, sill - 0.34, shell), (sill - 0.34, sill - 0.08, stripe), (sill - 0.08, sill, shell), (head, head + 0.12, shell), (head + 0.12, head + 0.19, stripe), (head + 0.19, 2.98, shell)] {
                w.side(s * WIDTH, a, b, y0, y1, s, col);
            }
            w.side(s * WIDTH, a, wa, sill, head, s, shell);
            w.side(s * WIDTH, wb, b, sill, head, s, shell);
            // 안
            w.side(s * INNER, a, b, FLOOR, sill, -s, white);
            w.side(s * INNER, a, wa, sill, head, -s, white);
            w.side(s * INNER, wb, b, sill, head, -s, white);
            w.side(s * INNER, a, b, head, FLOOR + 1.97, -s, white);
            // 창틀
            let (x0, x1) = (s * (INNER - 0.006), s * (WIDTH - 0.012));
            for (z0, z1, y0, y1, out) in [(wa, wb, sill, sill, 1.0), (wa, wb, head, head, -1.0)] {
                let _ = (y1, out);
                w.p.quad([[x0, y0, z0], [x0, y0, z1], [x1, y0, z1], [x1, y0, z0]], [[z0, 0.0], [z1, 0.0], [z1, 0.14], [z0, 0.14]], [0.0, out, 0.0], c(RUBBER, 30, 30, 32));
            }
            for z in [wa, wb] {
                w.end(z, x0.min(x1), x0.max(x1), sill, head, if z == wa { 1.0 } else { -1.0 }, c(RUBBER, 30, 30, 32));
            }
            for (z0, z1, y0, y1) in [(wa, wb, sill, sill + 0.022), (wa, wb, head - 0.022, head), (wa, wa + 0.022, sill, head), (wb - 0.022, wb, sill, head)] {
                w.cube([s * (INNER - 0.004), (y0 + y1) * 0.5, (z0 + z1) * 0.5], [0.008, (y1 - y0) * 0.5, (z1 - z0) * 0.5], c(RUBBER, 38, 38, 40));
            }
            if l > 2.6 {
                w.cube([s * (WIDTH - 0.05), (sill + head) * 0.5, (wa + wb) * 0.5], [0.03, (head - sill) * 0.5, 0.03], c(RUBBER, 30, 30, 32));
            }
            g.side(s * (WIDTH - 0.03), wa, wb, sill, head, s, c(GLASS, 0, 0, 0));
            // 창 위 광고틀
            if l > 2.6 {
                for (i, z) in [(0, (a + b) * 0.5 - 0.78), (1, (a + b) * 0.5 + 0.78)] {
                    let (y0, y1) = (FLOOR + 1.985, FLOOR + 2.10);
                    let v = [[s * (INNER - 0.03), y0, z - 0.72], [s * (INNER - 0.03), y0, z + 0.72], [s * (INNER - 0.115), y1, z + 0.72], [s * (INNER - 0.115), y1, z - 0.72]];
                    let uv = if s > 0.0 { [[0.0, 0.62], [1.0, 0.62], [1.0, 0.52], [0.0, 0.52]] } else { [[1.0, 0.62], [0.0, 0.62], [0.0, 0.52], [1.0, 0.52]] };
                    w.p.quad(v, uv, [-s, -0.3, 0.0], c(AD, (i * 3 + if s > 0.0 { 1 } else { 4 }) as u8, 0, 0));
                }
            }
            // 의자: 긴 칸은 일곱 자리, 끝 칸은 세 자리 (교통 약자석)
            if l > 2.6 {
                seats(&mut w, s, a + 0.20, b - 0.20, cloth, [206, 208, 208]);
            } else if l > 1.35 && !(cab && a < -nose + 0.1) {
                let (za, zb) = if b > 0.0 { (a + 0.20, b - 0.06) } else { (a + 0.06, b - 0.20) };
                seats(&mut w, s, za, zb, priority, [206, 208, 208]);
            }
        }
        // 지붕 어깨와 천장
        let roof = [[s * WIDTH, 2.98], [s * (WIDTH - 0.035), 3.16], [s * (WIDTH - 0.13), 3.34], [s * (WIDTH - 0.32), 3.50], [s * 0.80, 3.60], [0.0, 3.63]];
        w.run(&roof, -nose, e, |m| [s * 0.7, if m[1] > 3.3 { 1.0 } else { 0.3 }, 0.0], shell);
        let ceil = [[s * INNER, FLOOR + 1.97], [s * (INNER - 0.13), FLOOR + 2.075], [s * (INNER - 0.36), FLOOR + 2.13], [s * 0.86, CEILING]];
        w.run(&ceil, -nose, e, |_| [-s * 0.5, -1.0, 0.0], white);
        w.run(&[[s * WIDTH, low], [s * (WIDTH - 0.10), low - 0.10], [s * (WIDTH - 0.22), low - 0.12]], -nose, e, |_| [s, -0.4, 0.0], c(BODY, 4, 0, 0));
        // 손잡이 봉과 고리
        for x in [s * 0.88, s * 0.44] {
            let y = FLOOR + 1.88;
            for (a, b, door) in &cuts {
                if *door || b - a < 2.6 {
                    continue;
                }
                let (za, zb) = (a + 0.18, b - 0.18);
                w.bend(&[[x, CEILING - 0.02, za], [x, y + 0.05, za], [x, y, za + 0.05], [x, y, zb - 0.05], [x, y + 0.05, zb], [x, CEILING - 0.02, zb]], 0.0165, 10, c(STEEL, 0, 0, 0));
                let n = ((zb - za) / 0.29) as i32;
                for i in 0..n {
                    strap(&mut w, x, y, lerp(za + 0.16, zb - 0.16, i as f32 / (n - 1).max(1) as f32));
                }
                w.tube([x, y, (za + zb) * 0.5], [x, CEILING, (za + zb) * 0.5], 0.013, c(STEEL, 0, 0, 0));
            }
        }
        // 의자 앞 세로 봉
        for (a, b, door) in &cuts {
            if !*door && b - a > 2.6 {
                let z = (a + b) * 0.5;
                w.tube([s * (SEAT_X - 0.03), FLOOR + 0.02, z], [s * (SEAT_X - 0.03), CEILING - 0.02, z], 0.0165, c(STEEL, 0, 0, 0));
                for y in [FLOOR + 0.015, CEILING - 0.015] {
                    w.p.tube([s * (SEAT_X - 0.03), y - 0.012, z], [s * (SEAT_X - 0.03), y + 0.012, z], 0.040, 12, c(STEEL, 0, 0, 0));
                }
            }
        }
    }
    // ---- 바닥, 천장 가운데, 지붕 위 냉방기, 차 밑
    w.flat(-INNER, INNER, -nose, e, FLOOR, 1.0, c(20, CAR_L, 0, 0));
    w.p.quad([[-0.86, CEILING, -nose], [0.86, CEILING, -nose], [0.86, CEILING, e], [-0.86, CEILING, e]], [[-nose, -0.86], [-nose, 0.86], [e, 0.86], [e, -0.86]], [0.0, -1.0, 0.0], c(CEIL, CAR_L, 0, 0));
    for z in [-0.25f32, 0.25] {
        w.cube([0.0, 3.70, z * length], [0.92, 0.12, 1.55], c(BODY, 5, 0, 0));
        // 천장 송풍구
        w.cube([0.0, CEILING - 0.008, z * length], [0.20, 0.010, 1.9], c(RUBBER, 120, 122, 124));
    }
    w.flat(-WIDTH + 0.1, WIDTH - 0.1, -nose, e, low - 0.12, -1.0, c(BODY, 4, 0, 0));
    for (z, l) in [(-0.10f32, 1.5f32), (0.10, 1.1)] {
        for s in [-1.0f32, 1.0] {
            w.cube([s * 1.02, 0.60, z * length], [0.36, 0.24, l * 0.5], c(BODY, 4, 0, 0));
        }
    }
    // 대차와 바퀴
    for s in [-1.0f32, 1.0] {
        let z = s * (length * 0.5 - 3.1);
        for t in [-1.05f32, 1.05] {
            for x in [-0.7535f32, 0.7535] {
                w.p.tube([x - 0.065, 0.43, z + t], [x + 0.065, 0.43, z + t], 0.43, 28, c(RAIL, 0, 0, 0));
                w.p.tube([x + x.signum() * 0.066, 0.43, z + t], [x + x.signum() * 0.075, 0.43, z + t], 0.36, 24, c(RAIL, 1, 0, 0));
                w.p.tube([x + x.signum() * 0.07, 0.43, z + t], [x + x.signum() * 0.30, 0.43, z + t], 0.13, 14, c(BODY, 4, 0, 0));
            }
            w.p.tube([-0.7, 0.43, z + t], [0.7, 0.43, z + t], 0.085, 10, c(BODY, 4, 0, 0));
        }
        for x in [-1.0f32, 1.0] {
            w.cube([x, 0.62, z], [0.07, 0.085, 1.42], c(BODY, 4, 0, 0));
            for t in [-0.18f32, 0.18] {
                w.p.tube([x, 0.66, z + t], [x, 0.90, z + t], 0.11, 12, c(RUBBER, 30, 30, 30));
            }
        }
    }
    // ---- 끝벽: 칸 사이 통로
    for s in [-1.0f32, 1.0] {
        if s < 0.0 && cab {
            continue;
        }
        let z = s * e;
        for (o, col, x1, top) in [(-s, white, INNER, CEILING), (s, shell, WIDTH, 3.45)] {
            let y0 = if o == s { low } else { FLOOR };
            for k in [-1.0f32, 1.0] {
                w.end(z, k * GANGWAY, k * x1, y0, FLOOR + 1.97, o, col);
                w.end(z, k * GANGWAY, k * (x1 - 0.22), FLOOR + 1.97, top, o, col);
            }
            w.end(z, -GANGWAY, GANGWAY, FLOOR + 1.94, top, o, col);
        }
        // 주름막
        for k in [-1.0f32, 1.0] {
            for i in 0..6 {
                let (a, b) = (z + s * i as f32 * 0.047, z + s * (i + 1) as f32 * 0.047);
                let (xa, xb) = (k * (GANGWAY + if i % 2 == 0 { 0.0 } else { 0.03 }), k * (GANGWAY + if i % 2 == 0 { 0.03 } else { 0.0 }));
                w.p.quad([[xa, FLOOR, a], [xb, FLOOR, b], [xb, FLOOR + 1.97, b], [xa, FLOOR + 1.97, a]], [[0.0, 0.0], [0.05, 0.0], [0.05, 2.0], [0.0, 2.0]], [-k, 0.0, 0.0], c(RUBBER, 74, 76, 80));
                w.p.quad([[xa + k * 0.10, FLOOR - 0.1, a], [xb + k * 0.10, FLOOR - 0.1, b], [xb + k * 0.10, FLOOR + 2.1, b], [xa + k * 0.10, FLOOR + 2.1, a]], [[0.0, 0.0], [0.05, 0.0], [0.05, 2.0], [0.0, 2.0]], [k, 0.0, 0.0], c(RUBBER, 40, 41, 44));
            }
        }
        let (za, zb) = (z.min(z + s * 0.28), z.max(z + s * 0.28));
        w.flat(-GANGWAY - 0.03, GANGWAY + 0.03, za, zb, FLOOR + 0.006, 1.0, c(STEEL, 1, 0, 0));
        w.flat(-GANGWAY - 0.03, GANGWAY + 0.03, za, zb, FLOOR + 1.94, -1.0, c(RUBBER, 74, 76, 80));
        w.flat(-GANGWAY - 0.13, GANGWAY + 0.13, za, zb, FLOOR + 2.10, 1.0, c(RUBBER, 40, 41, 44));
        // 통로 테두리
        for k in [-1.0f32, 1.0] {
            w.cube([k * (GANGWAY + 0.02), FLOOR + 0.97, z - s * 0.02], [0.025, 0.97, 0.03], c(STEEL, 0, 0, 0));
        }
        w.cube([0.0, FLOOR + 1.955, z - s * 0.02], [GANGWAY + 0.045, 0.025, 0.03], c(STEEL, 0, 0, 0));
    }
    if cab {
        // 운전실 칸막이와 앞머리
        w.end(-nose + 0.02, -INNER, INNER, FLOOR, CEILING, 1.0, white);
        w.cube([0.0, FLOOR + 0.98, -nose + 0.03], [0.40, 0.96, 0.02], grey);
        w.end(-nose + 0.055, -0.26, 0.26, FLOOR + 1.05, FLOOR + 1.62, 1.0, c(BODY, 3, 0, 0));
        w.cube([0.30, FLOOR + 0.95, -nose + 0.065], [0.05, 0.02, 0.02], c(STEEL, 0, 0, 0));
        let z = -e - 0.30;
        let n = 10;
        // 앞으로 갈수록 좁아지고 아래가 나온 둥근 앞머리
        let ring = |t: f32| -> Vec<V3> {
            let k = 1.0 - 0.10 * t * t;
            let zz = lerp(-nose, z, t);
            let mut v = vec![];
            for i in 0..=24 {
                let a = i as f32 / 24.0;
                // 왼쪽 아래에서 위를 돌아 오른쪽 아래로
                let line: [V2; 12] = [[-1.46, low - 0.10], [-WIDTH, low], [-WIDTH, 2.98], [-1.43, 3.34], [-1.24, 3.50], [-0.80, 3.60], [0.80, 3.60], [1.24, 3.50], [1.43, 3.34], [WIDTH, 2.98], [WIDTH, low], [1.46, low - 0.10]];
                let total: f32 = line.windows(2).map(|w| len(sub(w[1], w[0]))).sum();
                let mut d = a * total;
                let mut p = line[11];
                for w in line.windows(2) {
                    let l = len(sub(w[1], w[0]));
                    if d <= l {
                        p = [lerp(w[0][0], w[1][0], d / l), lerp(w[0][1], w[1][1], d / l)];
                        break;
                    }
                    d -= l;
                }
                let lean = t * t * (p[1] - 1.9).max(0.0) * 0.36;
                v.push([p[0] * k, p[1] - t * t * (p[1] - 1.9).max(0.0) * 0.05, zz + lean]);
            }
            v
        };
        for i in 0..n {
            let (a, b) = (ring(i as f32 / n as f32), ring((i + 1) as f32 / n as f32));
            for j in 0..24 {
                let q = [a[j], b[j], b[j + 1], a[j + 1]];
                let m = [q[0][0], q[0][1] - 1.9, 0.0];
                let y = (q[0][1] + q[3][1]) * 0.5;
                let col = if (sill - 0.34..sill - 0.06).contains(&y) { stripe } else if i >= 3 { c(BODY, 5, 0, 0) } else { shell };
                w.p.quad(q, [[q[0][2], q[0][1]], [q[1][2], q[1][1]], [q[2][2], q[2][1]], [q[3][2], q[3][1]]], [m[0], m[1], -0.2], col);
            }
        }
        let f = ring(1.0);
        let at = |x: f32, y: f32| -> V3 { [x, y, z + (y - 1.9).max(0.0) * 0.36 - 0.004] };
        // 앞면: 아래 흰 판과 노선 빛깔, 가운데 큰 검은 유리, 위 행선판
        let edge = |y: f32| f.iter().filter(|p| p[0] > 0.0).min_by(|a, b| (a[1] - y).abs().total_cmp(&(b[1] - y).abs())).map_or(1.3, |p| p[0]);
        let ys = [low - 0.10, 1.25, 1.62, 1.80, 1.9, 2.35, 2.80, 3.10, 3.32, 3.50];
        for i in 0..9 {
            let (y0, y1) = (ys[i], ys[i + 1]);
            let (x0, x1) = (edge(y0), edge(y1));
            let col = match i { 0 => c(BODY, 5, 0, 0), 1 => c(BODY, 5, 0, 0), 2 => stripe, 3..=6 => c(BODY, 3, 0, 0), _ => c(BODY, 5, 0, 0) };
            let (a, b, d, e) = (at(-x0, y0), at(x0, y0), at(x1, y1), at(-x1, y1));
            w.p.quad([a, b, d, e], [[0.0, y0], [1.0, y0], [1.0, y1], [0.0, y1]], [0.0, 0.0, -1.0], col);
        }
        for s in [-1.0f32, 1.0] {
            // 앞등과 뒷등
            let q = at(s * 1.05, 1.45);
            w.cube([q[0], q[1], q[2] - 0.004], [0.17, 0.075, 0.012], c(BODY, 3, 0, 0));
            w.p.tube([s * 0.98, 1.45, q[2] - 0.012], [s * 0.98, 1.45, q[2] - 0.026], 0.055, 18, c(LAMP, 255, 250, 235));
            w.p.tube([s * 1.13, 1.45, q[2] - 0.012], [s * 1.13, 1.45, q[2] - 0.026], 0.045, 16, c(LAMP, 120, 8, 6));
        }
        // 연결기와 배장기
        w.cube([0.0, 0.55, z + 0.25], [1.25, 0.26, 0.10], c(BODY, 4, 0, 0));
        w.p.tube([0.0, 0.88, z + 0.3], [0.0, 0.88, z - 0.12], 0.10, 12, c(BODY, 4, 0, 0));
    }
    // ---- 문짝: 네 문의 같은 쪽 짝을 한 덩어리로
    let mut out: [[MeshBuf; 2]; 2] = Default::default();
    for (k, set) in out.iter_mut().enumerate() {
        let one = leaf(if k == 0 { -DOOR } else { 0.004 }, if k == 0 { -0.004 } else { DOOR });
        for (i, m) in one.into_iter().enumerate() {
            set[i].exact = true;
            for d in &ds {
                set[i].append(&m.clone().moved([0.0, 0.0, *d]));
            }
        }
    }
    Car { body: w.p.m, glass: g.p.m, leaf: out }
}
/// 가장 가까운 문 가운데까지의 거리 (칸 가운데에서 잰 자리 z)
pub fn door_near(length: f32, z: f32) -> f32 {
    doors(length).iter().map(|d| (z - d).abs()).fold(f32::MAX, f32::min)
}
/// 앉을 수 있는 자리: (자리, 보는 쪽 +1 오른쪽 벽에 등을 댄 자리는 -x를 본다)
pub fn places(length: f32, cab: bool) -> Vec<(V3, f32)> {
    let ds = doors(length);
    let mut v = vec![];
    for w in ds.windows(2) {
        let (a, b) = (w[0] + DOOR + 0.20, w[1] - DOOR - 0.20);
        let n = ((b - a) / 0.445).round() as i32;
        for s in [-1.0f32, 1.0] {
            for i in 0..n {
                v.push(([s * (INNER - 0.24), FLOOR + 0.43, lerp(a, b, (i as f32 + 0.5) / n as f32)], s));
            }
        }
    }
    let _ = cab;
    v
}
/// 칸 안에서 몸을 막는 벽들: (x 범위, z 범위). 문은 open이면 비운다 (+1 오른쪽, -1 왼쪽)
pub fn push(length: f32, cab: bool, tail: bool, q: V2, r: f32, open: f32, side: f32) -> Option<V2> {
    let e = length * 0.5;
    let ds = doors(length);
    let near = ds.iter().map(|d| (q[1] - d).abs()).fold(f32::MAX, f32::min);
    let at_door = near < DOOR - r * 0.6;
    let mut x = q[0];
    let mut z = q[1];
    // 앞뒤가 막힌 칸
    if cab && z < -e + 1.9 + r {
        z = -e + 1.9 + r;
    }
    if tail && z > e - 1.9 - r {
        z = e - 1.9 - r;
    }
    // 칸 끝 통로
    let gang = z.abs() > e - 0.30;
    let lim = if gang {
        GANGWAY - r
    } else if at_door {
        if open > 0.6 && x.signum() == side { 9.0 } else { INNER - 0.02 - r }
    } else if ds.windows(2).any(|w| z > w[0] + DOOR + 0.18 - r && z < w[1] - DOOR - 0.18 + r) || z.abs() > ds[ds.len() - 1] + DOOR + 0.18 - r {
        SEAT_X - r * 0.55
    } else {
        INNER - 0.05 - r
    };
    if x.abs() > lim {
        // 문간이나 통로 모서리에 걸린 몸은 가까운 쪽으로 민다
        let over = x.abs() - lim;
        if over > r + 0.05 && !gang {
            let d = ds.iter().copied().min_by(|a, b| (z - a).abs().total_cmp(&(z - b).abs())).unwrap();
            let want = d + (z - d).signum() * (DOOR - r * 0.62);
            if near < DOOR + 0.45 {
                z = want;
            } else {
                x = x.signum() * lim;
            }
        } else if gang && over > 0.12 {
            z = z.signum() * (e - 0.30 - 0.001);
        } else {
            x = x.signum() * lim;
        }
    }
    let d = [x - q[0], z - q[1]];
    (len(d) > 1e-5).then_some(d)
}
