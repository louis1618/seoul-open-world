//! 큰 지도와 길 찾기.
use crate::{atlas, input::*, player::*, sky::*, stream::*, ui::*};
use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}, tasks::{AsyncComputeTaskPool, Task, block_on, futures_lite::future}, window::{CursorOptions, PrimaryWindow}};
use seoul_sim::{autopilot::AutoPilot, driver::Driver};
use seoul_world::net::{Graph, Route, edge_tile, nearest, tile_edges};
use std::{collections::HashMap, sync::Arc};

/// 목적지와 길 찾기.
#[derive(Resource, Default)]
pub struct Nav {
    graph: Option<Arc<Graph>>,
    make: Option<Task<Graph>>,
    pub dest: Option<[f32; 2]>,
    pub name: String,
    find: Option<Task<Option<Route>>>,
    /// 길을 찾으면 바로 자동 주행
    pub auto: bool,
    off: f32,
    had: bool,
}
impl Nav {
    pub fn clear(&mut self) {
        (self.dest, self.find, self.auto, self.had) = (None, None, false, false);
    }
    pub fn set(&mut self, dest: [f32; 2], name: String) {
        self.clear();
        (self.dest, self.name) = (Some(dest), name);
    }
    pub fn busy(&self) -> bool {
        self.dest.is_some() && !self.had
    }
}

/// 지도 화면의 상태
#[derive(Resource)]
pub struct MapView {
    x: f64,
    z: f64,
    /// 화면 1픽셀이 몇 미터인지
    scale: f64,
    goal: f64,
    base: (f64, f64),
    pin: Option<[f32; 2]>,
    pin_name: String,
    sel: usize,
    open: bool,
    drag: Option<(Vec2, f32)>,
    tiles: HashMap<(u8, i32, i32), Entity>,
    jobs: Vec<((u8, i32, i32), Task<Vec<u8>>)>,
    drawn: (f64, usize),
    labels: Vec<Entity>,
    /// 어느 픽셀을 키운 채로 확대할지
    grip: Option<Vec2>,
    /// 지하철 노선도를 펼쳤으면 (가운데에서 밀린 정도, 배율)
    metro: Option<(Vec2, f32)>,
}
/// 노선도 그림의 크기
const METRO: Vec2 = Vec2::new(1440.0, 1720.0);
#[derive(Component)]
struct MapRoot;
#[derive(Component)]
struct Sheet;
#[derive(Component)]
struct TileNode;
#[derive(Component)]
struct Trace;
#[derive(Component)]
struct Label(usize);
#[derive(Component, Clone, Copy, PartialEq)]
enum Mark {
    Me,
    Pin,
    Cross,
    Panel,
    PanelName,
    Row(usize),
    Foot,
    /// 노선도의 바탕과 그림
    Sheet,
    Metro,
}

pub struct MapPlugin;
impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Nav>()
            .insert_resource(MapView { x: 0.0, z: 0.0, scale: 6.0, goal: 6.0, base: (0.0, 0.0), pin: None, pin_name: String::new(), sel: 0, open: false, drag: None, tiles: default(), jobs: vec![], drawn: (0.0, 0), labels: vec![], grip: None, metro: None })
            .add_systems(Startup, setup.after(Skinned))
            .add_systems(Update, (guide.in_set(Playing).after(Drive), (sheets, lines, marks, labels).chain().after(Steering).after(Drive)));
    }
}

fn setup(mut commands: Commands, map: Res<Map>, mut nav: ResMut<Nav>, assets: Res<AssetServer>, skin: Res<Skin>, mut v: ResMut<MapView>) {
    let w = map.0.clone();
    nav.make = Some(AsyncComputeTaskPool::get().spawn(async move { Graph::build(&w) }));
    let m = &map.0.meta;
    let t = seoul_world::data::TILE;
    let abs = Node { position_type: PositionType::Absolute, ..default() };
    let full = Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..abs.clone() };
    let mid = |x: f32, y: f32, n: Node| Node { left: Val::Percent(50.0), top: Val::Percent(50.0), margin: UiRect { left: Val::Px(-x * 0.5), top: Val::Px(-y * 0.5), ..default() }, width: Val::Px(x), height: Val::Px(y), ..n };
    let s = &*skin;
    let mut labels = vec![];
    commands.spawn((MapRoot, GlobalZIndex(25), Node { overflow: Overflow::clip(), ..full.clone() }, BackgroundColor(Color::srgb_u8(24, 34, 40)), Visibility::Hidden)).with_children(|c| {
        c.spawn((Sheet, Node { left: Val::Percent(50.0), top: Val::Percent(50.0), width: Val::Px(0.0), height: Val::Px(0.0), ..abs.clone() }, UiTransform::default())).with_children(|c| {
            c.spawn((Node { left: Val::Px(m.tx0 as f32 * t), top: Val::Px(m.tz0 as f32 * t), width: Val::Px((m.tx1 - m.tx0) as f32 * t), height: Val::Px((m.tz1 - m.tz0) as f32 * t), ..abs.clone() }, ImageNode::new(assets.load("map/overview.jpg"))));
        });
        for i in 0..60 {
            labels.push(c.spawn((Label(i), ZIndex(3), TextLayout::new(Justify::Center, LineBreak::NoWrap), mid(240.0, 24.0, abs.clone()), UiTransform::default(), Visibility::Hidden, txt(s, 1, 18.0, "", WHITE))).id());
        }
        c.spawn((Mark::Pin, ZIndex(4), mid(44.0, 44.0, abs.clone()), UiTransform::default(), ImageNode::new(s.goal.clone()).with_color(AMBER), Visibility::Hidden));
        c.spawn((Mark::Me, ZIndex(5), mid(34.0, 34.0, abs.clone()), UiTransform::default(), ImageNode::new(s.arrow.clone()).with_color(Color::srgb(0.36, 0.80, 1.0))));
        c.spawn((Mark::Cross, ZIndex(5), mid(30.0, 30.0, Node { border: UiRect::all(Val::Px(2.5)), border_radius: BorderRadius::MAX, ..abs.clone() }), BorderColor::all(WHITE), Visibility::Hidden));
        c.spawn((Mark::Panel, ZIndex(6), Node { right: Val::Px(70.0), bottom: Val::Px(90.0), width: Val::Px(360.0), flex_direction: FlexDirection::Column, padding: UiRect::all(Val::Px(24.0)), border_radius: BorderRadius::all(Val::Px(16.0)), ..abs.clone() }, BackgroundColor(Color::srgba(0.05, 0.075, 0.11, 0.92)), Visibility::Hidden)).with_children(|c| {
            c.spawn((Mark::PanelName, Node { margin: UiRect::bottom(Val::Px(12.0)), ..default() }, txt(s, 2, 30.0, "", WHITE)));
            for i in 0..4 {
                c.spawn((Mark::Row(i), RowUi(100 + i), Node { height: Val::Px(46.0), align_items: AlignItems::Center, ..default() }, txt(s, 1, 25.0, "", WHITE)));
            }
        });
        c.spawn((Mark::Sheet, ZIndex(7), full.clone(), BackgroundColor(Color::srgb_u8(236, 238, 240)), Visibility::Hidden)).with_child((Mark::Metro, mid(METRO.x, METRO.y, abs.clone()), UiTransform::default(), ImageNode::new(assets.load("textures/metro_map.jpg"))));
        c.spawn((ZIndex(6), Node { right: Val::Px(24.0), bottom: Val::Px(14.0), ..abs.clone() }, txt(s, 0, 14.0, "© OpenStreetMap 기여자", Color::srgba(1.0, 1.0, 1.0, 0.6))));
        c.spawn((ZIndex(8), Node { left: Val::Px(0.0), bottom: Val::Px(30.0), width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..abs.clone() })).with_child((Mark::Foot, txt(s, 0, 20.0, "", Color::srgba(1.0, 1.0, 1.0, 0.85))));
    });
    v.labels = labels;
}

fn options(p: &Player, has: bool) -> Vec<&'static str> {
    let mut v = vec![match p.mode { Mode::Plane => "방향 안내", _ => "길 안내" }];
    match p.mode {
        Mode::Car => v.push("자동 주행"),
        Mode::Plane => v.push("가까운 활주로에 자동 착륙"),
        _ => {}
    }
    v.push("여기로 이동");
    if has {
        v.push("안내 끄기");
    }
    v
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn control(time: Res<Time<Real>>, mut c: ResMut<Ctl>, mut ui: ResMut<Ui>, mut v: ResMut<MapView>, mut p: ResMut<Player>, mut nav: ResMut<Nav>, map: Res<Map>, clim: Res<Climate>, m: Res<ButtonInput<MouseButton>>, win: Query<(&Window, &mut CursorOptions), With<PrimaryWindow>>, scale: Res<UiScale>, boxes: Query<(&RowUi, &ComputedNode, &UiGlobalTransform, &ViewVisibility)>) {
    if ui.screen != Screen::Map {
        v.open = false;
        return;
    }
    let v = &mut *v;
    let dt = time.delta_secs().min(0.05) as f64;
    let q = p.pos();
    if !v.open {
        v.open = true;
        (v.x, v.z, v.base) = (q.x, q.z, (q.x.round(), q.z.round()));
        v.goal = match p.mode { Mode::Walk => 1.6, Mode::Car => 4.0, Mode::Plane => 16.0 };
        v.scale = v.goal * 1.25;
        v.pin = nav.dest;
        v.pin_name = nav.name.clone();
        (v.sel, v.drag, v.metro) = (0, None, None);
        if v.pin.is_some() {
            v.pin = None;
        }
    }
    let Some((w, _)) = win.iter().next() else { return };
    let unit = (w.scale_factor() * scale.0) as f64;
    let size = Vec2::new(w.physical_width() as f32, w.physical_height() as f32);
    let mouse = pointer(&win).filter(|_| !c.pad);
    let world = |v: &MapView, at: Vec2| {
        let d = (at - size * 0.5).as_dvec2() / unit * v.scale;
        [(v.x + d.x) as f32, (v.z + d.y) as f32]
    };
    // 지하철 노선도: 끌어서 옮기고 휠로 키운다
    if c.enter {
        let fit = size.y / unit as f32 / METRO.y;
        v.metro = if v.metro.is_some() { None } else { Some((Vec2::ZERO, fit)) };
        (v.drag, v.pin) = (None, None);
        p.cues.push(Cue::Click);
        return;
    }
    if let Some((mut off, mut k)) = v.metro {
        if c.back || c.menu || c.map {
            v.metro = None;
            p.cues.push(Cue::Click);
            return;
        }
        let u = unit as f32;
        let fit = size.y / u / METRO.y;
        let zoom = c.zoom * if c.pad { 0.35 } else { 0.22 };
        let to = (k * zoom.exp()).clamp(fit * 0.9, fit.max(1.0) * 1.8);
        let hold = mouse.map_or(Vec2::ZERO, |m| (m - size * 0.5) / u);
        off = hold - (hold - off) * (to / k);
        k = to;
        off -= Vec2::new(c.stick.x, -c.stick.y) * 900.0 * dt as f32;
        if let Some(at) = mouse {
            if c.click {
                v.drag = Some((at, 0.0));
            }
            if let Some((was, _)) = v.drag {
                off += (at - was) / u;
                v.drag = m.pressed(MouseButton::Left).then_some((at, 0.0));
            }
        }
        let room = (METRO * k * 0.5).max(size / u * 0.5) - size / u * 0.5 + 40.0;
        v.metro = Some((off.clamp(-room, room), k));
        return;
    }
    let list = options(&p, nav.dest.is_some());
    let mut act = false;
    if (c.back || c.menu) && v.pin.is_some() {
        v.pin = None;
        p.cues.push(Cue::Click);
    } else if c.back || c.menu || c.map {
        ui.open(Screen::Play);
        p.cues.push(Cue::Click);
        *c = Ctl { pad: c.pad, ..default() };
        return;
    }
    if v.pin.is_some() {
        if c.nav.y != 0 {
            v.sel = (v.sel as i32 + c.nav.y).rem_euclid(list.len() as i32) as usize;
            p.cues.push(Cue::Click);
        }
        if let Some(at) = mouse && let Some(b) = boxes.iter().find(|(r, b, t, s)| r.0 >= 100 && s.get() && b.contains_point(**t, at)) {
            v.sel = (b.0.0 - 100).min(list.len() - 1);
            act = c.click;
            c.click = false;
        }
        act |= c.ok;
    } else {
        v.x += c.stick.x as f64 * v.scale * 900.0 * dt;
        v.z -= c.stick.y as f64 * v.scale * 900.0 * dt;
    }
    // 확대·축소는 가리킨 자리를 붙잡고
    let zoom = c.zoom as f64 * if c.pad { 0.35 } else { 0.22 } + (c.yaw as f64) * dt * 1.8;
    if zoom != 0.0 {
        v.goal = (v.goal * (-zoom).exp()).clamp(0.35, 42.0);
        v.grip = mouse.filter(|_| c.zoom != 0.0);
    }
    if (v.goal / v.scale - 1.0).abs() > 1e-3 {
        let hold = v.grip.unwrap_or(size * 0.5);
        let a = world(v, hold);
        v.scale += (v.goal - v.scale) * (1.0 - (-dt * 12.0).exp());
        let b = world(v, hold);
        v.x += (a[0] - b[0]) as f64;
        v.z += (a[1] - b[1]) as f64;
    }
    // 끌어서 옮기고, 끌지 않고 떼면 목적지를 찍는다
    let mut set = None;
    if let Some(at) = mouse {
        if c.click {
            v.drag = Some((at, 0.0));
        }
        if let Some((was, far)) = v.drag {
            if m.pressed(MouseButton::Left) {
                let d = (at - was).as_dvec2() / unit * v.scale;
                (v.x, v.z) = (v.x - d.x, v.z - d.y);
                v.drag = Some((at, far + (at - was).length()));
            } else {
                if far < 8.0 {
                    set = Some(world(v, at));
                }
                v.drag = None;
            }
        }
    }
    if c.ok && v.pin.is_none() {
        set = Some(match (c.pad, mouse) { (false, Some(at)) => world(v, at), _ => [v.x as f32, v.z as f32] });
    }
    let meta = &map.0.meta;
    let t = seoul_world::data::TILE as f64;
    v.x = v.x.clamp(meta.tx0 as f64 * t, meta.tx1 as f64 * t);
    v.z = v.z.clamp(meta.tz0 as f64 * t, meta.tz1 as f64 * t);
    if let Some(at) = set {
        v.pin = Some(at);
        v.sel = 0;
        v.pin_name = name_of(&map, at);
        p.cues.push(Cue::Click);
        return;
    }
    if let (true, Some(at)) = (act, v.pin) {
        p.cues.push(Cue::Ok);
        match list[v.sel.min(list.len() - 1)] {
            "여기로 이동" => {
                nav.clear();
                (p.route, p.driver, p.pilot) = (None, None, None);
                let near = map.0.meta.runways.iter().any(|r| seoul_world::util::len(seoul_world::util::sub(seoul_world::util::closest(r.a, r.b, at).0, at)) < 120.0);
                p.go = Some(if p.mode == Mode::Plane && near { runway_near(&map.0, at[0], at[1]) } else { Go::Place { x: at[0] as f64, z: at[1] as f64, yaw: None, mode: p.mode } });
            }
            "안내 끄기" => {
                nav.clear();
                (p.route, p.driver) = (None, None);
            }
            "가까운 활주로에 자동 착륙" => {
                let r = map.0.meta.runways.iter().min_by(|a, b| {
                    let d = |r: &seoul_world::data::Runway| (r.a[0] + r.b[0] - at[0] * 2.0).hypot(r.a[1] + r.b[1] - at[1] * 2.0);
                    d(a).total_cmp(&d(b))
                }).unwrap().clone();
                let wind = clim.wind();
                let high = (p.plane.pos.y as f32).max(420.0);
                p.pilot = Some(AutoPilot::new(&p.plane, &r, [wind.x, wind.z], high));
                nav.clear();
                nav.dest = Some([(r.a[0] + r.b[0]) * 0.5, (r.a[1] + r.b[1]) * 0.5]);
                nav.name = r.airport.clone();
                nav.had = true;
                ui.say("자동 조종 · 조종간을 크게 움직이면 꺼집니다");
            }
            o => {
                nav.clear();
                (p.route, p.driver) = (None, None);
                nav.dest = Some(at);
                nav.name = v.pin_name.clone();
                nav.auto = o == "자동 주행";
                nav.had = p.mode == Mode::Plane;
            }
        }
        v.pin = None;
        *c = Ctl { pad: c.pad, ..default() };
        ui.open(Screen::Play);
    }
}
fn name_of(map: &Map, at: [f32; 2]) -> String {
    let d = |a: &seoul_world::data::Place| (a.2 - at[0]).hypot(a.3 - at[1]);
    let near = |k: &str, r: f32| map.0.meta.places.iter().filter(|a| a.1 == k && d(a) < r).min_by(|a, b| d(a).total_cmp(&d(b))).map(|a| a.0.clone());
    near("역", 260.0).or_else(|| near("동", 9000.0)).unwrap_or_else(|| "고른 자리".into())
}

/// 길을 찾고, 벗어나면 다시 찾는다.
fn guide(time: Res<Time>, map: Res<Map>, mut nav: ResMut<Nav>, mut p: ResMut<Player>, mut ui: ResMut<Ui>) {
    let nav = &mut *nav;
    if let Some(t) = &mut nav.make && let Some(g) = block_on(future::poll_once(t)) {
        nav.graph = Some(Arc::new(g));
        nav.make = None;
    }
    let Some(d) = nav.dest else { return };
    let q = p.pos();
    let (x, z) = (q.x as f32, q.z as f32);
    if p.mode == Mode::Plane {
        if (d[0] - x).hypot(d[1] - z) < 400.0 && p.pilot.is_none() {
            ui.say(format!("{} 도착", nav.name));
            nav.clear();
        }
        return;
    }
    if let Some(t) = &mut nav.find {
        let Some(r) = block_on(future::poll_once(t)) else { return };
        nav.find = None;
        match r {
            Some(r) if r.line.len() > 1 => {
                if nav.auto && p.mode == Mode::Car && p.driver.is_none() {
                    p.driver = Some(Driver::start(&r, q.as_vec3()));
                    if !nav.had {
                        ui.say("자동 주행 · 직접 운전하면 꺼집니다");
                    }
                }
                p.route = Some(r);
                p.route_s = 0.0;
                nav.had = true;
                nav.off = 0.0;
            }
            _ => {
                ui.say("그곳으로 가는 길을 찾지 못했습니다");
                nav.clear();
            }
        }
        return;
    }
    if nav.had && p.route.is_none() {
        // 도착했거나 너무 멀어졌다
        if (d[0] - x).hypot(d[1] - z) < 160.0 {
            ui.say(format!("{} 도착", nav.name));
            nav.clear();
            return;
        }
    }
    if let Some(r) = &p.route {
        let (_, off) = r.project([x, z], (p.route_s - 80.0).max(0.0), p.route_s + 500.0);
        nav.off = if off > 45.0 { nav.off + time.delta_secs() } else { 0.0 };
        nav.auto &= p.driver.is_some();
        if nav.off < 2.5 {
            return;
        }
    }
    let Some(g) = nav.graph.clone() else { return };
    let (w, yaw) = (map.0.clone(), p.yaw());
    let foot = p.mode == Mode::Walk;
    nav.off = -6.0;
    nav.find = Some(AsyncComputeTaskPool::get().spawn(async move {
        let s = nearest(&w, x, z, 6, |e| e.len > 4.0)?;
        let e = nearest(&w, d[0], d[1], if foot { 6 } else { 5 }, |_| true)?;
        let fwd = yaw.sin() * s.dir[0] - yaw.cos() * s.dir[1] >= 0.0;
        let (tx, tz, _) = edge_tile(&w.meta, s.edge);
        let one = tile_edges(&w, &w.tile(tx, tz)?).iter().any(|q| q.0 == s.edge && q.1.oneway);
        let path = g.route(s.edge, fwd || one, e.edge)?;
        Some(Route::make(&w, &path, [s.pos[0], s.pos[2]], [e.pos[0], e.pos[2]]))
    }));
}

/// 보이는 만큼만 지도 조각을 뒤에서 그려 붙인다.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sheets(mut commands: Commands, ui: Res<Ui>, mut v: ResMut<MapView>, map: Res<Map>, mut images: ResMut<Assets<Image>>, scale: Res<UiScale>, win: Query<&Window, With<PrimaryWindow>>, mut root: Query<&mut Visibility, With<MapRoot>>, mut sheet: Query<(Entity, &mut UiTransform), With<Sheet>>, tiles: Query<Entity, With<TileNode>>) {
    let on = ui.screen == Screen::Map;
    if let Ok(mut r) = root.single_mut() {
        r.set_if_neq(if on { Visibility::Visible } else { Visibility::Hidden });
    }
    let v = &mut *v;
    if !on {
        if !v.tiles.is_empty() {
            tiles.iter().for_each(|e| commands.entity(e).despawn());
            v.tiles.clear();
            v.jobs.clear();
        }
        return;
    }
    let (Ok((root, mut t)), Ok(w)) = (sheet.single_mut(), win.single()) else { return };
    let k = 1.0 / v.scale;
    t.set_if_neq(UiTransform { translation: Val2::px((-v.x * k) as f32, (-v.z * k) as f32), scale: Vec2::splat(k as f32), ..default() });
    let half = (w.width() as f64 / scale.0 as f64 * 0.5 * v.scale, w.height() as f64 / scale.0 as f64 * 0.5 * v.scale);
    let lvl = if v.goal > 9.0 { None } else if v.goal > 1.5 { Some((1u8, 2048.0f64)) } else { Some((2u8, 512.0)) };
    let mut want = vec![];
    if let Some((l, s)) = lvl {
        let r = |c: f64, h: f64| (((c - h) / s).floor() as i32, ((c + h) / s).floor() as i32);
        let ((a, b), (c, d)) = (r(v.x, half.0), r(v.z, half.1));
        for z in c..=d {
            for x in a..=b {
                want.push((l, x, z));
            }
        }
        let mid = ((v.x / s - 0.5), (v.z / s - 0.5));
        want.sort_by(|p, q| ((p.1 as f64 - mid.0).hypot(p.2 as f64 - mid.1)).total_cmp(&(q.1 as f64 - mid.0).hypot(q.2 as f64 - mid.1)));
    }
    let done: Vec<_> = {
        let mut out = vec![];
        v.jobs.retain_mut(|(key, t)| match block_on(future::poll_once(t)) {
            Some(d) => { out.push((*key, d)); false }
            None => true,
        });
        out
    };
    for (key, data) in done {
        let s = if key.0 == 1 { 2048.0f32 } else { 512.0 };
        let pad = s / 256.0;
        let img = images.add(Image::new(Extent3d { width: 516, height: 516, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD));
        let e = commands.spawn((TileNode, ZIndex(key.0 as i32), ImageNode::new(img), Node { position_type: PositionType::Absolute, left: Val::Px(key.1 as f32 * s - pad), top: Val::Px(key.2 as f32 * s - pad), width: Val::Px(s + pad * 2.0), height: Val::Px(s + pad * 2.0), ..default() }, ChildOf(root))).id();
        v.tiles.insert(key, e);
    }
    // 화면을 벗어난 조각과 다른 배율의 조각은 새 조각이 다 붙은 뒤에 치운다
    let full = want.iter().all(|k| v.tiles.contains_key(k));
    let l = lvl.map_or(0, |l| l.0);
    let (vx, vz) = (v.x, v.z);
    v.tiles.retain(|key, e| {
        let s = if key.0 == 1 { 2048.0 } else { 512.0 };
        let d = ((key.1 as f64 + 0.5) * s - vx).abs() - half.0 - s < s * 1.5 && ((key.2 as f64 + 0.5) * s - vz).abs() - half.1 - s < s * 1.5;
        let keep = d && (key.0 == l || !full);
        if !keep {
            commands.entity(*e).despawn();
        }
        keep
    });
    v.jobs.retain(|j| want.contains(&j.0));
    for key in want {
        if v.jobs.len() >= 6 {
            break;
        }
        if v.tiles.contains_key(&key) || v.jobs.iter().any(|j| j.0 == key) {
            continue;
        }
        let w = map.0.clone();
        v.jobs.push((key, AsyncComputeTaskPool::get().spawn(async move {
            let s = if key.0 == 1 { 2048.0f32 } else { 512.0 };
            let pad = s / 256.0;
            atlas::draw(&w, key.1 as f32 * s - pad, key.2 as f32 * s - pad, s + pad * 2.0, 516).take()
        })));
    }
}

/// 안내 길을 지도 위에 긋는다.
fn lines(mut commands: Commands, ui: Res<Ui>, mut v: ResMut<MapView>, p: Res<Player>, old: Query<Entity, With<Trace>>, sheet: Query<Entity, With<Sheet>>) {
    let sig = if ui.screen == Screen::Map { p.route.as_ref().map_or(0, |r| r.line.len() + p.route_s as usize) } else { 0 };
    if sig == v.drawn.1 && (sig == 0 || (v.scale / v.drawn.0 - 1.0).abs() < 0.12) {
        return;
    }
    v.drawn = (v.scale, sig);
    old.iter().for_each(|e| commands.entity(e).despawn());
    let (true, Some(r), Ok(root)) = (sig > 0, &p.route, sheet.single()) else { return };
    let tol = v.scale as f32 * 1.6;
    let pts: Vec<Vec2> = r.line.iter().filter(|q| q[3] >= p.route_s - 5.0).map(|q| Vec2::new(q[0], q[2])).collect();
    // 곧은 구간은 묶어서 조각 수를 줄인다
    let mut keep = vec![];
    let mut i = 0;
    while i < pts.len() {
        keep.push(pts[i]);
        let mut j = i + 1;
        while j + 1 < pts.len() && (i + 1..=j).all(|k| { let (c, _) = seoul_world::util::closest(pts[i].into(), pts[j + 1].into(), pts[k].into()); Vec2::from(c).distance(pts[k]) < tol }) && j - i < 60 {
            j += 1;
        }
        i = j;
    }
    let h = v.scale as f32 * 7.0;
    for q in keep.windows(2) {
        let (d, m) = (q[1] - q[0], (q[0] + q[1]) * 0.5);
        let l = d.length() + h;
        commands.spawn((Trace, ZIndex(8), Node { position_type: PositionType::Absolute, left: Val::Px(m.x - l * 0.5), top: Val::Px(m.y - h * 0.5), width: Val::Px(l), height: Val::Px(h), border_radius: BorderRadius::MAX, ..default() }, UiTransform::from_rotation(Rot2::radians(d.y.atan2(d.x))), BackgroundColor(Color::srgb(0.30, 0.76, 1.0)), ChildOf(root)));
    }
}

#[allow(clippy::type_complexity)]
fn marks(ui: Res<Ui>, v: Res<MapView>, p: Res<Player>, nav: Res<Nav>, ctl: Res<Ctl>, mut q: Query<(&Mark, Option<&mut UiTransform>, Option<&mut Visibility>, Option<&mut Text>, Option<&mut TextColor>)>) {
    if ui.screen != Screen::Map {
        return;
    }
    let at = |x: f64, z: f64| Vec2::new(((x - v.x) / v.scale) as f32, ((z - v.z) / v.scale) as f32);
    let list = options(&p, nav.dest.is_some());
    let vis = |b: bool| if b { Visibility::Inherited } else { Visibility::Hidden };
    for (m, t, s, x, c) in &mut q {
        let place = |t: Option<Mut<UiTransform>>, o: Vec2, r: f32| if let Some(mut t) = t { t.set_if_neq(UiTransform { translation: Val2::px(o.x, o.y), rotation: Rot2::radians(r), ..default() }); };
        match m {
            Mark::Me => place(t, at(p.pos().x, p.pos().z), p.yaw()),
            Mark::Pin => {
                let g = v.pin.or(nav.dest);
                if let Some(g) = g {
                    place(t, at(g[0] as f64, g[1] as f64) - Vec2::Y * 19.0, 0.0);
                }
                if let Some(mut s) = s { s.set_if_neq(vis(g.is_some())); }
            }
            Mark::Cross => if let Some(mut s) = s { s.set_if_neq(vis(ctl.pad && v.pin.is_none())); },
            Mark::Sheet => if let Some(mut s) = s { s.set_if_neq(vis(v.metro.is_some())); },
            Mark::Metro => if let (Some((o, k)), Some(mut t)) = (v.metro, t) { t.set_if_neq(UiTransform { translation: Val2::px(o.x, o.y), scale: Vec2::splat(k), ..default() }); },
            Mark::Panel => if let Some(mut s) = s { s.set_if_neq(vis(v.pin.is_some())); },
            Mark::PanelName | Mark::Foot | Mark::Row(_) => {
                let n = match m {
                    Mark::PanelName => {
                        let d = v.pin.map_or(0.0, |g| (g[0] as f64 - p.pos().x).hypot(g[1] as f64 - p.pos().z));
                        format!("{}  {}", v.pin_name, far(d as f32))
                    }
                    Mark::Row(i) => list.get(*i).map_or(String::new(), |s| s.to_string()),
                    _ if v.metro.is_some() && ctl.pad => "왼쪽 스틱 이동 · LT RT 확대와 축소 · Ⓨ 지도로".into(),
                    _ if v.metro.is_some() => "끌어서 이동 · 휠로 확대와 축소 · F 지도로".into(),
                    _ if ctl.pad => "왼쪽 스틱 이동 · LT RT 확대와 축소 · Ⓐ 고르기 · Ⓨ 지하철 노선도 · Ⓑ 닫기".into(),
                    _ => "끌어서 이동 · 휠로 확대와 축소 · 눌러서 목적지 고르기 · F 지하철 노선도 · Esc 닫기".into(),
                };
                if let Some(mut x) = x && x.0 != n { x.0 = n; }
                let c = match (m, c) { (Mark::Foot, Some(mut c)) => { c.set_if_neq(TextColor(if v.metro.is_some() { Color::srgba(0.10, 0.12, 0.16, 0.9) } else { Color::srgba(1.0, 1.0, 1.0, 0.85) })); None } (_, c) => c };
                if let (Mark::Row(i), Some(mut c)) = (m, c) { c.set_if_neq(TextColor(if *i == v.sel { AMBER } else { Color::srgba(1.0, 1.0, 1.0, 0.82) })); }
            }
        }
    }
}

/// 이름표: 배율에 맞는 것만, 겹치지 않게.
fn labels(ui: Res<Ui>, v: Res<MapView>, map: Res<Map>, scale: Res<UiScale>, win: Query<&Window, With<PrimaryWindow>>, mut q: Query<(&Label, &mut UiTransform, &mut Visibility, &mut Text, &mut TextColor, &mut TextFont)>) {
    let (true, Ok(w)) = (ui.screen == Screen::Map, win.single()) else { return };
    let half = Vec2::new(w.width(), w.height()) / scale.0 * 0.5;
    let k = v.scale;
    let mut list: Vec<(u8, &str, Vec2)> = vec![];
    for a in &map.0.meta.places {
        let rank = match a.1.as_str() { "구" => 0u8, "역" => 2, _ => 1 };
        if (rank == 0 && k < 5.0) || (rank == 1 && !(0.0..13.0).contains(&k)) || (rank == 2 && k > 6.0) {
            continue;
        }
        let q = Vec2::new(((a.2 as f64 - v.x) / k) as f32, ((a.3 as f64 - v.z) / k) as f32);
        if q.x.abs() < half.x + 60.0 && q.y.abs() < half.y + 20.0 {
            list.push((rank, &a.0, q));
        }
    }
    let ports = [("김포공항", 4usize), ("인천국제공항", 1), ("여의도 활주로", 6)].map(|(n, i)| { let r = &map.0.meta.runways[i]; (n, Vec2::new((((r.a[0] + r.b[0]) as f64 * 0.5 - v.x) / k) as f32, (((r.a[1] + r.b[1]) as f64 * 0.5 - v.z) / k) as f32)) });
    list.extend(ports.iter().map(|(n, q)| (3u8, *n, *q + Vec2::Y * 24.0)));
    list.sort_by_key(|a| if a.0 == 3 { 0 } else { a.0 + 1 });
    // 아래 안내문과 출처 표시 자리는 비워 둔다
    let mut used: Vec<(Vec2, f32)> = vec![(Vec2::new(0.0, half.y - 36.0), 270.0), (Vec2::new(half.x - 100.0, half.y - 18.0), 110.0)];
    let mut pick = vec![];
    for a in list {
        let wide = a.1.chars().count() as f32 * 9.0 + 12.0;
        if used.iter().all(|u| (u.0.x - a.2.x).abs() > u.1 + wide || (u.0.y - a.2.y).abs() > 27.0) {
            used.push((a.2, wide));
            pick.push(a);
        }
        if pick.len() >= 60 {
            break;
        }
    }
    for (l, mut t, mut s, mut x, mut c, mut f) in &mut q {
        match pick.get(l.0) {
            Some((r, n, at)) => {
                s.set_if_neq(Visibility::Inherited);
                t.set_if_neq(UiTransform::from_translation(Val2::px(at.x.round(), at.y.round())));
                if x.0 != *n {
                    x.0 = n.to_string();
                }
                let col = match r { 0 => Color::srgba(1.0, 1.0, 1.0, 0.95), 1 => Color::srgba(0.86, 0.90, 0.95, 0.82), 3 => AMBER, _ => Color::srgba(0.60, 0.82, 0.98, 0.9) };
                c.set_if_neq(TextColor(col));
                let z = FontSize::Px(match r { 0 => 22.0, 1 => 17.0, 3 => 20.0, _ => 16.0 });
                if f.font_size != z {
                    f.font_size = z;
                }
            }
            None => { s.set_if_neq(Visibility::Hidden); }
        }
    }
}
