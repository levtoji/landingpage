# landingpage

Personal landing page of Lev Perschin, built with [Yew](https://yew.rs) (Rust → WebAssembly),
[Trunk](https://trunkrs.dev) and [Tailwind CSS v4](https://tailwindcss.com).

Live: <https://perschin.net> · Party game: <https://perschin.net/never-have-i-ever>

## Development

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked   # or grab a release binary
trunk serve --open             # dev server with live reload
```

Trunk downloads the Tailwind standalone CLI itself; no Node.js needed.

Checks (same as CI):

```sh
cargo fmt --check
cargo clippy --target wasm32-unknown-unknown -- -D warnings
cargo test
trunk build --release
```

## Structure

| Path | Purpose |
| --- | --- |
| `src/main.rs`, `src/route.rs` | App shell and routes (`yew-router`) |
| `src/pages/` | Home, “Never have I ever” game, 404 |
| `src/components/` | Canvas background, icons, links, skill pills |
| `styles/tailwind.css` | Tailwind entry: theme (sRGB colours), fonts, custom classes |
| `assets/fonts/` | Self-hosted Poppins (SIL OFL 1.1) |

## Deployment

Every push to `main` builds in GitHub Actions and uploads `dist/` to the web host via FTPS
(`.github/workflows/build.yml`). Pull requests are built and checked but never deployed.

The host serves static files without rewrites, so each client-side route gets its own copy of
`index.html` in CI. When adding a route, extend `Route::STATIC_PATHS` and the
“Add route entry points” step; a test keeps the two in sync.
