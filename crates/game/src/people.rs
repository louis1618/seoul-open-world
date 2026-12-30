//! 사람: 뼈대 동작을 섞고, 손과 팔을 맞추고, 화면에 세운다.
use crate::{gfx::*, models::*, stream::{Origin, Placing}};
use bevy::{
    asset::RenderAssetUsages,
    math::{Affine3A, DVec3},
    mesh::{
        Indices, MeshTag, PrimitiveTopology, VertexAttributeValues,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
    prelude::*,
};
use serde::Deserialize;
use std::collections::HashMap;

pub const N: usize = 22;
pub mod bone {
    pub const NECK: usize = 4;
    pub const HEAD: usize = 5;
    pub const L_ARM: usize = 7;
    pub const L_CLAV: usize = 6;
    pub const L_HAND: usize = 9;
    pub const R_ARM: usize = 11;
    pub const R_HAND: usize = 13;
    pub const L_THIGH: usize = 14;
    pub const R_THIGH: usize = 18;
}

#[derive(Deserialize)]
struct Head {
    parents: Vec<i32>,
    clips: HashMap<String, ClipHead>,
    who: Vec<WhoHead>,
}
#[derive(Deserialize)]
struct ClipHead {
    n: usize,
    fps: f32,
    speed: f32,
    #[serde(rename = "loop")]
    _loop: serde_json::Value,
    at: usize,
}
#[derive(Deserialize)]
struct WhoHead {
    name: String,
    female: serde_json::Value,
    hip: f32,
    offs: Vec<[f32; 3]>,
    ibm: serde_json::Value,
    parts: HashMap<String, [usize; 3]>,
    at: usize,
    grip: Vec<serde_json::Value>,
}
pub struct Clip {
    pub fps: f32,
    /// 제자리 동작이면 0
    pub speed: f32,
    q: Vec<[Quat; N]>,
    p: Vec<Vec3>,
}
impl Clip {
    pub fn secs(&self) -> f32 {
        (self.q.len() - 1).max(1) as f32 / self.fps
    }
    /// 한 바퀴 도는 동안 나아가는 거리
    pub fn stride(&self) -> f32 {
        self.speed * self.secs()
    }
    /// 주기 안의 위치 u(0~1)
    pub fn at(&self, u: f32) -> Pose {
        let n = self.q.len() - 1;
        let x = u.rem_euclid(1.0) * n as f32;
        let i = (x as usize).min(n - 1);
        let t = x - i as f32;
        Pose { q: std::array::from_fn(|b| near(self.q[i][b], self.q[i + 1][b], t)), p: self.p[i].lerp(self.p[i + 1], t) }
    }
}
fn near(a: Quat, b: Quat, t: f32) -> Quat {
    let b = if a.dot(b) < 0.0 { -b } else { b };
    (a * (1.0 - t) + b * t).normalize()
}
#[derive(Clone, Copy)]
pub struct Pose {
    pub q: [Quat; N],
    pub p: Vec3,
}
impl Pose {
    pub fn mix(&self, o: &Pose, t: f32) -> Pose {
        Pose { q: std::array::from_fn(|b| near(self.q[b], o.q[b], t)), p: self.p.lerp(o.p, t) }
    }
    /// 뼈 몇 개만 다른 동작에서 가져온다.
    pub fn layer(&mut self, o: &Pose, bones: std::ops::Range<usize>, t: f32) {
        for b in bones {
            self.q[b] = near(self.q[b], o.q[b], t);
        }
    }
}

pub struct Avatar {
    pub female: bool,
    hip: f32,
    offs: [Vec3; N],
    ibm: Handle<SkinnedMeshInverseBindposes>,
    lod: [Handle<Mesh>; 3],
    mask: Handle<Mesh>,
    coat: Handle<Mesh>,
    under: Handle<Mesh>,
    headless: Handle<Mesh>,
    grip: Handle<Mesh>,
    hold: [Mat3; 2],
    at: [Vec3; 2],
    mat: M3<Person>,
}
#[derive(Resource)]
pub struct People {
    pub who: Vec<Avatar>,
    clips: HashMap<String, Clip>,
    parents: [usize; N],
}
impl People {
    pub fn clip(&self, female: bool, name: &str) -> &Clip {
        &self.clips[&format!("{}_{name}", if female { "f" } else { "m" })]
    }
    /// 뼈마다의 자리 (발밑 원점, 앞 -z).
    pub fn solve(&self, who: usize, pose: &Pose) -> [Affine3A; N] {
        let a = &self.who[who];
        // 동작은 표준 체형 기준이라 골반 높이를 체형에 맞춘다
        let k = a.hip / if a.female { self.hips(true) } else { self.hips(false) };
        let mut g = [Affine3A::IDENTITY; N];
        g[0] = Affine3A::from_rotation_translation(pose.q[0], pose.p * k);
        for b in 1..N {
            g[b] = g[self.parents[b]] * Affine3A::from_rotation_translation(pose.q[b], a.offs[b]);
        }
        g
    }
    fn hips(&self, f: bool) -> f32 {
        self.clip(f, "idle").p[0].y
    }
    /// 두 마디 팔다리의 끝을 목표에 댄다. root=윗마디 번호, pole=굽는 쪽
    pub fn reach(&self, g: &mut [Affine3A; N], root: usize, target: Vec3, pole: Vec3, hand: Option<Quat>) {
        let p = |g: &[Affine3A; N], b: usize| Vec3::from(g[b].translation);
        let (a, b, c) = (p(g, root), p(g, root + 1), p(g, root + 2));
        let (l0, l1) = ((b - a).length(), (c - b).length());
        let d = target - a;
        let l = d.length().clamp((l0 - l1).abs() + 0.01, l0 + l1 - 0.004);
        let n = d.normalize_or(Vec3::NEG_Y);
        let x = (l0 * l0 - l1 * l1 + l * l) / (2.0 * l);
        let h = (l0 * l0 - x * x).max(0.0).sqrt();
        let side = (pole - n * pole.dot(n)).normalize_or(Vec3::Y);
        let mid = a + n * x + side * h;
        let end = a + n * l;
        let turn = |from: Vec3, to: Vec3, m: &Affine3A, at: Vec3| {
            let r = Quat::from_rotation_arc(from.normalize_or(Vec3::X), to.normalize_or(Vec3::X));
            let (_, q, _) = m.to_scale_rotation_translation();
            Affine3A::from_rotation_translation((r * q).normalize(), at)
        };
        let old = g[root + 2];
        let rel = g[root + 1].inverse() * old;
        g[root] = turn(b - a, mid - a, &g[root], a);
        g[root + 1] = turn(c - b, end - mid, &g[root + 1], mid);
        let q = hand.unwrap_or_else(|| (g[root + 1] * rel).to_scale_rotation_translation().1);
        g[root + 2] = Affine3A::from_rotation_translation(q, end);
        if root >= bone::L_THIGH {
            // 발끝도 발을 따라간다
            let toe = old.inverse() * g[root + 3];
            g[root + 3] = g[root + 2] * toe;
        }
    }
}

/// 겉모습.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Wear {
    pub coat: bool,
    pub mask: bool,
    /// 내가 1인칭으로 보는 몸: 머리를 뺀다
    pub headless: bool,
    /// 핸들을 쥔 손 모양 (1인칭 운전)
    pub grip: bool,
    pub tag: u32,
    pub lod: u8,
}
#[derive(Component)]
pub struct Body {
    pub who: usize,
    pub pos: DVec3,
    pub rot: Quat,
    pub bones: [Affine3A; N],
    pub wear: Wear,
    shown: Option<(usize, Wear)>,
    joints: Vec<Entity>,
    meshes: Vec<Entity>,
}
/// 몸을 만든다. 뼈는 뿌리 개체로 두고 행렬만 직접 써 넣는다.
pub fn spawn(commands: &mut Commands, who: usize, wear: Wear) -> Entity {
    let joints: Vec<Entity> = (0..N).map(|_| commands.spawn(GlobalTransform::IDENTITY).id()).collect();
    commands.spawn((Body { who, pos: DVec3::ZERO, rot: Quat::IDENTITY, bones: [Affine3A::IDENTITY; N], wear, shown: None, joints, meshes: vec![] }, Transform::default(), Visibility::Visible)).id()
}
pub fn despawn(commands: &mut Commands, e: Entity, b: &Body) {
    for j in &b.joints {
        commands.entity(*j).despawn();
    }
    commands.entity(e).despawn();
}

/// 몸을 화면에 맞추는 단계 (자세를 다 정한 뒤).
#[derive(SystemSet, Clone, PartialEq, Eq, Debug, Hash)]
pub struct Dressing;
pub struct PeoplePlugin;
impl Plugin for PeoplePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, load.after(crate::gfx::setup)).add_systems(PostUpdate, (dress, apply).chain().in_set(Dressing).after(Placing).before(TransformSystems::Propagate));
    }
}

fn dress(mut commands: Commands, people: Res<People>, mut q: Query<(Entity, &mut Body)>) {
    for (e, mut b) in &mut q {
        if b.shown == Some((b.who, b.wear)) {
            continue;
        }
        let same = b.shown.is_some_and(|(w, s)| w == b.who && Wear { tag: 0, ..s } == Wear { tag: 0, ..b.wear });
        b.shown = Some((b.who, b.wear));
        if same {
            for m in &b.meshes {
                commands.entity(*m).insert(MeshTag::new(b.wear.tag));
            }
            continue;
        }
        let a = &people.who[b.who];
        let w = b.wear;
        let mut list = vec![];
        if w.headless {
            list.push(if w.grip { a.grip.clone() } else { a.headless.clone() });
        } else if w.coat {
            list.extend([a.under.clone(), a.coat.clone()]);
        } else {
            list.push(a.lod[w.lod as usize].clone());
        }
        if w.mask && !w.headless && w.lod < 2 {
            list.push(a.mask.clone());
        }
        // 있던 것은 모양만 바꿔 끼운다: 새로 만들면 첫 프레임에 그늘 계산이 비어 까맣게 깜빡인다
        while b.meshes.len() > list.len() {
            let m = b.meshes.pop().unwrap();
            commands.entity(m).despawn();
        }
        for (i, m) in list.into_iter().enumerate() {
            if let Some(id) = b.meshes.get(i) {
                commands.entity(*id).insert((Mesh3d(m), a.mat.clone(), MeshTag::new(w.tag), SkinnedMesh { inverse_bindposes: a.ibm.clone(), joints: b.joints.clone() }));
                continue;
            }
            let id = commands.spawn((Mesh3d(m), a.mat.clone(), MeshTag::new(w.tag), SkinnedMesh { inverse_bindposes: a.ibm.clone(), joints: b.joints.clone() }, ChildOf(e), Transform::default())).id();
            b.meshes.push(id);
        }
    }
}
fn apply(o: Res<Origin>, mut q: Query<(&Body, &mut Transform)>, mut g: Query<&mut GlobalTransform, Without<Body>>) {
    for (b, mut t) in &mut q {
        t.translation = o.local(b.pos);
        t.rotation = b.rot;
        let root = Affine3A::from_rotation_translation(b.rot, t.translation);
        for (j, m) in b.joints.iter().zip(&b.bones) {
            if let Ok(mut x) = g.get_mut(*j) {
                *x = GlobalTransform::from(root * *m);
            }
        }
    }
}

/// cut: 빼고 그릴 뼈들. 1인칭에서는 머리를, 운전석에서는 가슴 위까지 뺀다
fn mesh(b: &[u8], at: usize, part: [usize; 3], tangents: bool, cut: &[usize]) -> Mesh {
    let [o, nv, ni] = part;
    let b = &b[at..];
    let (p, n, mut uv) = split(&f32s(&b[o..o + nv * 32]));
    // 외투에는 그림이 없다: 누빔 자리를 정하게 처음 자세의 높이를 싣는다
    for (t, q) in uv.iter_mut().zip(&p).filter(|(t, _)| t[0] < -0.5) {
        t[1] = q[1];
    }
    let mut o = o + nv * 32;
    let col: Vec<[f32; 4]> = b[o..o + nv * 3].chunks_exact(3).map(|c| [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 2.0, 1.0]).collect();
    o += nv * 3;
    let jo: Vec<[u16; 4]> = b[o..o + nv * 4].chunks_exact(4).map(|c| std::array::from_fn(|i| c[i] as u16)).collect();
    o += nv * 4;
    let we: Vec<[f32; 4]> = b[o..o + nv * 4]
        .chunks_exact(4)
        .map(|c| {
            let s = c.iter().map(|v| *v as f32).sum::<f32>().max(1.0);
            std::array::from_fn(|i| c[i] as f32 / s)
        })
        .collect();
    o = (o + nv * 4).next_multiple_of(4);
    let mut ix: Vec<u32> = b[o..o + ni * 4].chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
    if !cut.is_empty() {
        let head = |i: u32| (0..4).map(|k| if cut.contains(&(jo[i as usize][k] as usize)) { we[i as usize][k] } else { 0.0 }).sum::<f32>() > 0.5;
        ix = ix.chunks_exact(3).filter(|t| !t.iter().all(|i| head(*i))).flatten().copied().collect();
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, VertexAttributeValues::Uint16x4(jo))
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, we)
        .with_inserted_indices(Indices::U32(ix));
    if tangents {
        let _ = m.generate_tangents();
    }
    m
}

fn load(mut commands: Commands, shared: Res<Shared>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<Mat<Person>>>, mut images: ResMut<Assets<Image>>, mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>) {
    let (h, b) = pack("people/people.bin");
    let h: Head = serde_json::from_value(h).unwrap();
    let mut clips = HashMap::new();
    for (k, c) in &h.clips {
        let v = f32s(&b[c.at..c.at + c.n * (N * 4 + 3) * 4]);
        let (mut q, mut p) = (vec![], vec![]);
        for f in v.chunks_exact(N * 4 + 3) {
            q.push(std::array::from_fn(|i| Quat::from_xyzw(f[i * 4], f[i * 4 + 1], f[i * 4 + 2], f[i * 4 + 3]).normalize()));
            p.push(Vec3::new(f[N * 4], f[N * 4 + 1], f[N * 4 + 2]));
        }
        clips.insert(k.clone(), Clip { fps: c.fps, speed: c.speed, q, p });
    }
    let dir = assets_dir().join("people");
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(w) = h.who.get(i) else { break };
                let mut c = open(&dir.join(format!("{}_c.jpg", w.name)));
                let a = open(&dir.join(format!("{}_a.jpg", w.name)));
                let (cw, ch) = c.dimensions();
                let (kx, ky) = (cw / a.width(), ch / a.height());
                for (x, y, p) in c.enumerate_pixels_mut() {
                    p.0[3] = a.get_pixel((x / kx).min(a.width() - 1), (y / ky).min(a.height() - 1)).0[0];
                }
                let n = open(&dir.join(format!("{}_n.jpg", w.name)));
                let (nw, nh) = n.dimensions();
                let (cd, cl) = mips(c.into_raw(), cw as usize, ch as usize, true, true);
                let (nd, nl) = mips(n.into_raw(), nw as usize, nh as usize, false, false);
                let part = |k: &str, t: bool, cut: &[usize]| mesh(&b, w.at, w.parts[k], t, cut);
                let m = [part("lod0", true, &[]), part("lod1", false, &[]), part("lod2", false, &[]), part("mask", false, &[]), part("coat", false, &[]), part("under", true, &[]), part("lod0", true, &[bone::HEAD]), part("grip", true, &[3, bone::NECK, bone::HEAD, 6, 10])];
                done.lock().unwrap().push((i, image(cd, cw, ch, 1, cl, true, false), image(nd, nw, nh, 1, nl, false, false), m));
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| d.0);
    let who = done
        .into_iter()
        .map(|(i, c, n, m)| {
            let w = &h.who[i];
            let mut m = m.into_iter().map(|m| meshes.add(small(m)));
            let mut t = || m.next().unwrap();
            let ibm: Vec<f32> = flat(&w.ibm);
            let mat = mats.add(Mat {
                base: StandardMaterial { base_color_texture: Some(images.add(c)), normal_map_texture: Some(images.add(n)), alpha_mode: AlphaMode::Mask(0.45), double_sided: true, cull_mode: None, ..default() },
                extension: Person::new(&shared, Vec4::ZERO),
            });
            Avatar {
                female: w.female.as_bool().unwrap_or_else(|| w.female.as_i64() == Some(1)),
                hip: w.hip,
                offs: std::array::from_fn(|i| w.offs[i].into()),
                ibm: binds.add(SkinnedMeshInverseBindposes::from(ibm.chunks_exact(16).map(Mat4::from_cols_slice).collect::<Vec<_>>())),
                lod: [t(), t(), t()],
                mask: t(),
                coat: t(),
                under: t(),
                headless: t(),
                grip: t(),
                hold: std::array::from_fn(|i| Mat3::from_cols_slice(&flat(&w.grip[i])[3..12])),
                at: std::array::from_fn(|i| Vec3::from_slice(&flat(&w.grip[i])[..3])),
                mat: MeshMaterial3d(mat),
            }
        })
        .collect();
    commands.insert_resource(People { who, clips, parents: std::array::from_fn(|i| h.parents[i].max(0) as usize) });
}
fn flat(v: &serde_json::Value) -> Vec<f32> {
    match v {
        serde_json::Value::Array(a) => a.iter().flat_map(flat).collect(),
        v => vec![v.as_f64().unwrap_or(0.0) as f32],
    }
}

/// 걸음: 속도에 따라 서기·걷기·뛰기를 섞고, 나아간 거리만큼만 발을 옮긴다.
#[derive(Clone, Copy, Debug, Default)]
pub struct Gait {
    pub phase: f32,
    pub v: f32,
    pub walk: &'static str,
}
impl Gait {
    pub fn step(&mut self, dt: f32, v: f32, ds: f32, p: &People, female: bool, time: f32, idle: &str) -> Pose {
        self.v += (v - self.v) * (1.0 - (-dt * 9.0).exp());
        let walk = p.clip(female, if self.walk.is_empty() { "walk" } else { self.walk });
        let run = p.clip(female, "run");
        let r = ((self.v - 1.9) / 1.3).clamp(0.0, 1.0);
        let stride = walk.stride() * (1.0 - r) + run.stride() * r;
        // 아주 느리거나 빠를 때는 보폭도 달라진다
        let ref_v = walk.speed * (1.0 - r) + run.speed * r;
        let k = (self.v / ref_v.max(0.1)).clamp(0.5, 1.7).powf(0.4);
        self.phase = (self.phase + ds / (stride * k).max(0.2)).fract();
        let mut pose = if r < 0.001 { walk.at(self.phase) } else if r > 0.999 { run.at(self.phase) } else { walk.at(self.phase).mix(&run.at(self.phase), r) };
        let w = ((self.v - 0.08) / 0.55).clamp(0.0, 1.0);
        if w < 1.0 {
            let c = p.clip(female, idle);
            pose = c.at(time / c.secs()).mix(&pose, w * w * (3.0 - 2.0 * w));
        }
        pose
    }
}
/// 우산을 든 왼팔: 원본 동작이 왼손으로 든다.
pub fn hold_umbrella(p: &People, female: bool, pose: &mut Pose, time: f32) {
    let c = p.clip(female, "umbrella");
    pose.layer(&c.at(time / c.secs()), bone::L_CLAV..bone::L_HAND + 1, 1.0);
}
/// 우산이 놓일 자리: 손에서 시작해 머리 바로 위로 기울인다. 몸 좌표계.
pub fn umbrella_at(bones: &[Affine3A; N]) -> Transform {
    let hand = Vec3::from(bones[bone::L_HAND].translation) + Vec3::Y * 0.05;
    let head = Vec3::from(bones[bone::HEAD].translation);
    let over = Vec3::new(head.x + (hand.x - head.x) * 0.22, (head.y + 0.47).max(hand.y + 0.70), head.z - 0.06);
    let mut d = over - hand;
    d.y = d.y.max(0.62);
    // 살대를 머리가 우산 안에 들어올 만큼 뽑는다
    Transform::from_translation(hand).with_rotation(Quat::from_rotation_arc(Vec3::Y, d.normalize())).with_scale(Vec3::new(1.0, (d.length() / 0.80).clamp(1.0, 1.6), 1.0))
}
/// 땅바닥에 앉은 자세 (무릎을 세우고).
pub fn sit_down(p: &People, who: usize, time: f32) -> [Affine3A; N] {
    let c = p.clip(p.who[who].female, "sit");
    let mut g = p.solve(who, &c.at(time));
    let hip = Vec3::from(g[0].translation);
    let m = Affine3A::from_translation(Vec3::new(0.0, 0.13, 0.0)) * Affine3A::from_quat(Quat::from_rotation_x(0.22)) * Affine3A::from_translation(-hip);
    for b in &mut g {
        *b = m * *b;
    }
    for (r, s) in [(bone::L_THIGH, -1.0f32), (bone::R_THIGH, 1.0)] {
        let flat = g[r + 2].to_scale_rotation_translation().1;
        p.reach(&mut g, r, Vec3::new(0.13 * s, 0.09, -0.52 - 0.06 * s), Vec3::new(0.12 * s, 1.0, -0.3), Some(flat));
    }
    g
}
/// 열차 긴 의자에 앉은 자세. 손은 무릎이나 전화기에
pub fn bench(p: &People, who: usize, time: f32, seat: f32, phone: bool) -> [Affine3A; N] {
    let s = [0.0f32, 0.31, 0.57, 0.83][who % 4];
    let mut g = drive_pose(p, who, 0.02, Vec3::new(0.0, seat + 0.10, 0.04), 0.02 + 0.05 * s, if phone {
        let up = 0.44 + 0.012 * (time * 0.7).sin();
        [-1.0f32, 1.0].map(|k| Hold(Vec3::new(0.038 * k, seat + up, -0.27), Vec3::new(-0.15 * k, 1.0, 0.25), Vec3::new(-k, 0.0, 0.35)))
    } else {
        [-1.0f32, 1.0].map(|k| Hold(Vec3::new(0.10 * k, seat + 0.215, -0.26), Vec3::new(-k, 0.0, -0.45), Vec3::new(0.0, -1.0, 0.0)))
    }, [Vec3::new(-0.10 - 0.04 * s, 0.09, -0.50), Vec3::new(0.10 + 0.03 * s, 0.09, -0.48 - 0.05 * s)]);
    let nod = if phone { 0.42 } else { 0.10 + 0.05 * (time * 0.31).sin() };
    for b in [bone::NECK, bone::HEAD] {
        let (_, q, t) = g[b].to_scale_rotation_translation();
        g[b] = Affine3A::from_rotation_translation(Quat::from_rotation_x(-nod * if b == bone::HEAD { 1.0 } else { 0.5 }) * q, t);
    }
    g
}
/// 손잡이를 잡은 오른팔
pub fn strap(p: &People, g: &mut [Affine3A; N], time: f32) {
    let sway = 0.02 * (time * 1.1).sin();
    p.reach(g, bone::R_ARM, Vec3::new(0.20 + sway, 1.70, -0.20), Vec3::new(0.7, -0.6, -0.2), None);
}
/// 운전석: 골반을 seat에 두고 lean만큼 기댄 뒤 손과 발을 댄다.
/// 쥘 자리: 테의 한가운데, 엄지가 갈 방향, 손바닥이 볼 방향
#[derive(Clone, Copy)]
pub struct Hold(pub Vec3, pub Vec3, pub Vec3);
impl People {
    /// 손뼈가 놓일 자리와 방향. 왼손 뼈대는 오른손을 거울에 비춘 꼴이라 손끝 방향의 부호가 반대다
    fn grasp(&self, who: usize, side: usize, h: Hold) -> (Vec3, Quat) {
        let a = &self.who[who];
        let l = a.hold[side];
        let up = h.1.normalize();
        let palm = (h.2 - up * h.2.dot(up)).normalize();
        let sign = l.x_axis.cross(l.y_axis).dot(l.z_axis).signum();
        let q = Quat::from_mat3(&(Mat3::from_cols(up, palm, up.cross(palm) * sign) * l.transpose())).normalize();
        (h.0 - q * a.at[side], q)
    }
}
/// time: 앉은 동작의 어느 자리인지(0~1)
pub fn drive_pose(p: &People, who: usize, time: f32, seat: Vec3, lean: f32, hands: [Hold; 2], feet: [Vec3; 2]) -> [Affine3A; N] {
    let c = p.clip(p.who[who].female, "sit");
    let mut g = p.solve(who, &c.at(time));
    let hip = Vec3::from(g[0].translation);
    let m = Affine3A::from_translation(seat) * Affine3A::from_quat(Quat::from_rotation_x(lean)) * Affine3A::from_translation(-hip);
    for b in &mut g {
        *b = m * *b;
    }
    // 고개는 다시 앞을 본다
    for b in [bone::NECK, bone::HEAD] {
        let (_, q, t) = g[b].to_scale_rotation_translation();
        g[b] = Affine3A::from_rotation_translation(Quat::from_rotation_x(-lean * 0.8) * q, t);
    }
    // 팔이 모자라면 팔꿈치에 여유가 남을 만큼 몸을 앞으로 당겨 앉는다
    let hold = [0, 1].map(|i| p.grasp(who, i, hands[i]));
    let short = [bone::L_ARM, bone::R_ARM].iter().zip(&hold).map(|(r, h)| {
        let q = |k: usize| Vec3::from(g[k].translation);
        (h.0 - q(*r)).length() - 0.94 * ((q(r + 1) - q(*r)).length() + (q(r + 2) - q(r + 1)).length())
    }).fold(0.0f32, f32::max);
    for b in &mut g {
        b.translation.z -= short.min(0.25);
    }
    for (i, (r, s)) in [(bone::L_ARM, -1.0f32), (bone::R_ARM, 1.0)].into_iter().enumerate() {
        let (at, q) = hold[i];
        p.reach(&mut g, r, at, Vec3::new(0.55 * s, -1.0, 0.25), Some(q));
    }
    for (i, (r, s)) in [(bone::L_THIGH, -1.0f32), (bone::R_THIGH, 1.0)].into_iter().enumerate() {
        p.reach(&mut g, r, feet[i], Vec3::new(0.18 * s, 1.0, -0.15), None);
    }
    g
}
