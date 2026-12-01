use crate::engine::renderer::Vertex;
use crate::world::block::{BlockId, Face, GLASS_CTM_OFFSET};
use crate::world::chunk::{Chunk, CHUNK_HEIGHT, CHUNK_SIZE};

pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

struct FaceDef {
    face: Face,
    normal: [i32; 3],
    corners: [[f32; 3]; 4],
    uvs: [[f32; 2]; 4],
    dir_shade: f32,
}

const FACES: [FaceDef; 6] = [
    // Top (+Y)
    FaceDef {
        face: Face::Top,
        normal: [0, 1, 0],
        corners: [
            [0.0, 1.0, 0.0],
            [0.0, 1.0, 1.0],
            [1.0, 1.0, 1.0],
            [1.0, 1.0, 0.0],
        ],
        uvs: [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]],
        dir_shade: 1.0,
    },
    // Bottom (-Y)
    FaceDef {
        face: Face::Bottom,
        normal: [0, -1, 0],
        corners: [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
        ],
        uvs: [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        dir_shade: 0.55,
    },
    // South (+Z)
    FaceDef {
        face: Face::South,
        normal: [0, 0, 1],
        corners: [
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
        ],
        uvs: [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        dir_shade: 0.88,
    },
    // North (-Z)
    FaceDef {
        face: Face::North,
        normal: [0, 0, -1],
        corners: [
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
        ],
        uvs: [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        dir_shade: 0.88,
    },
    // East (+X)
    FaceDef {
        face: Face::East,
        normal: [1, 0, 0],
        corners: [
            [1.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, 1.0, 1.0],
        ],
        uvs: [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        dir_shade: 0.80,
    },
    // West (-X)
    FaceDef {
        face: Face::West,
        normal: [0 - 1, 0, 0],
        corners: [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 1.0],
            [0.0, 1.0, 0.0],
        ],
        uvs: [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        dir_shade: 0.80,
    },
];

pub fn build_chunk_mesh<F>(chunk: &Chunk, get_world_block: F) -> MeshData
where
    F: Fn(i32, i32, i32) -> BlockId,
{
    let mut vertices = Vec::with_capacity(4096);
    let mut indices = Vec::with_capacity(6144);

    let base_x = chunk.cx * CHUNK_SIZE as i32;
    let base_z = chunk.cz * CHUNK_SIZE as i32;

    for y in 0..CHUNK_HEIGHT {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let block = chunk.get(x, y, z);
                if block.is_air() {
                    continue;
                }

                let wx = base_x + x as i32;
                let wy = y as i32;
                let wz = base_z + z as i32;

                for fd in &FACES {
                    let nx = wx + fd.normal[0];
                    let ny = wy + fd.normal[1];
                    let nz = wz + fd.normal[2];

                    let neighbor = get_world_block(nx, ny, nz);
                    if neighbor.is_opaque() || (block == BlockId::Glass && neighbor == BlockId::Glass)
                    {
                        continue;
                    }

                    let tex_index = if block == BlockId::Glass {
                        GLASS_CTM_OFFSET + connected_glass_tile(&get_world_block, wx, wy, wz, fd.face)
                    } else {
                        block.texture_index(fd.face)
                    };
                    let tint = block.face_tint(fd.face);
                    let base_vert = vertices.len() as u32;

                    let mut ao_vals = [1.0_f32; 4];
                    for i in 0..4 {
                        let corner = fd.corners[i];
                        let ao = vertex_ao(
                            &get_world_block,
                            wx,
                            wy,
                            wz,
                            fd.normal,
                            corner,
                        );
                        ao_vals[i] = ao;

                        vertices.push(Vertex {
                            position: [
                                wx as f32 + corner[0],
                                wy as f32 + corner[1],
                                wz as f32 + corner[2],
                            ],
                            uv: fd.uvs[i],
                            tex_index,
                            light_ao: fd.dir_shade * ao,
                            tint,
                        });
                    }

                    // Flip quad diagonal when needed to prevent AO interpolation artifacts
                    if ao_vals[0] + ao_vals[2] > ao_vals[1] + ao_vals[3] {
                        indices.extend_from_slice(&[
                            base_vert,
                            base_vert + 1,
                            base_vert + 2,
                            base_vert,
                            base_vert + 2,
                            base_vert + 3,
                        ]);
                    } else {
                        indices.extend_from_slice(&[
                            base_vert + 1,
                            base_vert + 2,
                            base_vert + 3,
                            base_vert + 1,
                            base_vert + 3,
                            base_vert,
                        ]);
                    }
                }
            }
        }
    }

    MeshData { vertices, indices }
}

fn vertex_ao<F>(
    get_block: &F,
    wx: i32,
    wy: i32,
    wz: i32,
    normal: [i32; 3],
    corner: [f32; 3],
) -> f32
where
    F: Fn(i32, i32, i32) -> BlockId,
{
    let ox = if corner[0] > 0.5 { 1 } else { -1 };
    let oy = if corner[1] > 0.5 { 1 } else { -1 };
    let oz = if corner[2] > 0.5 { 1 } else { -1 };

    let is_occ = |dx: i32, dy: i32, dz: i32| -> u8 {
        if get_block(wx + dx, wy + dy, wz + dz).is_opaque() {
            1
        } else {
            0
        }
    };

    let (s1, s2, c) = if normal[0] != 0 {
        (
            is_occ(normal[0], oy, 0),
            is_occ(normal[0], 0, oz),
            is_occ(normal[0], oy, oz),
        )
    } else if normal[1] != 0 {
        (
            is_occ(ox, normal[1], 0),
            is_occ(0, normal[1], oz),
            is_occ(ox, normal[1], oz),
        )
    } else {
        (
            is_occ(ox, 0, normal[2]),
            is_occ(0, oy, normal[2]),
            is_occ(ox, oy, normal[2]),
        )
    };

    let occ_level = if s1 == 1 && s2 == 1 { 3 } else { s1 + s2 + c };
    match occ_level {
        0 => 1.0,
        1 => 0.82,
        2 => 0.66,
        _ => 0.50,
    }
}

/// Maps 8-bit neighbor mask (bit0=L, 1=UL, 2=U, 3=UR, 4=R, 5=DR, 6=D, 7=DL)
/// to OptiFine 47-tile CTM index (0..46).
fn connected_glass_tile<F>(
    get_block: &F,
    wx: i32,
    wy: i32,
    wz: i32,
    face: Face,
) -> u32
where
    F: Fn(i32, i32, i32) -> BlockId,
{
    let (right, up): ([i32; 3], [i32; 3]) = match face {
        Face::Top => ([1, 0, 0], [0, 0, -1]),
        Face::Bottom => ([1, 0, 0], [0, 0, 1]),
        Face::South => ([1, 0, 0], [0, 1, 0]),
        Face::North => ([-1, 0, 0], [0, 1, 0]),
        Face::East => ([0, 0, -1], [0, 1, 0]),
        Face::West => ([0, 0, 1], [0, 1, 0]),
    };

    let is_glass = |du: i32, dv: i32| -> bool {
        let nx = wx + right[0] * du + up[0] * dv;
        let ny = wy + right[1] * du + up[1] * dv;
        let nz = wz + right[2] * du + up[2] * dv;
        get_block(nx, ny, nz) == BlockId::Glass
    };

    let l = is_glass(-1, 0);
    let r = is_glass(1, 0);
    let u = is_glass(0, 1);
    let d = is_glass(0, -1);

    let ul = u && l && is_glass(-1, 1);
    let ur = u && r && is_glass(1, 1);
    let dr = d && r && is_glass(1, -1);
    let dl = d && l && is_glass(-1, -1);

    match (u, r, d, l, ul, ur, dr, dl) {
        // All 4 cardinals
        (true, true, true, true, true, true, true, true) => 26,
        (true, true, true, true, false, false, false, false) => 46,
        (true, true, true, true, true, true, true, false) => 33,
        (true, true, true, true, true, true, false, true) => 32,
        (true, true, true, true, true, false, true, true) => 44,
        (true, true, true, true, false, true, true, true) => 45,
        (true, true, true, true, true, true, false, false) => 17,
        (true, true, true, true, false, false, true, true) => 29,
        (true, true, true, true, false, true, true, false) => 19,
        (true, true, true, true, true, false, false, true) => 18,
        (true, true, true, true, true, false, true, false) => 31,
        (true, true, true, true, false, true, false, true) => 30,
        (true, true, true, true, true, false, false, false) => 40,
        (true, true, true, true, false, true, false, false) => 41,
        (true, true, true, true, false, false, true, false) => 28,
        (true, true, true, true, false, false, false, true) => 27,

        // 3 cardinals
        (false, true, true, true, _, _, true, true) => 14,
        (false, true, true, true, _, _, true, false) => 20,
        (false, true, true, true, _, _, false, true) => 21,
        (false, true, true, true, _, _, false, false) => 34,

        (true, false, true, true, true, _, _, true) => 25,
        (true, false, true, true, false, _, _, true) => 16,
        (true, false, true, true, true, _, _, false) => 22,
        (true, false, true, true, false, _, _, false) => 35,

        (true, true, false, true, true, true, _, _) => 38,
        (true, true, false, true, true, false, _, _) => 43,
        (true, true, false, true, false, true, _, _) => 42,
        (true, true, false, true, false, false, _, _) => 11,

        (true, true, true, false, _, true, true, _) => 23,
        (true, true, true, false, _, true, false, _) => 10,
        (true, true, true, false, _, false, true, _) => 8,
        (true, true, true, false, _, false, false, _) => 9,

        _ => match (u, r, d, l) {
            // 2 cardinals (opposite)
            (false, true, false, true) => 2,
            (true, false, true, false) => 24,
            // 2 cardinals (corners)
            (false, true, true, false) => if dr { 13 } else { 4 },
            (false, false, true, true) => if dl { 15 } else { 5 },
            (true, true, false, false) => if ur { 37 } else { 6 },
            (true, false, false, true) => if ul { 39 } else { 7 },
            // 1 cardinal
            (false, true, false, false) => 1,
            (false, false, false, true) => 3,
            (false, false, true, false) => 12,
            (true, false, false, false) => 36,
            // 0 cardinals
            (false, false, false, false) => 0,
            _ => 0,
        },
    }
}
