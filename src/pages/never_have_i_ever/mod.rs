//! "Never have I ever" party game, served at `/never-have-i-ever`.

mod questions;
mod state;

use crate::rng;
use crate::route::Route;
use gloo_events::{EventListener, EventListenerOptions};
use questions::{Category, Lang, QUESTIONS};
use state::{Game, MAX_NAME_LEN, MAX_PLAYERS, Mode, new_deck};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_router::prelude::*;

const LANG_KEY: &str = "nhie-lang";
const PLAYERS_KEY: &str = "nhie-players";
const MODE_KEY: &str = "nhie-mode";
const FINGER_OPTIONS: [u32; 3] = [3, 5, 10];

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn load(key: &str) -> Option<String> {
    storage()?.get_item(key).ok()?
}

fn save(key: &str, value: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(key, value);
    }
}

fn initial_lang() -> Lang {
    let pref = load(LANG_KEY).or_else(|| web_sys::window()?.navigator().language());
    match pref {
        Some(l) if l.to_lowercase().starts_with("de") => Lang::De,
        _ => Lang::En,
    }
}

fn mode_to_str(mode: Mode) -> String {
    match mode {
        Mode::Points => "points".into(),
        Mode::Fingers(n) => format!("fingers:{n}"),
    }
}

fn mode_from_str(s: &str) -> Mode {
    s.strip_prefix("fingers:")
        .and_then(|n| n.parse().ok())
        .filter(|n| FINGER_OPTIONS.contains(n))
        .map_or(Mode::Points, Mode::Fingers)
}

fn shuffled(categories: &std::collections::HashSet<Category>) -> Vec<usize> {
    new_deck(categories, |n| rng::range(0, n))
}

/// Wrapper so the game can be driven by `use_reducer`.
#[derive(PartialEq)]
struct State(Game);

impl State {
    fn init() -> Self {
        let names = load(PLAYERS_KEY)
            .map(|s| s.lines().map(str::to_owned).collect())
            .unwrap_or_default();
        let mode = load(MODE_KEY).map_or(Mode::Points, |s| mode_from_str(&s));
        let deck = shuffled(&state::default_categories());
        Self(Game::new(initial_lang(), names, mode, deck))
    }
}

enum Action {
    Next,
    Prev,
    Reshuffle,
    ToggleCategory(Category),
    SetLang(Lang),
    AddPlayer(String),
    RemovePlayer(u32),
    ToggleAnswer(u32),
    SetMode(Mode),
    NewRound,
}

impl Reducible for State {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let mut g = self.0.clone();
        match action {
            Action::Next => g.next(),
            Action::Prev => g.prev(),
            Action::Reshuffle => g.set_deck(shuffled(&g.categories)),
            Action::ToggleCategory(c) => {
                if !g.categories.remove(&c) {
                    g.categories.insert(c);
                }
                g.set_deck(shuffled(&g.categories));
            }
            Action::SetLang(l) => {
                save(LANG_KEY, if l == Lang::De { "de" } else { "en" });
                g.lang = l;
            }
            Action::AddPlayer(name) => {
                g.add_player(&name);
            }
            Action::RemovePlayer(id) => g.remove_player(id),
            Action::ToggleAnswer(id) => g.toggle_answer(id),
            Action::SetMode(m) => g.set_mode(m),
            Action::NewRound => {
                g.reset_scores();
                g.set_deck(shuffled(&g.categories));
            }
        }
        Rc::new(State(g))
    }
}

/// Space / Enter / → = next card, ← = previous card. Ignored while typing or on buttons.
#[hook]
fn use_keyboard_controls(dispatcher: UseReducerDispatcher<State>) {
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
                    let tag = e
                        .target()
                        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                        .map(|el| el.tag_name())
                        .unwrap_or_default();
                    if matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT") {
                        return;
                    }
                    match e.key().as_str() {
                        " " | "Enter" if tag != "BUTTON" => {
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

#[function_component]
pub fn NeverHaveIEver() -> Html {
    let state = use_reducer(State::init);
    let game = &state.0;
    let lang = game.lang;
    let t = move |de: &'static str, en: &'static str| if lang == Lang::De { de } else { en };

    use_keyboard_controls(state.dispatcher());

    use_effect_with(lang, |lang| {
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

    // Remember the table between visits.
    {
        let names: Vec<String> = game.players.iter().map(|p| p.name.clone()).collect();
        use_effect_with((names, game.mode), |(names, mode)| {
            save(PLAYERS_KEY, &names.join("\n"));
            save(MODE_KEY, &mode_to_str(*mode));
        });
    }

    let dispatch = |action: fn() -> Action| {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(action()))
    };
    let on_next = dispatch(|| Action::Next);
    let on_prev = dispatch(|| Action::Prev);
    let on_reshuffle = dispatch(|| Action::Reshuffle);
    let on_new_round = dispatch(|| Action::NewRound);

    let lang_button = |l: Lang, label: &'static str| {
        let state = state.clone();
        let active = lang == l;
        html! {
            <button
                class={classes!("px-3", "py-1", "rounded-full", "text-sm", "font-semibold", "transition",
                    if active { "bg-white text-pink-600" } else { "text-white/80 hover:text-white" })}
                aria-pressed={active.to_string()}
                onclick={Callback::from(move |_| state.dispatch(Action::SetLang(l)))}
            >{label}</button>
        }
    };

    let category_chips = Category::ALL.into_iter().map(|c| {
        let active = game.categories.contains(&c);
        let state = state.clone();
        html! {
            <button
                class={classes!("px-3", "py-1.5", "rounded-full", "text-sm", "font-bold", "transition", "border-2",
                    if active { "bg-lime-500 border-lime-500 text-white hover:bg-lime-600" }
                    else { "border-white/40 text-white/70 hover:border-white hover:text-white" })}
                aria-pressed={active.to_string()}
                onclick={Callback::from(move |_| state.dispatch(Action::ToggleCategory(c)))}
            >{format!("{} {}", c.emoji(), c.label(lang))}</button>
        }
    });

    let total = game.deck.len();
    let card = if let Some(winner) = game.winner() {
        html! {
            <div class="nhie-card brand-gradient text-center space-y-6" key="winner">
                <p class="text-6xl">{"🏆"}</p>
                <p class="text-3xl font-bold">
                    { match lang { Lang::De => format!("{} gewinnt!", winner.name), Lang::En => format!("{} wins!", winner.name) } }
                </p>
                <p class="text-white/90">{t("Alle anderen haben keine Finger mehr.", "Everyone else is out of fingers.")}</p>
                <button onclick={on_new_round.clone()}
                    class="bg-lime-500 hover:bg-lime-600 text-white font-bold py-3 px-6 rounded-full shadow">
                    {t("Neue Runde", "New round")}
                </button>
            </div>
        }
    } else if total == 0 {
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
                <button onclick={on_reshuffle}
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

    // "I have" buttons for each player on the current card.
    let show_answers = !game.players.is_empty() && !game.finished() && game.winner().is_none();
    let answer_buttons = game.players.iter().map(|p| {
        let answered = game.has_answered(p.id);
        let out = game.is_out(p) && !answered;
        let id = p.id;
        let state = state.clone();
        let status = match game.mode {
            Mode::Points => format!("🍻 {}", p.score),
            Mode::Fingers(lives) => format!("🖐 {}", lives.saturating_sub(p.score)),
        };
        html! {
            <button
                class={classes!("px-3", "py-2", "rounded-xl", "text-sm", "font-semibold", "border-2", "transition", "flex", "items-center", "gap-2",
                    if answered { "bg-white text-pink-600 border-white" }
                    else if out { "border-white/20 text-white/40 line-through" }
                    else { "border-white/40 text-white hover:border-white" })}
                aria-pressed={answered.to_string()}
                disabled={out}
                onclick={Callback::from(move |_| state.dispatch(Action::ToggleAnswer(id)))}
            >
                <span>{&p.name}</span>
                <span class="tabular-nums opacity-80">{status}</span>
            </button>
        }
    });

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

            <div class="flex flex-wrap justify-center gap-2 mb-8 max-w-2xl">{ for category_chips }</div>

            <div class="w-full max-w-2xl">{ card }</div>

            if show_answers {
                <div class="w-full max-w-2xl mt-4">
                    <p class="text-sm text-white/60 mb-2">{t("Wer hat schon? Antippen:", "Who has? Tap:")}</p>
                    <div class="flex flex-wrap gap-2">{ for answer_buttons }</div>
                </div>
            }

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

            <PlayerSetup state={state.clone()} on_new_round={on_new_round} />

            <p class="hidden sm:block text-white/40 text-xs mt-6">
                {t("Tipp: Leertaste oder Pfeiltasten zum Blättern.", "Tip: use Space or the arrow keys.")}
            </p>
        </main>
    }
}

#[derive(Properties, PartialEq)]
struct PlayerSetupProps {
    state: UseReducerHandle<State>,
    on_new_round: Callback<MouseEvent>,
}

/// Optional player list and scoring mode.
#[function_component]
fn PlayerSetup(props: &PlayerSetupProps) -> Html {
    let state = &props.state;
    let game = &state.0;
    let lang = game.lang;
    let t = move |de: &'static str, en: &'static str| if lang == Lang::De { de } else { en };
    let input = use_node_ref();

    let on_add = {
        let state = state.clone();
        let input = input.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            if let Some(field) = input.cast::<HtmlInputElement>() {
                state.dispatch(Action::AddPlayer(field.value()));
                field.set_value("");
                let _ = field.focus();
            }
        })
    };

    let mode_button = |mode: Mode, label: String| {
        let state = state.clone();
        let active = game.mode == mode;
        html! {
            <button type="button"
                class={classes!("px-3", "py-1.5", "rounded-full", "text-sm", "font-semibold", "transition",
                    if active { "bg-white text-pink-600" } else { "text-white/80 hover:text-white" })}
                aria-pressed={active.to_string()}
                onclick={Callback::from(move |_| state.dispatch(Action::SetMode(mode)))}
            >{label}</button>
        }
    };

    let players = game.players.iter().map(|p| {
        let state = state.clone();
        let id = p.id;
        html! {
            <li class="flex items-center gap-1 bg-white/10 rounded-full pl-3 pr-1 py-1 text-sm">
                <span>{&p.name}</span>
                <button type="button"
                    class="w-6 h-6 rounded-full hover:bg-white/20 text-white/70 hover:text-white"
                    aria-label={format!("{} {}", t("Entfernen:", "Remove:"), p.name)}
                    onclick={Callback::from(move |_| state.dispatch(Action::RemovePlayer(id)))}
                >{"×"}</button>
            </li>
        }
    });

    let full = game.players.len() >= MAX_PLAYERS;

    html! {
        <details class="w-full max-w-2xl mt-8 rounded-2xl bg-white/5 border border-white/10" open={!game.players.is_empty()}>
            <summary class="cursor-pointer select-none px-5 py-4 font-semibold">
                { format!("👥 {} ({})", t("Spieler", "Players"), game.players.len()) }
                <span class="font-normal text-white/60">{ t(" – optional, zählt Punkte oder Finger", " – optional, keeps score") }</span>
            </summary>
            <div class="px-5 pb-5 space-y-4">
                <form class="flex gap-2" onsubmit={on_add}>
                    <input ref={input} type="text" maxlength={MAX_NAME_LEN.to_string()} disabled={full}
                        placeholder={if full { t("Tisch ist voll", "Table is full") } else { t("Name", "Name") }}
                        aria-label={t("Name des Spielers", "Player name")}
                        class="flex-1 min-w-0 rounded-full bg-white/10 border-2 border-white/20 focus:border-lime-400 outline-none px-4 py-2 placeholder:text-white/40" />
                    <button type="submit" disabled={full}
                        class="px-4 py-2 rounded-full font-bold bg-lime-500 hover:bg-lime-600 disabled:opacity-30">
                        {t("Hinzufügen", "Add")}
                    </button>
                </form>

                if !game.players.is_empty() {
                    <ul class="flex flex-wrap gap-2">{ for players }</ul>
                }

                <div class="flex flex-wrap items-center gap-2">
                    <span class="text-sm text-white/60">{t("Modus:", "Mode:")}</span>
                    <div class="flex flex-wrap rounded-full bg-white/10 p-1" role="group">
                        { mode_button(Mode::Points, t("Punkte zählen", "Count points").to_string()) }
                        { for FINGER_OPTIONS.iter().map(|&n| mode_button(Mode::Fingers(n), format!("🖐 {n} {}", t("Finger", "fingers")))) }
                    </div>
                </div>
                <p class="text-xs text-white/50">
                    { match game.mode {
                        Mode::Points => t("Wer am Ende die meisten Punkte hat, hat am meisten erlebt.", "Whoever has the most points has done the most."),
                        Mode::Fingers(_) => t("Jedes „Hab ich schon“ kostet einen Finger. Wer zuletzt noch Finger hat, gewinnt.", "Every “I have” costs a finger. Last one with fingers left wins."),
                    } }
                </p>

                if !game.players.is_empty() {
                    <button type="button" onclick={props.on_new_round.clone()}
                        class="text-sm underline underline-offset-4 text-white/70 hover:text-white">
                        {t("Punkte zurücksetzen & neu mischen", "Reset scores & reshuffle")}
                    </button>
                }
            </div>
        </details>
    }
}
