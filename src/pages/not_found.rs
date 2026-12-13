use crate::route::Route;
use yew::prelude::*;
use yew_router::prelude::*;

#[function_component]
pub fn NotFound() -> Html {
    html! {
        <main class="min-h-screen grid place-items-center p-6 text-white text-center">
            <div class="glass-panel rounded-3xl px-10 py-8 space-y-4">
                <p class="text-6xl font-bold">{"404"}</p>
                <p class="text-white/85">{"Diese Seite gibt es nicht."}</p>
                <Link<Route> to={Route::Home} classes="btn-primary inline-block font-semibold py-2 px-5 rounded-full">
                    {"Zurück zur Startseite"}
                </Link<Route>>
            </div>
        </main>
    }
}
