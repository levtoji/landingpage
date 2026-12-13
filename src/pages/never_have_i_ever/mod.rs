//! "Never have I ever" party game, served at `/never-have-i-ever`.

mod questions;

use crate::rng;
use crate::route::Route;
use gloo_events::{EventListener, EventListenerOptions};
use questions::{Category, Lang, QUESTIONS};
use std::collections::HashSet;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use yew::prelude::*;
use yew_router::prelude::*;

const LANG_KEY: &str = "nhie-lang";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn initial_lang() -> Lang {
    let stored = storage().and_then(|s| s.get_item(LANG_KEY).ok().flatten());
    let pref = stored.or_else(|| web_sys::window().and_then(|w| w.navigator().language()));
    match pref {
        Some(l) if l.to_lowercase().starts_with("de") => Lang::De,
        _ => Lang::En,
    }
}

/// Indices into `QUESTIONS` for the selected categories, shuffled (Fisher–Yates).
fn new_deck(categories: &HashSet<Category>) -> Vec<usize> {
    let mut deck: Vec<usize> = QUESTIONS
        .iter()
        .enumerate()
        .filter(|(_, q)| categories.contains(&q.category))
        .map(|(i, _)| i)
        .collect();
    for i in (1..deck.len()).rev() {
        let j = rng::range(0, i as u32 + 1) as usize;
        deck.swap(i, j);
    }
    deck
}

#[derive(Clone, PartialEq)]
struct Game {
    lang: Lang,
    categories: HashSet<Category>,
    deck: Vec<usize>,
    /// Position in the deck; `deck.len()` means "all cards played".
    pos: usize,
}

impl Game {
    fn new() -> Self {
        let categories: HashSet<Category> = Category::ALL
            .into_iter()
            .filter(|c| *c != Category::Spicy)
            .collect();
        Self {
            lang: initial_lang(),
            deck: new_deck(&categories),
            categories,
            pos: 0,
        }
    }

    fn finished(&self) -> bool {
        self.pos >= self.deck.len()
    }
}

enum Action {
    Next,
    Prev,
    Reshuffle,
    Toggle(Category),
    SetLang(Lang),
}

impl Reducible for Game {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let mut g = (*self).clone();
        match action {
            Action::Next if !g.deck.is_empty() => g.pos = (g.pos + 1).min(g.deck.len()),
            Action::Next => {}
            Action::Prev => g.pos = g.pos.saturating_sub(1),
            Action::Reshuffle => {
                g.deck = new_deck(&g.categories);
                g.pos = 0;
            }
            Action::Toggle(c) => {
                if !g.categories.remove(&c) {
                    g.categories.insert(c);
                }
                g.deck = new_deck(&g.categories);
                g.pos = 0;
            }
            Action::SetLang(l) => {
                if let Some(s) = storage() {
                    let _ = s.set_item(LANG_KEY, if l == Lang::De { "de" } else { "en" });
                }
                g.lang = l;
            }
        }
        Rc::new(g)
    }
}

#[function_component]
pub fn NeverHaveIEver() -> Html {
    let game = use_reducer(Game::new);

    use_effect_with(game.lang, |lang| {
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(root) = doc.document_element() {
                let _ = root.set_attribute("lang", if *lang == Lang::De { "de" } else { "en" });
            }
            doc.set_title(match lang {
                Lang::De => "Ich hab noch nie … – Lev Perschin",
                Lang::En => "Never have I ever … – Lev Perschin",
            });
        }
    });

    // Keyboard controls: Space / Enter / → = next, ← = back.
    {
        let dispatcher = game.dispatcher();
        use_effect_with((), move |_| {
            let listener = web_sys::window().and_then(|w| w.document()).map(|doc| {
                // Non-passive so Space can be kept from scrolling the page.
                EventListener::new_with_options(
                    &doc,
                    "keydown",
                    EventListenerOptions::enable_prevent_default(),
                    move |e| {
                        let Some(e) = e.dyn_ref::<web_sys::KeyboardEvent>() else {
                            return;
                        };
                        // Let focused buttons handle their own Space/Enter.
                        let on_button = e
                            .target()
                            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                            .is_some_and(|el| el.tag_name() == "BUTTON");
                        match e.key().as_str() {
                            " " | "Enter" if !on_button => {
                                e.prevent_default();
                                dispatcher.dispatch(Action::Next);
                            }
                            "ArrowRight" => dispatcher.dispatch(Action::Next),
                            "ArrowLeft" => dispatcher.dispatch(Action::Prev),
                            _ => {}
                        }
                    },
                )
            });
            move || drop(listener)
        });
    }

    let lang = game.lang;
    let t = |de: &'static str, en: &'static str| if lang == Lang::De { de } else { en };

    let on_next = {
        let game = game.clone();
        Callback::from(move |_| game.dispatch(Action::Next))
    };
    let on_prev = {
        let game = game.clone();
        Callback::from(move |_: MouseEvent| game.dispatch(Action::Prev))
    };
    let on_reshuffle = {
        let game = game.clone();
        Callback::from(move |_: MouseEvent| game.dispatch(Action::Reshuffle))
    };

    let lang_button = |l: Lang, label: &'static str| {
        let game = game.clone();
        let active = game.lang == l;
        html! {
            <button
                class={classes!("px-3", "py-1", "rounded-full", "text-sm", "font-semibold", "transition",
                    if active { "bg-white text-pink-600" } else { "text-white/80 hover:text-white" })}
                aria-pressed={active.to_string()}
                onclick={Callback::from(move |_| game.dispatch(Action::SetLang(l)))}
            >{label}</button>
        }
    };

    let chips = Category::ALL.into_iter().map(|c| {
        let active = game.categories.contains(&c);
        let game = game.clone();
        html! {
            <button
                class={classes!("px-3", "py-1.5", "rounded-full", "text-sm", "font-bold", "transition", "border-2",
                    if active { "bg-lime-500 border-lime-500 text-white hover:bg-lime-600" }
                    else { "border-white/40 text-white/70 hover:border-white hover:text-white" })}
                aria-pressed={active.to_string()}
                onclick={Callback::from(move |_| game.dispatch(Action::Toggle(c)))}
            >{format!("{} {}", c.emoji(), c.label(lang))}</button>
        }
    });

    let total = game.deck.len();
    let card = if total == 0 {
        html! {
            <div class="nhie-card brand-gradient text-center">
                <p class="text-2xl font-semibold">{t("Wähle mindestens eine Kategorie.", "Pick at least one category.")}</p>
            </div>
        }
    } else if game.finished() {
        html! {
            <div class="nhie-card brand-gradient text-center space-y-6" key="done">
                <p class="text-5xl">{"🏁"}</p>
                <p class="text-2xl font-semibold">{t("Alle Karten gespielt!", "That's all the cards!")}</p>
                <button onclick={on_reshuffle.clone()}
                    class="bg-lime-500 hover:bg-lime-600 text-white font-bold py-3 px-6 rounded-full shadow">
                    {t("Neu mischen", "Shuffle again")}
                </button>
            </div>
        }
    } else {
        let q = &QUESTIONS[game.deck[game.pos]];
        html! {
            <button key={game.pos} onclick={on_next.clone()}
                class="nhie-card brand-gradient text-left cursor-pointer focus-visible:outline-4 focus-visible:outline-lime-400"
                aria-label={t("Nächste Karte", "Next card")}>
                <span class="block text-sm uppercase tracking-widest text-white/80 mb-4">
                    {format!("{} {}", q.category.emoji(), q.category.label(lang))}
                </span>
                <span class="block text-xl sm:text-2xl font-medium text-white/90 mb-2">
                    {t("Ich hab noch nie …", "Never have I ever …")}
                </span>
                <span class="block text-2xl sm:text-4xl font-bold leading-snug">{q.text(lang)}</span>
            </button>
        }
    };

    html! {
        <main class="min-h-screen flex flex-col items-center px-4 py-6 sm:py-10 text-white">
            <header class="w-full max-w-2xl flex items-center justify-between gap-4 mb-6">
                <Link<Route> to={Route::Home} classes="text-sm text-white/70 hover:text-white">{"← Lev Perschin"}</Link<Route>>
                <div class="flex rounded-full bg-white/10 p-1" role="group" aria-label="Language">
                    { lang_button(Lang::De, "DE") }
                    { lang_button(Lang::En, "EN") }
                </div>
            </header>

            <h1 class="text-3xl sm:text-5xl font-bold text-center mb-2">
                {t("Ich hab noch nie", "Never have I ever")}
            </h1>
            <p class="text-white/70 text-center mb-6 max-w-md">
                {t("Wer es schon mal getan hat, trinkt einen Schluck oder klappt einen Finger ein.",
                   "If you have done it, take a sip or put a finger down.")}
            </p>

            <div class="flex flex-wrap justify-center gap-2 mb-8 max-w-2xl">{ for chips }</div>

            <div class="w-full max-w-2xl">{ card }</div>

            <div class="w-full max-w-2xl flex items-center justify-between mt-6">
                <button onclick={on_prev} disabled={game.pos == 0 || total == 0}
                    class="px-5 py-3 rounded-full font-semibold border-2 border-white/40 hover:border-white disabled:opacity-30 disabled:hover:border-white/40">
                    {t("← Zurück", "← Back")}
                </button>
                <span class="text-white/70 tabular-nums" aria-live="polite">
                    { if total > 0 { format!("{} / {}", (game.pos + 1).min(total), total) } else { String::new() } }
                </span>
                <button onclick={on_next} disabled={game.finished()}
                    class="px-5 py-3 rounded-full font-bold bg-lime-500 hover:bg-lime-600 disabled:opacity-30 disabled:hover:bg-lime-500">
                    {t("Weiter →", "Next →")}
                </button>
            </div>

            <p class="hidden sm:block text-white/40 text-xs mt-6">
                {t("Tipp: Leertaste oder Pfeiltasten zum Blättern.", "Tip: use Space or the arrow keys.")}
            </p>
        </main>
    }
}
