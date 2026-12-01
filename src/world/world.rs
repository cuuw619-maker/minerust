use std::collections::HashMap;

use crate::engine::renderer::{ChunkMeshGpu, Renderer};
use crate::world::block::BlockId;
use crate::world::chunk::{Chunk, CHUNK_HEIGHT, CHUNK_SIZE};
use crate::world::gen::TerrainGenerator;
use crate::world::mesher::build_chunk_mesh;

pub struct World {
    chunks: HashMap<(i32, i32), Chunk>,
    meshes: HashMap<(i32, i32), ChunkMeshGpu>,
    generator: TerrainGenerator,
    pub render_distance: i32,
}

impl World {
    pub fn new(seed: u32, render_distance: i32) -> Self {
        Self {
            chunks: HashMap::new(),
            meshes: HashMap::new(),
            generator: TerrainGenerator::new(seed),
            render_distance,
        }
    }

    pub fn world_to_chunk(wx: i32, wz: i32) -> (i32, i32, usize, usize) {
        let s = CHUNK_SIZE as i32;
        let cx = wx.div_euclid(s);
        let cz = wz.div_euclid(s);
        let lx = wx.rem_euclid(s) as usize;
        let lz = wz.rem_euclid(s) as usize;
        (cx, cz, lx, lz)
    }

    pub fn get_block(&self, wx: i32, wy: i32, wz: i32) -> BlockId {
        if wy < 0 || wy >= CHUNK_HEIGHT as i32 {
            return BlockId::Air;
        }
        let (cx, cz, lx, lz) = Self::world_to_chunk(wx, wz);
        match self.chunks.get(&(cx, cz)) {
            Some(chunk) => chunk.get(lx, wy as usize, lz),
            None => BlockId::Air,
        }
    }

    pub fn set_block(&mut self, wx: i32, wy: i32, wz: i32, block: BlockId) {
        if wy < 0 || wy >= CHUNK_HEIGHT as i32 {
            return;
        }
        let (cx, cz, lx, lz) = Self::world_to_chunk(wx, wz);
        if let Some(chunk) = self.chunks.get_mut(&(cx, cz)) {
            chunk.set(lx, wy as usize, lz, block);
        }
        // Mark neighbor chunks dirty if block is on a chunk boundary
        if lx == 0 {
            if let Some(c) = self.chunks.get_mut(&(cx - 1, cz)) {
                c.dirty = true;
            }
        } else if lx == CHUNK_SIZE - 1 {
            if let Some(c) = self.chunks.get_mut(&(cx + 1, cz)) {
                c.dirty = true;
            }
        }
        if lz == 0 {
            if let Some(c) = self.chunks.get_mut(&(cx, cz - 1)) {
                c.dirty = true;
            }
        } else if lz == CHUNK_SIZE - 1 {
            if let Some(c) = self.chunks.get_mut(&(cx, cz + 1)) {
                c.dirty = true;
            }
        }
    }

    pub fn update_around(&mut self, player_x: f32, player_z: f32, renderer: &Renderer) {
        let pcx = (player_x.floor() as i32).div_euclid(CHUNK_SIZE as i32);
        let pcz = (player_z.floor() as i32).div_euclid(CHUNK_SIZE as i32);

        // Generate missing chunks within render distance (limit per frame for smoothness)
        let mut generated = 0;
        'outer: for dx in -self.render_distance..=self.render_distance {
            for dz in -self.render_distance..=self.render_distance {
                let key = (pcx + dx, pcz + dz);
                if !self.chunks.contains_key(&key) {
                    let chunk = self.generator.generate_chunk(key.0, key.1);
                    self.chunks.insert(key, chunk);
                    // Mark neighbors dirty so border faces update
                    for (nx, nz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        if let Some(nc) = self.chunks.get_mut(&(key.0 + nx, key.1 + nz)) {
                            nc.dirty = true;
                        }
                    }
                    generated += 1;
                    if generated >= 8 {
                        break 'outer;
                    }
                }
            }
        }

        // Unload far chunks
        let max_dist = self.render_distance + 2;
        self.chunks.retain(|&(cx, cz), _| {
            (cx - pcx).abs() <= max_dist && (cz - pcz).abs() <= max_dist
        });
        self.meshes.retain(|&(cx, cz), _| {
            (cx - pcx).abs() <= max_dist && (cz - pcz).abs() <= max_dist
        });

        // Rebuild dirty meshes (limit per frame)
        let dirty_keys: Vec<(i32, i32)> = self
            .chunks
            .iter()
            .filter(|(_, c)| c.dirty)
            .map(|(&k, _)| k)
            .take(8)
            .collect();

        for key in dirty_keys {
            if let Some(chunk) = self.chunks.get(&key) {
                let mesh_data = build_chunk_mesh(chunk, |x, y, z| self.get_block(x, y, z));
                if let Some(gpu_mesh) = renderer.upload_mesh(&mesh_data.vertices, &mesh_data.indices) {
                    self.meshes.insert(key, gpu_mesh);
                } else {
                    self.meshes.remove(&key);
                }
            }
            if let Some(chunk) = self.chunks.get_mut(&key) {
                chunk.dirty = false;
            }
        }
    }

    pub fn pregenerate_spawn(&mut self, renderer: &Renderer) {
        for dx in -self.render_distance..=self.render_distance {
            for dz in -self.render_distance..=self.render_distance {
                let chunk = self.generator.generate_chunk(dx, dz);
                self.chunks.insert((dx, dz), chunk);
            }
        }
        let keys: Vec<(i32, i32)> = self.chunks.keys().copied().collect();
        for key in keys {
            if let Some(chunk) = self.chunks.get(&key) {
                let mesh_data = build_chunk_mesh(chunk, |x, y, z| self.get_block(x, y, z));
                if let Some(gpu_mesh) = renderer.upload_mesh(&mesh_data.vertices, &mesh_data.indices) {
                    self.meshes.insert(key, gpu_mesh);
                }
            }
            if let Some(chunk) = self.chunks.get_mut(&key) {
                chunk.dirty = false;
            }
        }
    }

    pub fn spawn_height(&self, wx: i32, wz: i32) -> f32 {
        for y in (0..CHUNK_HEIGHT as i32).rev() {
            if self.get_block(wx, y, wz).is_solid() {
                return (y + 1) as f32;
            }
        }
        70.0
    }

    pub fn meshes(&self) -> Vec<&ChunkMeshGpu> {
        self.meshes.values().collect()
    }
}
