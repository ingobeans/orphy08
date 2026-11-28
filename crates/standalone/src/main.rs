#![allow(clippy::missing_safety_doc)]

use macroquad::{miniquad::window::screen_size, prelude::*};
use orphy08::*;

fn window() -> Conf {
    Conf {
        window_title: "orphy08".to_string(),
        window_width: 128 * 5,
        window_height: 128 * 5,
        ..Default::default()
    }
}
/// Swaps the Red and Blue color channels in a pixel buffer
fn swap_red_blue(pixels: &mut [u8]) {
    for chunk in pixels.chunks_exact_mut(4) {
        chunk.swap(0, 2);
    }
}

#[macroquad::main(window)]
async fn main() {
    let (_, video_data_addr) = access_shared_memory(VIDEO_MEMORY_LABEL, VIDEO_DATA_SIZE, true);
    let (_, input_map_addr) = access_shared_memory(INPUT_MAP_MEMORY_LABEL, INPUT_MAP_SIZE, true);
    set_up_memory_cleanup();

    let cart = std::env::args().nth(1).unwrap_or_default();
    let rx = launch_orphy08(&cart, true, video_data_addr as _);

    let texture = Texture2D::from_rgba8(128, 128, &[0; VIDEO_DATA_SIZE]);
    texture.set_filter(FilterMode::Nearest);

    loop {
        // Draw new frame if it is available
        if let Ok(OrphyMessage::NewFrame) = rx.try_recv() {
            let mut pixels = unsafe {
                let pixels =
                    std::slice::from_raw_parts(video_data_addr as *mut u8, VIDEO_DATA_SIZE);
                pixels.to_vec()
            };

            // Pico-8 uses the BGRA color format, while macroquad requires RGBA
            swap_red_blue(&mut pixels);

            texture.update_from_bytes(128, 128, &pixels[..]);
        }

        fn get_pico8_key(key: KeyCode) -> Option<Pico8KeyCode> {
            match key {
                KeyCode::Right => Some(Pico8KeyCode::Right),
                KeyCode::Left => Some(Pico8KeyCode::Left),
                KeyCode::Up => Some(Pico8KeyCode::Up),
                KeyCode::Down => Some(Pico8KeyCode::Down),
                KeyCode::Z => Some(Pico8KeyCode::O),
                KeyCode::X => Some(Pico8KeyCode::X),
                _ => None,
            }
        }

        for key in get_keys_pressed() {
            if let Some(key) = get_pico8_key(key) {
                set_pico8_key_map_state(key, true, 0, input_map_addr as _);
            }
        }
        for key in get_keys_released() {
            if let Some(key) = get_pico8_key(key) {
                set_pico8_key_map_state(key, false, 0, input_map_addr as _);
            }
        }

        let (mut screen_w, mut screen_h) = screen_size();
        let scale = screen_dpi_scale();
        screen_w /= scale;
        screen_h /= scale;
        let scale_factor = (screen_w / 128.0).min(screen_h / 128.0);
        let size = 128.0 * scale_factor;
        let x = (screen_w - size) / 2.0;
        let y = (screen_h - size) / 2.0;

        draw_texture_ex(
            &texture,
            x,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::new(size, size)),
                ..Default::default()
            },
        );
        next_frame().await
    }
}
