use std::collections::HashMap;
use std::path::Path;

use egui::{
    Align2, Color32, Context, FontId, Pos2, Rect, RichText, Rounding, Sense, Stroke,
    TextureHandle, TextureOptions, Vec2,
};

use crate::game::player::Player;
use crate::physics::raycast::RaycastHit;
use crate::world::block::{ALL_PLACEABLE_BLOCKS, BlockId, Face};
use crate::world::chunk::CHUNK_SIZE;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum GameScreen {
    MainMenu,
    Settings { from_pause: bool },
    Playing,
    Paused,
    Inventory,
}

#[derive(Clone, Debug)]
pub struct GameSettings {
    pub fov_deg: f32,
    pub render_distance: i32,
    pub mouse_sensitivity: f32,
    pub view_bobbing: bool,
    pub vsync: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            fov_deg: 70.0,
            render_distance: 4,
            mouse_sensitivity: 0.0022,
            view_bobbing: true,
            vsync: true,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum UiAction {
    None,
    StartWorld,
    Resume,
    MainMenu,
    Quit,
    ApplyVsync,
}

pub struct UiAssets {
    pub menu_bg: TextureHandle,
    pub widgets: TextureHandle,
    pub block_icons: HashMap<BlockId, TextureHandle>,
}

impl UiAssets {
    pub fn load(ctx: &Context) -> Self {
        let menu_bg = load_egui_texture(
            ctx,
            "menu_bg",
            Path::new("assets/textures/gui/menu_background.png"),
        );
        let widgets = load_egui_texture(
            ctx,
            "widgets",
            Path::new("assets/textures/gui/widgets.png"),
        );

        let mut block_icons = HashMap::new();
        for block in ALL_PLACEABLE_BLOCKS {
            let path = Path::new("assets/textures/block").join(block.icon_texture_name());
            let tex = load_egui_texture(ctx, block.name(), &path);
            block_icons.insert(block, tex);
        }

        Self {
            menu_bg,
            widgets,
            block_icons,
        }
    }
}

fn load_egui_texture(ctx: &Context, name: &str, path: &Path) -> TextureHandle {
    let img = image::open(path)
        .unwrap_or_else(|e| panic!("Failed to load UI texture {:?}: {}", path, e))
        .to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    ctx.load_texture(name, color_image, TextureOptions::NEAREST)
}

pub fn seed_from_str(input: &str) -> u32 {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return 42;
    }
    if let Ok(num) = trimmed.parse::<i64>() {
        return num as u32;
    }
    let mut hash: u32 = 2166136261;
    for b in trimmed.as_bytes() {
        hash ^= *b as u32;
        hash = hash.wrapping_mul(16777619);
    }
    hash
}

fn draw_menu_background(ctx: &Context, assets: &UiAssets, dim: bool) {
    let screen = ctx.screen_rect();
    let painter = ctx.layer_painter(egui::LayerId::background());
    // Tile CozyUI menu_background.png
    let tile_size = 64.0;
    let uv = Rect::from_min_max(
        Pos2::ZERO,
        Pos2::new(screen.width() / tile_size, screen.height() / tile_size),
    );
    painter.image(
        assets.menu_bg.id(),
        screen,
        uv,
        if dim {
            Color32::from_rgb(130, 130, 130)
        } else {
            Color32::from_rgb(185, 185, 185)
        },
    );
}

fn mc_button(ui: &mut egui::Ui, assets: &UiAssets, label: &str, width: f32, height: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        // CozyUI widgets.png: normal button at y=66..86, hovered at y=86..106 (of 256)
        let v_min = if hovered { 86.0 / 256.0 } else { 66.0 / 256.0 };
        let v_max = if hovered { 106.0 / 256.0 } else { 86.0 / 256.0 };
        let uv = Rect::from_min_max(Pos2::new(0.0, v_min), Pos2::new(200.0 / 256.0, v_max));
        ui.painter().image(assets.widgets.id(), rect, uv, Color32::WHITE);

        let text_color = if hovered {
            Color32::from_rgb(255, 255, 160)
        } else {
            Color32::WHITE
        };
        ui.painter().text(
            rect.center() + Vec2::new(1.5, 1.5),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(18.0),
            Color32::from_black_alpha(160),
        );
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(18.0),
            text_color,
        );
    }
    response.clicked()
}

pub fn draw_main_menu(
    ctx: &Context,
    assets: &UiAssets,
    seed_input: &mut String,
) -> UiAction {
    draw_menu_background(ctx, assets, false);
    let mut action = UiAction::None;

    egui::CentralPanel::default()
        .frame(egui::Frame::none())
        .show(ctx, |ui| {
            let center = ui.max_rect().center();
            ui.allocate_new_ui(
                egui::UiBuilder::new().max_rect(Rect::from_center_size(
                    center,
                    Vec2::new(360.0, 360.0),
                )),
                |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new("MINERUST")
                                .size(48.0)
                                .strong()
                                .color(Color32::WHITE),
                        );
                        ui.label(
                            RichText::new("Custom Rust + wgpu Voxel Engine")
                                .size(14.0)
                                .color(Color32::from_rgb(220, 220, 140)),
                        );
                        ui.add_space(28.0);

                        ui.label(
                            RichText::new("World Seed (number or text):")
                                .size(14.0)
                                .color(Color32::WHITE),
                        );
                        ui.add_space(4.0);
                        ui.add(
                            egui::TextEdit::singleline(seed_input)
                                .desired_width(300.0)
                                .hint_text("e.g. 42 or minerust"),
                        );
                        ui.add_space(16.0);

                        if mc_button(ui, assets, "Play World", 300.0, 42.0) {
                            action = UiAction::StartWorld;
                        }
                        ui.add_space(10.0);
                        if mc_button(ui, assets, "Settings", 300.0, 42.0) {
                            // Handled by caller switching screen
                            action = UiAction::ApplyVsync; // Wait: let's use dedicated screen transition
                        }
                        ui.add_space(10.0);
                        if mc_button(ui, assets, "Quit", 300.0, 42.0) {
                            action = UiAction::Quit;
                        }
                    });
                },
            );
        });

    action
}

pub enum MenuAction {
    None,
    StartWorld,
    OpenSettings,
    Back,
    Resume,
    MainMenu,
    Quit,
    ChangedVsync,
}

pub fn draw_main_menu_v2(
    ctx: &Context,
    assets: &UiAssets,
    seed_input: &mut String,
) -> MenuAction {
    draw_menu_background(ctx, assets, false);
    let mut action = MenuAction::None;

    egui::CentralPanel::default()
        .frame(egui::Frame::none())
        .show(ctx, |ui| {
            let center = ui.max_rect().center();
            ui.allocate_new_ui(
                egui::UiBuilder::new().max_rect(Rect::from_center_size(
                    center,
                    Vec2::new(360.0, 360.0),
                )),
                |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new("MINERUST")
                                .size(48.0)
                                .strong()
                                .color(Color32::WHITE),
                        );
                        ui.label(
                            RichText::new("Custom Rust + wgpu Voxel Engine")
                                .size(14.0)
                                .color(Color32::from_rgb(230, 230, 120)),
                        );
                        ui.add_space(26.0);

                        ui.label(
                            RichText::new("World Seed (number or text):")
                                .size(14.0)
                                .color(Color32::WHITE),
                        );
                        ui.add_space(4.0);
                        ui.add(
                            egui::TextEdit::singleline(seed_input)
                                .desired_width(300.0)
                                .hint_text("42"),
                        );
                        ui.add_space(16.0);

                        if mc_button(ui, assets, "Play World", 300.0, 42.0) {
                            action = MenuAction::StartWorld;
                        }
                        ui.add_space(10.0);
                        if mc_button(ui, assets, "Settings", 300.0, 42.0) {
                            action = MenuAction::OpenSettings;
                        }
                        ui.add_space(10.0);
                        if mc_button(ui, assets, "Quit", 300.0, 42.0) {
                            action = MenuAction::Quit;
                        }
                    });
                },
            );
        });

    action
}

pub fn draw_pause_menu(ctx: &Context, assets: &UiAssets) -> MenuAction {
    let screen = ctx.screen_rect();
    ctx.layer_painter(egui::LayerId::background()).rect_filled(
        screen,
        0.0,
        Color32::from_black_alpha(140),
    );
    let mut action = MenuAction::None;

    egui::CentralPanel::default()
        .frame(egui::Frame::none())
        .show(ctx, |ui| {
            let center = ui.max_rect().center();
            ui.allocate_new_ui(
                egui::UiBuilder::new().max_rect(Rect::from_center_size(
                    center,
                    Vec2::new(320.0, 280.0),
                )),
                |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("Game Paused").size(28.0).strong().color(Color32::WHITE));
                        ui.add_space(24.0);
                        if mc_button(ui, assets, "Back to Game", 300.0, 42.0) {
                            action = MenuAction::Resume;
                        }
                        ui.add_space(10.0);
                        if mc_button(ui, assets, "Settings", 300.0, 42.0) {
                            action = MenuAction::OpenSettings;
                        }
                        ui.add_space(10.0);
                        if mc_button(ui, assets, "Save & Quit to Title", 300.0, 42.0) {
                            action = MenuAction::MainMenu;
                        }
                    });
                },
            );
        });

    action
}

pub fn draw_settings_menu(
    ctx: &Context,
    assets: &UiAssets,
    settings: &mut GameSettings,
    from_pause: bool,
) -> MenuAction {
    if from_pause {
        let screen = ctx.screen_rect();
        ctx.layer_painter(egui::LayerId::background()).rect_filled(
            screen,
            0.0,
            Color32::from_black_alpha(160),
        );
    } else {
        draw_menu_background(ctx, assets, true);
    }

    let mut action = MenuAction::None;
    egui::CentralPanel::default()
        .frame(egui::Frame::none())
        .show(ctx, |ui| {
            let center = ui.max_rect().center();
            ui.allocate_new_ui(
                egui::UiBuilder::new().max_rect(Rect::from_center_size(
                    center,
                    Vec2::new(420.0, 360.0),
                )),
                |ui| {
                    egui::Frame::none()
                        .fill(Color32::from_black_alpha(180))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(20.0)
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new("Settings").size(26.0).strong().color(Color32::WHITE),
                                );
                            });
                            ui.add_space(16.0);

                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("FOV: {:.0}", settings.fov_deg)).color(Color32::WHITE));
                                ui.add(egui::Slider::new(&mut settings.fov_deg, 50.0..=110.0).show_value(false));
                            });
                            ui.add_space(8.0);

                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("Render Distance: {} chunks", settings.render_distance)).color(Color32::WHITE));
                                ui.add(egui::Slider::new(&mut settings.render_distance, 2..=10).show_value(false));
                            });
                            ui.add_space(8.0);

                            let mut sens_pct = (settings.mouse_sensitivity / 0.0022 * 100.0).round();
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("Sensitivity: {:.0}%", sens_pct)).color(Color32::WHITE));
                                if ui.add(egui::Slider::new(&mut sens_pct, 25.0..=250.0).show_value(false)).changed() {
                                    settings.mouse_sensitivity = sens_pct / 100.0 * 0.0022;
                                }
                            });
                            ui.add_space(8.0);

                            ui.checkbox(&mut settings.view_bobbing, RichText::new("View Bobbing").color(Color32::WHITE));
                            ui.add_space(4.0);
                            if ui.checkbox(&mut settings.vsync, RichText::new("VSync").color(Color32::WHITE)).changed() {
                                action = MenuAction::ChangedVsync;
                            }

                            ui.add_space(20.0);
                            ui.vertical_centered(|ui| {
                                if mc_button(ui, assets, "Done", 260.0, 40.0) {
                                    action = MenuAction::Back;
                                }
                            });
                        });
                },
            );
        });

    action
}

pub fn draw_hotbar(ctx: &Context, assets: &UiAssets, player: &Player) {
    let screen = ctx.screen_rect();
    let scale = 2.2;
    let bar_w = 182.0 * scale;
    let bar_h = 22.0 * scale;
    let bar_rect = Rect::from_min_size(
        Pos2::new((screen.width() - bar_w) * 0.5, screen.height() - bar_h - 14.0),
        Vec2::new(bar_w, bar_h),
    );

    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, "hotbar".into()));
    // CozyUI widgets.png hotbar: (0,0) -> (182,22)
    let hotbar_uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(182.0 / 256.0, 22.0 / 256.0));
    painter.image(assets.widgets.id(), bar_rect, hotbar_uv, Color32::WHITE);

    // Block icons in each of the 9 slots
    for i in 0..9 {
        let block = player.hotbar[i];
        if let Some(tex) = assets.block_icons.get(&block) {
            let slot_x = bar_rect.min.x + (3.0 + i as f32 * 20.0) * scale;
            let slot_y = bar_rect.min.y + 3.0 * scale;
            let icon_rect = Rect::from_min_size(
                Pos2::new(slot_x, slot_y),
                Vec2::splat(16.0 * scale),
            );
            let tint = match block {
                BlockId::OakLeaves => Color32::from_rgb(110, 200, 70),
                _ => Color32::WHITE,
            };
            painter.image(
                tex.id(),
                icon_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                tint,
            );
        }
    }

    // Selected slot frame from widgets.png: (0,22) -> (24,46)
    let sel_x = bar_rect.min.x + (player.selected_slot as f32 * 20.0 - 1.0) * scale;
    let sel_y = bar_rect.min.y - 1.0 * scale;
    let sel_rect = Rect::from_min_size(Pos2::new(sel_x, sel_y), Vec2::splat(24.0 * scale));
    let sel_uv = Rect::from_min_max(
        Pos2::new(0.0, 22.0 / 256.0),
        Pos2::new(24.0 / 256.0, 46.0 / 256.0),
    );
    painter.image(assets.widgets.id(), sel_rect, sel_uv, Color32::WHITE);

    // Selected block name above hotbar
    painter.text(
        Pos2::new(screen.center().x, bar_rect.min.y - 14.0),
        Align2::CENTER_BOTTOM,
        player.selected_block().name(),
        FontId::proportional(15.0),
        Color32::WHITE,
    );
}

pub fn draw_inventory(ctx: &Context, assets: &UiAssets, player: &mut Player) {
    let screen = ctx.screen_rect();
    ctx.layer_painter(egui::LayerId::background()).rect_filled(
        screen,
        0.0,
        Color32::from_black_alpha(130),
    );

    egui::Window::new("Creative Inventory (Click block to put in active hotbar slot)")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.label(format!("Active Hotbar Slot: {} ({})", player.selected_slot + 1, player.selected_block().name()));
            ui.add_space(8.0);

            egui::Grid::new("inv_grid").spacing(Vec2::splat(8.0)).show(ui, |ui| {
                for (idx, &block) in ALL_PLACEABLE_BLOCKS.iter().enumerate() {
                    if let Some(tex) = assets.block_icons.get(&block) {
                        let tint = match block {
                            BlockId::OakLeaves => Color32::from_rgb(110, 200, 70),
                            _ => Color32::WHITE,
                        };
                        let btn = egui::ImageButton::new((tex.id(), Vec2::splat(40.0)))
                            .tint(tint);
                        let resp = ui.add(btn).on_hover_text(block.name());
                        if resp.clicked() {
                            player.hotbar[player.selected_slot] = block;
                        }
                    }
                    if (idx + 1) % 7 == 0 {
                        ui.end_row();
                    }
                }
            });

            ui.add_space(12.0);
            ui.separator();
            ui.label("Hotbar (click slot to select):");
            ui.horizontal(|ui| {
                for i in 0..9 {
                    let b = player.hotbar[i];
                    let is_sel = i == player.selected_slot;
                    if let Some(tex) = assets.block_icons.get(&b) {
                        let frame_color = if is_sel {
                            Color32::from_rgb(255, 220, 80)
                        } else {
                            Color32::from_gray(90)
                        };
                        let resp = egui::Frame::none()
                            .stroke(Stroke::new(if is_sel { 2.5 } else { 1.0 }, frame_color))
                            .inner_margin(3.0)
                            .show(ui, |ui| {
                                ui.add(egui::Image::new((tex.id(), Vec2::splat(32.0))))
                            });
                        if resp.response.interact(Sense::click()).clicked() {
                            player.selected_slot = i;
                        }
                    }
                }
            });
            ui.add_space(6.0);
            ui.label(RichText::new("Press E or Esc to close").small().color(Color32::LIGHT_GRAY));
        });
}

pub fn draw_f3_debug(
    ctx: &Context,
    fps: u32,
    player: &Player,
    yaw: f32,
    pitch: f32,
    seed: u32,
    render_distance: i32,
    hit: Option<RaycastHit>,
    target_block: Option<BlockId>,
) {
    let pos = player.position;
    let cx = (pos.x.floor() as i32).div_euclid(CHUNK_SIZE as i32);
    let cz = (pos.z.floor() as i32).div_euclid(CHUNK_SIZE as i32);
    let lx = (pos.x.floor() as i32).rem_euclid(CHUNK_SIZE as i32);
    let lz = (pos.z.floor() as i32).rem_euclid(CHUNK_SIZE as i32);

    let yaw_deg = yaw.to_degrees().rem_euclid(360.0);
    let facing = if (45.0..135.0).contains(&yaw_deg) {
        "South (+Z)"
    } else if (135.0..225.0).contains(&yaw_deg) {
        "West (-X)"
    } else if (225.0..315.0).contains(&yaw_deg) {
        "North (-Z)"
    } else {
        "East (+X)"
    };

    let speed = (player.velocity.x * player.velocity.x + player.velocity.z * player.velocity.z).sqrt();

    let mut lines = vec![
        format!("MineRust 0.2.0 (Rust + wgpu + WGSL)"),
        format!("FPS: {} | Render Distance: {} chunks", fps, render_distance),
        format!("XYZ: {:.2} / {:.2} / {:.2}", pos.x, pos.y, pos.z),
        format!("Chunk: {} {} (local {} {} {})", cx, cz, lx, pos.y.floor() as i32, lz),
        format!("Facing: {} ({:.1}° / {:.1}°)", facing, yaw_deg, pitch.to_degrees()),
        format!(
            "Mode: {} | Sprint: {} | Ground: {} | Speed: {:.2} m/s",
            if player.flying { "FLY" } else { "WALK" },
            if player.sprinting { "ON" } else { "OFF" },
            player.on_ground,
            speed
        ),
        format!("Seed: {}", seed),
    ];

    if let (Some(h), Some(b)) = (hit, target_block) {
        lines.push(format!(
            "Looking at: {} {} {} ({})",
            h.block[0],
            h.block[1],
            h.block[2],
            b.name()
        ));
    }

    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, "f3".into()));
    let mut y = 10.0;
    for line in lines {
        let font = FontId::monospace(14.0);
        let galley = painter.layout_no_wrap(line, font, Color32::WHITE);
        let bg_rect = Rect::from_min_size(Pos2::new(8.0, y), galley.size() + Vec2::new(8.0, 2.0));
        painter.rect_filled(bg_rect, 2.0, Color32::from_black_alpha(140));
        painter.galley(Pos2::new(12.0, y + 1.0), galley, Color32::WHITE);
        y += bg_rect.height() + 2.0;
    }
}

// Keep unused Face import out by removing if not needed
#[allow(dead_code)]
fn _unused_face(_f: Face) {}
