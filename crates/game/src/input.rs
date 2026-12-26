//! 조작: 게임패드를 먼저 생각하고, 키보드와 마우스도 같은 뜻으로 옮긴다.
use bevy::{input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll}, prelude::*};

#[derive(Resource, Default, Clone, Debug)]
pub struct Ctl {
    /// 걷기 방향 / 조종간 (오른쪽 +, 앞 +)
    pub stick: Vec2,
    /// 시선 이동 (라디안)
    pub look: Vec2,
    pub zoom: f32,
    pub throttle: f32,
    pub brake: f32,
    pub yaw: f32,
    pub run: bool,
    pub jump: bool,
    pub hand: bool,
    pub horn: bool,
    pub up: bool,
    pub down: bool,
    pub enter: bool,
    pub view: bool,
    pub lights: bool,
    pub flaps: bool,
    pub reset: bool,
    pub sit: bool,
    pub blink: i8,
    pub map: bool,
    pub teleport: bool,
    pub switch: bool,
    pub photo: bool,
    pub menu: bool,
    pub ok: bool,
    pub back: bool,
    pub tab: i8,
    /// 메뉴 이동 (오른쪽 +, 아래 +)
    pub nav: IVec2,
    pub pad: bool,
    pub click: bool,
}

#[derive(Default)]
pub struct Hold {
    dir: IVec2,
    t: f32,
    steer: f32,
    pitch: f32,
}
#[derive(Resource)]
pub struct Sense {
    pub mouse: f32,
    pub pad: f32,
    pub invert: bool,
}
impl Default for Sense {
    fn default() -> Self {
        Sense { mouse: 1.0, pad: 1.0, invert: false }
    }
}
/// 자동 시험이나 시연이 조작을 대신할 때 켠다.
#[derive(Resource, Default)]
pub struct Script(pub Option<Ctl>);

pub struct InputPlugin;
impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ctl>().init_resource::<Sense>().init_resource::<Script>().add_systems(PreUpdate, read.after(bevy::input::InputSystems));
    }
}

fn curve(v: Vec2, dead: f32) -> Vec2 {
    let l = v.length();
    if l < dead { Vec2::ZERO } else { v / l * ((l - dead) / (1.0 - dead)).min(1.0) }
}

#[allow(clippy::too_many_arguments)]
pub fn read(time: Res<Time<Real>>, k: Res<ButtonInput<KeyCode>>, m: Res<ButtonInput<MouseButton>>, mv: Res<AccumulatedMouseMotion>, sc: Res<AccumulatedMouseScroll>, pads: Query<&Gamepad>, sense: Res<Sense>, script: Res<Script>, cur: Query<&bevy::window::CursorOptions>, mut c: ResMut<Ctl>, mut h: Local<Hold>) {
    use KeyCode::*;
    let dt = time.delta_secs().min(0.05);
    let was = c.pad;
    *c = Ctl { pad: was, ..default() };
    if let Some(s) = &script.0 {
        *c = s.clone();
        return;
    }
    let ax = |a: &[KeyCode], b: &[KeyCode]| a.iter().any(|x| k.pressed(*x)) as i32 as f32 - b.iter().any(|x| k.pressed(*x)) as i32 as f32;
    let raw = Vec2::new(ax(&[KeyD, ArrowRight], &[KeyA, ArrowLeft]), ax(&[KeyW, ArrowUp], &[KeyS, ArrowDown]));
    // 자판은 켜짐·꺼짐뿐이라 부드럽게 따라간다
    let ease = |v: &mut f32, t: f32, up: f32, dn: f32| {
        let r = if t == 0.0 || t * *v < 0.0 { dn } else { up };
        *v += (t - *v).clamp(-r * dt, r * dt);
    };
    ease(&mut h.steer, raw.x, 2.6, 5.5);
    ease(&mut h.pitch, raw.y, 2.6, 5.0);
    c.stick = Vec2::new(h.steer, h.pitch);
    if raw != Vec2::ZERO && raw.length() > 1.0 {
        c.stick = c.stick.clamp_length_max(1.0);
    }
    c.throttle = k.pressed(KeyW).max(k.pressed(ArrowUp)) as i32 as f32;
    c.brake = k.pressed(KeyS).max(k.pressed(ArrowDown)) as i32 as f32;
    c.yaw = ax(&[KeyE], &[KeyQ]);
    let locked = cur.iter().any(|c| c.grab_mode != bevy::window::CursorGrabMode::None);
    if locked || m.pressed(MouseButton::Right) {
        c.look = mv.delta * 0.0022 * sense.mouse;
    }
    c.zoom = sc.delta.y;
    c.run = k.pressed(ShiftLeft);
    c.jump = k.just_pressed(Space);
    c.hand = k.pressed(Space);
    c.horn = k.pressed(KeyH);
    c.up = k.pressed(ShiftLeft);
    c.down = k.pressed(ControlLeft);
    c.enter = k.just_pressed(KeyF);
    c.view = k.just_pressed(KeyV);
    c.lights = k.just_pressed(KeyL);
    c.flaps = k.just_pressed(KeyG);
    c.reset = k.just_pressed(KeyR);
    c.sit = k.just_pressed(KeyC);
    c.blink = k.just_pressed(KeyX) as i8 - k.just_pressed(KeyZ) as i8;
    c.map = k.just_pressed(KeyM);
    c.teleport = k.just_pressed(KeyT);
    c.switch = k.just_pressed(Tab);
    c.photo = k.just_pressed(KeyP);
    c.menu = k.just_pressed(Escape);
    c.ok = k.any_just_pressed([Enter, NumpadEnter, Space]);
    c.back = k.just_pressed(Escape) || k.just_pressed(Backspace);
    c.tab = k.just_pressed(KeyE) as i8 - k.just_pressed(KeyQ) as i8;
    c.click = m.just_pressed(MouseButton::Left);
    let mut nav = IVec2::new(raw.x as i32, -raw.y as i32);
    if k.get_just_pressed().next().is_some() || m.get_just_pressed().next().is_some() || mv.delta.length() > 6.0 {
        c.pad = false;
    }
    for g in &pads {
        use GamepadButton::*;
        let l = curve(g.left_stick(), 0.14);
        let r = curve(g.right_stick(), 0.12);
        if l.length() > 0.3 || r.length() > 0.3 || g.get_just_pressed().next().is_some() {
            c.pad = true;
        }
        if l != Vec2::ZERO {
            c.stick = Vec2::new(l.x * l.x.abs().powf(0.35), l.y * l.y.abs().powf(0.35));
        }
        c.look += Vec2::new(r.x * r.length(), -r.y * r.length()) * 2.9 * dt * sense.pad;
        c.throttle = c.throttle.max(g.get(RightTrigger2).unwrap_or(0.0));
        c.brake = c.brake.max(g.get(LeftTrigger2).unwrap_or(0.0));
        c.yaw += g.pressed(RightTrigger) as i32 as f32 - g.pressed(LeftTrigger) as i32 as f32;
        c.run |= g.pressed(RightTrigger) || g.pressed(LeftThumb);
        c.jump |= g.just_pressed(South);
        c.hand |= g.pressed(South);
        c.horn |= g.pressed(West);
        c.up |= g.pressed(RightTrigger2);
        c.down |= g.pressed(LeftTrigger2);
        c.enter |= g.just_pressed(North);
        c.view |= g.just_pressed(RightThumb);
        c.flaps |= g.just_pressed(West);
        c.lights |= g.just_pressed(DPadUp);
        c.switch |= g.just_pressed(DPadLeft);
        c.teleport |= g.just_pressed(DPadRight);
        c.photo |= g.just_pressed(DPadDown);
        c.map |= g.just_pressed(Select);
        c.menu |= g.just_pressed(Start);
        c.ok |= g.just_pressed(South);
        c.back |= g.just_pressed(East);
        c.sit |= g.just_pressed(East);
        c.reset |= g.just_pressed(LeftThumb) && g.pressed(East);
        c.tab += g.just_pressed(RightTrigger) as i8 - g.just_pressed(LeftTrigger) as i8;
        c.zoom += (g.get(RightTrigger2).unwrap_or(0.0) - g.get(LeftTrigger2).unwrap_or(0.0)) * dt * 9.0;
        let d = IVec2::new(g.pressed(DPadRight) as i32 - g.pressed(DPadLeft) as i32, g.pressed(DPadDown) as i32 - g.pressed(DPadUp) as i32);
        nav += d;
        if l.length() > 0.55 {
            nav += if l.x.abs() > l.y.abs() { IVec2::new(l.x.signum() as i32, 0) } else { IVec2::new(0, -l.y.signum() as i32) };
        }
    }
    if sense.invert {
        c.look.y = -c.look.y;
    }
    c.yaw = c.yaw.clamp(-1.0, 1.0);
    // 메뉴 이동은 누르고 있으면 반복된다
    let nav = nav.clamp(IVec2::splat(-1), IVec2::ONE);
    if nav == h.dir && nav != IVec2::ZERO {
        h.t -= dt;
        if h.t <= 0.0 {
            h.t = 0.11;
            c.nav = nav;
        }
    } else {
        c.nav = nav;
        h.dir = nav;
        h.t = 0.38;
    }
}
