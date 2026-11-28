use enum_iterator::{Sequence, cardinality};

use crate::sdl_types::SDL_Scancode;

/// Write a key event to the key map loaded as shared memory
///
/// Player can only be 0 or 1
pub fn set_pico8_key_map_state(
    code: Pico8KeyCode,
    pressed_state: bool,
    player: u8,
    shared_addr: *mut u8,
) {
    unsafe {
        *shared_addr.add(player as usize * cardinality::<Pico8KeyCode>() + code as usize) =
            if pressed_state { 1 } else { 0 };
    }
}

#[derive(Sequence)]
pub enum Pico8KeyCode {
    Left,
    Right,
    Up,
    Down,
    O,
    X,
}

impl Pico8KeyCode {
    pub fn to_scancode(self, player: u8) -> SDL_Scancode {
        if player == 0 {
            match self {
                Pico8KeyCode::Left => SDL_Scancode::SDL_SCANCODE_LEFT,
                Pico8KeyCode::Right => SDL_Scancode::SDL_SCANCODE_RIGHT,
                Pico8KeyCode::Up => SDL_Scancode::SDL_SCANCODE_UP,
                Pico8KeyCode::Down => SDL_Scancode::SDL_SCANCODE_DOWN,
                Pico8KeyCode::O => SDL_Scancode::SDL_SCANCODE_Z,
                Pico8KeyCode::X => SDL_Scancode::SDL_SCANCODE_X,
            }
        } else if player == 1 {
            match self {
                Pico8KeyCode::Left => SDL_Scancode::SDL_SCANCODE_S,
                Pico8KeyCode::Right => SDL_Scancode::SDL_SCANCODE_F,
                Pico8KeyCode::Up => SDL_Scancode::SDL_SCANCODE_E,
                Pico8KeyCode::Down => SDL_Scancode::SDL_SCANCODE_D,
                Pico8KeyCode::O => SDL_Scancode::SDL_SCANCODE_W,
                Pico8KeyCode::X => SDL_Scancode::SDL_SCANCODE_Q,
            }
        } else {
            eprintln!(
                "ERROR: player {} is not supported. Allowed values are: 0 and 1",
                player
            );
            SDL_Scancode::SDL_SCANCODE_U
        }
    }
}
