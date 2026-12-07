use bevy::prelude::*;

pub const PITCH_LIMIT: f32 = 1.54;
pub const MIN_DISTANCE: f32 = 0.25;
pub const MAX_DISTANCE: f32 = 3_000.0;
pub const MIN_FLY_SPEED: f32 = 0.5;
pub const MAX_FLY_SPEED: f32 = 60.0;

#[derive(Component)]
pub struct EditorCamera3d;

#[derive(Component)]
pub struct EditorCamera2d;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CameraPreset {
    Perspective,
    Top,
    Front,
    Right,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct FlyInput {
    pub forward: f32,
    pub right: f32,
    pub up: f32,
    pub fast: bool,
    pub slow: bool,
}

impl FlyInput {
    pub fn speed_multiplier(&self) -> f32 {
        if self.fast {
            2.5
        } else if self.slow {
            0.3
        } else {
            1.0
        }
    }
}

#[derive(Clone, Debug)]
pub struct CameraRig {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub target: Vec3,
    pub fly_speed: f32,
    pub sensitivity: f32,
    pub zoom_2d: f32,
    pub pan_2d: Vec2,
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            yaw: 0.65,
            pitch: -0.45,
            distance: 7.5,
            target: Vec3::ZERO,
            fly_speed: 6.0,
            sensitivity: 0.005,
            zoom_2d: 1.0,
            pan_2d: Vec2::ZERO,
        }
    }
}

impl CameraRig {
    pub fn rotation(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0)
    }

    pub fn forward(&self) -> Vec3 {
        self.rotation() * Vec3::NEG_Z
    }

    pub fn right(&self) -> Vec3 {
        self.rotation() * Vec3::X
    }

    pub fn up(&self) -> Vec3 {
        self.rotation() * Vec3::Y
    }

    pub fn eye_position(&self) -> Vec3 {
        self.target + self.rotation() * Vec3::new(0.0, 0.0, self.distance.max(MIN_DISTANCE))
    }

    pub fn freelook_rotate(&mut self, delta: Vec2) {
        let eye = self.eye_position();
        self.yaw -= delta.x * self.sensitivity;
        self.pitch = (self.pitch - delta.y * self.sensitivity).clamp(-PITCH_LIMIT, PITCH_LIMIT);
        self.target = eye + self.forward() * self.distance.max(MIN_DISTANCE);
    }

    pub fn freelook_move(&mut self, input: FlyInput, dt: f32) {
        let dir = self.forward() * input.forward + self.right() * input.right + Vec3::Y * input.up;
        if dir.length_squared() > 0.0 {
            self.target += dir.normalize() * self.fly_speed * input.speed_multiplier() * dt;
        }
    }

    pub fn adjust_fly_speed(&mut self, scroll_y: f32) {
        let factor = 1.0 + (scroll_y * 0.002).clamp(-0.4, 0.4);
        self.fly_speed = (self.fly_speed * factor).clamp(MIN_FLY_SPEED, MAX_FLY_SPEED);
    }

    pub fn orbit_3d(&mut self, delta: Vec2) {
        self.yaw -= delta.x * self.sensitivity;
        self.pitch = (self.pitch - delta.y * self.sensitivity).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    }

    pub fn pan_3d(&mut self, delta: Vec2) {
        let scale = self.distance.max(MIN_DISTANCE) * 0.0015;
        self.target += (-self.right() * delta.x + self.up() * delta.y) * scale;
    }

    pub fn zoom_3d(&mut self, scroll_y: f32) {
        let factor = 1.0 - (scroll_y * 0.0015).clamp(-0.5, 0.5);
        self.distance = (self.distance * factor).clamp(MIN_DISTANCE, MAX_DISTANCE);
    }

    pub fn focus_on(&mut self, point: Vec3, radius: f32) {
        self.target = point;
        self.distance = (radius * 2.5).clamp(1.5, 100.0);
    }

    pub fn set_preset(&mut self, preset: CameraPreset) {
        match preset {
            CameraPreset::Perspective => {
                self.yaw = 0.65;
                self.pitch = -0.45;
            }
            CameraPreset::Top => {
                self.yaw = 0.0;
                self.pitch = -PITCH_LIMIT;
            }
            CameraPreset::Front => {
                self.yaw = 0.0;
                self.pitch = 0.0;
            }
            CameraPreset::Right => {
                self.yaw = std::f32::consts::FRAC_PI_2;
                self.pitch = 0.0;
            }
        }
    }

    pub fn tick_turntable(&mut self, dt: f32) {
        self.yaw += dt * 0.55;
    }

    pub fn zoom_2d_by(&mut self, scroll_y: f32) {
        let factor = 1.0 + (scroll_y * 0.0015).clamp(-0.5, 0.5);
        self.zoom_2d = (self.zoom_2d * factor).clamp(0.05, 20.0);
    }

    pub fn pan_2d_by(&mut self, delta: Vec2) {
        let z = self.zoom_2d.max(0.05);
        self.pan_2d.x -= delta.x / z;
        self.pan_2d.y += delta.y / z;
    }

    pub fn move_2d(&mut self, dir: Vec2, dt: f32) {
        if dir.length_squared() > 0.0 {
            self.pan_2d += dir.normalize() * (420.0 / self.zoom_2d.max(0.05)) * dt;
        }
    }

    pub fn reset_2d(&mut self) {
        self.zoom_2d = 1.0;
        self.pan_2d = Vec2::ZERO;
    }
}

pub fn ray_aabb_hit(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let mut tmin = 0.0_f32;
    let mut tmax = f32::INFINITY;

    for axis in 0..3 {
        let o = origin[axis];
        let d = dir[axis];
        let lo = min[axis];
        let hi = max[axis];

        if d.abs() < 1e-8 {
            if o < lo || o > hi {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t1 = (lo - o) * inv;
            let mut t2 = (hi - o) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }

    Some(tmin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn freelook_rotate_keeps_eye_position_fixed() {
        let mut rig = CameraRig::default();
        let eye_before = rig.eye_position();
        rig.freelook_rotate(Vec2::new(120.0, -45.0));
        let eye_after = rig.eye_position();
        assert!((eye_before - eye_after).length() < 1e-4);
    }

    #[test]
    fn freelook_move_moves_along_camera_basis() {
        let mut rig = CameraRig {
            yaw: 0.0,
            pitch: 0.0,
            fly_speed: 10.0,
            ..default()
        };
        let start = rig.target;
        rig.freelook_move(
            FlyInput {
                forward: 1.0,
                right: 0.0,
                up: 0.0,
                fast: false,
                slow: false,
            },
            0.5,
        );
        assert!((rig.target - (start + Vec3::NEG_Z * 5.0)).length() < 1e-4);
    }

    #[test]
    fn orbit_preserves_target_and_distance() {
        let mut rig = CameraRig::default();
        let target_before = rig.target;
        let dist_before = rig.distance;
        rig.orbit_3d(Vec2::new(80.0, 30.0));
        assert_eq!(rig.target, target_before);
        assert_eq!(rig.distance, dist_before);
        assert!((rig.eye_position() - rig.target).length() - dist_before < 1e-4);
    }

    #[test]
    fn pan_moves_in_camera_plane() {
        let mut rig = CameraRig {
            yaw: 0.0,
            pitch: 0.0,
            distance: 10.0,
            ..default()
        };
        rig.pan_3d(Vec2::new(100.0, 0.0));
        assert!(rig.target.x < 0.0);
        assert!(rig.target.y.abs() < 1e-6);
        assert!(rig.target.z.abs() < 1e-6);
    }

    #[test]
    fn ray_aabb_hit_front_miss_and_behind() {
        let min = Vec3::splat(-1.0);
        let max = Vec3::splat(1.0);
        let hit = ray_aabb_hit(Vec3::new(0.0, 0.0, 5.0), Vec3::NEG_Z, min, max);
        assert!((hit.unwrap() - 4.0).abs() < 1e-4);

        let miss = ray_aabb_hit(Vec3::new(3.0, 0.0, 5.0), Vec3::NEG_Z, min, max);
        assert!(miss.is_none());

        let behind = ray_aabb_hit(Vec3::new(0.0, 0.0, -5.0), Vec3::NEG_Z, min, max);
        assert!(behind.is_none());
    }

    #[test]
    fn zoom_2d_clamps_within_bounds() {
        let mut rig = CameraRig::default();
        for _ in 0..50 {
            rig.zoom_2d_by(500.0);
        }
        assert!((rig.zoom_2d - 20.0).abs() < 1e-4);
        for _ in 0..100 {
            rig.zoom_2d_by(-500.0);
        }
        assert!((rig.zoom_2d - 0.05).abs() < 1e-4);
    }
}
