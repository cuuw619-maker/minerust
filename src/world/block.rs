#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BlockId {
    Air = 0,
    Grass = 1,
    Dirt = 2,
    Stone = 3,
    Cobblestone = 4,
    OakLog = 5,
    OakLeaves = 6,
    OakPlanks = 7,
    Sand = 8,
    Glass = 9,
    Bedrock = 10,
    CoalOre = 11,
    IronOre = 12,
    DiamondOre = 13,
}

pub const TEXTURE_NAMES: &[&str] = &[
    "grass_block_top.png",  // 0
    "grass_block_side.png", // 1
    "dirt.png",             // 2
    "stone.png",            // 3
    "cobblestone.png",      // 4
    "oak_log.png",          // 5
    "oak_log_top.png",      // 6
    "oak_leaves.png",       // 7
    "oak_planks.png",       // 8
    "sand.png",             // 9
    "glass.png",            // 10
    "bedrock.png",          // 11
    "coal_ore.png",         // 12
    "iron_ore.png",         // 13
    "diamond_ore.png",      // 14
];

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Face {
    Top,    // +Y
    Bottom, // -Y
    East,   // +X
    West,   // -X
    South,  // +Z
    North,  // -Z
}

pub const GLASS_CTM_OFFSET: u32 = 15;
pub const GLASS_CTM_COUNT: usize = 47;

pub const ALL_PLACEABLE_BLOCKS: [BlockId; 13] = [
    BlockId::Grass,
    BlockId::Dirt,
    BlockId::Stone,
    BlockId::Cobblestone,
    BlockId::OakPlanks,
    BlockId::OakLog,
    BlockId::OakLeaves,
    BlockId::Sand,
    BlockId::Glass,
    BlockId::Bedrock,
    BlockId::CoalOre,
    BlockId::IronOre,
    BlockId::DiamondOre,
];

pub const HOTBAR_BLOCKS: [BlockId; 9] = [
    BlockId::Grass,
    BlockId::Dirt,
    BlockId::Stone,
    BlockId::Cobblestone,
    BlockId::OakPlanks,
    BlockId::OakLog,
    BlockId::OakLeaves,
    BlockId::Sand,
    BlockId::Glass,
];

impl BlockId {
    pub fn is_air(self) -> bool {
        self == BlockId::Air
    }

    pub fn is_solid(self) -> bool {
        self != BlockId::Air
    }

    pub fn is_opaque(self) -> bool {
        !matches!(self, BlockId::Air | BlockId::Glass | BlockId::OakLeaves)
    }

    pub fn texture_index(self, face: Face) -> u32 {
        match self {
            BlockId::Air => 0,
            BlockId::Grass => match face {
                Face::Top => 0,
                Face::Bottom => 2,
                _ => 1,
            },
            BlockId::Dirt => 2,
            BlockId::Stone => 3,
            BlockId::Cobblestone => 4,
            BlockId::OakLog => match face {
                Face::Top | Face::Bottom => 6,
                _ => 5,
            },
            BlockId::OakLeaves => 7,
            BlockId::OakPlanks => 8,
            BlockId::Sand => 9,
            BlockId::Glass => 10,
            BlockId::Bedrock => 11,
            BlockId::CoalOre => 12,
            BlockId::IronOre => 13,
            BlockId::DiamondOre => 14,
        }
    }

    pub fn face_tint(self, face: Face) -> [f32; 3] {
        match (self, face) {
            (BlockId::Grass, Face::Top) => [0.50, 0.86, 0.28],
            (BlockId::OakLeaves, _) => [0.40, 0.76, 0.24],
            _ => [1.0, 1.0, 1.0],
        }
    }

    pub fn icon_texture_name(self) -> &'static str {
        match self {
            BlockId::Air => "dirt.png",
            BlockId::Grass => "grass_block_side.png",
            _ => TEXTURE_NAMES[self.texture_index(Face::North) as usize],
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            BlockId::Air => "Air",
            BlockId::Grass => "Grass Block",
            BlockId::Dirt => "Dirt",
            BlockId::Stone => "Stone",
            BlockId::Cobblestone => "Cobblestone",
            BlockId::OakLog => "Oak Log",
            BlockId::OakLeaves => "Oak Leaves",
            BlockId::OakPlanks => "Oak Planks",
            BlockId::Sand => "Sand",
            BlockId::Glass => "Glass",
            BlockId::Bedrock => "Bedrock",
            BlockId::CoalOre => "Coal Ore",
            BlockId::IronOre => "Iron Ore",
            BlockId::DiamondOre => "Diamond Ore",
        }
    }
}
