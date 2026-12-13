use crate::rng;
use gloo_timers::callback::Timeout;
use yew::prelude::*;

#[derive(Clone, PartialEq, Properties)]
pub struct ParticleProps {
    pub position_x: u32,
    pub position_y: u32,
    pub state: bool,
}

#[function_component]
pub fn Particle(props: &ParticleProps) -> Html {
    let one = use_state(|| props.state);
    let one_cloned = one.clone();
    use_effect(move || {
        Timeout::new(100 * rng::range(1, 11), move || {
            one.set(!*one);
        })
        .forget();
    });
    html! {
        <>
        <div class="absolute text-lime-500" style={format!("left: {}%; top: {}%; transform: translate(-50%, -50%);", props.position_x + 1, props.position_y + 1)}>
            <p class="particle font-mono leading-none">{ if *one_cloned { "1" } else { "0" } }</p>
        </div>
        </>
    }
}
