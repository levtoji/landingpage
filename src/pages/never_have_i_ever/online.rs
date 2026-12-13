//! Online mode: every player joins a room on their own phone. The room lives
//! on a small PHP server (`api/nhie.php`); clients poll it for changes.

use super::questions::Lang;
use super::state::{Card, Game, Mode, Player, RoomSnapshot};
use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

/// How often an open room asks the server for changes.
pub const POLL_MS: u32 = 1200;

/// This device's seat in a room. The token proves who we are.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Session {
    pub code: String,
    pub token: String,
    pub id: u32,
}

#[derive(Clone, PartialEq, Debug, Deserialize)]
pub struct Room {
    pub code: String,
    pub v: u64,
    pub mode: String,
    pub deck: Vec<String>,
    pub custom: Vec<String>,
    pub pos: usize,
    pub players: Vec<RoomPlayer>,
    pub answers: HashMap<String, Vec<u32>>,
}

#[derive(Clone, PartialEq, Debug, Deserialize)]
pub struct RoomPlayer {
    pub id: u32,
    pub name: String,
    pub score: u32,
    pub host: bool,
}

impl Room {
    pub fn is_host(&self, id: u32) -> bool {
        self.players.iter().any(|p| p.id == id && p.host)
    }

    pub fn has_player(&self, id: u32) -> bool {
        self.players.iter().any(|p| p.id == id)
    }

    pub fn to_game(&self, lang: Lang) -> Game {
        let answered = self
            .answers
            .iter()
            .filter_map(|(pos, ids)| Some((pos.parse().ok()?, ids.iter().copied().collect())))
            .collect::<HashMap<usize, HashSet<u32>>>();
        Game::from_room(
            lang,
            RoomSnapshot {
                mode: Mode::from_code(&self.mode).unwrap_or(Mode::Points),
                deck: self
                    .deck
                    .iter()
                    .filter_map(|c| Card::from_code(c))
                    .collect(),
                custom: self.custom.clone(),
                pos: self.pos,
                players: self
                    .players
                    .iter()
                    .map(|p| Player {
                        id: p.id,
                        name: p.name.clone(),
                        score: p.score,
                    })
                    .collect(),
                answered,
            },
        )
    }
}

/// What went wrong talking to the server: its error code, or `network`.
#[derive(Clone, PartialEq, Debug)]
pub struct ApiError(pub String);

impl ApiError {
    pub fn message(&self, lang: Lang) -> &'static str {
        let (de, en) = match self.0.as_str() {
            "no_room" => (
                "Diesen Raum gibt es nicht (mehr).",
                "This room doesn't exist (anymore).",
            ),
            "name_taken" => (
                "Der Name ist in diesem Raum schon vergeben.",
                "That name is already taken in this room.",
            ),
            "room_full" => ("Der Raum ist voll.", "The room is full."),
            "bad_name" => ("Bitte gib deinen Namen ein.", "Please enter your name."),
            "bad_code" => (
                "Der Raum-Code hat vier Buchstaben.",
                "Room codes have four letters.",
            ),
            "not_in_room" | "removed" => (
                "Du bist nicht mehr in diesem Raum.",
                "You are no longer in this room.",
            ),
            "rate_limited" => (
                "Du hast gerade sehr viele Räume erstellt. Warte etwas und versuch es später nochmal.",
                "You've created a lot of rooms just now. Please wait a while and try again.",
            ),
            "too_many_rooms" | "no_free_code" => (
                "Gerade sind zu viele Räume offen. Versuch es gleich nochmal.",
                "Too many rooms are open right now. Please try again shortly.",
            ),
            "network" => ("Keine Verbindung zum Server.", "Can't reach the server."),
            _ => ("Da ist etwas schiefgelaufen.", "Something went wrong."),
        };
        if lang == Lang::De { de } else { en }
    }
}

#[derive(Deserialize)]
struct Reply {
    room: Option<Room>,
    token: Option<String>,
    id: Option<u32>,
    error: Option<String>,
    #[serde(default)]
    closed: bool,
}

/// Result of a request that changes or reads a room. A reply without a room
/// (`{"unchanged": true}`, or a stale tap) leaves the state as it is.
pub enum Update {
    Room(Room),
    Unchanged,
    Closed,
}

/// The room server is part of the deployed site. A local static dev server
/// cannot run PHP, so local builds talk to the live one.
fn endpoint() -> &'static str {
    let local = web_sys::window()
        .and_then(|w| w.location().hostname().ok())
        .is_some_and(|h| h == "localhost" || h == "127.0.0.1");
    if local {
        "https://perschin.net/api/nhie.php"
    } else {
        "/api/nhie.php"
    }
}

async fn reply(request: Result<Request, gloo_net::Error>) -> Result<Reply, ApiError> {
    let network = |_| ApiError("network".into());
    let response = request.map_err(network)?.send().await.map_err(network)?;
    let text = response.text().await.map_err(network)?;
    let reply: Reply = serde_json::from_str(&text).map_err(|_| ApiError("network".into()))?;
    match reply.error {
        Some(error) => Err(ApiError(error)),
        None => Ok(reply),
    }
}

async fn post(body: Value) -> Result<Reply, ApiError> {
    // text/plain keeps this a "simple" request, so no CORS preflight is needed.
    reply(
        Request::post(endpoint())
            .header("Content-Type", "text/plain")
            .body(body.to_string()),
    )
    .await
}

fn update(reply: Reply) -> Update {
    match reply {
        Reply { closed: true, .. } => Update::Closed,
        Reply {
            room: Some(room), ..
        } => Update::Room(room),
        _ => Update::Unchanged,
    }
}

fn joined(reply: Reply, code: Option<&str>) -> Result<(Session, Room), ApiError> {
    match reply {
        Reply {
            room: Some(room),
            token: Some(token),
            id: Some(id),
            ..
        } if code.is_none_or(|c| c.eq_ignore_ascii_case(&room.code)) => Ok((
            Session {
                code: room.code.clone(),
                token,
                id,
            },
            room,
        )),
        _ => Err(ApiError("network".into())),
    }
}

pub async fn create(
    name: String,
    mode: Mode,
    deck: Vec<String>,
    custom: Vec<String>,
) -> Result<(Session, Room), ApiError> {
    let reply = post(json!({
        "action": "create", "name": name, "mode": mode.code(), "deck": deck, "custom": custom,
    }))
    .await?;
    joined(reply, None)
}

pub async fn join(code: String, name: String) -> Result<(Session, Room), ApiError> {
    let reply = post(json!({ "action": "join", "code": code, "name": name })).await?;
    joined(reply, Some(&code))
}

/// Current room state; `Unchanged` if it is still at version `v`.
pub async fn fetch(code: &str, v: Option<u64>) -> Result<Update, ApiError> {
    let mut url = format!("{}?action=state&code={code}", endpoint());
    if let Some(v) = v {
        url.push_str(&format!("&v={v}"));
    }
    Ok(update(reply(Request::get(&url).build()).await?))
}

/// Sends a game action for this player, e.g. `next` with `{"from": 3}`.
pub async fn send(session: &Session, action: &str, mut args: Value) -> Result<Update, ApiError> {
    args["action"] = action.into();
    args["code"] = session.code.clone().into();
    args["token"] = session.token.clone().into();
    Ok(update(post(args).await?))
}
