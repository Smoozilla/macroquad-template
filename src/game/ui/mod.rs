use macroquad::prelude::*;

use crate::game::state::State;

pub struct UI {}

impl UI {
    pub fn hud(state:&State) {
        if state.gameover {
                draw_text("GAME OVER", (screen_width()*0.5) - 100., (screen_height()*0.5) - 48., 48., WHITE);
        } else {
            if state.paused {
                draw_text("PAUSED", (screen_width()*0.5) - 100., (screen_height()*0.5) - 48., 48., WHITE);
            } else {
                draw_text(&format!("Points: {}", state.points), screen_width()*0.4, 30., 50., WHITE);
            }
        }
    }
}