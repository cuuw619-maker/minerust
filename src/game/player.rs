use glam::Vec3;

use crate::engine::camera::Camera;
use crate::world::block::{BlockId, HOTBAR_BLOCKS};

pub const PLAYER_HALF_WIDTH: f32 = 0.3;
pub const PLAYER_HEIGHT: f32 = 1.8;
pub const PLAYER_EYE_HEIGHT: f32 = 1.62;

#[derive(Default)]
pub struct InputState {
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub sneak: bool,
}

pub struct Player {
    pub position: Vec3,
    pub velocity: Vec3,
    pub on_ground: bool,
    pub flying: bool,
    pub sprinting: bool,
    pub selected_slot: usize,
    pub hotbar: [BlockId; 9],
    pub bob_phase: f32,
    pub bob_strength: f32,
    pub current_fov_deg: f32,
}

impl Player {
    pub fn new(position: Vec3, base_fov_deg: f32) -> Self {
        Self {
            position,
            velocity: Vec3::ZERO,
            on_ground: false,
            flying: false,
            sprinting: false,
            selected_slot: 0,
            hotbar: HOTBAR_BLOCKS,
            bob_phase: 0.0,
            bob_strength: 0.0,
            current_fov_deg: base_fov_deg,
        }
    }

    pub fn eye_position(&self) -> Vec3 {
        self.position + Vec3::new(0.0, PLAYER_EYE_HEIGHT, 0.0)
    }

    pub fn selected_block(&self) -> BlockId {
        self.hotbar[self.selected_slot % self.hotbar.len()]
    }

    pub fn intersects_block(&self, bx: i32, by: i32, bz: i32) -> bool {
        let min_x = self.position.x - PLAYER_HALF_WIDTH;
        let max_x = self.position.x + PLAYER_HALF_WIDTH;
        let min_y = self.position.y;
        let max_y = self.position.y + PLAYER_HEIGHT;
        let min_z = self.position.z - PLAYER_HALF_WIDTH;
        let max_z = self.position.z + PLAYER_HALF_WIDTH;

        max_x > bx as f32
            && min_x < (bx + 1) as f32
            && max_y > by as f32
            && min_y < (by + 1) as f32
            && max_z > bz as f32
            && min_z < (bz + 1) as f32
    }

    pub fn update<F>(
        &mut self,
        dt: f32,
        input: &InputState,
        camera: &mut Camera,
        base_fov_deg: f32,
        view_bobbing: bool,
        is_solid: F,
    ) where
        F: Fn(i32, i32, i32) -> bool,
    {
        let dt = dt.min(0.05);

        // Stop sprinting if player stops holding forward
        if !input.forward {
            self.sprinting = false;
        }

        let mut wish_dir = Vec3::ZERO;
        let fwd = camera.forward_xz();
        let right = camera.right_xz();

        if input.forward {
            wish_dir += fwd;
        }
        if input.backward {
            wish_dir -= fwd;
        }
        if input.right {
            wish_dir += right;
        }
        if input.left {
            wish_dir -= right;
        }
        if wish_dir.length_squared() > 0.0 {
            wish_dir = wish_dir.normalize();
        }

        let target_speed = if self.flying {
            if self.sprinting { 18.0 } else { 10.5 }
        } else if self.sprinting {
            7.4
        } else if input.sneak {
            2.4
        } else {
            4.8
        };

        // Smooth acceleration + sliding friction on XZ
        let target_vx = wish_dir.x * target_speed;
        let target_vz = wish_dir.z * target_speed;

        let accel = if self.flying {
            10.0
        } else if self.on_ground {
            if wish_dir.length_squared() > 0.0 { 14.0 } else { 9.0 }
        } else {
            4.5
        };
        let t = (accel * dt).min(1.0);
        self.velocity.x += (target_vx - self.velocity.x) * t;
        self.velocity.z += (target_vz - self.velocity.z) * t;

        if wish_dir.length_squared() == 0.0
            && (self.velocity.x * self.velocity.x + self.velocity.z * self.velocity.z) < 0.001
        {
            self.velocity.x = 0.0;
            self.velocity.z = 0.0;
        }

        if self.flying {
            let mut target_vy = 0.0;
            if input.jump {
                target_vy += target_speed;
            }
            if input.sneak {
                target_vy -= target_speed;
            }
            self.velocity.y += (target_vy - self.velocity.y) * (10.0 * dt).min(1.0);
            self.on_ground = false;
        } else {
            self.velocity.y -= 26.0 * dt;
            if self.velocity.y < -50.0 {
                self.velocity.y = -50.0;
            }
            if input.jump && self.on_ground {
                self.velocity.y = 8.6;
                self.on_ground = false;
            }
        }

        // Axis-separated AABB movement & collision
        let hit_x = self.move_axis(0, self.velocity.x * dt, &is_solid);
        if hit_x {
            self.velocity.x = 0.0;
        }
        let hit_z = self.move_axis(2, self.velocity.z * dt, &is_solid);
        if hit_z {
            self.velocity.z = 0.0;
        }
        let hit_y = self.move_axis(1, self.velocity.y * dt, &is_solid);
        if hit_y {
            if self.velocity.y < 0.0 {
                self.on_ground = true;
            }
            self.velocity.y = 0.0;
        } else if !self.flying {
            self.on_ground = false;
        }

        // Smooth FOV boost when sprinting
        let horiz_speed = (self.velocity.x * self.velocity.x + self.velocity.z * self.velocity.z).sqrt();
        let target_fov = if self.sprinting && horiz_speed > 3.0 {
            base_fov_deg + 8.5
        } else {
            base_fov_deg
        };
        self.current_fov_deg += (target_fov - self.current_fov_deg) * (10.0 * dt).min(1.0);
        camera.fovy = self.current_fov_deg.to_radians();

        // View bobbing
        let mut bob_offset = Vec3::ZERO;
        if view_bobbing && self.on_ground && !self.flying && horiz_speed > 0.3 {
            let speed_ratio = (horiz_speed / 4.8).min(1.6);
            self.bob_phase += dt * 9.5 * speed_ratio;
            self.bob_strength += (1.0 - self.bob_strength) * (10.0 * dt).min(1.0);
        } else {
            self.bob_strength += (0.0 - self.bob_strength) * (10.0 * dt).min(1.0);
        }

        if self.bob_strength > 0.005 {
            let vertical = (self.bob_phase * 2.0).sin() * 0.045 * self.bob_strength;
            let lateral = self.bob_phase.sin() * 0.03 * self.bob_strength;
            bob_offset = right * lateral + Vec3::new(0.0, vertical, 0.0);
        }

        camera.position = self.eye_position() + bob_offset;
    }

    fn move_axis<F>(&mut self, axis: usize, delta: f32, is_solid: &F) -> bool
    where
        F: Fn(i32, i32, i32) -> bool,
    {
        if delta == 0.0 {
            return false;
        }

        self.position[axis] += delta;

        let min_x = (self.position.x - PLAYER_HALF_WIDTH).floor() as i32;
        let max_x = (self.position.x + PLAYER_HALF_WIDTH - 1e-4).floor() as i32;
        let min_y = self.position.y.floor() as i32;
        let max_y = (self.position.y + PLAYER_HEIGHT - 1e-4).floor() as i32;
        let min_z = (self.position.z - PLAYER_HALF_WIDTH).floor() as i32;
        let max_z = (self.position.z + PLAYER_HALF_WIDTH - 1e-4).floor() as i32;

        let mut collided = false;
        for bx in min_x..=max_x {
            for by in min_y..=max_y {
                for bz in min_z..=max_z {
                    if is_solid(bx, by, bz) {
                        collided = true;
                        match axis {
                            0 => {
                                if delta > 0.0 {
                                    self.position.x = bx as f32 - PLAYER_HALF_WIDTH;
                                } else {
                                    self.position.x = (bx + 1) as f32 + PLAYER_HALF_WIDTH;
                                }
                            }
                            1 => {
                                if delta > 0.0 {
                                    self.position.y = by as f32 - PLAYER_HEIGHT;
                                } else {
                                    self.position.y = (by + 1) as f32;
                                }
                            }
                            2 => {
                                if delta > 0.0 {
                                    self.position.z = bz as f32 - PLAYER_HALF_WIDTH;
                                } else {
                                    self.position.z = (bz + 1) as f32 + PLAYER_HALF_WIDTH;
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        collided
    }
}
