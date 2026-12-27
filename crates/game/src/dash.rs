//! 차와 비행기 안의 화면: 실제 도로 자료로 그리는 길 안내와 택시 요금.
//! 바탕 지도는 북쪽이 위인 한 장으로 따로 그려 두고, 가는 방향에 맞춰 돌리고 눕히는 일은 셰이더가 한다.
use crate::{atlas, gfx::*, mapview::Nav, models::Models, player::{Mode, Player}, stream::Map, ui::{Skin, far, txt}};
use bevy::{prelude::*, tasks::{AsyncComputeTaskPool, Task, block_on, poll_once}, ui::UiTargetCamera};
use seoul_world::{World, net::{Route, nearest}};
use tiny_skia as sk;

#[derive(Resource)]
pub struct Screens {
    pub map: Handle<Image>,
    pub over: Handle<Image>,
    cam: Entity,
    /// 지금 깔린 지도의 가운데와 크기, 그때의 길
    at: Option<([f32; 3], usize)>,
    job: Option<(Task<Image>, [f32; 3], usize)>,
    spot: Option<Task<Option<(u16, u8)>>>,
    road: (String, u32),
    wait: f32,
    /// 글자가 바뀌면 몇 장면만 다시 그린다
    fresh: u8,
    meter: (f32, bool),
}
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Pane {
    Drive,
    Fly,
    Card,
    Icon,
    Dist,
    Name,
    Then,
    Road,
    Goal,
    Limit,
    LimitText,
    Gs,
    Trk,
    Alt,
    To,
    Far,
}
pub struct DashPlugin;
impl Plugin for DashPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, setup).add_systems(PostStartup, tree).add_systems(Update, (chart, spot, words, meter));
    }
}
pub const OVER: (u32, u32) = (1024, 400);

pub fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    use bevy::render::render_resource::{TextureFormat, TextureUsages};
    let map = images.add(image(vec![6, 9, 13, 255], 1, 1, 1, 1, true, false));
    let mut img = Image::new_target_texture(OVER.0, OVER.1, TextureFormat::Rgba8UnormSrgb, None);
    img.texture_descriptor.usage |= TextureUsages::TEXTURE_BINDING;
    let over = images.add(img);
    let cam = commands
        .spawn((Camera2d, Camera { order: -2, is_active: false, clear_color: ClearColorConfig::Custom(Color::NONE), ..default() }, bevy::camera::RenderTarget::Image(over.clone().into()), Msaa::Off, bevy::camera::visibility::RenderLayers::layer(7)))
        .id();
    commands.insert_resource(Screens { map, over, cam, at: None, job: None, spot: None, road: (String::new(), 50), wait: 0.0, fresh: 0, meter: (4800.0, false) });
}

fn tree(mut commands: Commands, s: Res<Skin>, sc: Res<Screens>) {
    let abs = Node { position_type: PositionType::Absolute, ..default() };
    let full = Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..abs.clone() };
    let dark = BackgroundColor(Color::srgba(0.03, 0.05, 0.075, 0.93));
    let pill = |l: Val, r: Val, b: f32| Node { left: l, right: r, bottom: Val::Px(b), height: Val::Px(70.0), padding: UiRect::horizontal(Val::Px(22.0)), align_items: AlignItems::Center, column_gap: Val::Px(12.0), border_radius: BorderRadius::MAX, ..abs.clone() };
    let soft = Color::srgba(0.75, 0.82, 0.90, 1.0);
    commands.spawn((UiTargetCamera(sc.cam), full.clone())).with_children(|c| {
        c.spawn((Pane::Drive, full.clone())).with_children(|c| {
            // 왼쪽: 다음에 돌 곳
            c.spawn((Pane::Card, Node { left: Val::Px(18.0), top: Val::Px(18.0), width: Val::Px(400.0), padding: UiRect::all(Val::Px(20.0)), flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), border_radius: BorderRadius::all(Val::Px(18.0)), ..abs.clone() }, BackgroundColor(Color::srgb(0.02, 0.24, 0.62)))).with_children(|c| {
                c.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(14.0), ..default() }).with_children(|c| {
                    c.spawn((Pane::Icon, ImageNode::new(s.ahead.clone()), Node { width: Val::Px(112.0), height: Val::Px(112.0), ..default() }));
                    c.spawn((Pane::Dist, txt(&s, 2, 74.0, "", Color::WHITE)));
                });
                c.spawn((Pane::Name, txt(&s, 1, 44.0, "", Color::WHITE)));
                c.spawn((Pane::Then, txt(&s, 0, 33.0, "", Color::srgb(0.72, 0.84, 1.0))));
            });
            c.spawn((pill(Val::Px(18.0), Val::Auto, 18.0), dark)).with_child((Pane::Road, txt(&s, 1, 40.0, "", Color::WHITE)));
            c.spawn((pill(Val::Auto, Val::Px(18.0), 18.0), dark)).with_child((Pane::Goal, txt(&s, 1, 38.0, "", soft)));
            // 제한 속도 표지
            c.spawn((Pane::Limit, Node { right: Val::Px(22.0), top: Val::Px(20.0), width: Val::Px(116.0), height: Val::Px(116.0), border: UiRect::all(Val::Px(13.0)), border_radius: BorderRadius::MAX, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..abs.clone() }, BorderColor::all(Color::srgb(0.86, 0.07, 0.07)), BackgroundColor(Color::srgb(0.95, 0.95, 0.94)))).with_child((Pane::LimitText, Text::new("50"), TextFont { font: s.bold.clone(), font_size: FontSize::Px(56.0), ..default() }, TextColor(Color::srgb(0.04, 0.04, 0.05))));
        });
        c.spawn((Pane::Fly, Node { display: Display::None, ..full.clone() })).with_child((Node { left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(300.0), height: Val::Percent(100.0), padding: UiRect::axes(Val::Px(22.0), Val::Px(14.0)), flex_direction: FlexDirection::Column, justify_content: JustifyContent::SpaceBetween, ..abs.clone() }, BackgroundColor(Color::srgba(0.01, 0.015, 0.02, 0.96)))).with_children(|_| {});
    });
}

/// 비행 화면의 왼쪽 숫자 칸은 나무를 세운 뒤에 채운다
fn fly_rows(c: &mut Commands, s: &Skin, root: Entity) {
    c.entity(root).with_children(|c| {
        for (k, n) in [(Pane::Gs, "GS  kt"), (Pane::Trk, "TRK"), (Pane::Alt, "ALT  ft"), (Pane::To, "WPT"), (Pane::Far, "DIS")] {
            c.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::FlexEnd, ..default() }).with_children(|c| {
                c.spawn(txt(s, 1, 24.0, n, Color::srgb(0.45, 0.75, 0.95)));
                c.spawn((k, txt(s, 2, 38.0, "", Color::srgb(0.75, 1.0, 0.80))));
            });
        }
    });
}

/// 안내할 길을 지도 위에 굵게 긋는다.
fn trace(pm: &mut sk::Pixmap, line: &[[f32; 4]], from: f32, o: [f32; 3], px: f32) {
    let k = px / o[2];
    let mut pb = sk::PathBuilder::new();
    let mut open = false;
    for q in line.iter().filter(|q| q[3] > from - 25.0) {
        let (x, y) = ((q[0] - o[0]) * k, (q[2] - o[1]) * k);
        if x < -px || y < -px || x > px * 2.0 || y > px * 2.0 {
            open = false;
        } else if open {
            pb.line_to(x, y);
        } else {
            pb.move_to(x, y);
            open = true;
        }
    }
    let Some(p) = pb.finish() else { return };
    for (w, c) in [(14.0, (230, 240, 255)), (10.0, (30, 122, 255))] {
        let mut ink = sk::Paint { anti_alias: true, ..Default::default() };
        ink.set_color_rgba8(c.0, c.1, c.2, 255);
        pm.stroke_path(&p, &ink, &sk::Stroke { width: (w * k).max(w * 0.35), line_cap: sk::LineCap::Round, line_join: sk::LineJoin::Round, ..Default::default() }, sk::Transform::identity(), None);
    }
}
fn paint(w: &World, line: &[[f32; 4]], from: f32, o: [f32; 3], px: u32) -> Image {
    let mut pm = atlas::draw(w, o[0], o[1], o[2], px);
    trace(&mut pm, line, from, o, px as f32);
    let (d, l) = mips(pm.take(), px as usize, px as usize, true, false);
    image(d, px, px, 1, l, true, false)
}

/// 자리나 길이 바뀌면 바탕 지도를 새로 그려 바꿔 끼운다.
fn chart(p: Res<Player>, map: Res<Map>, models: Res<Models>, mut sc: ResMut<Screens>, mut images: ResMut<Assets<Image>>, mut mats: ResMut<Assets<Mat<Vehicle>>>) {
    let sc = &mut *sc;
    if let Some((mut job, o, sig)) = sc.job.take() {
        if let Some(img) = block_on(poll_once(&mut job)) {
            sc.map = images.add(img);
            if let Some(mut m) = mats.get_mut(&models.body.0) {
                m.base.metallic_roughness_texture = Some(sc.map.clone());
                m.extension.ext = Vec4::new(0.0, o[0], o[1], o[2]);
            }
            sc.at = Some((o, sig));
        } else {
            sc.job = Some((job, o, sig));
        }
        return;
    }
    if p.mode == Mode::Walk || p.inside < 0.05 {
        return;
    }
    let (size, slack, px) = if p.mode == Mode::Plane { (14_336.0f32, 1500.0, 1024) } else { (1152.0, 110.0, 1664) };
    let q = p.pos();
    let sig = p.route.as_ref().map_or(0, |r: &Route| r.line.len() * 7 + r.length() as usize + 1);
    let (cx, cz) = (q.x as f32, q.z as f32);
    if sc.at.is_some_and(|(o, s)| s == sig && o[2] == size && (o[0] + size * 0.5 - cx).hypot(o[1] + size * 0.5 - cz) < slack) {
        return;
    }
    let o = [cx - size * 0.5, cz - size * 0.5, size];
    let (w, line, from) = (map.0.clone(), p.route.as_ref().map_or(vec![], |r| r.line.clone()), p.route_s);
    sc.job = Some((AsyncComputeTaskPool::get().spawn(async move { paint(&w, &line, from, o, px) }), o, sig));
}
/// 지금 달리는 길의 이름과 제한 속도 (안전속도 5030 기준)
fn spot(time: Res<Time>, p: Res<Player>, map: Res<Map>, mut sc: ResMut<Screens>) {
    if p.mode != Mode::Car || p.inside < 0.05 {
        return;
    }
    let sc = &mut *sc;
    sc.wait -= time.delta_secs();
    if let Some(mut t) = sc.spot.take() {
        match block_on(poll_once(&mut t)) {
            Some(Some((n, k))) => {
                sc.road = (map.0.name(n).to_string(), [100, 80, 50, 50, 30, 30, 30, 50][k.min(7) as usize]);
            }
            Some(None) => {}
            None => sc.spot = Some(t),
        }
    } else if sc.wait <= 0.0 {
        sc.wait = 0.8;
        let (w, q) = (map.0.clone(), p.pos());
        sc.spot = Some(AsyncComputeTaskPool::get().spawn(async move { nearest(&w, q.x as f32, q.z as f32, 7, |_| true).and_then(|s| {
            let (tx, tz, i) = seoul_world::net::edge_tile(&w.meta, s.edge);
            w.tile(tx, tz).and_then(|t| t.edges.get(i).map(|e| (e.name, e.k)))
        }) }));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn words(mut commands: Commands, p: Res<Player>, nav: Res<Nav>, map: Res<Map>, skin: Res<Skin>, st: Res<WorldState>, mut sc: ResMut<Screens>, mut cam: Query<&mut Camera>, mut tx: Query<(&Pane, &mut Text)>, mut nd: Query<(Entity, &Pane, &mut Node, Option<&mut ImageNode>, Option<&Children>), Without<Text>>, mut built: Local<bool>) {
    let on = p.mode != Mode::Walk && p.inside > 0.05;
    let Ok(mut cam) = cam.get_mut(sc.cam) else { return };
    if !on {
        if cam.is_active {
            cam.is_active = false;
        }
        return;
    }
    if !*built {
        if let Some((_, _, _, _, Some(ch))) = nd.iter().find(|q| *q.1 == Pane::Fly) {
            fly_rows(&mut commands, &skin, ch[0]);
            *built = true;
        }
    }
    let mut dirty = sc.at.is_none() || !*built;
    let air = p.mode == Mode::Plane;
    let (pos, v) = (p.pos(), p.vel());
    let mut turn: Option<(Handle<Image>, bool, String, String, String)> = None;
    let mut goal = String::new();
    if let Some(r) = p.route.as_ref().filter(|_| !air) {
        let s = p.route_s;
        let mut ahead = r.turns.iter().filter(|t| t.s > s + 1.0);
        let word = |a: f32| if a.abs() > 2.7 { "유턴" } else if a > 0.75 { "우회전" } else if a < -0.75 { "좌회전" } else if a > 0.0 { "오른쪽 길" } else { "왼쪽 길" };
        turn = Some(match ahead.next() {
            Some(t) => {
                let ic = if t.angle.abs() > 2.7 { &skin.back } else if t.angle.abs() > 0.75 { &skin.turn } else { &skin.slight };
                let then = ahead.next().map_or(String::new(), |n| format!("이어서 {} {}", far(n.s - t.s), word(n.angle)));
                (ic.clone(), t.angle < 0.0, far(t.s - s), map.0.name(t.name).to_string(), then)
            }
            None => (skin.goal.clone(), false, far(r.length() - s), nav.name.clone(), String::new()),
        });
        let left = r.length() - s;
        let t = st.hour + left / 7.5 / 3600.0;
        goal = format!("{:02}:{:02} 도착 · {}", t as u32 % 24, (t.fract() * 60.0) as u32, far(left));
    }
    let show = |b: bool| if b { Display::Flex } else { Display::None };
    for (_, k, mut n, img, _) in &mut nd {
        let d = match k {
            Pane::Drive => show(!air),
            Pane::Fly => show(air),
            Pane::Card => show(turn.is_some()),
            Pane::Icon => {
                if let (Some(mut i), Some(t)) = (img, &turn) {
                    if i.image != t.0 || i.flip_x != t.1 {
                        (i.image, i.flip_x) = (t.0.clone(), t.1);
                        dirty = true;
                    }
                }
                Display::Flex
            }
            _ => continue,
        };
        if n.display != d {
            n.display = d;
            dirty = true;
        }
    }
    for (k, mut t) in &mut tx {
        let s = match k {
            Pane::Dist => turn.as_ref().map_or(String::new(), |t| t.2.clone()),
            Pane::Name => turn.as_ref().map_or(String::new(), |t| t.3.clone()),
            Pane::Then => turn.as_ref().map_or(String::new(), |t| t.4.clone()),
            Pane::Road => if sc.road.0.is_empty() { "이름 없는 길".into() } else { sc.road.0.clone() },
            Pane::Goal => if goal.is_empty() { format!("{:02}:{:02}", st.hour as u32, (st.hour.fract() * 60.0) as u32) } else { goal.clone() },
            Pane::LimitText => sc.road.1.to_string(),
            Pane::Gs => format!("{:.0}", v.x.hypot(v.z) * 1.943_84),
            Pane::Trk => format!("{:03.0}°", (p.yaw().to_degrees().rem_euclid(360.0)).round() % 360.0),
            Pane::Alt => format!("{:.0}", (pos.y * 3.280_84 / 10.0).round() * 10.0),
            Pane::To => nav.dest.map_or("----".into(), |_| nav.name.chars().take(6).collect()),
            Pane::Far => nav.dest.map_or("--".into(), |d| format!("{:.1}", (d[0] - pos.x as f32).hypot(d[1] - pos.z as f32) / 1852.0)),
            _ => continue,
        };
        if t.0 != s {
            t.0 = s;
            dirty = true;
        }
    }
    sc.fresh = if dirty { 4 } else { sc.fresh.saturating_sub(1) };
    if cam.is_active != (sc.fresh > 0) {
        cam.is_active = sc.fresh > 0;
    }
}

/// 서울 중형 택시: 기본 1.6 km 4,800원, 그 뒤 131 m마다 100원. 천천히 갈 때는 30초마다 100원.
fn meter(time: Res<Time>, p: Res<Player>, mut st: ResMut<WorldState>, mut sc: ResMut<Screens>, mut run: Local<f32>) {
    let on = p.mode == Mode::Car && p.kind == 2;
    if !on {
        *run = 0.0;
        sc.meter = (4800.0, false);
    } else {
        let v = p.vel().length();
        *run += v.max(131.0 / 30.0 * (v > 0.0 && v < 4.2) as u8 as f32) * time.delta_secs();
        sc.meter = (4800.0 + ((*run - 1600.0).max(0.0) / 131.0).floor() * 100.0, true);
    }
    st.more = [sc.meter.0, 0.0, (p.mode != Mode::Walk) as u8 as f32];
}
