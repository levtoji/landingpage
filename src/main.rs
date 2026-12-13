mod components;
mod pages;
mod rng;
mod route;

use components::BinaryRain;
use route::Route;
use yew::prelude::*;
use yew_router::prelude::*;

fn switch(route: Route) -> Html {
    match route {
        Route::Home => html! { <pages::Home /> },
        Route::NeverHaveIEver => html! { <pages::NeverHaveIEver /> },
        Route::NotFound => html! { <pages::NotFound /> },
    }
}

#[function_component]
fn App() -> Html {
    html! {
        <BrowserRouter>
            <BinaryRain />
            <Switch<Route> render={switch} />
        </BrowserRouter>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
