//! 차량·비행기·도보 물리. 엔진과 화면에 의존하지 않고, 같은 입력이면 같은 결과를 낸다.
//!
//! 좌표: x=동쪽, y=위, z=남쪽. 물체의 앞은 -z, 오른쪽은 +x.
pub mod autopilot;
pub mod car;
pub mod crowd;
pub mod driver;
pub mod plane;
pub mod traffic;
pub mod walk;

use glam::{DVec3, Vec3};
use seoul_world::collide::{Colliders, Ground, Surface};

/// 물리 계산이 세상에 묻는 것들. 시험에서는 평평한 땅으로 바꿔 끼운다.
pub trait Env {
    fn ground(&self, x: f32, z: f32, ref_y: f32) -> Ground;
    /// 바퀴가 닿을 면 (y=지금 닿아 있는 높이)
    fn road(&self, x: f32, z: f32, y: f32) -> Ground {
        self.ground(x, z, y)
    }
    fn push_out(&self, x: f32, z: f32, y: f32, h: f32, r: f32) -> Option<[f32; 2]>;
    /// 노면 마찰 배수: 마른 길 1, 비 0.72, 눈 0.35
    fn grip(&self) -> f32 {
        1.0
    }
    fn wind(&self) -> Vec3 {
        Vec3::ZERO
    }
}

pub struct CityEnv<'a> {
    pub col: &'a Colliders,
    pub grip: f32,
    pub wind: Vec3,
}
impl Env for CityEnv<'_> {
    fn ground(&self, x: f32, z: f32, ref_y: f32) -> Ground {
        self.col.ground(x, z, ref_y)
    }
    fn road(&self, x: f32, z: f32, y: f32) -> Ground {
        self.col.road(x, z, y)
    }
    fn push_out(&self, x: f32, z: f32, y: f32, h: f32, r: f32) -> Option<[f32; 2]> {
        self.col.push_out(x, z, y, h, r)
    }
    fn grip(&self) -> f32 {
        self.grip
    }
    fn wind(&self) -> Vec3 {
        self.wind
    }
}

/// 끝없이 평평한 땅 (시험용).
pub struct Flat {
    pub grip: f32,
    pub wind: Vec3,
}
impl Default for Flat {
    fn default() -> Self {
        Flat { grip: 1.0, wind: Vec3::ZERO }
    }
}
impl Env for Flat {
    fn ground(&self, _: f32, _: f32, _: f32) -> Ground {
        Ground { y: 0.0, normal: [0.0, 1.0, 0.0], surface: Surface::Road, deck: false }
    }
    fn push_out(&self, _: f32, _: f32, _: f32, _: f32, _: f32) -> Option<[f32; 2]> {
        None
    }
    fn grip(&self) -> f32 {
        self.grip
    }
    fn wind(&self) -> Vec3 {
        self.wind
    }
}

/// 보조 기능 단계.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum Assist {
    #[default]
    Easy,
    Standard,
    Real,
}

/// 움직이는 장애물 (다른 차, 기둥).
#[derive(Clone, Copy, Debug)]
pub struct Obstacle {
    pub pos: DVec3,
    pub vel: Vec3,
    pub radius: f32,
    pub mass: f32,
}

pub fn approach(v: f32, target: f32, step: f32) -> f32 {
    if (target - v).abs() <= step { target } else { v + step * (target - v).signum() }
}
/// -π~π 로 접은 각도.
pub fn wrap(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    let r = a.rem_euclid(t);
    if r > t * 0.5 { r - t } else { r }
}
/// 진행 방향(-z가 0, 동쪽이 +)의 나침반 각도.
pub fn heading(f: Vec3) -> f32 {
    f.x.atan2(-f.z)
}
