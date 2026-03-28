# use_click_away silent failure repro

Minimal reproduction for a `yew-hooks` bug where the second
`use_click_away` in the same component silently fails.

## Steps

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
trunk serve
```

1. Click **"First (works)"** to open, click elsewhere to dismiss. Works.
2. Click **"Second (broken)"** to open, click elsewhere to dismiss. Stays open.
