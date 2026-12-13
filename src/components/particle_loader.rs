use super::particle::*;
use crate::rng;
use yew::prelude::*;

#[derive(Default, Clone, PartialEq, Eq)]
pub struct Position {
    pub x: u32,
    pub y: u32,
}

/// Cell of a 50×50 grid (in percent, step 2) covering the whole layer.
fn get_random_position() -> Position {
    Position {
        x: rng::range(0, 50) * 2,
        y: rng::range(0, 50) * 2,
    }
}

/// Decorative background of blinking ones and zeros. Rendered into a fixed,
/// viewport-sized layer so it covers the whole screen regardless of page height.
#[function_component]
pub fn ParticleLoader() -> Html {
    let mut used_positions: Vec<Position> = vec![];
    let particles = (1..=1000)
        .map(|_| {
            let mut position = get_random_position();
            while used_positions.contains(&position) {
                position = get_random_position();
            }
            used_positions.push(position.clone());
            let props = ParticleProps {
                position_x: position.x,
                position_y: position.y,
                state: rng::chance(0.5),
            };
            html!(<Particle ..props />)
        })
        .collect::<Html>();
    html! {
        <div class="fixed top-0 left-0 w-full h-lvh -z-10 overflow-hidden pointer-events-none select-none" aria-hidden="true">
            { particles }
        </div>
    }
}
