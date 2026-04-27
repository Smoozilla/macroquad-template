use macroquad::prelude::*;

use crate::game::state::State;

pub enum PickupKind {
    Food,
    Poison,
}

pub struct Pickup {
    pub position:Vec2,
    pub prev_pos:Vec2,
    pub kind:PickupKind,
    pub color:Color,
    pub radius:f32,
}

impl Pickup {
    pub fn food(position:Vec2) -> Self {
        Self {
            position,
            prev_pos:position,
            kind:PickupKind::Food,
            color:GREEN,
            radius:20.,
        }
    }
    pub fn poison(position:Vec2) -> Self {
        Self {
            position,
            prev_pos:position,
            kind:PickupKind::Poison,
            color:RED,
            radius:10.,
        }
    }
    pub fn draw(&self, state:&State) {
        let position = self.prev_pos.lerp(self.position, state.ralpha);
        draw_circle(position.x, position.y, self.radius, self.color);
    }
}