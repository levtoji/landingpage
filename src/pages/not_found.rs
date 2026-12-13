use crate::route::Route;
use yew::prelude::*;
use yew_router::prelude::*;

#[function_component]
pub fn NotFound() -> Html {
    html! {
        <main class="min-h-screen grid place-items-center p-6 text-white text-center">
            <div class="space-y-4">
                <p class="text-6xl font-bold">{"404"}</p>
                <p class="text-white/70">{"Diese Seite gibt es nicht."}</p>
                <Link<Route> to={Route::Home} classes="inline-block bg-lime-500 hover:bg-lime-600 font-semibold py-2 px-4 rounded">
                    {"Zurück zur Startseite"}
                </Link<Route>>
            </div>
        </main>
    }
}
