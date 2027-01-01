# lull

Quiet places, made from code. A growing collection of audiovisual landscapes for
browsers and native desktops, written in Rust. Each piece owns its visual world
and its synthesized soundscape.

The first is **Moonlit forest**: snow-laden spruce and fir on rolling ground, a winding
stream, slow snowfall, a pale auroral veil, and an occasional distant elk. You hear
wind and water, ticking ice, snow sliding from boughs and now and then an owl, all
synthesized locally. There are no downloaded art or audio assets.

The second is **[Dice · Inner light](src/pieces/dice/README.md)**: five slowly
tumbling Platonic solids, carved edge frames, mirrored interiors and a quiet
glass-like synthesized soundscape.

The third is **[Ribbons](src/pieces/ribbons/README.md)**: translucent ribbons strung between
sixteen circling bodies, which strike a soft string whenever a ribbon turns over.

The fourth is **[Nacre · Cylinder garden](src/pieces/nacre/README.md)**: an engraved
mineral estuary inside a rotating world, with fan-shaped vegetation, curved seas,
and overlapping synthesized water washes.

The fifth is **[Ember · Hollow world](src/pieces/ember/README.md)**: a burning island and
the moon seen from a lake inside a hollowed, spinning asteroid, painted stroke by stroke on
a canvas that is never wiped, with a synthesized fire heard as far off as it is.

The sixth is **[Vale · Open ring](src/pieces/vale/README.md)**: a lake among wooded hills
on the inside of a ring world, whose far side climbs out of the haze and overhead, with
drifting clouds, wind and birdsong.

The seventh is **[Loam · Forest floor](src/pieces/loam/README.md)**: mushrooms, moss and a small
creek under old trees, which go through the year in forty minutes. A slowly path traced picture
holds the running water, and a synthesized guitar plays to the season.

The eighth is **[Washday · Two sheets](src/pieces/washday/README.md)**: an old mended sheet and the
one its patch was cut from, drying in a yard inside a ring world. A reed organ keeps running out of
breath, and a slide guitar answers.

## Visit and controls

The gallery is at <https://bddap-bot.github.io/lull/>.

Touch, click or press Space to start sound in a browser. Volume is deliberately modest.
There, a touch or a move of the mouse shows the controls for three seconds: the pieces, hourly
shuffle, sound and full screen. A native window shows them until **H** hides them. The screen stays awake while the page is full screen.

An iPhone lets no page go full screen. There, add lull to the Home Screen from Safari's
Share menu and open it from its icon: it runs without the browser's bars.

Press **M** to toggle sound, **F** for fullscreen, **H** to show or hide the controls,
**1** to select the forest, **2** for Dice, **3** for Ribbons, **4** for Nacre, **5** for Ember, **6** for Vale, **7** for Loam, **8** for Washday, or **S** for hourly shuffle.
Native **Escape** exits.

On the web, press **A** or **Enter** to browse pictures and again to choose.
Move with the D-pad, left stick or arrow keys. Outside the chooser, left and right
step through the pieces. **Y** restores hourly shuffle. **B** or **Escape** backs
out of the chooser or leaves full screen.

Shuffle deals the pieces in rounds from the UTC hour: each round shows every piece for one
hour, in an order of its own. Clients with the same catalog and correct clocks select the
same piece at each hour boundary. A new catalog may change the sequence.

## Build

Install Rust with [rustup](https://rustup.rs), which reads the version from
`rust-toolchain.toml`. Linux builds need a C compiler, ALSA development headers,
and X11/OpenGL libraries (Debian/Ubuntu: `build-essential libasound2-dev
libx11-dev libxi-dev libgl1-mesa-dev`).

```sh
cargo run --release
cargo run --release -- --screensaver
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```

`--screensaver` opens fullscreen, starts quiet audio, hides the controls, and exits
on keyboard or pointer activity after a two-second grace period.
`--mute` suppresses automatic native playback. `--clean` hides the controls.
`--elk-preview` advances the scene clock for visual inspection of the encounter.
`--measure` reports frame intervals and memory every 30 seconds.
`--forest`, `--dice`, `--ribbons`, `--nacre`, `--ember`, `--vale`, `--loam` or `--washday` opens that piece; in a browser, `?piece=forest` and so on.

```sh
npm ci
npx playwright-core install --with-deps chromium
sh scripts/build-web.sh
python3 -m http.server --directory dist 8000
```

Open `http://localhost:8000`. The Pages workflow builds the same Rust source and
publishes the static site on every push to `main`.

### Browser tests

With a build in `dist`, `npm test` goes full screen and back by touch in Chromium, uses the
other controls and the keyboard, and checks what an iPhone is shown in WebKit. It also
draws every piece in WebKit, fails if one is blank or logs an error, and saves the frames
in `webkit-frames`. It needs
Node 22 or later, `npm ci`, and once
`npx playwright-core install --with-deps chromium webkit`. `LULL_URL` points it at a
published build instead, such as the live gallery.

### Browser frame rate

`scripts/measure-web.mjs` prints the frame intervals and memory of the live page, or of another
build given with `--url`, in a Chromium you name. It needs Node 22 or later. On a Linux
machine whose screen is off or in use, give it a headless compositor:

```sh
gamescope --backend headless -W 1920 -H 1080 -r 60 -- \
  node scripts/measure-web.mjs /path/to/chromium -- --use-angle=vulkan \
  --enable-features=Vulkan,VulkanFromANGLE,DefaultANGLEVulkan --ignore-gpu-blocklist
```

Xvfb is no substitute: it copies every frame through the CPU. Check that the renderer
printed is the GPU you mean to measure.

`--size 1920x1080 --samples 60` takes half an hour, a row for each 30 seconds, which shows
whether memory and frame rate hold. Pick a piece in the URL, or the hour may change it. Memory is what each
process holds, read on Linux, without what a graphics card holds of its own.

For comparisons, `--epoch 1700000000` starts every page at the same hour, then lets
its clock advance normally; this keeps the Ribbons seed consistent between builds.
`--jsonl samples.jsonl` appends raw frame and script intervals, GPU pass counters,
process memory and the time until the first frame is submitted. Times are in
milliseconds, except GPU elapsed totals in nanoseconds; memory is in MiB. GPU pass data requires
`--cost`.
The printed interval summary includes mean, median, p95, p99 and maximum.
Startup measures submission, not when a physical display first shows the frame.

Intervals stop at the display's refresh, so compare two builds with `--cost`. It lifts
the limit and splits each shader program's GPU time into vertices, covering pixels
(fill) and computing their color (shader), then compares sound off with sound on.

## Steam Big Picture screensaver

Steam shows any folder holding an `index.html` under its
`config/uioverrides/screensavers/` as a screensaver. It starts the page when idle
and dismisses it on input.

```sh
sh scripts/build-web.sh
mkdir -p ~/.steam/root/config/uioverrides/screensavers/lull
cp dist/* ~/.steam/root/config/uioverrides/screensavers/lull/
```

Choose it under Settings → Customization → Screensaver. Served by Steam, the page
draws at the display's full resolution, up to 30 frames a second, and has no
controls. Its sound starts wherever the browser lets a page play without a click.
Steam does not: allow it over Steam's DevTools port with a `Runtime.evaluate` that sets
`userGesture` and dispatches a `touchstart` event on the document.

The live gallery is the same build. To follow it, fetch
<https://bddap-bot.github.io/lull/SHA256SUMS> and, when it changes, the files it
lists. `commit` among them names the source revision, and `pieces` holds the names that
`?piece=` takes, one to a line.

## Add a place

Put each piece in `src/pieces/`, with its own geometry, animation, and audio
synthesis. Register it in `CATALOG` in `src/pieces/mod.rs`, and its name in lower case
in `web/pieces`, in the same order. Keep selection independent of rendering; never
restart a piece simply because the same catalog entry wins the next hour. See
[the design](DESIGN.md) and the collection epic.

## License

Dual licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your
option. Dependencies retain their own licenses. `web/mq_js_bundle.js` is
[Macroquad](https://github.com/not-fl3/macroquad)'s MIT/Apache-2.0 JavaScript
adapter at revision 2c60f754.
