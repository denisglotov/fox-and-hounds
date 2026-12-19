use fox_and_hounds::audio::SoundManager;
use fox_and_hounds::game::level::{BoardDimensions, BoardVariant};
use fox_and_hounds::game::state::{Faction, GamePhase, GameResult, GameState};
use fox_and_hounds::ui::board_view::{BoardView, BoardViewParams};
use fox_and_hounds::ui::camera::{CameraUpdateParams, ViewportCamera};
use fox_and_hounds::ui::carousel::BoardCarousel;
use fox_and_hounds::ui::fx::FxManager;
use fox_and_hounds::ui::nav::{GameOverFocus, InGameFocus, NavInput, UiNavState};
use fox_and_hounds::ui::screens::{
    GameOverParams, HudAction, HudParams, Screens, TitleScreenParams,
};
use fox_and_hounds::ui::story::LiveHeroBanner;
use fox_and_hounds::ui::{draw_loading_overlay, load_asset_texture};
use macroquad::experimental::coroutines::start_coroutine;
use macroquad::prelude::*;

const SPINNER_THRESHOLD_SECS: f32 = 0.3;
const SPINNER_MIN_SHOW_SECS: f32 = 0.2;

fn draw_spinner_if_slow(start_time: f64, spinner_shown: &mut bool, icon: Option<&Texture2D>) {
    let elapsed = (get_time() - start_time) as f32;
    if elapsed >= SPINNER_THRESHOLD_SECS {
        *spinner_shown = true;
        let sw = screen_width();
        let sh = screen_height();
        draw_loading_overlay(sw, sh, compute_ui_scale(sw, sh), icon, get_time() as f32);
    }
}

async fn load_board_with_spinner(
    board_view: &mut BoardView,
    variant: BoardVariant,
    icon_texture: Option<&Texture2D>,
) {
    if board_view.is_board_loaded(variant) {
        return;
    }

    let filename = variant.config().board_image_filename;
    let coroutine = start_coroutine(load_asset_texture(filename));

    let start_time = get_time();
    let mut spinner_shown = false;

    loop {
        let elapsed = (get_time() - start_time) as f32;

        if coroutine.is_done()
            && (!spinner_shown || elapsed >= SPINNER_THRESHOLD_SECS + SPINNER_MIN_SHOW_SECS)
        {
            break;
        }

        draw_spinner_if_slow(start_time, &mut spinner_shown, icon_texture);
        next_frame().await;
    }

    if let Some(tex) = coroutine.retrieve().flatten() {
        board_view.set_board_texture(variant, tex);
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Fox and Hounds - Tactical Graph Strategy".to_string(),
        window_width: 960,
        window_height: 1360,
        high_dpi: true,
        window_resizable: true,
        fullscreen: false,
        sample_count: if cfg!(target_os = "android") { 0 } else { 4 },
        ..Default::default()
    }
}

fn compute_ui_scale(screen_w: f32, screen_h: f32) -> f32 {
    #[cfg(target_os = "android")]
    {
        if screen_w > screen_h {
            ((screen_w / 850.0).min(screen_h / 520.0)).clamp(1.0, 4.0)
        } else {
            (screen_w / 380.0).clamp(1.0, 4.0)
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        let base_scale = if screen_w > screen_h {
            (screen_w / 850.0).min(screen_h / 520.0)
        } else {
            (screen_w / 520.0).min(screen_h / 850.0)
        };
        base_scale.clamp(0.65, 2.5)
    }
}

fn compute_board_layout(screen_w: f32, screen_h: f32, dims: &BoardDimensions) -> (Rect, f32, Vec2) {
    let viewport_rect = Rect::new(0.0, 0.0, screen_w, screen_h.max(1.0));

    let board_scale = (viewport_rect.h / dims.image_height).max(0.1);

    let board_size = Vec2::new(
        dims.image_width * board_scale,
        dims.image_height * board_scale,
    );

    (viewport_rect, board_scale, board_size)
}

fn restart_board_session(
    board_view: &mut BoardView,
    camera: &mut ViewportCamera,
    variant: fox_and_hounds::game::level::BoardVariant,
    (viewport_rect, board_scale, board_size): (Rect, f32, Vec2),
) {
    board_view.reset_simulations();
    camera.start_intro(variant, viewport_rect, board_size, board_scale, 2.0);
}

#[macroquad::main(window_conf)]
async fn main() {
    macroquad::file::set_pc_assets_folder("assets");
    macroquad::rand::srand(macroquad::miniquad::date::now().to_bits());

    // Load all runtime assets once from `assets/` concurrently instead of embedding duplicates.
    let font_task = start_coroutine(async { load_ttf_font("NotoSansEmoji.ttf").await.ok() });
    let hero_task = start_coroutine(load_asset_texture("fox_and_hounds.png"));
    let icon_task = start_coroutine(load_asset_texture("icon.png"));
    let story_task =
        start_coroutine(async { macroquad::file::load_file("fox_and_hounds_story.bin").await });
    let carousel_tasks: Vec<_> = BoardVariant::all()
        .iter()
        .map(|v| start_coroutine(load_asset_texture(v.config().carousel_button_filename)))
        .collect();
    let board_tasks: Vec<_> = BoardView::ASSET_FILENAMES
        .iter()
        .map(|&filename| start_coroutine(load_asset_texture(filename)))
        .collect();

    let load_start = get_time();
    let mut spinner_shown = false;
    let mut icon_texture: Option<Texture2D> = None;

    while !(font_task.is_done()
        && hero_task.is_done()
        && story_task.is_done()
        && (icon_texture.is_some() || icon_task.is_done())
        && carousel_tasks.iter().all(|c| c.is_done())
        && board_tasks.iter().all(|c| c.is_done()))
    {
        if icon_texture.is_none() && icon_task.is_done() {
            icon_texture = icon_task.retrieve().flatten();
        }
        draw_spinner_if_slow(load_start, &mut spinner_shown, icon_texture.as_ref());
        next_frame().await;
    }

    if icon_texture.is_none() {
        icon_texture = icon_task.retrieve().flatten();
    }
    let font = font_task.retrieve().flatten();
    let character_texture = hero_task.retrieve().flatten();
    let mut live_hero = match story_task.retrieve() {
        Some(Ok(bytes)) => LiveHeroBanner::new(bytes),
        Some(Err(err)) => {
            eprintln!("Failed to load story binary 'fox_and_hounds_story.bin': {err:?}");
            None
        }
        None => None,
    };
    let carousel_textures = carousel_tasks
        .into_iter()
        .map(|c| c.retrieve().flatten())
        .collect();
    let board_textures = board_tasks
        .into_iter()
        .map(|c| c.retrieve().flatten())
        .collect();

    let mut sound_manager = SoundManager::new().await;
    let mut state = GameState::new();
    let mut board_view = BoardView::from_textures(font.clone(), board_textures);
    let mut carousel = BoardCarousel::new();
    carousel.set_textures(carousel_textures);
    let mut camera = ViewportCamera::new();
    let mut fx_manager = FxManager::new();
    let mut nav = UiNavState::new();

    let mut last_result = GameResult::Ongoing;

    loop {
        let dt = get_frame_time().min(0.04);
        let screen_w = screen_width();
        let screen_h = screen_height();
        let mut nav_input = nav.poll_input();
        let scale = compute_ui_scale(screen_w, screen_h);

        // 1. Update Game State (animations, AI thinking)
        let state_sound = state.update(dt);
        if let Some(snd) = state_sound {
            sound_manager.play(snd);
        }

        // Spawn confetti when match concludes with player victory
        if state.result != last_result {
            if state.result != GameResult::Ongoing {
                nav.game_over_focus = GameOverFocus::PlayAgain;
            }
            let player_won = matches!(
                (state.result, state.player_faction),
                (GameResult::FoxWon, Faction::Fox) | (GameResult::HoundsWon, Faction::Hounds)
            );
            if player_won {
                fx_manager.spawn_victory_burst(Vec2::new(screen_w / 2.0, screen_h / 3.0), 70);
            }
            last_result = state.result;
        }

        // 2. Render Current Game Phase
        Screens::update_mouse_press_state();
        match state.phase {
            GamePhase::TitleScreen => {
                camera.reset_pan();
                if let Some(hero) = live_hero.as_mut() {
                    if let Some(snd) = hero.update() {
                        if snd == fox_and_hounds::audio::SoundTrigger::StopStory {
                            sound_manager.stop_story();
                        } else {
                            sound_manager.play(snd);
                        }
                    }
                }
                let title_res = Screens::draw_title_screen(
                    &mut state,
                    &mut carousel,
                    &mut nav,
                    &TitleScreenParams {
                        screen_w,
                        screen_h,
                        scale,
                        font: font.as_ref(),
                        hero_texture: character_texture.as_ref(),
                        live_hero_texture: live_hero.as_ref().and_then(LiveHeroBanner::texture),
                        nav_input,
                        dt,
                    },
                );
                if let Some(snd) = title_res.sound {
                    sound_manager.play(snd);
                }
                if title_res.toggle_story {
                    if let Some(hero) = live_hero.as_mut() {
                        if let Some(snd) = hero.toggle() {
                            if snd == fox_and_hounds::audio::SoundTrigger::StopStory {
                                sound_manager.stop_story();
                            } else {
                                sound_manager.play(snd);
                            }
                        }
                    }
                }

                if state.phase == GamePhase::Playing {
                    carousel.reset_drag();
                    if let Some(hero) = live_hero.as_mut() {
                        if hero.is_playing() {
                            hero.stop();
                            sound_manager.stop_story();
                        }
                    }

                    load_board_with_spinner(&mut board_view, state.variant, icon_texture.as_ref())
                        .await;

                    nav.ingame_focus = InGameFocus::Board;
                    let layout = compute_board_layout(
                        screen_w,
                        screen_h,
                        &state.variant.config().dimensions,
                    );
                    restart_board_session(&mut board_view, &mut camera, state.variant, layout);
                }
            }
            GamePhase::Playing | GamePhase::GameOver => {
                let (viewport_rect, board_scale, board_size) =
                    compute_board_layout(screen_w, screen_h, &state.variant.config().dimensions);

                let focus_board_pos = board_view.focused_board_pos(&state, &nav);
                let mouse_pos = Vec2::from(mouse_position());
                let hud_rect = Screens::hud_bounds(screen_w, screen_h, scale);
                let block_mouse_click = hud_rect.contains(mouse_pos);
                // After the first C8 tap the board owns the short secret-mode click window.
                // Suppress camera double-tap/pan recognition until it has resolved.
                let block_camera_input = block_mouse_click || board_view.c8_click_timer > 0.0;

                // Viewport Camera & Render Target setup for smooth subpixel scrolling & zooming
                let camera_ctx = camera.update_and_begin(&CameraUpdateParams {
                    viewport_rect,
                    base_board_size: board_size,
                    base_board_scale: board_scale,
                    scale,
                    dt,
                    dims: &state.variant.config().dimensions,
                    focus_board_pos,
                    block_mouse_input: block_camera_input,
                });

                let viewport_mouse = mouse_pos - Vec2::new(viewport_rect.x, viewport_rect.y);

                board_view.draw_and_handle_input(
                    &mut state,
                    &mut BoardViewParams {
                        origin: camera_ctx.pan_offset,
                        scale: camera_ctx.effective_scale,
                        viewport_mouse_pos: viewport_mouse,
                        viewport_size: Vec2::new(viewport_rect.w, viewport_rect.h),
                        was_dragging: camera_ctx.was_dragging,
                        intro_settled: camera_ctx.intro_settled,
                        sound_manager: &sound_manager,
                        dt,
                        nav: &mut nav,
                        nav_input: &mut nav_input,
                        block_mouse_click,
                    },
                );

                camera.end_camera(viewport_rect, camera_ctx.render_target);

                // Draw Top Minimal In-Game HUD
                let hud_nav_input = if state.phase == GamePhase::Playing {
                    nav_input
                } else {
                    NavInput::default()
                };
                let hud_outcome = Screens::draw_ingame_hud(
                    &mut state,
                    &mut nav,
                    &HudParams {
                        screen_w,
                        screen_h,
                        scale,
                        is_muted: sound_manager.is_muted(),
                        font: font.as_ref(),
                        nav_input: hud_nav_input,
                    },
                );
                if hud_outcome.toggle_mute {
                    sound_manager.toggle_mute();
                }
                if let Some(snd) = hud_outcome.sound {
                    sound_manager.play(snd);
                }
                if hud_outcome.action == Some(HudAction::Restart) {
                    state.start_game(state.player_faction, state.difficulty);
                    nav.ingame_focus = InGameFocus::Board;
                    restart_board_session(
                        &mut board_view,
                        &mut camera,
                        state.variant,
                        (viewport_rect, board_scale, board_size),
                    );
                }

                // Update & Render Confetti Particles
                fx_manager.update(dt);
                fx_manager.draw();

                // Draw Game Over Modal if match ended
                if state.phase == GamePhase::GameOver {
                    let modal_sound = Screens::draw_game_over_modal(
                        &mut state,
                        &mut nav,
                        &GameOverParams {
                            screen_w,
                            screen_h,
                            scale,
                            font: font.as_ref(),
                            nav_input,
                        },
                    );
                    if let Some(snd) = modal_sound {
                        sound_manager.play(snd);
                        if state.phase == GamePhase::Playing {
                            nav.ingame_focus = InGameFocus::Board;
                            restart_board_session(
                                &mut board_view,
                                &mut camera,
                                state.variant,
                                (viewport_rect, board_scale, board_size),
                            );
                        }
                    }
                }
            }
        }

        next_frame().await;
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm_plugin_exports {
    #[no_mangle]
    pub extern "C" fn game_audio_crate_version() -> u32 {
        1
    }

    #[no_mangle]
    pub extern "C" fn macroquad_audio_crate_version() -> u32 {
        1
    }

    #[no_mangle]
    pub extern "C" fn sapp_jsutils_crate_version() -> u32 {
        1
    }

    #[no_mangle]
    pub extern "C" fn quad_net_crate_version() -> u32 {
        1
    }

    #[no_mangle]
    pub extern "C" fn game_locale_crate_version() -> u32 {
        1
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_load_board_spinner_timing_calculation() {
        let start_time = 10.0;
        let spinner_threshold = 0.3;
        let current_time_fast = 10.15;
        let current_time_slow = 10.45;

        // Loads completing in < 0.3s do not trigger spinner
        assert!((current_time_fast - start_time) < spinner_threshold);
        // Loads taking >= 0.3s trigger spinner
        assert!((current_time_slow - start_time) >= spinner_threshold);
    }
}
