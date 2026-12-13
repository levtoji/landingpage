//! "Never have I ever" party game, served at `/never-have-i-ever`.

mod online;
mod questions;
mod state;

use crate::rng;
use crate::route::Route;
use gloo_events::{EventListener, EventListenerOptions};
use gloo_timers::callback::Interval;
use online::{ApiError, Room, Session, Update};
use questions::{Category, Lang};
use serde_json::json;
use state::{FINGER_OPTIONS, Game, MAX_CUSTOM, MAX_CUSTOM_LEN, MAX_NAME_LEN, MAX_PLAYERS, Mode};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_router::prelude::*;

const LANG_KEY: &str = "nhie-lang";
const PLAYERS_KEY: &str = "nhie-players";
const MODE_KEY: &str = "nhie-mode";
const CUSTOM_KEY: &str = "nhie-custom";
const SESSION_KEY: &str = "nhie-online";
const ONLINE_NAME_KEY: &str = "nhie-online-name";
/// Minimum horizontal finger travel (px) that counts as a swipe.
const SWIPE_PX: i32 = 60;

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

fn remove(key: &str) {
    if let Some(s) = storage() {
        let _ = s.remove_item(key);
    }
}

/// Room code from an invite link (`?room=ABCD`).
fn url_room() -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    search
        .trim_start_matches('?')
        .split('&')
        .find_map(|kv| kv.strip_prefix("room="))
        .map(str::to_uppercase)
        .filter(|c| c.len() == 4 && c.chars().all(|ch| ch.is_ascii_uppercase()))
}

/// Puts the room into the address bar so a reload (or a copied URL) rejoins it.
fn set_url_room(code: Option<&str>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let path = window.location().pathname().unwrap_or_default();
    let url = match code {
        Some(code) => format!("{path}?room={code}"),
        None => path,
    };
    if let Ok(history) = window.history() {
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&url));
    }
}

fn invite_link(code: &str) -> String {
    let origin = web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default();
    format!("{origin}/never-have-i-ever?room={code}")
}

fn rand(n: u32) -> u32 {
    rng::range(0, n)
}

fn lines(key: &str) -> Vec<String> {
    load(key)
        .map(|s| s.lines().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// The local game (one shared device) and, while connected, an online room.
#[derive(PartialEq)]
struct State {
    local: Game,
    online: Option<Online>,
    error: Option<ApiError>,
}

#[derive(Clone, PartialEq)]
struct Online {
    session: Session,
    room: Room,
    /// The room rendered as a game, so the same UI can show it.
    game: Game,
}

impl State {
    fn init() -> Self {
        let mode = load(MODE_KEY)
            .and_then(|s| Mode::from_code(&s))
            .unwrap_or(Mode::Points);
        Self {
            local: Game::new(
                initial_lang(),
                lines(PLAYERS_KEY),
                mode,
                lines(CUSTOM_KEY),
                rand,
            ),
            online: None,
            error: None,
        }
    }

    /// The game on screen.
    fn game(&self) -> &Game {
        self.online.as_ref().map_or(&self.local, |o| &o.game)
    }

    /// Offline everyone may change everything; online only the host.
    fn is_host(&self) -> bool {
        self.online
            .as_ref()
            .is_none_or(|o| o.room.is_host(o.session.id))
    }
}

enum Action {
    Next,
    Prev,
    Reshuffle,
    ToggleCategory(Category),
    ToggleCustom,
    AddCustom(String),
    RemoveCustom(usize),
    SetLang(Lang),
    AddPlayer(String),
    RemovePlayer(u32),
    ToggleAnswer(u32),
    SetMode(Mode),
    NewRound,
    /// Entered a room (created, joined or restored after a reload).
    Joined(Session, Room),
    /// Newer room state from the server.
    Room(Room),
    /// Left the room, possibly because of an error.
    Left(Option<ApiError>),
    Error(Option<ApiError>),
}

impl Reducible for State {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let mut g = self.local.clone();
        let mut online = self.online.clone();
        let mut error = self.error.clone();
        match action {
            Action::Next => g.next(),
            Action::Prev => g.prev(),
            Action::Reshuffle => g.shuffle(rand),
            Action::ToggleCategory(c) => {
                if !g.categories.remove(&c) {
                    g.categories.insert(c);
                }
                g.shuffle(rand);
            }
            Action::ToggleCustom => {
                g.custom_enabled = !g.custom_enabled;
                g.shuffle(rand);
            }
            Action::AddCustom(text) => {
                g.add_custom(&text);
            }
            Action::RemoveCustom(i) => g.remove_custom(i),
            Action::SetLang(l) => {
                save(LANG_KEY, if l == Lang::De { "de" } else { "en" });
                g.lang = l;
                if let Some(o) = &mut online {
                    o.game = o.room.to_game(l);
                }
            }
            Action::AddPlayer(name) => {
                g.add_player(&name);
            }
            Action::RemovePlayer(id) => g.remove_player(id),
            Action::ToggleAnswer(id) => g.toggle_answer(id),
            Action::SetMode(m) => g.set_mode(m),
            Action::NewRound => {
                g.reset_scores();
                g.shuffle(rand);
            }
            Action::Joined(session, room) => {
                save(
                    SESSION_KEY,
                    &serde_json::to_string(&session).unwrap_or_default(),
                );
                let game = room.to_game(g.lang);
                online = Some(Online {
                    session,
                    room,
                    game,
                });
                error = None;
            }
            Action::Room(room) => {
                if let Some(o) = &mut online {
                    // Ignore late answers for another room or an older version.
                    if room.code == o.session.code && room.v >= o.room.v {
                        if room.has_player(o.session.id) {
                            o.game = room.to_game(g.lang);
                            o.room = room;
                        } else {
                            online = None;
                            remove(SESSION_KEY);
                            error = Some(ApiError("removed".into()));
                        }
                    }
                }
            }
            Action::Left(why) => {
                online = None;
                remove(SESSION_KEY);
                error = why;
            }
            Action::Error(e) => error = e,
        }
        Rc::new(State {
            local: g,
            online,
            error,
        })
    }
}

/// Sends a request for the room and feeds the answer back into the state.
fn send_online(
    dispatcher: UseReducerDispatcher<State>,
    session: Session,
    action: &'static str,
    args: serde_json::Value,
) {
    wasm_bindgen_futures::spawn_local(async move {
        match online::send(&session, action, args).await {
            Ok(Update::Room(room)) => dispatcher.dispatch(Action::Room(room)),
            Ok(Update::Closed) => dispatcher.dispatch(Action::Left(None)),
            Ok(Update::Unchanged) => {}
            Err(e) if matches!(e.0.as_str(), "no_room" | "not_in_room") => {
                dispatcher.dispatch(Action::Left(Some(e)))
            }
            Err(e) => dispatcher.dispatch(Action::Error(Some(e))),
        }
    });
}

/// Runs a user action: locally it goes straight into the reducer, in a room
/// it becomes a request to the server (which then sends the new state).
fn act(state: &UseReducerHandle<State>, action: Action) {
    let Some(o) = &state.online else {
        state.dispatch(action);
        return;
    };
    let session = o.session.clone();
    let pos = o.room.pos;
    let (name, args) = match action {
        Action::Next => ("next", json!({ "from": pos })),
        Action::Prev => ("prev", json!({ "from": pos })),
        Action::ToggleAnswer(id) if id == session.id => ("answer", json!({ "pos": pos })),
        // You can only answer for yourself.
        Action::ToggleAnswer(_) => return,
        Action::SetMode(m) => ("mode", json!({ "mode": m.code() })),
        Action::RemovePlayer(id) => ("remove", json!({ "id": id })),
        Action::Reshuffle | Action::NewRound => {
            let reset = matches!(action, Action::NewRound);
            let (deck, custom) = state.local.deal_codes(rand);
            (
                "deal",
                json!({ "deck": deck, "custom": custom, "reset_scores": reset }),
            )
        }
        Action::ToggleCategory(_) | Action::ToggleCustom => {
            // Keep the host's selection locally and deal the room a matching deck.
            let mut g = state.local.clone();
            match action {
                Action::ToggleCategory(c) => {
                    if !g.categories.remove(&c) {
                        g.categories.insert(c);
                    }
                }
                _ => g.custom_enabled = !g.custom_enabled,
            }
            let (deck, custom) = g.deal_codes(rand);
            state.dispatch(action);
            (
                "deal",
                json!({ "deck": deck, "custom": custom, "reset_scores": false }),
            )
        }
        other => {
            state.dispatch(other);
            return;
        }
    };
    send_online(state.dispatcher(), session, name, args);
}

/// Restores a room after a reload and keeps an open room up to date.
#[hook]
fn use_room_sync(latest: Rc<RefCell<UseReducerHandle<State>>>) {
    let code = latest
        .borrow()
        .online
        .as_ref()
        .map(|o| o.session.code.clone());

    {
        let latest = latest.clone();
        use_effect_with((), move |_| {
            let session = load(SESSION_KEY).and_then(|s| serde_json::from_str::<Session>(&s).ok());
            let invite = url_room();
            if let Some(session) = session.filter(|s| invite.as_ref().is_none_or(|c| *c == s.code))
            {
                let dispatcher = latest.borrow().dispatcher();
                wasm_bindgen_futures::spawn_local(async move {
                    match online::fetch(&session.code, None).await {
                        Ok(Update::Room(room)) if room.has_player(session.id) => {
                            dispatcher.dispatch(Action::Joined(session, room))
                        }
                        Err(e) if e.0 == "network" => {}
                        _ => dispatcher.dispatch(Action::Left(None)),
                    }
                });
            }
        });
    }

    let previous = use_mut_ref(|| None::<String>);
    use_effect_with(code, move |code| {
        // Address bar: show the room while in it, drop it after leaving.
        if code.is_some() {
            set_url_room(code.as_deref());
        } else if previous.borrow().is_some() {
            set_url_room(None);
        }
        *previous.borrow_mut() = code.clone();

        let busy = Rc::new(Cell::new(false));
        let interval = code.clone().map(|code| {
            Interval::new(online::POLL_MS, move || {
                let hidden = web_sys::window()
                    .and_then(|w| w.document())
                    .is_some_and(|d| d.hidden());
                if hidden || busy.get() {
                    return;
                }
                busy.set(true);
                let handle = latest.borrow().clone();
                let v = handle.online.as_ref().map(|o| o.room.v);
                let dispatcher = handle.dispatcher();
                let (code, busy) = (code.clone(), busy.clone());
                wasm_bindgen_futures::spawn_local(async move {
                    match online::fetch(&code, v).await {
                        Ok(Update::Room(room)) => dispatcher.dispatch(Action::Room(room)),
                        Err(e) if e.0 == "no_room" => dispatcher.dispatch(Action::Left(Some(e))),
                        _ => {}
                    }
                    busy.set(false);
                });
            })
        });
        move || drop(interval)
    });
}

/// Space / Enter / → = next card, ← = previous card. Ignored while typing or on buttons.
#[hook]
fn use_keyboard_controls(latest: Rc<RefCell<UseReducerHandle<State>>>) {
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
                    let state = latest.borrow().clone();
                    match e.key().as_str() {
                        " " | "Enter" if tag != "BUTTON" => {
                            e.prevent_default();
                            act(&state, Action::Next);
                        }
                        "ArrowRight" => act(&state, Action::Next),
                        "ArrowLeft" => act(&state, Action::Prev),
                        _ => {}
                    }
                },
            )
        });
        move || drop(listener)
    });
}

/// Calls `obj[name](arg)` if that method exists; for browser APIs that
/// `web-sys` only exposes behind unstable flags.
fn call_method(obj: &JsValue, name: &str, arg: Option<&JsValue>) -> Option<JsValue> {
    let f: js_sys::Function = js_sys::Reflect::get(obj, &name.into())
        .ok()?
        .dyn_into()
        .ok()?;
    match arg {
        Some(arg) => f.call1(obj, arg),
        None => f.call0(obj),
    }
    .ok()
}

/// Keeps the screen on while the game is open (the phone usually lies on the
/// table). Browsers drop the lock when the tab is hidden, so it is re-requested
/// when the page becomes visible again. Silently does nothing if unsupported.
#[hook]
fn use_wake_lock() {
    use_effect_with((), |_| {
        let sentinel: Rc<RefCell<Option<JsValue>>> = Rc::default();
        let request = {
            let sentinel = sentinel.clone();
            move || {
                let Some(window) = web_sys::window() else {
                    return;
                };
                if window.document().is_some_and(|d| d.hidden()) {
                    return;
                }
                let Ok(wake_lock) = js_sys::Reflect::get(&window.navigator(), &"wakeLock".into())
                else {
                    return;
                };
                if wake_lock.is_undefined() {
                    return;
                }
                let Some(promise) = call_method(&wake_lock, "request", Some(&"screen".into()))
                else {
                    return;
                };
                let sentinel = sentinel.clone();
                let on_ok = Closure::once_into_js(move |s: JsValue| {
                    *sentinel.borrow_mut() = Some(s);
                });
                let on_err = Closure::once_into_js(|_: JsValue| {});
                let then = js_sys::Reflect::get(&promise, &"then".into())
                    .ok()
                    .and_then(|f| f.dyn_into::<js_sys::Function>().ok());
                if let Some(then) = then {
                    let _ = then.call2(&promise, &on_ok, &on_err);
                }
            }
        };
        request();
        let listener = web_sys::window()
            .and_then(|w| w.document())
            .map(|doc| EventListener::new(&doc, "visibilitychange", move |_| request()));
        move || {
            drop(listener);
            if let Some(s) = sentinel.borrow_mut().take() {
                call_method(&s, "release", None);
            }
        }
    });
}

/// Touch handlers for the card: swipe left = next, swipe right = previous.
#[hook]
fn use_swipe(state: UseReducerHandle<State>) -> (Callback<TouchEvent>, Callback<TouchEvent>) {
    let start = use_mut_ref(|| None::<(i32, i32)>);
    let point = |e: &TouchEvent| {
        e.changed_touches()
            .get(0)
            .map(|t| (t.client_x(), t.client_y()))
    };
    let on_start = {
        let start = start.clone();
        Callback::from(move |e: TouchEvent| *start.borrow_mut() = point(&e))
    };
    let on_end = Callback::from(move |e: TouchEvent| {
        let (Some((x0, y0)), Some((x1, y1))) = (start.borrow_mut().take(), point(&e)) else {
            return;
        };
        let (dx, dy) = (x1 - x0, y1 - y0);
        if dx.abs() >= SWIPE_PX && dx.abs() > dy.abs() * 2 {
            e.prevent_default(); // no click on the card afterwards
            act(&state, if dx < 0 { Action::Next } else { Action::Prev });
        }
    });
    (on_start, on_end)
}

/// Places with medals; in points mode the extremes get a title.
fn ranking_list(game: &Game) -> Html {
    let lang = game.lang;
    let t = move |de: &'static str, en: &'static str| if lang == Lang::De { de } else { en };
    let ranking = game.ranking();
    let last_place = ranking.last().map_or(0, |(place, _)| *place);
    let rows = ranking.iter().map(|(place, p)| {
        let medal = match place {
            1 => "🥇",
            2 => "🥈",
            3 => "🥉",
            _ => "",
        };
        let value = match game.mode {
            Mode::Points => format!("🍻 {}", p.score),
            Mode::Fingers(lives) => format!("🖐 {}", lives.saturating_sub(p.score)),
        };
        let title = match game.mode {
            Mode::Points if *place == 1 && p.score > 0 => {
                t("👑 Hat am meisten erlebt", "👑 Has done it all")
            }
            Mode::Points if *place == last_place && last_place > 1 => {
                t("😇 Unschuldsengel", "😇 Innocent angel")
            }
            _ => "",
        };
        html! {
            <li class="flex items-center gap-3 bg-white/15 rounded-xl px-4 py-2 text-left">
                <span class="w-8 text-center font-bold tabular-nums">
                    { if medal.is_empty() { format!("{place}.") } else { medal.to_owned() } }
                </span>
                <span class="flex-1 min-w-0">
                    <span class="font-semibold">{&p.name}</span>
                    if !title.is_empty() { <span class="block text-xs text-white/80">{title}</span> }
                </span>
                <span class="tabular-nums">{value}</span>
            </li>
        }
    });
    html! { <ol class="space-y-2 max-w-sm mx-auto">{ for rows }</ol> }
}

#[function_component]
pub fn NeverHaveIEver() -> Html {
    let state = use_reducer(State::init);
    let game = state.game();
    let lang = state.local.lang;
    let is_online = state.online.is_some();
    let is_host = state.is_host();
    let t = move |de: &'static str, en: &'static str| if lang == Lang::De { de } else { en };

    // Long-lived listeners need the newest state, not the one from their first render.
    let latest = use_mut_ref(|| state.clone());
    *latest.borrow_mut() = state.clone();

    use_keyboard_controls(latest.clone());
    use_room_sync(latest);
    use_wake_lock();
    let (on_touch_start, on_touch_end) = use_swipe(state.clone());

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
        let local = &state.local;
        let names: Vec<String> = local.players.iter().map(|p| p.name.clone()).collect();
        use_effect_with((names, local.mode), |(names, mode)| {
            save(PLAYERS_KEY, &names.join("\n"));
            save(MODE_KEY, &mode.code());
        });
        use_effect_with(local.custom().to_vec(), |custom| {
            save(CUSTOM_KEY, &custom.join("\n"));
        });
    }

    let dispatch = |action: fn() -> Action| {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| act(&state, action()))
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
        let active = state.local.categories.contains(&c);
        let state = state.clone();
        html! {
            <button
                class={classes!("px-3", "py-1.5", "rounded-full", "text-sm", "font-bold", "transition", "border-2",
                    if active { "bg-lime-500 border-lime-500 text-white hover:bg-lime-600" }
                    else { "border-white/40 text-white/70 hover:border-white hover:text-white" })}
                aria-pressed={active.to_string()}
                onclick={Callback::from(move |_| act(&state, Action::ToggleCategory(c)))}
            >{format!("{} {}", c.emoji(), c.label(lang))}</button>
        }
    });
    let custom_chip = (!state.local.custom().is_empty()).then(|| {
        let active = state.local.custom_enabled;
        let count = state.local.custom().len();
        let state = state.clone();
        html! {
            <button
                class={classes!("px-3", "py-1.5", "rounded-full", "text-sm", "font-bold", "transition", "border-2",
                    if active { "bg-lime-500 border-lime-500 text-white hover:bg-lime-600" }
                    else { "border-white/40 text-white/70 hover:border-white hover:text-white" })}
                aria-pressed={active.to_string()}
                onclick={Callback::from(move |_| act(&state, Action::ToggleCustom))}
            >{format!("✍️ {} ({})", t("Eigene", "Your own"), count)}</button>
        }
    });

    let total = game.deck.len();
    let card = if let Some(winner) = game.winner() {
        html! {
            <div class="nhie-card brand-gradient text-center space-y-6" key="winner">
                <p class="text-6xl motion-safe:animate-bounce">{"🏆"}</p>
                <p class="text-3xl font-bold">
                    { match lang { Lang::De => format!("{} gewinnt!", winner.name), Lang::En => format!("{} wins!", winner.name) } }
                </p>
                <p class="text-white/90">{t("Alle anderen haben keine Finger mehr.", "Everyone else is out of fingers.")}</p>
                { ranking_list(game) }
                if is_host {
                    <button onclick={on_new_round.clone()}
                        class="bg-lime-500 hover:bg-lime-600 text-white font-bold py-3 px-6 rounded-full shadow">
                        {t("Neue Runde", "New round")}
                    </button>
                } else {
                    <p class="text-white/80">{t("Warte auf den Host …", "Waiting for the host …")}</p>
                }
            </div>
        }
    } else if total == 0 {
        html! {
            <div class="nhie-card brand-gradient text-center">
                <p class="text-2xl font-semibold">
                    { if is_host { t("Wähle mindestens eine Kategorie.", "Pick at least one category.") }
                      else { t("Warte auf den Host …", "Waiting for the host …") } }
                </p>
            </div>
        }
    } else if game.finished() {
        html! {
            <div class="nhie-card brand-gradient text-center space-y-6" key="done">
                <p class="text-5xl">{"🏁"}</p>
                <p class="text-2xl font-semibold">{t("Alle Karten gespielt!", "That's all the cards!")}</p>
                if !game.players.is_empty() { { ranking_list(game) } }
                if is_host {
                    <button onclick={on_reshuffle}
                        class="bg-lime-500 hover:bg-lime-600 text-white font-bold py-3 px-6 rounded-full shadow">
                        {t("Neu mischen", "Shuffle again")}
                    </button>
                } else {
                    <p class="text-white/80">{t("Warte auf den Host …", "Waiting for the host …")}</p>
                }
            </div>
        }
    } else if let Some(card) = game.current() {
        let (category, text) = game.card_text(card, lang);
        let label = match category {
            Some(c) => format!("{} {}", c.emoji(), c.label(lang)),
            None => format!("✍️ {}", t("Eigene Frage", "Your own")),
        };
        html! {
            <button key={game.pos} onclick={on_next.clone()}
                class="nhie-card brand-gradient text-left cursor-pointer focus-visible:outline-4 focus-visible:outline-lime-400">
                <span class="block text-sm uppercase tracking-widest text-white/80 mb-4">{label}</span>
                <span class="block text-xl sm:text-2xl font-medium text-white/90 mb-2">
                    {t("Ich hab noch nie …", "Never have I ever …")}
                </span>
                <span class="block text-2xl sm:text-4xl font-bold leading-snug break-words">{text.to_owned()}</span>
            </button>
        }
    } else {
        Html::default()
    };

    // "I have" buttons for each player on the current card.
    let show_answers = !game.players.is_empty() && !game.finished() && game.winner().is_none();
    let me = state.online.as_ref().map(|o| o.session.id);
    let answer_buttons = game.players.iter().map(|p| {
        let answered = game.has_answered(p.id);
        let out = game.is_out(p) && !answered;
        let id = p.id;
        let mine = me.is_none_or(|me| me == id);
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
                    else if mine { "border-white/40 text-white hover:border-white" }
                    else { "border-white/20 text-white/70" },
                    (mine && me.is_some()).then_some("ring-2 ring-lime-400"))}
                aria-pressed={answered.to_string()}
                disabled={out || !mine}
                onclick={Callback::from(move |_| act(&state, Action::ToggleAnswer(id)))}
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

            if let Some(e) = &state.error {
                <div class="w-full max-w-2xl mb-4 flex items-center gap-3 rounded-2xl bg-red-600/90 px-4 py-3" role="alert">
                    <span class="flex-1">{e.message(lang)}</span>
                    <button type="button" class="w-7 h-7 rounded-full hover:bg-white/20" aria-label={t("Schließen", "Close")}
                        onclick={let state = state.clone(); Callback::from(move |_| state.dispatch(Action::Error(None)))}>{"×"}</button>
                </div>
            }

            if let Some(o) = &state.online {
                <RoomBar state={state.clone()} room={o.room.clone()} me={o.session.id} />
            }

            if is_host {
                <div class="flex flex-wrap justify-center gap-2 mb-8 max-w-2xl">{ for category_chips }{ for custom_chip }</div>
            } else {
                <p class="text-white/60 text-sm mb-6">{t("Der Host wählt die Kategorien.", "The host picks the categories.")}</p>
            }

            <div class="w-full max-w-2xl touch-pan-y" ontouchstart={on_touch_start} ontouchend={on_touch_end}>{ card }</div>

            if show_answers {
                <div class="w-full max-w-2xl mt-4">
                    <p class="text-sm text-white/60 mb-2">
                        { if is_online { t("Hast du schon? Tipp auf deinen Namen:", "Have you? Tap your name:") }
                          else { t("Wer hat schon? Antippen:", "Who has? Tap:") } }
                        <span class="ml-2 tabular-nums text-white/80">{format!("{}/{}", game.answered_count(), game.players.len())}</span>
                    </p>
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

            if !is_online {
                <OnlineLobby state={state.clone()} />
                <PlayerSetup state={state.clone()} on_new_round={on_new_round} />
                <CustomQuestions state={state.clone()} />
            }

            <p class="text-white/40 text-xs mt-6 text-center">
                {t("Tipp: Leertaste oder Pfeiltasten zum Blättern. Auf dem Handy: wischen.", "Tip: use Space or the arrow keys. On a phone: swipe.")}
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
    let game = &state.local;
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

#[derive(Properties, PartialEq)]
struct CustomQuestionsProps {
    state: UseReducerHandle<State>,
}

/// The players' own questions, saved in the browser.
#[function_component]
fn CustomQuestions(props: &CustomQuestionsProps) -> Html {
    let state = &props.state;
    let game = &state.local;
    let lang = game.lang;
    let t = move |de: &'static str, en: &'static str| if lang == Lang::De { de } else { en };
    let input = use_node_ref();
    let full = game.custom().len() >= MAX_CUSTOM;

    let on_add = {
        let state = state.clone();
        let input = input.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            if let Some(field) = input.cast::<HtmlInputElement>() {
                state.dispatch(Action::AddCustom(field.value()));
                field.set_value("");
            }
        })
    };

    let items = game.custom().iter().enumerate().map(|(i, text)| {
        let state = state.clone();
        html! {
            <li class="flex items-start gap-2 bg-white/10 rounded-xl pl-4 pr-1 py-1 text-sm">
                <span class="flex-1 min-w-0 py-1 break-words">{text}</span>
                <button type="button"
                    class="shrink-0 w-7 h-7 rounded-full hover:bg-white/20 text-white/70 hover:text-white"
                    aria-label={format!("{} {}", t("Löschen:", "Delete:"), text)}
                    onclick={Callback::from(move |_| state.dispatch(Action::RemoveCustom(i)))}
                >{"×"}</button>
            </li>
        }
    });

    html! {
        <details class="w-full max-w-2xl mt-4 rounded-2xl bg-white/5 border border-white/10">
            <summary class="cursor-pointer select-none px-5 py-4 font-semibold">
                { format!("✍️ {} ({})", t("Eigene Fragen", "Your own questions"), game.custom().len()) }
                <span class="font-normal text-white/60">{ t(" – kommt als nächste Karte", " – comes up next") }</span>
            </summary>
            <div class="px-5 pb-5 space-y-4">
                <form class="space-y-2" onsubmit={on_add}>
                    <label class="block text-sm text-white/70" for="nhie-custom">{t("Ich hab noch nie …", "Never have I ever …")}</label>
                    <div class="flex gap-2">
                        <input id="nhie-custom" ref={input} type="text" maxlength={(MAX_CUSTOM_LEN + 20).to_string()} disabled={full}
                            placeholder={t("… im Regen getanzt.", "… danced in the rain.")}
                            class="flex-1 min-w-0 rounded-full bg-white/10 border-2 border-white/20 focus:border-lime-400 outline-none px-4 py-2 placeholder:text-white/40" />
                        <button type="submit" disabled={full}
                            class="px-4 py-2 rounded-full font-bold bg-lime-500 hover:bg-lime-600 disabled:opacity-30">
                            {t("Hinzufügen", "Add")}
                        </button>
                    </div>
                </form>
                if !game.custom().is_empty() {
                    <ul class="space-y-2">{ for items }</ul>
                }
                <p class="text-xs text-white/50">
                    {t("Eigene Fragen bleiben nur in diesem Browser gespeichert.", "Your questions are only stored in this browser.")}
                </p>
            </div>
        </details>
    }
}

#[derive(Properties, PartialEq)]
struct OnlineLobbyProps {
    state: UseReducerHandle<State>,
}

/// Create a room or join one with its code; every player uses their own phone.
#[function_component]
fn OnlineLobby(props: &OnlineLobbyProps) -> Html {
    let state = &props.state;
    let lang = state.local.lang;
    let t = move |de: &'static str, en: &'static str| if lang == Lang::De { de } else { en };
    let name_ref = use_node_ref();
    let code_ref = use_node_ref();
    let busy = use_state(|| false);
    let invite = use_memo((), |_| url_room());

    // Read both fields, remember the name and run the request.
    let start = |join: bool| {
        let state = state.clone();
        let (name_ref, code_ref, busy) = (name_ref.clone(), code_ref.clone(), busy.clone());
        move || {
            if *busy {
                return;
            }
            let value = |r: &NodeRef| {
                r.cast::<HtmlInputElement>()
                    .map(|i| i.value().trim().to_owned())
                    .unwrap_or_default()
            };
            let (name, code) = (value(&name_ref), value(&code_ref).to_uppercase());
            if name.is_empty() {
                state.dispatch(Action::Error(Some(ApiError("bad_name".into()))));
                return;
            }
            save(ONLINE_NAME_KEY, &name);
            busy.set(true);
            let dispatcher = state.dispatcher();
            let mode = state.local.mode;
            let (deck, custom) = state.local.deal_codes(rand);
            let busy = busy.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let result = if join {
                    online::join(code, name).await
                } else {
                    online::create(name, mode, deck, custom).await
                };
                match result {
                    Ok((session, room)) => dispatcher.dispatch(Action::Joined(session, room)),
                    Err(e) => dispatcher.dispatch(Action::Error(Some(e))),
                }
                busy.set(false);
            });
        }
    };
    let on_join = {
        let join = start(true);
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            join();
        })
    };
    let on_create = {
        let create = start(false);
        Callback::from(move |_: MouseEvent| create())
    };

    let input_class = "min-w-0 rounded-full bg-white/10 border-2 border-white/20 focus:border-lime-400 outline-none px-4 py-2 placeholder:text-white/40";
    html! {
        <details class="w-full max-w-2xl mt-8 rounded-2xl bg-white/5 border border-white/10" open={invite.is_some()}>
            <summary class="cursor-pointer select-none px-5 py-4 font-semibold">
                { format!("🌐 {}", t("Online spielen", "Play online")) }
                <span class="font-normal text-white/60">{ t(" – jeder auf seinem eigenen Handy", " – everyone on their own phone") }</span>
            </summary>
            <form class="px-5 pb-5 space-y-3" onsubmit={on_join}>
                <input ref={name_ref} type="text" maxlength={MAX_NAME_LEN.to_string()} autocomplete="nickname"
                    value={load(ONLINE_NAME_KEY).unwrap_or_default()}
                    placeholder={t("Dein Name", "Your name")} aria-label={t("Dein Name", "Your name")}
                    class={classes!(input_class, "w-full")} />
                <div class="flex flex-wrap gap-2">
                    <input ref={code_ref} type="text" maxlength="4" autocapitalize="characters" autocomplete="off"
                        value={(*invite).clone().unwrap_or_default()}
                        placeholder={t("Raum-Code", "Room code")} aria-label={t("Raum-Code", "Room code")}
                        class={classes!(input_class, "flex-1", "uppercase", "tracking-widest", "font-bold")} />
                    <button type="submit" disabled={*busy}
                        class="px-4 py-2 rounded-full font-bold bg-lime-500 hover:bg-lime-600 disabled:opacity-30">
                        {t("Beitreten", "Join")}
                    </button>
                </div>
                <div class="flex items-center gap-3 text-sm text-white/60">
                    <span class="h-px flex-1 bg-white/20"></span>{t("oder", "or")}<span class="h-px flex-1 bg-white/20"></span>
                </div>
                <button type="button" onclick={on_create} disabled={*busy}
                    class="w-full px-4 py-2 rounded-full font-bold border-2 border-white/40 hover:border-white disabled:opacity-30">
                    {t("Neuen Raum erstellen", "Create a new room")}
                </button>
                <p class="text-xs text-white/50">
                    {t("Der Raum übernimmt deine Kategorien, eigenen Fragen und den Modus. Räume verschwinden nach 24 Stunden.",
                       "The room uses your categories, own questions and mode. Rooms disappear after 24 hours.")}
                </p>
            </form>
        </details>
    }
}

#[derive(Properties, PartialEq)]
struct RoomBarProps {
    state: UseReducerHandle<State>,
    room: Room,
    me: u32,
}

/// Room code, invite link, players and (for the host) the mode.
#[function_component]
fn RoomBar(props: &RoomBarProps) -> Html {
    let state = &props.state;
    let room = &props.room;
    let lang = state.local.lang;
    let t = move |de: &'static str, en: &'static str| if lang == Lang::De { de } else { en };
    let host = room.is_host(props.me);
    let copied = use_state(|| false);

    let on_share = {
        let (code, copied) = (room.code.clone(), copied.clone());
        Callback::from(move |_: MouseEvent| {
            let Some(navigator) = web_sys::window().map(|w| w.navigator()) else {
                return;
            };
            let link = invite_link(&code);
            // Phones get the system share sheet, desktops a copied link.
            let touch = navigator.max_touch_points() > 0;
            if touch {
                let data = js_sys::Object::new();
                let _ = js_sys::Reflect::set(&data, &"title".into(), &"Never have I ever".into());
                let _ = js_sys::Reflect::set(&data, &"url".into(), &link.clone().into());
                if call_method(&navigator, "share", Some(&data)).is_some() {
                    return;
                }
            }
            if let Ok(clipboard) = js_sys::Reflect::get(&navigator, &"clipboard".into()) {
                if call_method(&clipboard, "writeText", Some(&link.into())).is_some() {
                    copied.set(true);
                }
            }
        })
    };
    let on_leave = {
        let state = state.clone();
        let session = state.online.as_ref().map(|o| o.session.clone());
        Callback::from(move |_: MouseEvent| {
            if let Some(session) = session.clone() {
                // Leave right away; the server is told in the background.
                wasm_bindgen_futures::spawn_local(async move {
                    let _ = online::send(&session, "leave", json!({})).await;
                });
            }
            state.dispatch(Action::Left(None));
        })
    };

    let game = state.game();
    let mode_button = |mode: Mode, label: String| {
        let state = state.clone();
        let active = game.mode == mode;
        html! {
            <button type="button"
                class={classes!("px-3", "py-1", "rounded-full", "text-xs", "font-semibold", "transition",
                    if active { "bg-white text-pink-600" } else { "text-white/80 hover:text-white" })}
                aria-pressed={active.to_string()}
                onclick={Callback::from(move |_| act(&state, Action::SetMode(mode)))}
            >{label}</button>
        }
    };

    let players = room.players.iter().map(|p| {
        let state = state.clone();
        let id = p.id;
        let removable = host && id != props.me;
        html! {
            <li class={classes!("flex", "items-center", "gap-1", "rounded-full", "pl-3", "py-1", "text-sm",
                if id == props.me { "bg-lime-500/30" } else { "bg-white/10" },
                if removable { "pr-1" } else { "pr-3" })}>
                if p.host { <span title={t("Host", "Host")}>{"👑"}</span> }
                <span>{&p.name}</span>
                if removable {
                    <button type="button"
                        class="w-6 h-6 rounded-full hover:bg-white/20 text-white/70 hover:text-white"
                        aria-label={format!("{} {}", t("Entfernen:", "Remove:"), p.name)}
                        onclick={Callback::from(move |_| act(&state, Action::RemovePlayer(id)))}
                    >{"×"}</button>
                }
            </li>
        }
    });

    html! {
        <section class="w-full max-w-2xl mb-6 rounded-2xl bg-white/10 border border-white/15 p-4 space-y-3" aria-label={t("Online-Raum", "Online room")}>
            <div class="flex flex-wrap items-center gap-3">
                <span class="text-sm text-white/70">{t("Raum", "Room")}</span>
                <span class="text-2xl font-bold tracking-[0.3em]">{&room.code}</span>
                <button type="button" onclick={on_share}
                    class="px-3 py-1.5 rounded-full text-sm font-bold bg-lime-500 hover:bg-lime-600">
                    { if *copied { t("✓ Link kopiert", "✓ Link copied") } else { t("🔗 Einladen", "🔗 Invite") } }
                </button>
                <button type="button" onclick={on_leave}
                    class="ml-auto px-3 py-1.5 rounded-full text-sm border-2 border-white/30 hover:border-white">
                    {t("Verlassen", "Leave")}
                </button>
            </div>
            <ul class="flex flex-wrap gap-2">{ for players }</ul>
            if host {
                <div class="flex flex-wrap rounded-full bg-white/10 p-1 w-fit" role="group" aria-label={t("Modus", "Mode")}>
                    { mode_button(Mode::Points, t("Punkte", "Points").to_string()) }
                    { for FINGER_OPTIONS.iter().map(|&n| mode_button(Mode::Fingers(n), format!("🖐 {n}"))) }
                </div>
            }
        </section>
    }
}
