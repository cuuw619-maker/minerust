use glam::Vec3;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RaycastHit {
    pub block: [i32; 3],
    pub normal: [i32; 3],
}

/// 3D DDA voxel raycast.
pub fn raycast<F>(origin: Vec3, dir: Vec3, max_dist: f32, is_solid: F) -> Option<RaycastHit>
where
    F: Fn(i32, i32, i32) -> bool,
{
    let dir = dir.normalize_or_zero();
    if dir.length_squared() == 0.0 {
        return None;
    }

    let mut x = origin.x.floor() as i32;
    let mut y = origin.y.floor() as i32;
    let mut z = origin.z.floor() as i32;

    let step_x = if dir.x > 0.0 { 1 } else { -1 };
    let step_y = if dir.y > 0.0 { 1 } else { -1 };
    let step_z = if dir.z > 0.0 { 1 } else { -1 };

    let t_delta_x = if dir.x.abs() > 1e-6 { (1.0 / dir.x).abs() } else { f32::INFINITY };
    let t_delta_y = if dir.y.abs() > 1e-6 { (1.0 / dir.y).abs() } else { f32::INFINITY };
    let t_delta_z = if dir.z.abs() > 1e-6 { (1.0 / dir.z).abs() } else { f32::INFINITY };

    let mut t_max_x = if dir.x > 0.0 {
        ((x + 1) as f32 - origin.x) * t_delta_x
    } else if dir.x < 0.0 {
        (origin.x - x as f32) * t_delta_x
    } else {
        f32::INFINITY
    };

    let mut t_max_y = if dir.y > 0.0 {
        ((y + 1) as f32 - origin.y) * t_delta_y
    } else if dir.y < 0.0 {
        (origin.y - y as f32) * t_delta_y
    } else {
        f32::INFINITY
    };

    let mut t_max_z = if dir.z > 0.0 {
        ((z + 1) as f32 - origin.z) * t_delta_z
    } else if dir.z < 0.0 {
        (origin.z - z as f32) * t_delta_z
    } else {
        f32::INFINITY
    };

    let mut normal = [0, 0, 0];
    let mut dist = 0.0;

    while dist <= max_dist {
        if is_solid(x, y, z) && normal != [0, 0, 0] {
            return Some(RaycastHit {
                block: [x, y, z],
                normal,
            });
        }

        if t_max_x < t_max_y && t_max_x < t_max_z {
            dist = t_max_x;
            t_max_x += t_delta_x;
            x += step_x;
            normal = [-step_x, 0, 0];
        } else if t_max_y < t_max_z {
            dist = t_max_y;
            t_max_y += t_delta_y;
            y += step_y;
            normal = [0, -step_y, 0];
        } else {
            dist = t_max_z;
            t_max_z += t_delta_z;
            z += step_z;
            normal = [0, 0, -step_z];
        }
    }

    None
}
