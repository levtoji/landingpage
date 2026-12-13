//! Tiny randomness helpers backed by the browser's `Math.random()`.
//! Only used for visual effects and casual games, never for anything security related.

/// Random integer in `range` (half-open, `start < end`).
pub fn range(start: u32, end: u32) -> u32 {
    debug_assert!(start < end);
    start + (js_sys::Math::random() * f64::from(end - start)) as u32
}

/// `true` with probability `p`.
pub fn chance(p: f64) -> bool {
    js_sys::Math::random() < p
}

/// Uniform float in `[0, 1)`.
pub fn unit() -> f64 {
    js_sys::Math::random()
}
