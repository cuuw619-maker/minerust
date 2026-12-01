use glam::Vec3;
use minerust::engine::camera::Camera;
use minerust::game::player::{InputState, Player};
use minerust::physics::raycast::raycast;
use minerust::world::block::BlockId;
use minerust::world::chunk::Chunk;
use minerust::world::mesher::build_chunk_mesh;
use minerust::world::world::World;

#[test]
fn chunk_set_and_get() {
    let mut chunk = Chunk::new(0, 0);
    assert_eq!(chunk.get(3, 10, 7), BlockId::Air);
    chunk.set(3, 10, 7, BlockId::Stone);
    assert_eq!(chunk.get(3, 10, 7), BlockId::Stone);
    // Out-of-bounds safely returns Air
    assert_eq!(chunk.get(16, 10, 7), BlockId::Air);
}

#[test]
fn world_to_chunk_negative_coords() {
    assert_eq!(World::world_to_chunk(-1, -1), (-1, -1, 15, 15));
    assert_eq!(World::world_to_chunk(-16, 0), (-1, 0, 0, 0));
    assert_eq!(World::world_to_chunk(16, 31), (1, 1, 0, 15));
}

#[test]
fn mesher_culls_internal_faces() {
    let mut chunk = Chunk::new(0, 0);
    chunk.set(4, 10, 4, BlockId::Stone);
    let single = build_chunk_mesh(&chunk, |x, y, z| {
        if (0..16).contains(&x) && (0..128).contains(&y) && (0..16).contains(&z) {
            chunk.get(x as usize, y as usize, z as usize)
        } else {
            BlockId::Air
        }
    });
    assert_eq!(single.vertices.len(), 24);
    assert_eq!(single.indices.len(), 36);

    // Place adjacent stone block: 2 faces culled -> 10 faces left
    chunk.set(5, 10, 4, BlockId::Stone);
    let pair = build_chunk_mesh(&chunk, |x, y, z| {
        if (0..16).contains(&x) && (0..128).contains(&y) && (0..16).contains(&z) {
            chunk.get(x as usize, y as usize, z as usize)
        } else {
            BlockId::Air
        }
    });
    assert_eq!(pair.vertices.len(), 40);
    assert_eq!(pair.indices.len(), 60);
}

#[test]
fn dda_raycast_hits_block_and_normal() {
    let hit = raycast(
        Vec3::new(0.5, 5.5, 0.5),
        Vec3::new(1.0, 0.0, 0.0),
        10.0,
        |x, y, z| x == 4 && y == 5 && z == 0,
    )
    .expect("Expected raycast hit");
    assert_eq!(hit.block, [4, 5, 0]);
    assert_eq!(hit.normal, [-1, 0, 0]);
}

#[test]
fn player_collides_with_floor() {
    let mut player = Player::new(Vec3::new(0.5, 10.1, 0.5), 70.0);
    let mut camera = Camera::new(player.eye_position(), 16.0 / 9.0);
    let input = InputState::default();

    // Floor at y = 9 (top surface at y = 10.0)
    for _ in 0..30 {
        player.update(0.016, &input, &mut camera, 70.0, true, |_x, y, _z| y == 9);
    }
    assert!(player.on_ground);
    assert!((player.position.y - 10.0).abs() < 1e-4);
}

#[test]
fn seed_parsing_works_for_numbers_and_text() {
    use minerust::game::ui::seed_from_str;
    assert_eq!(seed_from_str("42"), 42);
    assert_eq!(seed_from_str("  "), 42);
    assert_eq!(seed_from_str("minerust"), seed_from_str("minerust"));
    assert_ne!(seed_from_str("alpha"), seed_from_str("beta"));
}
