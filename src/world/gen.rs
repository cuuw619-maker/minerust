use noise::{NoiseFn, Perlin};

use crate::world::block::BlockId;
use crate::world::chunk::{Chunk, CHUNK_HEIGHT, CHUNK_SIZE};

pub struct TerrainGenerator {
    perlin: Perlin,
}

impl TerrainGenerator {
    pub fn new(seed: u32) -> Self {
        Self {
            perlin: Perlin::new(seed),
        }
    }

    pub fn generate_chunk(&self, cx: i32, cz: i32) -> Chunk {
        let mut chunk = Chunk::new(cx, cz);

        for x in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                let wx = cx * CHUNK_SIZE as i32 + x as i32;
                let wz = cz * CHUNK_SIZE as i32 + z as i32;

                let h = self.height_at(wx, wz);

                for y in 0..=h.min(CHUNK_HEIGHT - 1) {
                    let block = if y == 0 {
                        BlockId::Bedrock
                    } else if y < h - 3 {
                        Self::ore_or_stone(wx, y as i32, wz)
                    } else if y < h {
                        if h <= 42 {
                            BlockId::Sand
                        } else {
                            BlockId::Dirt
                        }
                    } else if h <= 42 {
                        BlockId::Sand
                    } else {
                        BlockId::Grass
                    };
                    chunk.set(x, y, z, block);
                }

                // Place oak trees inside chunk interior so canopies stay whole
                if h > 43 && (2..CHUNK_SIZE - 2).contains(&x) && (2..CHUNK_SIZE - 2).contains(&z) {
                    let tree_hash = hash3(wx, 17, wz) % 100;
                    if tree_hash == 0 {
                        self.place_tree(&mut chunk, x, h + 1, z);
                    }
                }
            }
        }

        chunk
    }

    fn height_at(&self, wx: i32, wz: i32) -> usize {
        let fx = wx as f64;
        let fz = wz as f64;
        let n1 = self.perlin.get([fx * 0.015, fz * 0.015]);
        let n2 = self.perlin.get([fx * 0.045, fz * 0.045]) * 0.4;
        let n3 = self.perlin.get([fx * 0.1, fz * 0.1]) * 0.15;
        let combined = n1 + n2 + n3;
        let h = 48.0 + combined * 16.0;
        h.clamp(4.0, (CHUNK_HEIGHT - 12) as f64) as usize
    }

    fn ore_or_stone(x: i32, y: i32, z: i32) -> BlockId {
        let h = hash3(x, y, z) % 100;
        if y < 18 && h < 2 {
            BlockId::DiamondOre
        } else if y < 38 && h < 5 {
            BlockId::IronOre
        } else if h < 9 {
            BlockId::CoalOre
        } else {
            BlockId::Stone
        }
    }

    fn place_tree(&self, chunk: &mut Chunk, x: usize, base_y: usize, z: usize) {
        let trunk_height = 5;
        if base_y + trunk_height + 2 >= CHUNK_HEIGHT {
            return;
        }

        // Leaves canopy
        for dy in 3..=5 {
            let radius: isize = if dy == 5 { 1 } else { 2 };
            for dx in -radius..=radius {
                for dz in -radius..=radius {
                    if dx.abs() == radius && dz.abs() == radius && dy != 4 {
                        continue;
                    }
                    let lx = (x as isize + dx) as usize;
                    let ly = base_y + dy;
                    let lz = (z as isize + dz) as usize;
                    if chunk.get(lx, ly, lz).is_air() {
                        chunk.set(lx, ly, lz, BlockId::OakLeaves);
                    }
                }
            }
        }

        // Trunk
        for dy in 0..trunk_height {
            chunk.set(x, base_y + dy, z, BlockId::OakLog);
        }
    }
}

#[inline]
fn hash3(x: i32, y: i32, z: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374761393);
    h = h.wrapping_add((y as u32).wrapping_mul(668265263));
    h = h.wrapping_add((z as u32).wrapping_mul(2147483647));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}
