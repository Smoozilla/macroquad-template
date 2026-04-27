
use macroquad::prelude::*;

use crate::game::state::State;

pub static MOBILE_MAX_HP:u8 = 10;

#[derive(Default)]
pub enum Behaviour {
    #[default]
    NPC,
    Player,
}

#[derive(Default)]
pub struct Mobile {
    pub behaviour:Behaviour,
    pub position:Vec2,
    pub radius:f32,
    pub speed:f32,
    pub hp:u8,
    pub target:Option<Vec2>,

    pub prev_pos:Vec2, //for render alpha
    pub prev_rot:f32,

    // 'animation'
    rotation:f32,
    rot_toggle:bool,
}

impl Mobile {
    pub fn player(position:Vec2) -> Self {
        Self {
            behaviour:Behaviour::Player,
            speed:100.,
            radius:10.,
            position,
            hp:MOBILE_MAX_HP,
            ..Default::default()
        }
    }
    pub fn new(position:Vec2) -> Self {
        Self {
            speed:90.,
            radius:10.,
            position,
            hp:MOBILE_MAX_HP,
            ..Default::default()
        }
    }
    pub fn update(&mut self, state:&State) {
        //wobble 'animation'
        if self.target.is_some() {
            self.prev_rot = self.rotation;
            self.rotation += state.delta * 2.0 * if self.rot_toggle {-1.}else{1.};
            if self.rotation.abs() > 0.25 { self.rot_toggle = !self.rot_toggle; }
        } else {
            // reset rotation to 0 when stopping, but also get the smoothing effect as much as possible
            if self.rotation == 0. { self.prev_rot = 0.; }
            self.rotation = 0.;
        }
    }
    pub fn draw(&self, state:&State) {
        let size = self.radius * 3.0;
        let h_size = size * 0.5;
        let position = self.prev_pos.lerp(self.position, state.ralpha) - h_size;
        //debug collision
        //draw_circle(position.x + h_size, position.y + h_size, self.radius, GREEN);
        draw_texture_ex(&state.data.ferris, position.x, position.y, WHITE, DrawTextureParams {
            dest_size:Some(vec2(size,size)), //TODO: Aspect ratio so resize is even for h/w
            rotation:self.prev_rot.lerp(self.rotation, state.ralpha),
            ..Default::default()
        });

        draw_rectangle_ex(position.x+h_size, position.y + size, size * (self.hp as f32 / MOBILE_MAX_HP as f32), self.radius * 0.25, DrawRectangleParams {
            offset:vec2(0.5,0.5),
            color:RED,
            ..Default::default()
        });
    }
}