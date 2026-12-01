use std::sync::Arc;
use std::time::Instant;

use glam::Vec3;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

use minerust::engine::camera::Camera;
use minerust::engine::renderer::Renderer;
use minerust::game::player::{InputState, Player};
use minerust::game::ui::{
    draw_f3_debug, draw_hotbar, draw_inventory, draw_main_menu_v2, draw_pause_menu,
    draw_settings_menu, seed_from_str, GameScreen, GameSettings, MenuAction, UiAssets,
};
use minerust::physics::raycast::raycast;
use minerust::world::block::{BlockId, HOTBAR_BLOCKS, TEXTURE_NAMES};
use minerust::world::world::World;

struct GameState {
    window: Arc<Window>,
    renderer: Renderer,
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    ui_assets: UiAssets,

    screen: GameScreen,
    settings: GameSettings,
    seed_input: String,
    active_seed: u32,
    show_f3: bool,

    world: Option<World>,
    player: Player,
    camera: Camera,
    input: InputState,
    cursor_locked: bool,

    last_w_press: Option<Instant>,
    last_frame: Instant,
    fps_timer: Instant,
    frame_count: u32,
    current_fps: u32,
}

impl GameState {
    fn new(window: Arc<Window>) -> Self {
        let renderer = pollster::block_on(Renderer::new(Arc::clone(&window), TEXTURE_NAMES));
        let egui_ctx = egui::Context::default();
        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            None,
        );
        let ui_assets = UiAssets::load(&egui_ctx);
        let settings = GameSettings::default();
        let player = Player::new(Vec3::new(8.5, 64.0, 8.5), settings.fov_deg);
        let size = window.inner_size();
        let aspect = size.width.max(1) as f32 / size.height.max(1) as f32;
        let camera = Camera::new(player.eye_position(), aspect);

        Self {
            window,
            renderer,
            egui_ctx,
            egui_state,
            ui_assets,
            screen: GameScreen::MainMenu,
            settings,
            seed_input: "42".to_string(),
            active_seed: 42,
            show_f3: false,
            world: None,
            player,
            camera,
            input: InputState::default(),
            cursor_locked: false,
            last_w_press: None,
            last_frame: Instant::now(),
            fps_timer: Instant::now(),
            frame_count: 0,
            current_fps: 0,
        }
    }

    fn start_world(&mut self) {
        let seed = seed_from_str(&self.seed_input);
        self.active_seed = seed;
        let mut world = World::new(seed, self.settings.render_distance);
        world.pregenerate_spawn(&self.renderer);

        let spawn_y = world.spawn_height(8, 8) + 0.5;
        self.player = Player::new(Vec3::new(8.5, spawn_y, 8.5), self.settings.fov_deg);
        self.camera.position = self.player.eye_position();
        self.camera.yaw = -std::f32::consts::FRAC_PI_2;
        self.camera.pitch = -0.15;
        self.camera.fovy = self.settings.fov_deg.to_radians();

        self.world = Some(world);
        self.input = InputState::default();
        self.screen = GameScreen::Playing;
        self.set_cursor_lock(true);
    }

    fn set_cursor_lock(&mut self, lock: bool) {
        self.cursor_locked = lock;
        self.window.set_cursor_visible(!lock);
        if lock {
            let _ = self
                .window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| self.window.set_cursor_grab(CursorGrabMode::Confined));
        } else {
            let _ = self.window.set_cursor_grab(CursorGrabMode::None);
        }
    }

    fn update_title(&self) {
        let title = match self.screen {
            GameScreen::MainMenu => "MineRust | Main Menu".to_string(),
            GameScreen::Settings { .. } => "MineRust | Settings".to_string(),
            GameScreen::Paused => "MineRust | Paused".to_string(),
            GameScreen::Inventory => "MineRust | Inventory".to_string(),
            GameScreen::Playing => {
                let mode = if self.player.flying { "FLY" } else { "WALK" };
                format!(
                    "MineRust | FPS: {} | {} | Seed: {} | [F3] Debug [E] Inventory",
                    self.current_fps, mode, self.active_seed
                )
            }
        };
        self.window.set_title(&title);
    }
}

#[derive(Default)]
struct App {
    state: Option<GameState>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_none() {
            let attrs = Window::default_attributes()
                .with_title("MineRust")
                .with_inner_size(LogicalSize::new(1280.0, 720.0));
            let window = Arc::new(
                event_loop
                    .create_window(attrs)
                    .expect("Failed to create window"),
            );
            let gs = GameState::new(window);
            gs.update_title();
            self.state = Some(gs);
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(gs) = self.state.as_mut() else {
            return;
        };

        if gs.screen != GameScreen::Playing {
            let resp = gs.egui_state.on_window_event(&gs.window, &event);
            if resp.consumed {
                return;
            }
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(new_size) => {
                gs.renderer.resize(new_size);
                gs.camera.aspect =
                    new_size.width.max(1) as f32 / new_size.height.max(1) as f32;
            }
            WindowEvent::Focused(false) => {
                if gs.screen == GameScreen::Playing {
                    gs.set_cursor_lock(false);
                    gs.input = InputState::default();
                    gs.screen = GameScreen::Paused;
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
                if let PhysicalKey::Code(code) = event.physical_key {
                    match code {
                        KeyCode::Escape if pressed && !event.repeat => match gs.screen {
                            GameScreen::Playing => {
                                gs.screen = GameScreen::Paused;
                                gs.set_cursor_lock(false);
                                gs.input = InputState::default();
                            }
                            GameScreen::Paused => {
                                gs.screen = GameScreen::Playing;
                                gs.set_cursor_lock(true);
                            }
                            GameScreen::Inventory => {
                                gs.screen = GameScreen::Playing;
                                gs.set_cursor_lock(true);
                            }
                            GameScreen::Settings { from_pause } => {
                                gs.screen = if from_pause {
                                    GameScreen::Paused
                                } else {
                                    GameScreen::MainMenu
                                };
                            }
                            GameScreen::MainMenu => {}
                        },
                        KeyCode::KeyE if pressed && !event.repeat => match gs.screen {
                            GameScreen::Playing => {
                                gs.screen = GameScreen::Inventory;
                                gs.set_cursor_lock(false);
                                gs.input = InputState::default();
                            }
                            GameScreen::Inventory => {
                                gs.screen = GameScreen::Playing;
                                gs.set_cursor_lock(true);
                            }
                            _ => {}
                        },
                        KeyCode::F3 if pressed && !event.repeat => {
                            if matches!(
                                gs.screen,
                                GameScreen::Playing | GameScreen::Paused | GameScreen::Inventory
                            ) {
                                gs.show_f3 = !gs.show_f3;
                            }
                        }
                        _ if gs.screen == GameScreen::Playing => match code {
                            KeyCode::KeyW => {
                                if pressed && !event.repeat {
                                    let now = Instant::now();
                                    if let Some(prev) = gs.last_w_press {
                                        if now.duration_since(prev).as_secs_f32() < 0.30 {
                                            gs.player.sprinting = true;
                                        }
                                    }
                                    gs.last_w_press = Some(now);
                                }
                                gs.input.forward = pressed;
                            }
                            KeyCode::KeyS => gs.input.backward = pressed,
                            KeyCode::KeyA => gs.input.left = pressed,
                            KeyCode::KeyD => gs.input.right = pressed,
                            KeyCode::Space => gs.input.jump = pressed,
                            KeyCode::ShiftLeft => gs.input.sneak = pressed,
                            KeyCode::ControlLeft if pressed && !event.repeat => {
                                // Single press toggles sprint on (until forward stops)
                                if gs.input.forward {
                                    gs.player.sprinting = !gs.player.sprinting;
                                } else {
                                    gs.player.sprinting = true;
                                }
                            }
                            KeyCode::KeyF if pressed && !event.repeat => {
                                gs.player.flying = !gs.player.flying;
                                gs.player.velocity.y = 0.0;
                            }
                            KeyCode::Digit1 if pressed => gs.player.selected_slot = 0,
                            KeyCode::Digit2 if pressed => gs.player.selected_slot = 1,
                            KeyCode::Digit3 if pressed => gs.player.selected_slot = 2,
                            KeyCode::Digit4 if pressed => gs.player.selected_slot = 3,
                            KeyCode::Digit5 if pressed => gs.player.selected_slot = 4,
                            KeyCode::Digit6 if pressed => gs.player.selected_slot = 5,
                            KeyCode::Digit7 if pressed => gs.player.selected_slot = 6,
                            KeyCode::Digit8 if pressed => gs.player.selected_slot = 7,
                            KeyCode::Digit9 if pressed => gs.player.selected_slot = 8,
                            _ => {}
                        },
                        _ => {}
                    }
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button,
                ..
            } if gs.screen == GameScreen::Playing => {
                if !gs.cursor_locked {
                    gs.set_cursor_lock(true);
                    return;
                }
                if let Some(ref mut world) = gs.world {
                    let hit = raycast(
                        gs.camera.position,
                        gs.camera.forward(),
                        6.0,
                        |x, y, z| world.get_block(x, y, z).is_solid(),
                    );
                    if let Some(hit) = hit {
                        match button {
                            MouseButton::Left => {
                                let b = world.get_block(hit.block[0], hit.block[1], hit.block[2]);
                                if b != BlockId::Bedrock {
                                    world.set_block(
                                        hit.block[0],
                                        hit.block[1],
                                        hit.block[2],
                                        BlockId::Air,
                                    );
                                }
                            }
                            MouseButton::Right => {
                                let px = hit.block[0] + hit.normal[0];
                                let py = hit.block[1] + hit.normal[1];
                                let pz = hit.block[2] + hit.normal[2];
                                if !gs.player.intersects_block(px, py, pz) {
                                    let chosen = gs.player.selected_block();
                                    world.set_block(px, py, pz, chosen);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } if gs.screen == GameScreen::Playing => {
                let scroll = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(pos) => pos.y as f32 / 30.0,
                };
                if scroll > 0.0 {
                    gs.player.selected_slot =
                        (gs.player.selected_slot + HOTBAR_BLOCKS.len() - 1) % HOTBAR_BLOCKS.len();
                } else if scroll < 0.0 {
                    gs.player.selected_slot =
                        (gs.player.selected_slot + 1) % HOTBAR_BLOCKS.len();
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = (now - gs.last_frame).as_secs_f32();
                gs.last_frame = now;

                if gs.screen == GameScreen::Playing {
                    if let Some(ref mut world) = gs.world {
                        world.render_distance = gs.settings.render_distance;
                        gs.player.update(
                            dt,
                            &gs.input,
                            &mut gs.camera,
                            gs.settings.fov_deg,
                            gs.settings.view_bobbing,
                            |x, y, z| world.get_block(x, y, z).is_solid(),
                        );
                        world.update_around(
                            gs.player.position.x,
                            gs.player.position.z,
                            &gs.renderer,
                        );
                    }
                }

                let hit = if gs.screen == GameScreen::Playing {
                    gs.world.as_ref().and_then(|world| {
                        raycast(
                            gs.camera.position,
                            gs.camera.forward(),
                            6.0,
                            |x, y, z| world.get_block(x, y, z).is_solid(),
                        )
                    })
                } else {
                    None
                };
                let target_block = hit.and_then(|h| {
                    gs.world
                        .as_ref()
                        .map(|w| w.get_block(h.block[0], h.block[1], h.block[2]))
                });

                // Build egui frame
                let raw_input = gs.egui_state.take_egui_input(&gs.window);
                let mut pending_action = MenuAction::None;
                let full_output = gs.egui_ctx.run(raw_input, |ctx| {
                    match gs.screen {
                        GameScreen::MainMenu => {
                            pending_action = draw_main_menu_v2(
                                ctx,
                                &gs.ui_assets,
                                &mut gs.seed_input,
                            );
                        }
                        GameScreen::Paused => {
                            draw_hotbar(ctx, &gs.ui_assets, &gs.player);
                            pending_action = draw_pause_menu(ctx, &gs.ui_assets);
                        }
                        GameScreen::Settings { from_pause } => {
                            pending_action = draw_settings_menu(
                                ctx,
                                &gs.ui_assets,
                                &mut gs.settings,
                                from_pause,
                            );
                        }
                        GameScreen::Inventory => {
                            draw_hotbar(ctx, &gs.ui_assets, &gs.player);
                            draw_inventory(ctx, &gs.ui_assets, &mut gs.player);
                        }
                        GameScreen::Playing => {
                            draw_hotbar(ctx, &gs.ui_assets, &gs.player);
                        }
                    }

                    if gs.show_f3
                        && matches!(
                            gs.screen,
                            GameScreen::Playing | GameScreen::Paused | GameScreen::Inventory
                        )
                    {
                        draw_f3_debug(
                            ctx,
                            gs.current_fps,
                            &gs.player,
                            gs.camera.yaw,
                            gs.camera.pitch,
                            gs.active_seed,
                            gs.settings.render_distance,
                            hit,
                            target_block,
                        );
                    }
                });

                gs.egui_state
                    .handle_platform_output(&gs.window, full_output.platform_output);

                let tris = gs
                    .egui_ctx
                    .tessellate(full_output.shapes, full_output.pixels_per_point);
                let screen_desc = egui_wgpu::ScreenDescriptor {
                    size_in_pixels: [gs.renderer.size.width.max(1), gs.renderer.size.height.max(1)],
                    pixels_per_point: full_output.pixels_per_point,
                };

                let draw_world = gs.world.is_some()
                    && !matches!(gs.screen, GameScreen::MainMenu);
                let draw_crosshair = gs.screen == GameScreen::Playing;
                let meshes = gs
                    .world
                    .as_ref()
                    .map(|w| w.meshes())
                    .unwrap_or_default();

                match gs.renderer.render(
                    &gs.camera,
                    &meshes,
                    hit.map(|h| h.block),
                    draw_world,
                    draw_crosshair,
                    &tris,
                    &full_output.textures_delta,
                    &screen_desc,
                ) {
                    Ok(_) => {}
                    Err(wgpu::SurfaceError::Lost) => gs.renderer.resize(gs.renderer.size),
                    Err(wgpu::SurfaceError::OutOfMemory) => event_loop.exit(),
                    Err(e) => log::warn!("Render error: {:?}", e),
                }

                // Handle menu actions after render
                match pending_action {
                    MenuAction::None => {}
                    MenuAction::StartWorld => gs.start_world(),
                    MenuAction::OpenSettings => {
                        let from_pause = gs.screen == GameScreen::Paused;
                        gs.screen = GameScreen::Settings { from_pause };
                    }
                    MenuAction::Back => {
                        if let GameScreen::Settings { from_pause } = gs.screen {
                            gs.screen = if from_pause {
                                GameScreen::Paused
                            } else {
                                GameScreen::MainMenu
                            };
                        }
                    }
                    MenuAction::Resume => {
                        gs.screen = GameScreen::Playing;
                        gs.set_cursor_lock(true);
                    }
                    MenuAction::MainMenu => {
                        gs.world = None;
                        gs.screen = GameScreen::MainMenu;
                        gs.set_cursor_lock(false);
                    }
                    MenuAction::Quit => event_loop.exit(),
                    MenuAction::ChangedVsync => {
                        gs.renderer.set_vsync(gs.settings.vsync);
                    }
                }

                gs.frame_count += 1;
                if gs.fps_timer.elapsed().as_secs_f32() >= 0.5 {
                    gs.current_fps =
                        (gs.frame_count as f32 / gs.fps_timer.elapsed().as_secs_f32()) as u32;
                    gs.update_title();
                    gs.frame_count = 0;
                    gs.fps_timer = Instant::now();
                }
            }
            _ => {}
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: winit::event::DeviceId,
        event: DeviceEvent,
    ) {
        let Some(gs) = self.state.as_mut() else {
            return;
        };
        if !gs.cursor_locked || gs.screen != GameScreen::Playing {
            return;
        }
        if let DeviceEvent::MouseMotion { delta: (dx, dy) } = event {
            let sensitivity = gs.settings.mouse_sensitivity;
            gs.camera.yaw += dx as f32 * sensitivity;
            gs.camera.pitch = (gs.camera.pitch - dy as f32 * sensitivity).clamp(-1.55, 1.55);
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(gs) = self.state.as_ref() {
            gs.window.request_redraw();
        }
    }
}

fn main() {
    env_logger::init();
    let event_loop = EventLoop::new().expect("Failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App::default();
    event_loop.run_app(&mut app).expect("Event loop error");
}
