use glam::{Mat4, Vec3};

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniform {
    pub view_proj: [[f32; 4]; 4],
    pub camera_pos: [f32; 4],
    pub fog_color: [f32; 4],
}

impl CameraUniform {
    pub fn new(fog_color: [f32; 4]) -> Self {
        Self {
            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            camera_pos: [0.0; 4],
            fog_color,
        }
    }

    pub fn update(&mut self, camera: &Camera) {
        self.view_proj = camera.view_proj().to_cols_array_2d();
        self.camera_pos = [camera.position.x, camera.position.y, camera.position.z, 1.0];
    }
}

pub struct Camera {
    pub position: Vec3,
    /// Horizontal angle in radians (0 = +X, -PI/2 = -Z)
    pub yaw: f32,
    /// Vertical angle in radians (-PI/2 .. +PI/2)
    pub pitch: f32,
    pub aspect: f32,
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
}

impl Camera {
    pub fn new(position: Vec3, aspect: f32) -> Self {
        Self {
            position,
            yaw: -std::f32::consts::FRAC_PI_2,
            pitch: -0.2,
            aspect,
            fovy: 70.0_f32.to_radians(),
            znear: 0.1,
            zfar: 300.0,
        }
    }

    pub fn forward(&self) -> Vec3 {
        let (sin_p, cos_p) = self.pitch.sin_cos();
        let (sin_y, cos_y) = self.yaw.sin_cos();
        Vec3::new(cos_p * cos_y, sin_p, cos_p * sin_y).normalize()
    }

    pub fn forward_xz(&self) -> Vec3 {
        let (sin_y, cos_y) = self.yaw.sin_cos();
        Vec3::new(cos_y, 0.0, sin_y).normalize()
    }

    pub fn right_xz(&self) -> Vec3 {
        self.forward_xz().cross(Vec3::Y).normalize()
    }

    pub fn view_proj(&self) -> Mat4 {
        let view = Mat4::look_to_rh(self.position, self.forward(), Vec3::Y);
        let proj = Mat4::perspective_rh(self.fovy, self.aspect, self.znear, self.zfar);
        proj * view
    }
}
