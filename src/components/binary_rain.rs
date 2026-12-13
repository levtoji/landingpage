//! Decorative full-screen background: a faint grid of ones and zeros with
//! slow "rain" trails that make digits light up as they pass.
//!
//! Everything is drawn on a single `<canvas>` (instead of one DOM node per
//! digit), throttled to a low frame rate, paused by the browser in background
//! tabs, and rendered as a still image when the user prefers reduced motion.

use crate::rng;
use gloo_events::EventListener;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, Window};
use yew::prelude::*;

/// Size of one grid cell in CSS pixels.
const CELL: f64 = 22.0;
const FONT: &str = "15px ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";
const FRAME_MS: f64 = 1000.0 / 24.0;
/// lime-500 for idle digits, lime-200 for the head of a trail.
const COLOR: &str = "#84cc16";
const HEAD_COLOR: &str = "#d9f99d";

struct Digit {
    one: bool,
    /// Resting opacity; 0 means the cell stays empty unless a trail passes.
    base: f64,
    /// Extra brightness from a passing trail, decays every frame.
    glow: f64,
}

struct Trail {
    col: usize,
    /// Head position in rows (fractional, may be negative while entering).
    row: f64,
    speed: f64,
}

impl Trail {
    fn spawn(cols: usize, rows: usize, anywhere: bool) -> Self {
        let rows = rows as f64;
        Self {
            col: rng::range(0, cols.max(1) as u32) as usize,
            row: if anywhere {
                rng::unit() * rows
            } else {
                -rng::unit() * rows * 0.5
            },
            speed: 0.12 + rng::unit() * 0.25,
        }
    }
}

struct Rain {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    width: f64,
    height: f64,
    cols: usize,
    rows: usize,
    digits: Vec<Digit>,
    trails: Vec<Trail>,
    last_frame: f64,
}

impl Rain {
    fn new(canvas: HtmlCanvasElement) -> Option<Self> {
        let ctx = canvas
            .get_context("2d")
            .ok()??
            .dyn_into::<CanvasRenderingContext2d>()
            .ok()?;
        let mut rain = Self {
            canvas,
            ctx,
            width: 0.0,
            height: 0.0,
            cols: 0,
            rows: 0,
            digits: Vec::new(),
            trails: Vec::new(),
            last_frame: 0.0,
        };
        rain.resize();
        Some(rain)
    }

    /// Match the canvas to its CSS size and device pixel ratio, then rebuild the grid.
    fn resize(&mut self) {
        let dpr = window().device_pixel_ratio().clamp(1.0, 2.0);
        self.width = f64::from(self.canvas.client_width());
        self.height = f64::from(self.canvas.client_height());
        self.canvas.set_width((self.width * dpr) as u32);
        self.canvas.set_height((self.height * dpr) as u32);
        let _ = self.ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        self.ctx.set_font(FONT);
        self.ctx.set_text_align("center");
        self.ctx.set_text_baseline("middle");

        self.cols = (self.width / CELL).ceil() as usize;
        self.rows = (self.height / CELL).ceil() as usize;
        self.digits = (0..self.cols * self.rows)
            .map(|_| Digit {
                one: rng::chance(0.5),
                base: if rng::chance(0.45) {
                    0.08 + rng::unit() * 0.2
                } else {
                    0.0
                },
                glow: 0.0,
            })
            .collect();
        let trail_count = (self.cols / 4).max(3);
        self.trails = (0..trail_count)
            .map(|_| Trail::spawn(self.cols, self.rows, true))
            .collect();
    }

    fn step(&mut self) {
        for d in &mut self.digits {
            d.glow *= 0.93;
            if rng::chance(0.002) {
                d.one = !d.one;
            }
        }
        for t in &mut self.trails {
            t.row += t.speed;
            if t.row >= 0.0 && (t.row as usize) < self.rows {
                let d = &mut self.digits[t.row as usize * self.cols + t.col];
                if d.glow < 0.9 {
                    d.one = rng::chance(0.5);
                }
                d.glow = 1.0;
            }
            if t.row > self.rows as f64 + 12.0 {
                *t = Trail::spawn(self.cols, self.rows, false);
            }
        }
    }

    fn draw(&self) {
        let ctx = &self.ctx;
        ctx.clear_rect(0.0, 0.0, self.width, self.height);
        // Two passes so the fill style is set only twice per frame.
        for (pass, color) in [(0, COLOR), (1, HEAD_COLOR)] {
            ctx.set_fill_style_str(color);
            for (i, d) in self.digits.iter().enumerate() {
                let is_head = d.glow > 0.85;
                if (pass == 1) != is_head {
                    continue;
                }
                let alpha = d.base.max(d.glow * 0.8);
                if alpha < 0.03 {
                    continue;
                }
                ctx.set_global_alpha(alpha);
                let x = (i % self.cols) as f64 * CELL + CELL / 2.0;
                let y = (i / self.cols) as f64 * CELL + CELL / 2.0;
                let _ = ctx.fill_text(if d.one { "1" } else { "0" }, x, y);
            }
        }
        ctx.set_global_alpha(1.0);
    }
}

/// Self-scheduling `requestAnimationFrame` callback.
type FrameCallback = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

fn window() -> Window {
    web_sys::window().expect("running in a browser")
}

fn prefers_reduced_motion() -> bool {
    window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches())
}

#[function_component]
pub fn BinaryRain() -> Html {
    let canvas_ref = use_node_ref();

    {
        let canvas_ref = canvas_ref.clone();
        use_effect_with((), move |_| {
            let rain = canvas_ref
                .cast::<HtmlCanvasElement>()
                .and_then(Rain::new)
                .map(|r| Rc::new(RefCell::new(r)));

            let mut resize_listener = None;
            let running = Rc::new(Cell::new(true));
            let frame_id = Rc::new(Cell::new(None::<i32>));
            let tick: FrameCallback = Rc::new(RefCell::new(None));

            if let Some(rain) = rain {
                rain.borrow().draw();

                let r = rain.clone();
                resize_listener = Some(EventListener::new(&window(), "resize", move |_| {
                    let mut r = r.borrow_mut();
                    r.resize();
                    r.draw();
                }));

                if !prefers_reduced_motion() {
                    let (tick_inner, alive, raf_id) =
                        (tick.clone(), running.clone(), frame_id.clone());
                    *tick.borrow_mut() = Some(Closure::new(move |now: f64| {
                        if !alive.get() {
                            return;
                        }
                        {
                            let mut r = rain.borrow_mut();
                            if now - r.last_frame >= FRAME_MS {
                                r.last_frame = now;
                                r.step();
                                r.draw();
                            }
                        }
                        if let Some(cb) = tick_inner.borrow().as_ref() {
                            raf_id.set(
                                window()
                                    .request_animation_frame(cb.as_ref().unchecked_ref())
                                    .ok(),
                            );
                        }
                    }));
                    if let Some(cb) = tick.borrow().as_ref() {
                        frame_id.set(
                            window()
                                .request_animation_frame(cb.as_ref().unchecked_ref())
                                .ok(),
                        );
                    }
                }
            }

            move || {
                running.set(false);
                if let Some(id) = frame_id.get() {
                    let _ = window().cancel_animation_frame(id);
                }
                // Break the closure's self-reference so it can be freed.
                tick.borrow_mut().take();
                drop(resize_listener);
            }
        });
    }

    html! {
        <canvas
            ref={canvas_ref}
            class="fixed top-0 left-0 w-full h-lvh -z-10 pointer-events-none"
            aria-hidden="true"
        />
    }
}
