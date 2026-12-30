//! 화면: 제목, 계기, 차림표, 사진. 불투명한 판을 두지 않고 도시가 늘 보이게 한다.
use crate::{gfx::*, input::*, mapview::Nav, player::*, save::*, sky::*, stream::*};
use bevy::{
    core_pipeline::{fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin}, tonemapping::tonemapping, Core2dSystems},
    ecs::{schedule::ScheduleConfigs, system::BoxedSystem},
    math::DVec3,
    prelude::*,
    render::{extract_component::ExtractComponent, render_resource::ShaderType, view::screenshot::{Screenshot, save_to_disk}},
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use seoul_sim::{Assist, plane::Glide};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Screen {
    #[default]
    Title,
    Play,
    Pause,
    World,
    Who,
    Settings,
    Places,
    Switch,
    Map,
    Photo,
}
#[derive(Resource)]
pub struct Ui {
    pub screen: Screen,
    from: Screen,
    pub sel: usize,
    /// 화면이 열린 뒤 지난 시간
    pub age: f32,
    pub started: bool,
    sig: String,
    toast: Option<(String, f32)>,
    hint: Option<(String, f32)>,
    queue: Vec<(&'static str, String)>,
    wait: f32,
    note: Option<(String, f32)>,
    was: (f32, f32),
    pub free: Free,
    shutter: u8,
    pub area: String,
    area_t: f32,
    view: usize,
    tips: u8,
}
/// 사진 카메라
#[derive(Default, Clone, Copy)]
pub struct Free {
    pub pos: DVec3,
    pub yaw: f32,
    pub pitch: f32,
    pub fov: f32,
    at: DVec3,
    idle: f32,
}
impl Default for Ui {
    fn default() -> Self {
        let view = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as usize / 60);
        Ui { screen: Screen::Title, from: Screen::Title, sel: 0, age: 0.0, started: false, sig: String::new(), toast: None, hint: None, queue: vec![], wait: 1.5, note: None, was: (0.0, 0.0), free: Free::default(), shutter: 0, area: String::new(), area_t: 0.0, view, tips: 0 }
    }
}
impl Ui {
    pub fn say(&mut self, s: impl Into<String>) {
        self.toast = Some((s.into(), 0.0));
    }
    /// 제목 화면의 배경을 고른다.
    pub fn scene(&mut self, i: usize) {
        (self.view, self.age) = (i, 0.0);
    }
    pub fn show(&mut self, s: Screen, p: &Player, cam: &CamState, map: &Map) {
        enter(self, s, p, cam, map);
    }
    pub fn open(&mut self, s: Screen) {
        if self.screen != s {
            if matches!(self.screen, Screen::Title | Screen::Play | Screen::Pause) {
                self.from = self.screen;
            }
            (self.screen, self.sel, self.age) = (s, 0, 0.0);
        }
    }
}

#[derive(Resource, Clone)]
pub struct Skin {
    pub body: FontSource,
    pub semi: FontSource,
    pub bold: FontSource,
    pub turn: Handle<Image>,
    pub slight: Handle<Image>,
    pub ahead: Handle<Image>,
    pub back: Handle<Image>,
    pub goal: Handle<Image>,
    pub arrow: Handle<Image>,
    pub places: Vec<Handle<Image>>,
    pub rides: Vec<Handle<Image>>,
}
pub const AMBER: Color = Color::srgb(1.0, 0.757, 0.388);
pub const WHITE: Color = Color::WHITE;

/// 화면 밝기 조절을 함께 받는 색.
#[derive(Component, Clone, Copy)]
pub struct Ink(pub Color);
#[derive(Component)]
struct MenuRoot;
#[derive(Component)]
pub struct RowUi(pub usize);
#[derive(Component)]
struct RowBar(usize);
#[derive(Component)]
struct RowText(usize);
#[derive(Component)]
struct Card(usize);
#[derive(Component)]
struct Veil;
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Hud {
    Root,
    Drive,
    Meter,
    Speed,
    Gear,
    Turn,
    TurnIcon,
    TurnDist,
    TurnName,
    Fly,
    Air,
    Alt,
    Head,
    HeadName,
    Warn,
    Rail,
    Badge,
    BadgeText,
    RailBig,
    RailSmall,
    Prompt,
    PromptKey,
    PromptText,
    Land,
    LandName,
    Loc,
    Slope,
    Toast,
    Hint,
    Note,
    Help,
}

pub fn txt(skin: &Skin, w: u8, size: f32, s: impl Into<String>, c: Color) -> impl Bundle {
    let font = [&skin.body, &skin.semi, &skin.bold][w as usize].clone();
    (Text::new(s), TextFont { font, font_size: FontSize::Px(size), ..default() }, TextColor(c), TextShadow { offset: Vec2::new(0.0, (size * 0.03).max(1.0)), color: Color::srgba(0.0, 0.0, 0.0, 0.55) }, Ink(c))
}
/// 누를 단추 그림
fn cap(c: &mut ChildSpawnerCommands, skin: &Skin, s: &str, k: impl Bundle) {
    c.spawn((Node { min_width: Val::Px(34.0), height: Val::Px(34.0), padding: UiRect::horizontal(Val::Px(9.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() }, BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.75)), BackgroundColor(Color::srgba(0.03, 0.05, 0.08, 0.34)))).with_child((txt(skin, 1, 19.0, s, WHITE), k));
}
#[derive(Component)]
struct Plain;

pub struct UiPlugin;
/// 차림표 조작은 놀이보다 먼저.
#[derive(SystemSet, Clone, PartialEq, Eq, Debug, Hash)]
pub struct Steering;
impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ui>()
            .add_plugins(FullscreenMaterialPlugin::<Sight>::default())
            .configure_sets(Update, Playing.after(Steering).run_if(|u: Res<Ui>| u.screen == Screen::Play))
            .add_systems(Startup, setup.in_set(Skinned))
            .add_systems(Update, ((control, crate::mapview::control, pace).chain().in_set(Steering), (scenery, photo).after(Steering), (menu, paint, hud, tips, veil).chain().after(Drive).after(Steering)));
    }
}
#[derive(SystemSet, Clone, PartialEq, Eq, Debug, Hash)]
pub struct Skinned;

/// 색각 보정: 구별하기 어려운 색 차이를 보이는 색으로 옮긴다.
#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Default)]
#[extract_app(bevy::render::RenderApp)]
pub struct Sight {
    kind: Vec4,
}
impl Sight {
    pub fn new(k: u8) -> Self {
        Sight { kind: Vec4::new(k as f32, 0.0, 0.0, 0.0) }
    }
}
impl FullscreenMaterial for Sight {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        H_SIGHT.into()
    }
    fn schedule() -> impl bevy::ecs::schedule::ScheduleLabel + Clone {
        bevy::core_pipeline::Core2d
    }
    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        system.in_set(Core2dSystems::PostProcess).after(tonemapping)
    }
}

/// 화살표 같은 작은 그림은 그때그때 그려 쓴다.
fn icon(images: &mut Assets<Image>, f: impl Fn(&mut tiny_skia::PathBuilder), stroke: f32) -> Handle<Image> {
    use tiny_skia as sk;
    let n = 128;
    let mut pm = sk::Pixmap::new(n, n).unwrap();
    let mut pb = sk::PathBuilder::new();
    f(&mut pb);
    let p = pb.finish().unwrap();
    let mut ink = sk::Paint { anti_alias: true, ..Default::default() };
    ink.set_color_rgba8(255, 255, 255, 255);
    if stroke > 0.0 {
        pm.stroke_path(&p, &ink, &sk::Stroke { width: stroke, line_cap: sk::LineCap::Round, line_join: sk::LineJoin::Round, ..Default::default() }, sk::Transform::identity(), None);
    } else {
        pm.fill_path(&p, &ink, sk::FillRule::Winding, sk::Transform::identity(), None);
    }
    // 곱한 알파를 풀어 흰색 + 투명도로 만든다
    let data: Vec<u8> = pm.data().chunks_exact(4).flat_map(|c| [255, 255, 255, c[3]]).collect();
    images.add(Image::new(bevy::render::render_resource::Extent3d { width: n, height: n, depth_or_array_layers: 1 }, bevy::render::render_resource::TextureDimension::D2, data, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::RENDER_WORLD))
}

/// 동네 고르기: 이름, 한 줄, 위도, 경도, 바라볼 방향
/// 이름, 한 줄 소개, 위도, 경도, 바라볼 방향, 고개를 든 각도(정해 둔 자리에 그대로 설 때)
pub const PLACES: [(&str, &str, f64, f64, f32, Option<f32>); 24] = [
    ("여의도 한강공원", "잔디와 강바람", 37.52905, 126.93205, 20.0, None),
    ("광화문광장", "북악산을 마주 보는 큰길", 37.57165, 126.97685, 0.0, None),
    ("북촌", "기와지붕이 이어지는 길", 37.58306, 126.98736, -90.0, Some(2.0)),
    ("명동", "간판이 이어지는 골목", 37.56377, 126.98459, 261.0, Some(4.0)),
    ("남산", "서울이 다 보이는 자리", 37.55140, 126.98810, 200.0, None),
    ("동대문 DDP", "밤늦게까지 깨어 있는 곳", 37.56640, 127.00800, 70.0, None),
    ("홍대", "저녁마다 붐비는 골목", 37.55480, 126.92320, 330.0, None),
    ("이태원", "언덕과 골목", 37.53450, 126.99430, 90.0, None),
    ("반포 한강공원", "잠수교와 세빛섬", 37.51080, 126.99560, 330.0, None),
    ("성수", "붉은 벽돌 골목", 37.54460, 127.05038, 131.0, Some(3.0)),
    ("잠실", "하늘을 찌르는 탑", 37.50767, 127.09805, 37.0, Some(12.0)),
    ("강남역", "넓은 길과 빌딩 숲", 37.49900, 127.02680, 160.0, None),
    ("코엑스", "영동대로와 무역센터", 37.51207, 127.06091, 170.0, Some(4.0)),
    ("김포공항", "비행기를 타는 곳", 37.55900, 126.80300, 230.0, None),
    ("인천공항", "바다 위의 활주로", 37.45642, 126.44799, 300.0, Some(2.0)),
    ("창덕궁", "인정전 앞 품계석 사이", 37.57901, 126.99103, 8.6, Some(8.0)),
    ("덕수궁", "돌기둥 늘어선 석조전", 37.56589, 126.97424, 2.0, Some(7.0)),
    ("서울역", "옛 역과 새 역이 나란한 광장", 37.55522, 126.97214, 252.0, Some(6.0)),
    ("청계천", "빌딩 사이로 흐르는 물길", 37.569195, 126.978481, 98.0, Some(0.0)),
    ("용산", "연못에 비친 국립중앙박물관", 37.52215, 126.98006, 2.0, Some(3.0)),
    ("이화여대", "땅을 갈라 만든 골짜기 ECC", 37.56019, 126.94561, 35.6, Some(2.0)),
    ("석촌호수", "호수 위의 성과 놀이공원", 37.50815, 127.10108, 320.0, Some(6.0)),
    ("올림픽공원", "날개를 편 평화의문", 37.51863, 127.11624, 255.0, Some(8.0)),
    ("예술의전당", "갓을 얹은 오페라하우스", 37.48034, 127.01341, 175.0, Some(8.0)),
];
pub const RIDES: [&str; 5] = ["걷기", "승용차", "스포츠카", "택시", "경비행기"];

fn setup(mut commands: Commands, assets: Res<AssetServer>, mut images: ResMut<Assets<Image>>) {
    let f = |n: &str| FontSource::Handle(assets.load(format!("fonts/Pretendard-{n}.ttf")));
    let dir = assets_dir();
    let pic = |n: String| if dir.join(&n).exists() { assets.load(n) } else { Handle::default() };
    let head = |pb: &mut tiny_skia::PathBuilder, x: f32, y: f32, dx: f32, dy: f32| {
        let (s, w) = (26.0, 24.0);
        pb.move_to(x - dx * s - dy * w, y - dy * s + dx * w);
        pb.line_to(x, y);
        pb.line_to(x - dx * s + dy * w, y - dy * s - dx * w);
    };
    let skin = Skin {
        body: f("Regular"),
        semi: f("SemiBold"),
        bold: f("ExtraBold"),
        turn: icon(&mut images, |p| { p.move_to(34.0, 108.0); p.line_to(34.0, 62.0); p.quad_to(34.0, 44.0, 52.0, 44.0); p.line_to(102.0, 44.0); head(p, 104.0, 44.0, 1.0, 0.0); }, 14.0),
        slight: icon(&mut images, |p| { p.move_to(44.0, 110.0); p.line_to(44.0, 78.0); p.line_to(86.0, 32.0); head(p, 88.0, 30.0, 0.68, -0.73); }, 14.0),
        ahead: icon(&mut images, |p| { p.move_to(64.0, 110.0); p.line_to(64.0, 24.0); head(p, 64.0, 20.0, 0.0, -1.0); }, 14.0),
        back: icon(&mut images, |p| { p.move_to(92.0, 108.0); p.line_to(92.0, 50.0); p.cubic_to(92.0, 14.0, 40.0, 14.0, 40.0, 50.0); p.line_to(40.0, 92.0); head(p, 40.0, 96.0, 0.0, 1.0); }, 14.0),
        goal: icon(&mut images, |p| { p.move_to(64.0, 118.0); p.cubic_to(58.0, 96.0, 26.0, 78.0, 26.0, 48.0); p.cubic_to(26.0, 0.0, 102.0, 0.0, 102.0, 48.0); p.cubic_to(102.0, 78.0, 70.0, 96.0, 64.0, 118.0); p.close(); }, 0.0),
        arrow: icon(&mut images, |p| { p.move_to(64.0, 12.0); p.line_to(104.0, 112.0); p.line_to(64.0, 92.0); p.line_to(24.0, 112.0); p.close(); }, 0.0),
        places: (0..PLACES.len()).map(|i| pic(format!("places/{i}.jpg"))).collect(),
        rides: (0..RIDES.len()).map(|i| pic(format!("places/ride{i}.jpg"))).collect(),
    };
    commands.spawn((Veil, GlobalZIndex(20), Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::BLACK)));
    hud_tree(&mut commands, &skin);
    commands.insert_resource(skin);
}

fn hud_tree(commands: &mut Commands, s: &Skin) {
    let abs = Node { position_type: PositionType::Absolute, ..default() };
    let col = |g: f32| Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(g), ..default() };
    let line = |b: f32| Node { width: Val::Percent(100.0), bottom: Val::Px(b), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..abs.clone() };
    commands.spawn((Hud::Root, GlobalZIndex(5), Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..abs.clone() }, Visibility::Hidden)).with_children(|c| {
        // 운전: 속도와 다음 방향
        c.spawn((Hud::Drive, Node { column_gap: Val::Px(34.0), ..line(22.0) })).with_children(|c| {
            c.spawn((Hud::Turn, Node { column_gap: Val::Px(12.0), align_items: AlignItems::Center, ..default() })).with_children(|c| {
                c.spawn((Hud::TurnIcon, ImageNode::new(s.ahead.clone()), Node { width: Val::Px(54.0), height: Val::Px(54.0), ..default() }));
                c.spawn(Node { align_items: AlignItems::FlexStart, ..col(0.0) }).with_children(|c| {
                    c.spawn((Hud::TurnDist, txt(s, 2, 32.0, "", WHITE)));
                    c.spawn((Hud::TurnName, txt(s, 0, 19.0, "", Color::srgba(1.0, 1.0, 1.0, 0.85))));
                });
            });
            c.spawn((Hud::Meter, Node { column_gap: Val::Px(8.0), align_items: AlignItems::FlexEnd, ..default() })).with_children(|c| {
                c.spawn((Hud::Speed, txt(s, 2, 70.0, "0", WHITE)));
                c.spawn((Plain, Node { margin: UiRect::bottom(Val::Px(12.0)), ..default() }, txt(s, 1, 21.0, "km/h", Color::srgba(1.0, 1.0, 1.0, 0.8))));
                c.spawn((Hud::Gear, Node { margin: UiRect::bottom(Val::Px(11.0)), ..default() }, txt(s, 1, 24.0, "", AMBER)));
            });
        });
        // 비행: 속도, 고도, 방향
        c.spawn((Hud::Fly, Node { column_gap: Val::Px(58.0), ..line(38.0) })).with_children(|c| {
            for (k, unit) in [(Hud::Air, "km/h"), (Hud::Alt, "m"), (Hud::Head, "")] {
                c.spawn(Node { width: Val::Px(150.0), ..col(0.0) }).with_children(|c| {
                    c.spawn((k, txt(s, 2, 46.0, "0", WHITE)));
                    let t = txt(s, 1, 19.0, unit, Color::srgba(1.0, 1.0, 1.0, 0.8));
                    if k == Hud::Head { c.spawn((Hud::HeadName, t)); } else { c.spawn((Plain, t)); }
                });
            }
        });
        c.spawn(Node { top: Val::Percent(24.0), bottom: Val::Auto, ..line(0.0) }).with_child((Hud::Warn, txt(s, 2, 42.0, "", Color::srgb(1.0, 0.36, 0.26))));
        // 착륙 안내: 가로 눈금은 활주로 중심선, 세로 눈금은 내려가는 길
        c.spawn((Hud::Land, Node { top: Val::Px(46.0), bottom: Val::Auto, column_gap: Val::Px(26.0), ..line(0.0) })).with_children(|c| {
            c.spawn(Node { width: Val::Px(210.0), ..col(9.0) }).with_children(|c| {
                c.spawn((Hud::LandName, txt(s, 1, 22.0, "", WHITE)));
                c.spawn((Node { width: Val::Px(200.0), height: Val::Px(14.0), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() },)).with_children(|c| {
                    for i in 0..5 {
                        let q = if i == 2 { 3.0 } else { 7.0 };
                        c.spawn((Node { width: Val::Px(q), height: Val::Px(if i == 2 { 14.0 } else { 7.0 }), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.75))));
                    }
                    c.spawn((Hud::Loc, Node { width: Val::Px(13.0), height: Val::Px(13.0), top: Val::Px(0.5), left: Val::Px(93.0), ..abs.clone() }, UiTransform::from_rotation(Rot2::degrees(45.0)), BackgroundColor(AMBER)));
                });
            });
            c.spawn((Node { width: Val::Px(14.0), height: Val::Px(110.0), flex_direction: FlexDirection::Column, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() },)).with_children(|c| {
                for i in 0..5 {
                    c.spawn((Node { height: Val::Px(if i == 2 { 3.0 } else { 7.0 }), width: Val::Px(if i == 2 { 14.0 } else { 7.0 }), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.75))));
                }
                c.spawn((Hud::Slope, Node { width: Val::Px(13.0), height: Val::Px(13.0), left: Val::Px(0.5), top: Val::Px(48.0), ..abs.clone() }, UiTransform::from_rotation(Rot2::degrees(45.0)), BackgroundColor(AMBER)));
            });
        });
        // 지하철: 노선 표시와 역 이름, 다음 열차
        c.spawn((Hud::Rail, Node { column_gap: Val::Px(15.0), display: Display::None, ..line(34.0) })).with_children(|c| {
            c.spawn((Hud::Badge, Node { min_width: Val::Px(50.0), height: Val::Px(50.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(WHITE))).with_child((Hud::BadgeText, txt(s, 2, 29.0, "", WHITE)));
            c.spawn(Node { align_items: AlignItems::FlexStart, ..col(0.0) }).with_children(|c| {
                c.spawn((Hud::RailBig, txt(s, 2, 32.0, "", WHITE)));
                c.spawn((Hud::RailSmall, txt(s, 0, 20.0, "", Color::srgba(1.0, 1.0, 1.0, 0.88))));
            });
        });
        c.spawn((Hud::Prompt, Node { column_gap: Val::Px(12.0), ..line(176.0) })).with_children(|c| {
            cap(c, s, "F", Hud::PromptKey);
            c.spawn((Hud::PromptText, txt(s, 1, 25.0, "", WHITE)));
        });
        c.spawn(line(226.0)).with_child((Hud::Toast, txt(s, 1, 25.0, "", WHITE)));
        c.spawn(line(134.0)).with_child((Hud::Hint, txt(s, 0, 23.0, "", WHITE)));
        c.spawn((Node { left: Val::Px(64.0), top: Val::Px(52.0), ..abs.clone() },)).with_child((Hud::Note, txt(s, 2, 46.0, "", WHITE)));
    });
    // 사진 화면 도움말
    commands.spawn((GlobalZIndex(6), line(34.0))).with_child((Hud::Help, txt(s, 0, 21.0, "", Color::srgba(1.0, 1.0, 1.0, 0.9))));
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Id {
    Continue,
    Walk,
    Car,
    Fly,
    Resume,
    Places,
    Map,
    World,
    Who,
    Settings,
    Photo,
    Title,
    Quit,
    Assist,
    Hour,
    Flow,
    Season,
    Weather,
    Quality,
    Scale,
    Rays,
    Blur,
    Full,
    Volume,
    Text,
    Sight,
    Shake,
    Hud,
    Mouse,
    Pad,
    Invert,
    Body,
    Back,
    Place(usize),
    Ride(usize),
}
pub struct Row {
    pub id: Id,
    pub label: String,
    pub value: Option<String>,
}
fn row(id: Id, label: &str) -> Row {
    Row { id, label: label.into(), value: None }
}
fn val(id: Id, label: &str, v: impl Into<String>) -> Row {
    Row { id, label: label.into(), value: Some(v.into()) }
}
pub fn clock(h: f32) -> String {
    let m = (h * 60.0).round() as i32 % 1440;
    format!("{} {}:{:02}", if m < 720 { "오전" } else { "오후" }, (m / 60 + 11) % 12 + 1, m % 60)
}
/// 입을 사람들: 자료의 차례를 고르기 좋게 옮긴다
pub const LOOKS: [(usize, &str); 14] = [(0, "분홍 셔츠"), (1, "갈색 점퍼"), (2, "회색 티셔츠"), (3, "검은 후드티"), (4, "남색 블라우스"), (5, "검은 바지 정장"), (6, "갈색 치마 정장"), (7, "줄무늬 반팔"), (8, "낚시 조끼"), (9, "하늘색 셔츠"), (10, "청재킷"), (11, "남색 티셔츠"), (12, "넥타이 정장"), (13, "검은 조끼")];

fn rows(s: Screen, save: &Save, p: &Player, c: &Climate) -> Vec<Row> {
    let on = |b: bool| if b { "켬" } else { "끔" };
    let pc = |v: f32| format!("{:.0}%", v * 100.0);
    let o = &save.opts;
    match s {
        Screen::Title => {
            let mut r = vec![];
            if save.last.is_some() {
                r.push(row(Id::Continue, "이어서 하기"));
            }
            r.extend([row(Id::Walk, "걷기"), row(Id::Car, "차"), row(Id::Fly, "비행기"), row(Id::Settings, "설정"), row(Id::Quit, "끝내기")]);
            r
        }
        Screen::Pause => vec![row(Id::Resume, "계속하기"), row(Id::Places, "동네로 이동"), row(Id::Map, "지도"), row(Id::World, "시간과 날씨"), row(Id::Who, "캐릭터"), row(Id::Photo, "사진"), row(Id::Settings, "설정"), row(Id::Title, "처음 화면으로")],
        Screen::World => vec![
            val(Id::Hour, "시각", clock(c.hour)),
            val(Id::Flow, "시간 흐름", match c.flow as i32 { 0 => "멈춤".into(), 1 => "실제와 같게".to_string(), k => format!("{k}배") }),
            val(Id::Season, "계절", SEASONS[c.season]),
            val(Id::Weather, "날씨", c.weather.name()),
            row(Id::Back, "돌아가기"),
        ],
        Screen::Who => vec![val(Id::Body, "캐릭터", LOOKS.iter().find(|l| l.0 == p.who).map_or("", |l| l.1)), row(Id::Back, "돌아가기")],
        Screen::Settings => vec![
            val(Id::Assist, "조작 도움", match p.assist { Assist::Easy => "쉬움", Assist::Standard => "표준", Assist::Real => "리얼" }),
            val(Id::Quality, "그래픽", ["낮음", "보통", "높음"][o.quality.min(2) as usize]),
            val(Id::Scale, "화면 해상도", if o.scale == 0 { "자동".into() } else { format!("{}%", o.scale) }),
            val(Id::Rays, "레이 트레이싱 반사", match (crate::rays::can(), o.rays, crate::rays::on()) {
                (false, ..) => "지원하지 않는 그래픽카드",
                (_, true, true) => "켬",
                (_, false, false) => "끔",
                (_, true, _) => "켬 (다시 시작하면 적용)",
                (_, false, _) => "끔 (다시 시작하면 적용)",
            }),
            val(Id::Full, "전체 화면", on(o.full)),
            val(Id::Volume, "소리", pc(o.volume)),
            val(Id::Text, "글자 크기", pc(o.text)),
            val(Id::Sight, "색각 보정", ["끔", "적색약", "녹색약", "청색약"][o.sight.min(3) as usize]),
            val(Id::Blur, "움직임 번짐", on(o.blur)),
            val(Id::Shake, "카메라 흔들림", on(o.shake)),
            val(Id::Hud, "운전·비행 표시", on(o.hud)),
            val(Id::Mouse, "마우스 감도", pc(o.mouse)),
            val(Id::Pad, "스틱 감도", pc(o.pad)),
            val(Id::Invert, "시점 위아래 뒤집기", on(o.invert)),
            row(Id::Back, "돌아가기"),
        ],
        Screen::Places => PLACES.iter().enumerate().map(|(i, q)| row(Id::Place(i), q.0)).collect(),
        Screen::Switch => RIDES.iter().enumerate().map(|(i, q)| row(Id::Ride(i), q)).collect(),
        _ => vec![],
    }
}
fn columns(s: Screen) -> usize {
    match s {
        Screen::Places => 6,
        Screen::Switch => 5,
        _ => 1,
    }
}

/// 마우스가 가리키는 자리 (물리 픽셀)
pub fn pointer(win: &Query<(&Window, &mut CursorOptions), With<PrimaryWindow>>) -> Option<Vec2> {
    win.iter().next().and_then(|w| w.0.physical_cursor_position())
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn control(time: Res<Time<Real>>, mut c: ResMut<Ctl>, mut ui: ResMut<Ui>, mut p: ResMut<Player>, mut save: ResMut<Save>, mut clim: ResMut<Climate>, map: Res<Map>, mut nav: ResMut<Nav>, mut cam: ResMut<CamState>, boxes: Query<(&RowUi, &ComputedNode, &UiGlobalTransform)>, mut win: Query<(&Window, &mut CursorOptions), With<PrimaryWindow>>, mut exit: MessageWriter<AppExit>, mut seen: Local<Vec2>) {
    let ui = &mut *ui;
    ui.age += time.delta_secs();
    // 놀이 중에는 커서를 숨기고 붙잡는다
    let at = pointer(&win);
    if let Ok((w, mut cur)) = win.single_mut() {
        let hold = matches!(ui.screen, Screen::Play | Screen::Photo) && w.focused && !save.off;
        let mode = if hold { CursorGrabMode::Locked } else { CursorGrabMode::None };
        if cur.grab_mode != mode {
            cur.grab_mode = mode;
        }
        let show = !hold && !c.pad;
        if cur.visible != show {
            cur.visible = show;
        }
        // 창을 벗어나면 스스로 멈춘다
        if !w.focused && ui.screen == Screen::Play && !save.off && ui.age > 1.0 && p.go.is_none() {
            ui.open(Screen::Pause);
        }
    }
    let pad = c.pad;
    let clear = |c: &mut Ctl| *c = Ctl { pad, ..default() };
    match ui.screen {
        Screen::Play => {
            if p.go.is_some() || p.veil > 0.6 {
                return;
            }
            let go = if c.menu { Some(Screen::Pause) } else if c.map { Some(Screen::Map) } else if c.teleport { Some(Screen::Places) } else if c.switch { Some(Screen::Switch) } else if c.photo { Some(Screen::Photo) } else { None };
            if let Some(s) = go {
                p.cues.push(Cue::Click);
                enter(ui, s, &p, &cam, &map);
                clear(&mut c);
            }
            return;
        }
        Screen::Map => return,
        Screen::Photo => {
            if c.back || c.menu || c.photo {
                ui.open(Screen::Play);
                p.cues.push(Cue::Click);
                clear(&mut c);
            } else if c.ok || c.click {
                if ui.shutter == 0 {
                    ui.shutter = 1;
                }
            }
            return;
        }
        _ => {}
    }
    let list = rows(ui.screen, &save, &p, &clim);
    let n = list.len();
    let k = columns(ui.screen);
    let was = ui.sel;
    // 마우스가 움직였을 때만 가리킨 줄을 고른다
    let mut on = None;
    if let Some(m) = at.filter(|_| !pad) {
        on = boxes.iter().find(|(_, b, t)| b.contains_point(**t, m)).map(|b| b.0.0);
        if m.distance(*seen) > 1.5 {
            *seen = m;
            if let Some(i) = on {
                ui.sel = i;
            }
        }
    }
    if c.nav.y != 0 && n > 0 {
        let t = ui.sel as i32 + c.nav.y * k as i32;
        ui.sel = if k == 1 { t.rem_euclid(n as i32) as usize } else if (0..n as i32).contains(&t) { t as usize } else { ui.sel };
    }
    if c.nav.x != 0 && k > 1 {
        ui.sel = (ui.sel as i32 + c.nav.x).rem_euclid(n as i32) as usize;
    }
    ui.sel = ui.sel.min(n.saturating_sub(1));
    if ui.sel != was {
        p.cues.push(Cue::Click);
    }
    let hit = (c.click && on.is_some()) || (c.ok && ui.age > 0.15);
    let id = list.get(ui.sel).map(|r| r.id);
    let step = if hit { 1 } else if k == 1 { c.nav.x } else { 0 };
    if (c.back || c.menu) && ui.screen != Screen::Title {
        let to = match ui.screen {
            Screen::Pause | Screen::Switch => Screen::Play,
            Screen::Places if ui.from == Screen::Play => Screen::Play,
            Screen::Settings if ui.from == Screen::Title => Screen::Title,
            _ => Screen::Pause,
        };
        save.store();
        ui.open(to);
        p.cues.push(Cue::Click);
        clear(&mut c);
        return;
    }
    let Some(id) = id else { return };
    if list[ui.sel].value.is_some() {
        if step != 0 {
            p.cues.push(Cue::Click);
            adjust(id, step, &mut save, &mut p, &mut clim);
        }
        return;
    }
    if !hit {
        return;
    }
    p.cues.push(Cue::Ok);
    clear(&mut c);
    let w = &map.0;
    let begin = |ui: &mut Ui, p: &mut Player, go: Go| {
        if !ui.started {
            p.veil = 0.0;
        }
        ui.started = true;
        ui.open(Screen::Play);
        p.go = Some(go);
    };
    let spot = |i: usize| w.from_latlon(PLACES[i].2, PLACES[i].3);
    match id {
        Id::Continue => {
            if let Some(l) = save.last.clone() {
                let high = l.y as f32 - w.height(l.x as f32, l.z as f32) > 30.0;
                let go = match l.mode {
                    Mode::Plane if high => Go::Air { pos: DVec3::new(l.x, l.y, l.z), yaw: l.yaw },
                    Mode::Plane => runway_near(w, l.x as f32, l.z as f32),
                    Mode::Walk => Go::Stand { x: l.x, z: l.z, yaw: l.yaw, pitch: -0.06 },
                    m => Go::Place { x: l.x, z: l.z, yaw: Some(l.yaw), mode: m },
                };
                begin(ui, &mut p, go);
            }
        }
        Id::Walk => {
            begin(ui, &mut p, visit(0, w, Mode::Walk));
        }
        Id::Car => {
            let q = w.from_latlon(37.52450, 126.92600);
            begin(ui, &mut p, Go::Place { x: q[0] as f64, z: q[1] as f64, yaw: Some(0.8), mode: Mode::Car });
        }
        Id::Fly => begin(ui, &mut p, Go::Runway(w.meta.runways[6].clone(), false)),
        Id::Resume => ui.open(Screen::Play),
        Id::Back => {
            save.store();
            ui.open(if ui.from == Screen::Title { Screen::Title } else { Screen::Pause });
        }
        Id::Places | Id::Map | Id::World | Id::Who | Id::Settings | Id::Photo => {
            let s = match id { Id::Places => Screen::Places, Id::Map => Screen::Map, Id::World => Screen::World, Id::Who => Screen::Who, Id::Photo => Screen::Photo, _ => Screen::Settings };
            enter(ui, s, &p, &cam, &map);
        }
        Id::Title => {
            let s = save.bypass_change_detection();
            s.take(&p, &clim);
            s.store();
            ui.started = false;
            ui.view += 1;
            nav.clear();
            (p.route, p.driver, p.pilot) = (None, None, None);
            ui.open(Screen::Title);
        }
        Id::Quit => {
            if save.last.is_some() {
                save.store();
            }
            exit.write(AppExit::Success);
        }
        Id::Place(i) => {
            let q = spot(i);
            let go = match p.mode {
                Mode::Plane if i >= 13 => runway_near(w, q[0], q[1]),
                m => visit(i, w, m),
            };
            nav.clear();
            (p.route, p.driver, p.pilot) = (None, None, None);
            ui.note = Some((PLACES[i].0.into(), -1.2));
            begin(ui, &mut p, go);
        }
        Id::Ride(i) => {
            ride(i, &mut p, w);
            cam.glide();
            ui.open(Screen::Play);
        }
        _ => {}
    }
}
fn enter(ui: &mut Ui, s: Screen, p: &Player, cam: &CamState, map: &Map) {
    if s == Screen::Pause {
        ui.area = area(map, p.pos());
    }
    if s == Screen::Photo {
        let f = cam.rot * Vec3::NEG_Z;
        ui.free = Free { pos: cam.pos, yaw: seoul_sim::heading(f), pitch: f.y.clamp(-1.0, 1.0).asin(), fov: 50.0, at: p.pos(), idle: 0.0 };
    }
    ui.open(s);
}
/// 가장 가까운 동 이름
pub fn area(map: &Map, q: DVec3) -> String {
    map.0.meta.places.iter().filter(|a| a.1 == "동").min_by(|a, b| ((a.2 as f64 - q.x).hypot(a.3 as f64 - q.z)).total_cmp(&(b.2 as f64 - q.x).hypot(b.3 as f64 - q.z))).map_or(String::new(), |a| a.0.clone())
}
/// 가장 가까운 활주로의 가까운 끝
pub fn runway_near(w: &seoul_world::World, x: f32, z: f32) -> Go {
    let d = |p: [f32; 2]| (p[0] - x).hypot(p[1] - z);
    let r = w.meta.runways.iter().min_by(|a, b| d(a.a).min(d(a.b)).total_cmp(&d(b.a).min(d(b.b)))).unwrap();
    let rev = d(r.b) < d(r.a) && r.w > 35.0;
    Go::Runway(r.clone(), rev)
}
/// 그 자리에서 탈것을 바꾼다.
/// 이름난 동네로 가는 길.
pub fn visit(i: usize, w: &seoul_world::World, mode: Mode) -> Go {
    let (a, q) = (PLACES[i], w.from_latlon(PLACES[i].2, PLACES[i].3));
    let (x, z, yaw) = (q[0] as f64, q[1] as f64, a.4.to_radians());
    match (mode, a.5) {
        (Mode::Walk, Some(p)) => Go::Stand { x, z, yaw, pitch: p.to_radians() },
        _ => Go::Place { x, z, yaw: Some(yaw), mode },
    }
}
fn ride(i: usize, p: &mut Player, w: &seoul_world::World) {
    let q = p.pos();
    let yaw = p.yaw();
    if (1..=3).contains(&i) {
        if p.kind != i - 1 {
            p.kind = i - 1;
            p.car = seoul_sim::car::Car::new(spec(p.kind), p.car.pos, p.car.yaw());
            if p.mode == Mode::Car {
                p.go = Some(Go::Place { x: q.x, z: q.z, yaw: Some(yaw), mode: Mode::Car });
                return;
            }
        } else if p.mode == Mode::Car {
            return;
        }
        p.go = Some(Go::Place { x: q.x, z: q.z, yaw: Some(yaw), mode: Mode::Car });
    } else if i == 0 && p.mode != Mode::Walk {
        p.go = Some(Go::Stand { x: q.x, z: q.z, yaw, pitch: -0.06 });
    } else if i == 4 && p.mode != Mode::Plane {
        p.go = Some(match w.runway_at(q.x as f32, q.z as f32) {
            Some(_) => runway_near(w, q.x as f32, q.z as f32),
            None => Go::Place { x: q.x, z: q.z, yaw: Some(yaw), mode: Mode::Plane },
        });
    }
}
fn adjust(id: Id, d: i32, save: &mut Save, p: &mut Player, c: &mut Climate) {
    let pick = |i: usize, n: usize| (i as i32 + d).rem_euclid(n as i32) as usize;
    let near = |list: &[f32], v: f32| {
        let i = (0..list.len()).min_by(|a, b| (list[*a] - v).abs().total_cmp(&(list[*b] - v).abs())).unwrap();
        list[pick(i, list.len())]
    };
    let o = &mut save.opts;
    match id {
        Id::Assist => p.assist = [Assist::Easy, Assist::Standard, Assist::Real][pick(p.assist as usize, 3)],
        Id::Hour => c.hour = ((c.hour * 2.0).round() / 2.0 + d as f32 * 0.5).rem_euclid(24.0),
        Id::Flow => c.flow = near(&[0.0, 1.0, 10.0, 30.0, 60.0, 180.0], c.flow),
        Id::Season => c.season = pick(c.season, 4),
        Id::Weather => {
            c.weather = Weather::ALL[pick(Weather::ALL.iter().position(|w| *w == c.weather).unwrap_or(0), 5)];
            c.settle();
        }
        Id::Quality => o.quality = pick(o.quality as usize, 3) as u8,
        Id::Scale => {
            const LIST: [u8; 7] = [0, 50, 60, 70, 80, 90, 100];
            o.scale = LIST[pick(LIST.iter().position(|v| *v == o.scale).unwrap_or(0), LIST.len())];
        }
        Id::Rays => o.rays = !o.rays && crate::rays::can(),
        Id::Full => o.full = !o.full,
        Id::Volume => o.volume = near(&[0.0, 0.2, 0.4, 0.6, 0.8, 1.0], o.volume),
        Id::Text => o.text = near(&[0.85, 1.0, 1.15, 1.3, 1.5], o.text),
        Id::Sight => o.sight = pick(o.sight as usize, 4) as u8,
        Id::Shake => o.shake = !o.shake,
        Id::Blur => o.blur = !o.blur,
        Id::Hud => o.hud = !o.hud,
        Id::Mouse => o.mouse = near(&[0.4, 0.6, 0.8, 1.0, 1.25, 1.5, 2.0], o.mouse),
        Id::Pad => o.pad = near(&[0.4, 0.6, 0.8, 1.0, 1.25, 1.5, 2.0], o.pad),
        Id::Invert => o.invert = !o.invert,
        Id::Body => {
            let i = LOOKS.iter().position(|l| l.0 == p.who).unwrap_or(0);
            p.who = LOOKS[pick(i, LOOKS.len())].0;
        }
        _ => {}
    }
    save.assist = p.assist;
}

/// 차림표를 여는 동안에는 도시의 시간도 멈춘다.
fn pace(ui: Res<Ui>, p: Res<Player>, mut v: ResMut<Time<Virtual>>, mut scale: ResMut<UiScale>, save: Res<Save>, win: Query<&Window, With<PrimaryWindow>>) {
    let run = matches!(ui.screen, Screen::Title | Screen::Play) || p.go.is_some() || p.veil > 0.0;
    if v.is_paused() == run {
        if run { v.unpause() } else { v.pause() }
    }
    if let Ok(w) = win.single() {
        let s = (w.height() / 1080.0).min(w.width() / 1700.0).max(0.4) * if ui.screen == Screen::Map { 1.0 } else { save.opts.text.min(w.width() / w.height() * 0.85) };
        if (scale.0 - s).abs() > 1e-3 {
            scale.0 = s;
        }
    }
}

/// 제목 화면의 배경: 살아 있는 서울을 천천히 훑는다. 위도, 경도, 높이, 방향, 기울기, 훑는 속도
const VIEWS: [(f64, f64, f32, f32, f32, f32); 4] = [
    (37.5345, 126.9300, 62.0, 172.0, -3.0, 0.9),
    (37.5085, 126.9991, 68.0, 352.0, -4.5, 0.8),
    (37.5560, 126.9790, 190.0, 8.0, -9.0, 1.1),
    (37.5190, 127.0830, 60.0, 112.0, 1.0, 0.8),
];
/// 첫 화면에서 천천히 옆으로 흐르는 카메라
fn drift(w: &seoul_world::World, view: usize, age: f32) -> (DVec3, Quat) {
    let v = VIEWS[view % VIEWS.len()];
    let q = w.from_latlon(v.0, v.1);
    let yaw = v.3.to_radians();
    let t = (age * 0.02).sin() * 60.0 * v.5;
    let at = DVec3::new(q[0] as f64 + (yaw.cos() * t) as f64, w.height(q[0], q[1]) as f64 + v.2 as f64 + (age * 0.05).sin() as f64 * 2.0, q[1] as f64 + (yaw.sin() * t) as f64);
    (at, Quat::from_euler(EulerRot::YXZ, -(yaw - t * 0.0011), v.4.to_radians(), 0.0))
}
#[cfg(test)]
mod tests {
    use super::*;
    /// 첫 화면을 오래 켜 두어도 카메라가 건물에 들어가거나 코앞을 가로막히지 않는다.
    #[test]
    fn title_views_are_clear() {
        let w = std::sync::Arc::new(seoul_world::World::load(&crate::gfx::assets_dir().join("world")).unwrap());
        let mut col = seoul_world::collide::Colliders::new(w.clone());
        let mut bad = vec![];
        for v in 0..VIEWS.len() {
            for s in 0..160 {
                let (at, rot) = drift(&w, v, s as f32 * 2.0);
                for x in [-0.55, -0.3, 0.0, 0.3, 0.55] {
                    let d = (rot * Vec3::new(x, 0.0, -1.0)).normalize();
                    let near = (0..30).map(|k| k as f32 * 3.0).find(|l| {
                        let p = at + (d * *l).as_dvec3();
                        col.ensure(p.x as f32, p.z as f32);
                        col.solid(p.x as f32, p.y as f32, p.z as f32)
                    });
                    if let Some(l) = near {
                        bad.push((v, s * 2, x, l));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "막히는 곳 {}: {:?}", bad.len(), &bad[..bad.len().min(12)]);
    }
}
fn scenery(time: Res<Time<Real>>, map: Res<Map>, mut ui: ResMut<Ui>, mut cam: ResMut<CamState>, mut eye: ResMut<Eye>, st: Res<Stream>, mut p: ResMut<Player>, mut col: ResMut<Col>) {
    p.ghost = ui.screen == Screen::Title;
    cam.dress = ui.screen == Screen::Who;
    if ui.screen != Screen::Title {
        return;
    }
    let (at, rot) = drift(&map.0, ui.view, ui.age);
    (cam.pos, cam.rot) = (at, rot);
    cam.fov = 48.0;
    *eye = Eye { pos: at, vel: Vec3::ZERO };
    col.0.ensure(at.x as f32, at.z as f32);
    let dt = time.delta_secs().min(0.05);
    if st.ready && ui.age > 0.3 {
        p.veil = (p.veil - dt * 0.7).max(0.0);
    } else {
        p.veil = 1.0;
    }
    ui.tips = 0;
}

/// 사진: 시간을 멈추고 자유롭게 구도를 잡는다.
#[allow(clippy::too_many_arguments)]
fn photo(mut commands: Commands, time: Res<Time<Real>>, c: Res<Ctl>, map: Res<Map>, mut ui: ResMut<Ui>, mut cam: ResMut<CamState>, mut eye: ResMut<Eye>, mut p: ResMut<Player>, col: Res<Col>) {
    if ui.screen != Screen::Photo {
        ui.shutter = 0;
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let ui = &mut *ui;
    let f = &mut ui.free;
    let moved = c.look.length() > 0.001 || c.stick.length() > 0.1 || c.zoom != 0.0;
    f.idle = if moved { 0.0 } else { f.idle + dt };
    let k = f.fov / 60.0;
    f.yaw = seoul_sim::wrap(f.yaw + c.look.x * k);
    f.pitch = (f.pitch - c.look.y * k).clamp(-1.5, 1.5);
    f.fov = (f.fov - c.zoom * 2.5 - (c.throttle - c.brake) * if c.pad { 40.0 * dt } else { 0.0 }).clamp(9.0, 95.0);
    let rot = Quat::from_euler(EulerRot::YXZ, -f.yaw, f.pitch, 0.0);
    let v = rot * Vec3::new(c.stick.x, 0.0, -c.stick.y) + Vec3::Y * (c.yaw + c.up as i32 as f32 * !c.pad as i32 as f32 - c.down as i32 as f32 * !c.pad as i32 as f32);
    let far = if p.mode == Mode::Plane { 400.0 } else { 90.0 };
    let mut q = f.pos + (v * dt * if p.mode == Mode::Plane { 40.0 } else { 7.0 }).as_dvec3();
    q = f.at + (q - f.at).clamp_length_max(far);
    let (x, z) = (q.x as f32, q.z as f32);
    q.y = q.y.max(col.0.ground(x, z, q.y as f32 + 0.3).y.max(if col.0.trench(x, z).is_some() { f32::MIN } else { map.0.height(x, z) }) as f64 + 0.25);
    if col.0.push_out(x, z, q.y as f32 - 0.1, 0.2, 0.2).is_none() {
        f.pos = q;
    }
    (cam.pos, cam.rot, cam.fov) = (f.pos, rot, f.fov);
    *eye = Eye { pos: f.pos, vel: Vec3::ZERO };
    if ui.shutter > 0 {
        ui.shutter += 1;
        if ui.shutter == 4 {
            p.cues.push(Cue::Shutter);
            if let Some(d) = pictures() {
                let _ = std::fs::create_dir_all(&d);
                let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs());
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(d.join(format!("seoul_{n}.png"))));
                ui.say("사진 폴더에 저장했습니다");
            }
        }
        if ui.shutter > 8 {
            ui.shutter = 0;
        }
    }
}

/// 차림표를 그린다. 내용이 바뀔 때만 다시 만든다.
#[allow(clippy::too_many_arguments)]
fn menu(mut commands: Commands, mut ui: ResMut<Ui>, skin: Res<Skin>, save: Res<Save>, p: Res<Player>, c: Res<Climate>, ctl: Res<Ctl>, old: Query<Entity, With<MenuRoot>>) {
    let list = rows(ui.screen, &save, &p, &c);
    let sig = format!("{:?}{}{}", ui.screen, ctl.pad, list.iter().map(|r| format!("{}{:?}", r.label, r.value)).collect::<String>());
    if sig == ui.sig {
        return;
    }
    ui.sig = sig;
    old.iter().for_each(|e| commands.entity(e).despawn());
    if list.is_empty() {
        return;
    }
    let s = &*skin;
    let full = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() };
    let shade = |a: f32, angle: f32, reach: f32| BackgroundGradient::from(LinearGradient { angle, stops: vec![ColorStop::percent(Color::srgba(0.02, 0.035, 0.06, a), 0.0), ColorStop::percent(Color::srgba(0.02, 0.035, 0.06, a * 0.55), reach * 0.5), ColorStop::percent(Color::srgba(0.02, 0.035, 0.06, 0.0), reach)], ..default() });
    let key = |a: &'static str, b: &'static str| if ctl.pad { b } else { a };
    match ui.screen {
        Screen::Places | Screen::Switch => {
            let wide = ui.screen == Screen::Places;
            commands.spawn((MenuRoot, GlobalZIndex(30), Node { flex_direction: FlexDirection::Column, justify_content: if wide { JustifyContent::Center } else { JustifyContent::FlexEnd }, align_items: AlignItems::Center, padding: UiRect::bottom(Val::Px(if wide { 0.0 } else { 70.0 })), row_gap: Val::Px(26.0), ..full }, if wide { shade(0.86, LinearGradient::TO_TOP, 220.0) } else { shade(0.80, LinearGradient::TO_TOP, 60.0) })).with_children(|b| {
                b.spawn(txt(s, 2, if wide { 50.0 } else { 34.0 }, if wide { "어디로 갈까요?" } else { "무엇을 탈까요?" }, WHITE));
                let (cw, ch) = if wide { (250.0, 131.0) } else { (296.0, 157.0) };
                b.spawn(Node { width: Val::Px(if wide { 6.0 } else { 5.0 } * cw), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::Center, row_gap: Val::Px(18.0), ..default() }).with_children(|b| {
                    for (i, r) in list.iter().enumerate() {
                        let img = if wide { &s.places[i] } else { &s.rides[i] };
                        b.spawn((RowUi(i), Node { width: Val::Px(cw), flex_direction: FlexDirection::Column, padding: UiRect::horizontal(Val::Px(9.0)), row_gap: Val::Px(7.0), ..default() })).with_children(|b| {
                            let mut e = b.spawn((Card(i), Node { width: Val::Px(cw - 18.0), height: Val::Px(ch), border: UiRect::all(Val::Px(3.0)), border_radius: BorderRadius::all(Val::Px(12.0)), ..default() }, BorderColor::all(Color::NONE), BackgroundColor(Color::srgba(0.25, 0.32, 0.42, 0.5))));
                            if *img != Handle::default() {
                                e.insert(ImageNode::new(img.clone()));
                            }
                            b.spawn((RowText(i), txt(s, 1, 25.0, r.label.clone(), WHITE)));
                            if wide {
                                b.spawn((Node { margin: UiRect::top(Val::Px(-5.0)), ..default() }, txt(s, 0, 18.0, PLACES[i].1, Color::srgba(1.0, 1.0, 1.0, 0.68))));
                            }
                        });
                    }
                });
                b.spawn(txt(s, 0, 20.0, key("방향키로 고르고 Enter로 이동 · Esc 닫기", "Ⓐ 이동 · Ⓑ 닫기"), Color::srgba(1.0, 1.0, 1.0, 0.7)));
            });
        }
        k => {
            let title = k == Screen::Title;
            let (head, sub) = match k {
                Screen::Title => ("서울".to_string(), "걷고, 달리고, 날아오르는 도시".to_string()),
                Screen::Pause => (ui.area.clone(), format!("{} · {} · {}", SEASONS[c.season], clock(c.hour), c.weather.name())),
                Screen::World => ("시간과 날씨".into(), "고르는 대로 바로 바뀝니다".into()),
                Screen::Who => ("캐릭터".into(), "날씨에 따라 겉옷과 우산을 챙깁니다".into()),
                _ => ("설정".into(), String::new()),
            };
            let line = if list.len() > 10 { 49.0 } else { 58.0 };
            commands.spawn((MenuRoot, GlobalZIndex(30), Node { flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, padding: UiRect::left(Val::Px(118.0)), ..full }, shade(0.88, LinearGradient::TO_RIGHT, if title { 58.0 } else { 70.0 }))).with_children(|b| {
                b.spawn((Node { margin: UiRect::left(Val::Px(if title { -8.0 } else { -2.0 })), ..default() }, txt(s, 2, if title { 148.0 } else { 62.0 }, head, WHITE)));
                b.spawn((Node { margin: UiRect::bottom(Val::Px(if title { 46.0 } else { 34.0 })), ..default() }, txt(s, 0, if title { 27.0 } else { 23.0 }, sub, Color::srgba(1.0, 1.0, 1.0, 0.78))));
                for (i, r) in list.iter().enumerate() {
                    b.spawn((RowUi(i), Node { width: Val::Px(if r.value.is_some() { 640.0 } else { 380.0 }), height: Val::Px(line), align_items: AlignItems::Center, ..default() })).with_children(|b| {
                        b.spawn((RowBar(i), Node { width: Val::Px(5.0), height: Val::Px(28.0), margin: UiRect::right(Val::Px(18.0)), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(Color::NONE)));
                        b.spawn((RowText(i), Node { width: Val::Px(if r.value.is_some() { 330.0 } else { 340.0 }), ..default() }, txt(s, 1, if line > 50.0 { 33.0 } else { 28.0 }, r.label.clone(), WHITE)));
                        if let Some(v) = &r.value {
                            b.spawn((RowText(i), Node { width: Val::Px(16.0), ..default() }, txt(s, 0, 22.0, "‹", WHITE)));
                            b.spawn(Node { width: Val::Px(250.0), justify_content: JustifyContent::Center, ..default() }).with_child((RowText(i), TextLayout::new(Justify::Center, LineBreak::NoWrap), txt(s, 1, if line > 50.0 { 28.0 } else { 25.0 }, v.clone(), WHITE)));
                            b.spawn((RowText(i), txt(s, 0, 22.0, "›", WHITE)));
                        }
                    });
                }
                let foot = match k {
                    Screen::Title => format!("{} · {} · {}", SEASONS[c.season], clock((c.hour * 6.0).floor() / 6.0), c.weather.name()),
                    Screen::Settings => "쉬움은 차선·자세·착륙까지 도와주고, 리얼은 모든 도움을 끕니다".into(),
                    _ => String::new(),
                };
                if title {
                    b.spawn((Node { position_type: PositionType::Absolute, right: Val::Px(36.0), bottom: Val::Px(26.0), ..default() }, txt(s, 0, 15.0, "지도 자료 © OpenStreetMap 기여자", Color::srgba(1.0, 1.0, 1.0, 0.5))));
                }
                b.spawn((Node { margin: UiRect::top(Val::Px(30.0)), ..default() }, txt(s, 0, 20.0, foot, Color::srgba(1.0, 1.0, 1.0, 0.62))));
            });
        }
    }
}
#[allow(clippy::type_complexity)]
fn paint(ui: Res<Ui>, mut bars: Query<(&RowBar, &mut BackgroundColor)>, mut texts: Query<(&RowText, &Ink, &mut TextColor)>, mut cards: Query<(&Card, &mut BorderColor, &mut UiTransform), Without<RowText>>) {
    for (b, mut c) in &mut bars {
        c.set_if_neq(BackgroundColor(if b.0 == ui.sel { AMBER } else { Color::NONE }));
    }
    for (t, ink, mut c) in &mut texts {
        c.set_if_neq(TextColor(ink.0.with_alpha(ink.0.alpha() * if t.0 == ui.sel { 1.0 } else { 0.66 })));
    }
    for (k, mut b, mut t) in &mut cards {
        let on = k.0 == ui.sel;
        b.set_if_neq(BorderColor::all(if on { AMBER } else { Color::NONE }));
        t.set_if_neq(UiTransform::from_scale(Vec2::splat(if on { 1.035 } else { 1.0 })));
    }
}

fn veil(p: Res<Player>, mut q: Query<&mut BackgroundColor, With<Veil>>) {
    for mut c in &mut q {
        c.set_if_neq(BackgroundColor(Color::srgba(0.0, 0.0, 0.0, p.veil)));
    }
}

const WIND8: [&str; 8] = ["북", "북동", "동", "남동", "남", "남서", "서", "북서"];
pub fn far(m: f32) -> String {
    if m < 1000.0 { format!("{:.0} m", (m / 10.0).round() * 10.0) } else { format!("{:.1} km", m / 1000.0) }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn hud(time: Res<Time<Real>>, metro: (Res<crate::metro::Rail>, Res<Climate>), mut paint: Query<(&Hud, &mut BackgroundColor)>, mut ui: ResMut<Ui>, skin: Res<Skin>, save: Res<Save>, p: Res<Player>, nav: Res<Nav>, map: Res<Map>, ctl: Res<Ctl>, mut tx: Query<(&Hud, &mut Text, &mut TextColor, &mut TextShadow)>, mut nd: Query<(&Hud, &mut Node, Option<&mut ImageNode>, Option<&mut Visibility>), Without<Text>>, mut t: Local<f32>) {
    let dt = time.delta_secs().min(0.05);
    *t += dt;
    let ui = &mut *ui;
    let play = ui.screen == Screen::Play && p.go.is_none();
    for q in [&mut ui.toast, &mut ui.hint, &mut ui.note] {
        if let Some(q) = q {
            q.1 += dt;
        }
    }
    if ui.toast.as_ref().is_some_and(|q| q.1 > 3.4) {
        ui.toast = None;
    }
    if ui.note.as_ref().is_some_and(|q| q.1 > 4.0) {
        ui.note = None;
    }
    if ui.hint.as_ref().is_some_and(|q| q.1 > 7.0) {
        ui.hint = None;
        ui.wait = 2.5;
    }
    // 출력과 플랩은 바꾼 순간에만 알려 준다
    if p.mode == Mode::Plane && play {
        if (p.throttle - ui.was.0).abs() > 0.012 && p.pilot.is_none() {
            ui.toast = Some((format!("출력 {:.0}%", p.throttle * 100.0), 1.6));
        }
        if p.flaps != ui.was.1 && p.pilot.is_none() {
            ui.say(["플랩 접음", "플랩 절반", "플랩 모두 내림"][(p.flaps * 2.0).round() as usize]);
        }
    }
    ui.was = (p.throttle, p.flaps);
    let fade = |a: f32, end: f32| (a * 3.0).min((end - a) * 2.0).clamp(0.0, 1.0);
    let show = save.opts.hud;
    let v = p.vel();
    let pos = p.pos();
    // 다음 방향
    let mut turn: Option<(Handle<Image>, bool, String, String)> = None;
    if p.mode == Mode::Plane {
        if let Some(d) = nav.dest {
            let to = Vec2::new(d[0] - pos.x as f32, d[1] - pos.z as f32);
            let a = seoul_sim::wrap(to.x.atan2(-to.y) - p.yaw());
            let ic = if a.abs() < 0.2 { &skin.ahead } else if a.abs() < 0.9 { &skin.slight } else if a.abs() < 2.4 { &skin.turn } else { &skin.back };
            turn = Some((ic.clone(), a < 0.0, far(to.length()), nav.name.clone()));
        }
    } else if let Some(r) = &p.route {
        let s = p.route_s;
        turn = Some(match r.turns.iter().find(|t| t.s > s + 1.0) {
            Some(t) => {
                let ic = if t.angle.abs() > 2.7 { &skin.back } else if t.angle.abs() > 0.75 { &skin.turn } else { &skin.slight };
                (ic.clone(), t.angle < 0.0, far(t.s - s), map.0.name(t.name).to_string())
            }
            None => (skin.goal.clone(), false, far(r.length() - s), nav.name.clone()),
        });
    } else if nav.busy() {
        turn = Some((skin.ahead.clone(), false, "길 찾는 중".into(), nav.name.clone()));
    }
    let rail = if p.mode == Mode::Walk { metro.0.tell(p.walker.pos, metro.1.clock) } else { None };
    if let Some(r) = &rail {
        for (h, mut b) in &mut paint {
            if *h == Hud::Badge {
                b.set_if_neq(BackgroundColor(Color::srgb_u8(r.color[0], r.color[1], r.color[2])));
            }
        }
    }
    let air = p.mode == Mode::Plane;
    let glide = p.plane.guide.as_ref().filter(|_| air && !p.plane.on_ground && p.assist == Assist::Easy).and_then(|r| Glide::of(&p.plane, r).map(|g| (g, r))).filter(|(g, _)| g.dist > -150.0);
    let low = air && !p.plane.on_ground && p.plane.agl < 90.0 && v.y < -7.0 && p.plane.airborne_time > 6.0;
    let warn = if air && p.plane.stall { "실속 · 기수를 낮추고 출력을 올리세요" } else if low { "지면 접근 · 기수를 올리세요" } else { "" };
    let set = |h: Hud, node: &mut Node, on: bool| {
        let _ = h;
        let d = if on { Display::Flex } else { Display::None };
        if node.display != d {
            node.display = d;
        }
    };
    for (h, mut n, img, vis) in &mut nd {
        match h {
            Hud::Root => {
                if let Some(mut vis) = vis {
                    vis.set_if_neq(if play || ui.toast.is_some() && ui.screen == Screen::Photo { Visibility::Visible } else { Visibility::Hidden });
                }
            }
            Hud::Drive => {
                set(*h, &mut n, show && play && (p.mode == Mode::Car && !p.first || turn.is_some() && glide.is_none()));
                // 계기판이 보이는 1인칭과 비행 중에는 방향만 위쪽에
                let (a, b) = if air || p.mode == Mode::Car && p.first { (Val::Px(46.0), Val::Auto) } else { (Val::Auto, Val::Px(38.0)) };
                if n.top != a {
                    (n.top, n.bottom) = (a, b);
                }
            }
            Hud::Meter => set(*h, &mut n, p.mode == Mode::Car && !p.first),
            Hud::Fly => set(*h, &mut n, show && air && !p.first && play),
            Hud::Turn => set(*h, &mut n, turn.is_some()),
            Hud::TurnIcon => {
                if let (Some(mut i), Some(t)) = (img, &turn) {
                    if i.image != t.0 || i.flip_x != t.1 {
                        (i.image, i.flip_x) = (t.0.clone(), t.1);
                    }
                }
            }
            Hud::Land => set(*h, &mut n, glide.is_some() && play),
            Hud::Loc => {
                if let Some((g, _)) = &glide {
                    let l = Val::Px(93.0 - (g.off / (12.0 + g.dist.max(0.0) * 0.045)).clamp(-1.0, 1.0) * 90.0);
                    if n.left != l {
                        n.left = l;
                    }
                }
            }
            Hud::Slope => {
                if let Some((g, _)) = &glide {
                    let l = Val::Px(48.0 + (g.high / (6.0 + g.dist.max(0.0) * 0.022)).clamp(-1.0, 1.0) * 48.0);
                    if n.top != l {
                        n.top = l;
                    }
                }
            }
            Hud::Prompt => set(*h, &mut n, play && p.near.is_some()),
            Hud::Rail => set(*h, &mut n, show && play && rail.is_some() && p.veil < 0.5),
            _ => {}
        }
    }
    for (h, mut x, mut col, mut sh) in &mut tx {
        let mut put = |s: String| {
            if x.0 != s {
                x.0 = s;
            }
        };
        let mut alpha = None;
        match h {
            Hud::Speed => put(if p.mode == Mode::Walk { String::new() } else { format!("{:.0}", p.car.speed().abs() * 3.6) }),
            Hud::Gear => put(if p.mode == Mode::Car && p.assist == Assist::Real { match p.car.gear { 0 => if p.car.speed() < -0.2 { "R".into() } else { "N".into() }, g => format!("{g}단") } } else { String::new() }),
            Hud::TurnDist => put(turn.as_ref().map_or(String::new(), |t| t.2.clone())),
            Hud::TurnName => put(turn.as_ref().map_or(String::new(), |t| t.3.clone())),
            Hud::Air => put(format!("{:.0}", p.plane.airspeed * 3.6)),
            Hud::Alt => put(format!("{:.0}", (pos.y as f32).max(0.0))),
            Hud::Head => put(format!("{:03.0}°", p.yaw().to_degrees().rem_euclid(360.0).round() % 360.0)),
            Hud::HeadName => put(WIND8[((p.yaw().to_degrees().rem_euclid(360.0) + 22.5) / 45.0) as usize % 8].into()),
            Hud::Warn => {
                put(warn.into());
                alpha = Some(if (*t * 3.0).fract() < 0.7 { 1.0 } else { 0.35 });
            }
            Hud::BadgeText => put(rail.as_ref().map_or(String::new(), |r| r.badge.clone())),
            Hud::RailBig => put(rail.as_ref().map_or(String::new(), |r| r.big.clone())),
            Hud::RailSmall => put(rail.as_ref().map_or(String::new(), |r| r.small.clone())),
            Hud::PromptKey => put(if ctl.pad { "Y".into() } else { "F".into() }),
            Hud::PromptText => put(p.near.unwrap_or("").into()),
            Hud::LandName => put(glide.as_ref().map_or(String::new(), |(g, r)| format!("{} {}", r.airport, far(g.dist.max(0.0))))),
            Hud::Toast => {
                put(ui.toast.as_ref().map_or(String::new(), |q| q.0.clone()));
                alpha = ui.toast.as_ref().map(|q| fade(q.1, 3.4));
            }
            Hud::Hint => {
                put(ui.hint.as_ref().map_or(String::new(), |q| q.0.clone()));
                alpha = ui.hint.as_ref().map(|q| fade(q.1, 7.0));
            }
            Hud::Note => {
                put(ui.note.as_ref().map_or(String::new(), |q| q.0.clone()));
                alpha = ui.note.as_ref().map(|q| fade(q.1, 4.0));
            }
            Hud::Help => put(if ui.screen == Screen::Photo && ui.shutter == 0 && ui.free.idle < 6.0 { if ctl.pad { "왼쪽 스틱 이동 · 오른쪽 스틱 방향 · LT RT 화각 · LB RB 높이 · Ⓐ 찍기 · Ⓑ 닫기".into() } else { "WASD 이동 · 마우스 방향 · 휠 화각 · Q E 높이 · 왼쪽 단추 찍기 · Esc 닫기".into() } } else { String::new() }),
            _ => {}
        }
        if let Some(a) = alpha {
            col.set_if_neq(TextColor(col.0.with_alpha(a)));
            let k = sh.color.with_alpha(0.55 * a);
            if sh.color != k {
                sh.color = k;
            }
        }
    }
}

/// 처음 하는 일에만 한 줄씩 알려 준다.
fn tips(time: Res<Time<Real>>, mut ui: ResMut<Ui>, mut save: ResMut<Save>, p: Res<Player>, ctl: Res<Ctl>, mut was: Local<Option<(Mode, bool)>>, mut slow: Local<(f32, f32)>) {
    if save.off {
        return;
    }
    // 탈것이 바뀌거나 땅을 떠나면 앞의 안내는 거둔다
    let now = Some((p.mode, p.mode == Mode::Plane && p.plane.on_ground));
    if *was != now {
        *was = now;
        ui.hint = None;
        ui.queue.clear();
        ui.wait = 1.0;
    }
    if ui.screen != Screen::Play || p.go.is_some() || p.veil > 0.1 {
        return;
    }
    let ui = &mut *ui;
    // 그림이 오래 느리면(초당 34장 아래로 12초) 낮추는 길을 한 번 알려 준다
    slow.0 += (time.delta_secs().min(0.2) - slow.0) * 0.02;
    slow.1 = if slow.0 > 1.0 / 34.0 && save.opts.quality > 0 { slow.1 + time.delta_secs().min(0.2) } else { 0.0 };
    ui.area_t += time.delta_secs();
    ui.wait -= time.delta_secs();
    let mut ask = |k: &'static str, kb: &str, pad: &str| {
        if !save.seen.iter().any(|s| s == k) && !ui.queue.iter().any(|q| q.0 == k) {
            ui.queue.push((k, if ctl.pad { pad } else { kb }.to_string()));
        }
    };
    if slow.1 > 12.0 {
        ask("slow", "화면이 끊기면 Esc 메뉴의 설정에서 그래픽을 낮춰 보세요", "화면이 끊기면 Menu의 설정에서 그래픽을 낮춰 보세요");
    }
    match p.mode {
        Mode::Walk => {
            ask("walk", "WASD로 걷고 마우스로 둘러봅니다 · Shift 달리기", "왼쪽 스틱으로 걷고 오른쪽 스틱으로 둘러봅니다 · RB 달리기");
            ask("ride", "Tab을 누르면 차나 비행기로 바꿔 탑니다 · V 시점 바꾸기", "방향 단추 왼쪽을 누르면 차나 비행기로 바꿔 탑니다 · 오른쪽 스틱을 누르면 시점 바꾸기");
            ask("move", "T 원하는 동네로 이동 · M 지도 · P 사진", "방향 단추 오른쪽 동네로 이동 · View 지도 · 방향 단추 아래 사진");
        }
        Mode::Car => {
            ask("car", "W로 가고 S로 멈춥니다 · Space 사이드 브레이크 · F 내리기", "RT로 가고 LT로 멈춥니다 · Ⓐ 사이드 브레이크 · Ⓨ 내리기");
            ask("route", "M 지도에서 목적지를 고르면 길 안내와 자동 주행을 씁니다", "View 지도에서 목적지를 고르면 길 안내와 자동 주행을 씁니다");
        }
        Mode::Plane if p.plane.on_ground => {
            ask("takeoff", "Shift로 출력을 끝까지 올리고, 속도 100을 넘으면 S로 기수를 듭니다", "RT로 출력을 끝까지 올리고, 속도 100을 넘으면 왼쪽 스틱을 당깁니다");
        }
        Mode::Plane => {
            ask("fly", "A D로 기울여 돌고 W S로 내려가고 올라갑니다 · Shift Ctrl 출력", "왼쪽 스틱으로 조종하고 RT LT로 출력을 바꿉니다");
            if p.air_time > 40.0 {
                ask("land", "활주로 쪽으로 다가가면 내려가는 길을 화면 위에 알려 줍니다 · G 플랩", "활주로 쪽으로 다가가면 내려가는 길을 화면 위에 알려 줍니다 · Ⓧ 플랩");
            }
        }
    }
    if ui.hint.is_none() && ui.wait <= 0.0 && !ui.queue.is_empty() {
        let (k, s) = ui.queue.remove(0);
        ui.hint = Some((s, 0.0));
        save.bypass_change_detection().seen.push(k.into());
    }
    if ui.hint.is_none() && ui.queue.len() > 3 {
        ui.queue.truncate(3);
    }
}
