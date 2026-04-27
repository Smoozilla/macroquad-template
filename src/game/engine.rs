use macroquad::{miniquad::window::screen_size, prelude::*};

use crate::game::{mobile::{Behaviour, MOBILE_MAX_HP, Mobile}, pickup::{Pickup, PickupKind}, state::State, ui::UI};



pub struct Engine {
    mobiles:Vec<Mobile>,
    pickups:Vec<Pickup>,
    next_spawn_in:f32,
}

impl Engine {
    pub fn new(_state:&mut State) -> Self {
        Self {
            mobiles:vec![
                Mobile::player(Vec2::ZERO),
                Mobile::new(screen_size().into()),
            ],
            pickups:vec![],
            next_spawn_in:0.,
        }
    }

    pub fn update(&mut self, state:&mut State) {
        self.spawn_pickups(state);
        self.update_behaviour(state);
        self.update_movement(state);
        self.update_mobiles(state);
    }

    pub fn draw(&self, state:&State) {
        for pickup in self.pickups.iter() {
            pickup.draw(state);
        }
        // this is extremely simple and doesn't consider z order
        //  More advanced games would use this area to setup a shader pipeline and draw instances in proper order
        for mobile in self.mobiles.iter() {
            mobile.draw(state);
        }

        UI::hud(state);
    }

    fn spawn_pickups(&mut self, state:&State) {
        self.next_spawn_in -= state.delta;
        if self.next_spawn_in <= 0. {
            self.next_spawn_in = rand::gen_range(0.5, 1.5);
            let position = vec2(rand::gen_range(0., screen_width()), rand::gen_range(0., screen_height()));
            if rand::gen_range(0, 2) == 1 {
                self.pickups.push(Pickup::food(position));
            } else {
                self.pickups.push(Pickup::poison(position));
            }
        }
        // keep an opponent
        if self.mobiles.len() < 2 {
            self.mobiles.push(Mobile::new(screen_size().into()));
        }
    }

    fn update_behaviour(&mut self, state:&State) {
        for mobile in self.mobiles.iter_mut() {
            match mobile.behaviour {
                // apply user movement
                Behaviour::Player => {
                    if let Some(target) = state.input.move_dir {
                        mobile.target = Some(mobile.position + target);
                    } else { mobile.target = None; }
                },
                Behaviour::NPC => {
                    //look for food, go to it
                    if let Some(food) = self.pickups.iter().find(|p|match p.kind{PickupKind::Food=>true,_=>false}) {
                        mobile.target = Some(food.position);
                    } else { mobile.target = None; }
                }
            }
        }
    }

    fn update_movement(&mut self, state:&mut State) {
        for i in 0..self.mobiles.len() { //yes this is less rust 'safe' but this is a borrow fighting nightmare otherwise. just be careful and smart, and all good.
            // since a mobile can be removed during the loop, double check the i is safe to use still
            if i >= self.mobiles.len() { return; }
            //cache previous movement before movement
            self.mobiles[i].prev_pos = self.mobiles[i].position;
            if let Some(target) = self.mobiles[i].target {
                let velocity = (target - self.mobiles[i].position).normalize_or_zero();
                let distance = self.mobiles[i].speed * state.delta;
                self.mobiles[i].position = (self.mobiles[i].position + velocity * distance)
                    .clamp(Vec2::ZERO, screen_size().into());
                if let Some(pickup) = self.try_pickup(i) {
                    self.handle_pickup(pickup, i, state);
                }
            }
        }
    }

    fn update_mobiles(&mut self, state:&State) {
        for mobile in self.mobiles.iter_mut() {
            mobile.update(state);
        }
    }

    fn handle_pickup(&mut self, pickup:Pickup, mobile_index:usize, state:&mut State) {
        match pickup.kind {
            PickupKind::Food => {
                state.points += 1;
                //optionally heal on pickup
                //self.mobiles[mobile_index].hp = MOBILE_MAX_HP.min(self.mobiles[mobile_index].hp + 1);
                self.mobiles[mobile_index].radius += 2.0;
                self.mobiles[mobile_index].speed += 2.0;
                state.play_sound(super::data::sounds::SoundID::Pickup);
            },
            PickupKind::Poison => {
                if self.mobiles[mobile_index].hp <= 1 {
                    //ded
                    if mobile_index == 0 {
                        //game over
                        state.gameover = true;
                    } else {
                        self.mobiles.swap_remove(mobile_index);
                    }
                } else { self.mobiles[mobile_index].hp -= 1; }
                state.play_sound(super::data::sounds::SoundID::Damage);
            },
        }
    }

    fn try_pickup(&mut self, mobile_index:usize) -> Option<Pickup> {
        // super simple collision, works well for simple games, breaks down with many pickups.
        // to advance this further, use a custom spatial grid or the query pipeline in parry2d/rapier2d for example.
        for i in 0..self.pickups.len() {
            if self.pickups[i].position.distance(self.mobiles[mobile_index].position) <= self.pickups[i].radius + self.mobiles[mobile_index].radius {
                return Some(self.pickups.swap_remove(i));
            }
        }
        None
    }
}