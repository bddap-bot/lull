# lull

Quiet places, made from code. A growing collection of audiovisual landscapes for
browsers and native desktops, written in Rust. Each piece owns its visual world
and its synthesized soundscape.

The first is **Moonlit forest**: snow-laden conifers on rolling ground, a winding
stream, slow snowfall, a pale auroral veil, and an occasional distant elk. Water
and wind are synthesized locally. There are no downloaded art or audio assets.

## Visit and controls

The intended gallery address is <https://bddap-bot.github.io/lull/>. Deployment
status is visible in the repository's Actions tab.

Click or press Space to start sound in a browser. Volume is deliberately modest.
Press **M** to toggle sound, **F** for fullscreen, **H** to hide the overlay,
**1** to select the forest, or **S** for hourly shuffle. Native **Escape** exits.

Shuffle uses a fixed integer hash of the UTC hour. Clients with the same catalog
and correct clocks select the same piece at each hour boundary. With one piece,
the forest remains selected. A new catalog may change the sequence.

## Build

Install stable Rust. Linux builds need a C compiler, ALSA development headers,
and X11/OpenGL libraries (Debian/Ubuntu: `build-essential libasound2-dev
libx11-dev libxi-dev libgl1-mesa-dev`).

```sh
cargo run --release
cargo run --release -- --screensaver
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```

`--screensaver` opens fullscreen, starts quiet audio, hides the overlay, and exits
on keyboard or pointer activity after a two-second grace period. It is an
application mode; desktop inactivity detection and installation are separate work.
`--mute` suppresses automatic native playback. `--clean` hides the overlay.
`--elk-preview` advances the scene clock for visual inspection of the encounter.
`--measure` reports a 30-second sample of frame intervals after startup.

```sh
rustup target add wasm32-unknown-unknown
sh scripts/build-web.sh
python3 -m http.server --directory dist 8000
```

Open `http://localhost:8000`. The Pages workflow builds the same Rust source and
publishes the static site. In repository Settings → Pages, choose **GitHub
Actions** as the build source, then run the Pages workflow. The account must
support Pages for the repository's visibility.

## Add a place

Put each piece in `src/pieces/`, with its own geometry, animation, and audio
synthesis. Register it in the catalog and renderer dispatch. Keep selection
independent of rendering; never restart a piece simply because the same catalog
entry wins the next hour. See [the design](DESIGN.md) and the collection epic.

## License

Dual licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your
option. Dependencies retain their own licenses. The web runtime is Macroquad's
MIT/Apache-2.0 JavaScript adapter, fetched from a pinned revision during builds.
