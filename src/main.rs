mod audio;
mod geometry;
mod gpu;
#[cfg(target_os = "linux")]
mod metrics;
mod pieces;
mod slowly;
mod transition;
use macroquad::prelude::*;
use pieces::{listed, CATALOG};

#[cfg(target_arch = "wasm32")]
extern "C" {
    fn hdr_output() -> i32;
    fn epoch_seconds() -> f64;
    fn screensaver_page() -> i32;
    fn register_place(
        name: *const u8,
        len: usize,
        title: *const u8,
        title_len: usize,
        listed: i32,
    ) -> i32;
    fn take_pick() -> i32;
    fn sound_seconds() -> f64;
    fn sound_rate() -> f64;
    fn gallery_changed(piece: i32, shuffle: i32, sound: i32);
}
/// `web/controls.js` reads these by number.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sound {
    /// Nobody has chosen yet; a browser lets no page start sound unasked.
    Waiting = 0,
    On = 1,
    Off = 2,
}
/// The clock that sound plays by, which a browser holds until a gesture.
fn sound_clock() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { sound_seconds() }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        get_time()
    }
}
/// How many samples a second the device plays.
fn device_rate() -> u32 {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { sound_rate() as u32 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        // What quad-snd mixes at.
        44100
    }
}
const KEYS: &[KeyCode] = &[
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
    KeyCode::Key6,
    KeyCode::Key7,
    KeyCode::Key8,
    KeyCode::Key9,
];

#[cfg(target_arch = "wasm32")]
fn initial_choice() -> Option<usize> {
    let mut choice = None;
    for (i, entry) in CATALOG.iter().enumerate() {
        let (name, title) = (entry.name, entry.title);
        let listed = entry.listed as i32;
        if unsafe {
            register_place(
                name.as_ptr(),
                name.len(),
                title.as_ptr(),
                title.len(),
                listed,
            )
        } != 0
        {
            choice = Some(i);
        }
    }
    choice
}

#[cfg(not(target_arch = "wasm32"))]
fn initial_choice(args: &[String]) -> Option<usize> {
    CATALOG
        .iter()
        .position(|entry| args.contains(&format!("--{}", entry.name.to_lowercase())))
}

fn epoch() -> u64 {
    wall_time() as u64
}
fn wall_time() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { epoch_seconds() }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64()
    }
}
fn screensaver() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { screensaver_page() != 0 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::args().any(|x| x == "--screensaver")
    }
}
fn conf() -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        miniquad_conf: Conf {
            window_title: "lull".into(),
            window_width: 1920,
            window_height: 1080,
            high_dpi: cfg!(target_arch = "wasm32") && screensaver(),
            sample_count: 4,
            ..Default::default()
        },
        draw_call_vertex_capacity: 10000,
        draw_call_index_capacity: 12000,
        ..Default::default()
    }
}
#[macroquad::main(conf)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let screensaver = screensaver();
    let native = !cfg!(target_arch = "wasm32");
    // The web page has controls of its own.
    let mut clean = !native || screensaver || args.iter().any(|x| x == "--clean");
    if screensaver && native {
        set_fullscreen(true);
    }
    #[cfg(not(target_arch = "wasm32"))]
    unsafe {
        let renderer = miniquad::gl::glGetString(0x1F01);
        if !renderer.is_null() {
            eprintln!(
                "Renderer: {}",
                std::ffi::CStr::from_ptr(renderer.cast()).to_string_lossy()
            );
        }
    }
    audio::init();
    let mut places = Vec::new();
    for entry in CATALOG {
        places.push(if entry.preload {
            Some((entry.open)().await)
        } else {
            None
        });
    }
    #[cfg(target_arch = "wasm32")]
    let initial = initial_choice();
    #[cfg(not(target_arch = "wasm32"))]
    let initial = initial_choice(&args);
    let mut manual = initial.unwrap_or_default();
    let mut active: Option<usize> = None;
    let mut sound = Sound::Waiting;
    let mut sound_moved = (sound_clock(), f64::NEG_INFINITY);
    let mut shuffle = initial.is_none();
    let mut full = screensaver;
    #[cfg(target_os = "linux")]
    let mut metrics = args
        .iter()
        .any(|x| x == "--measure")
        .then(metrics::Metrics::new);
    let began = get_time();
    let mut mouse_previous = mouse_position();
    loop {
        if native {
            show_mouse(!clean);
        }
        let t = get_time() - began;
        #[cfg(target_os = "linux")]
        if let Some(metrics) = &mut metrics {
            metrics.begin(t);
        }
        let pressed = get_last_key_pressed();
        if screensaver
            && native
            && t > 2.
            && (pressed.is_some()
                || is_mouse_button_pressed(MouseButton::Left)
                || is_mouse_button_pressed(MouseButton::Right)
                || is_mouse_button_pressed(MouseButton::Middle)
                || mouse_wheel() != (0.0, 0.0)
                || mouse_position() != mouse_previous)
        {
            break;
        }
        mouse_previous = mouse_position();
        if is_key_pressed(KeyCode::Escape) && native {
            break;
        }
        let touch = touches()
            .into_iter()
            .find(|t| t.phase == TouchPhase::Started);
        let pointer = if let Some(touch) = touch {
            Some(touch.position)
        } else if is_mouse_button_pressed(MouseButton::Left) {
            Some(Vec2::from(mouse_position()))
        } else {
            None
        };
        let auto = (native || screensaver) && !args.iter().any(|x| x == "--mute");
        if is_key_pressed(KeyCode::M) {
            sound = if sound == Sound::On {
                Sound::Off
            } else {
                Sound::On
            };
        } else if (sound == Sound::Waiting && auto)
            || is_key_pressed(KeyCode::Space)
            // On the web a touch also shows the controls, so it leaves a chosen silence alone.
            || (pointer.is_some() && (native || sound == Sound::Waiting))
        {
            sound = Sound::On;
        }
        if native && is_key_pressed(KeyCode::H) {
            clean = !clean;
        }
        if is_key_pressed(KeyCode::S) {
            shuffle = true;
        }
        #[cfg(target_arch = "wasm32")]
        let pick = unsafe { take_pick() } as usize;
        #[cfg(not(target_arch = "wasm32"))]
        let pick = usize::MAX;
        for i in 0..listed() {
            let clicked = !clean && pointer.is_some_and(|p| picker_rect(i).contains(p));
            if KEYS.get(i).is_some_and(|key| is_key_pressed(*key)) || clicked || pick == i {
                shuffle = false;
                manual = i;
            }
        }
        if native && is_key_pressed(KeyCode::F) {
            full = !full;
            set_fullscreen(full);
        }
        let (selected, fade) = transition::selection(wall_time(), (!shuffle).then_some(manual));
        #[cfg(target_arch = "wasm32")]
        unsafe {
            gallery_changed(selected as i32, shuffle as i32, sound as i32);
        }
        let requested = (sound == Sound::On).then_some(selected);
        if active != requested {
            if let Some(i) = active {
                places[i].as_mut().unwrap().hush();
            }
        }
        audio::fade(fade.gain());
        if places[selected].is_none() {
            places[selected] = Some((CATALOG[selected].open)().await);
        }
        let place = places[selected].as_mut().unwrap();
        if active != requested {
            if requested.is_some() {
                place.start();
            }
            active = requested;
        }
        let now = sound_clock();
        if now != sound_moved.0 {
            sound_moved = (now, t);
        }
        let heard = active.is_some() && t - sound_moved.1 < 0.3;
        place.frame(t, heard);
        fade.draw();
        if !clean {
            let mode = if shuffle {
                "UTC hourly shuffle"
            } else {
                "Selected piece"
            };
            let audio = if !place.audio_available() {
                "Audio unavailable"
            } else if sound == Sound::On {
                "Sound on · M mute"
            } else {
                "Click / Space for sound · M toggle"
            };
            let footer = "S Shuffle   F Fullscreen   H Hide";
            let status = format!("{mode}   {audio}");
            let font_size = (screen_width() / 34.0).clamp(10.0, 18.0);
            let title = CATALOG[selected].title;
            let labels: Vec<String> = CATALOG[..listed()]
                .iter()
                .enumerate()
                .map(|(i, piece)| {
                    if i < KEYS.len() {
                        format!("{}  {}", i + 1, piece.name)
                    } else {
                        piece.name.to_owned()
                    }
                })
                .collect();
            // Atlas growth must happen before any glyph using the old texture is queued.
            for (text, size) in [
                ("lull", 30),
                (title, 16),
                (&labels.concat(), 20),
                (footer, font_size as u16),
                (&status, font_size as u16),
            ] {
                measure_text(text, None, size, 1.);
            }
            let pale = CATALOG[selected].pale && fade.gain() > 0.4;
            let ink = |light| {
                if pale {
                    Color::new(0.06, 0.10, 0.15, 0.9)
                } else {
                    light
                }
            };
            let heading = ink(Color::new(0.85, 0.91, 0.95, 0.85));
            draw_text("lull", 35., 48., 30., heading);
            let subheading = ink(Color::new(0.65, 0.76, 0.84, 0.8));
            draw_text(title, 36., 73., 16., subheading);
            for (i, label) in labels.iter().enumerate() {
                let r = picker_rect(i);
                draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.06, 0.10, 0.15, 0.9));
                if selected == i {
                    draw_rectangle(
                        r.x,
                        r.y + r.h - 2.,
                        r.w,
                        2.,
                        Color::new(0.65, 0.76, 0.84, 0.85),
                    );
                }
                draw_text(
                    label,
                    r.x + 14.,
                    r.y + 28.,
                    20.,
                    Color::new(0.8, 0.86, 0.92, 0.95),
                );
            }
            draw_rectangle(
                0.,
                screen_height() - 65.,
                screen_width(),
                65.,
                Color::new(0.01, 0.025, 0.04, 0.55),
            );
            draw_text(
                footer,
                28.,
                screen_height() - 38.,
                font_size,
                Color::new(0.72, 0.82, 0.88, 0.9),
            );
            draw_text(
                &status,
                28.,
                screen_height() - 16.,
                font_size,
                Color::new(0.72, 0.82, 0.88, 0.9),
            );
        }
        #[cfg(target_os = "linux")]
        if let Some(metrics) = &mut metrics {
            metrics.end(t);
        }
        next_frame().await;
    }
}

fn picker_rect(index: usize) -> Rect {
    let columns = ((screen_width() - 48.) / 132.).max(1.) as usize;
    Rect::new(
        28. + (index % columns) as f32 * 132.,
        92. + (index / columns) as f32 * 52.,
        124.,
        44.,
    )
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn flags_follow_catalog_order() {
    for (index, entry) in CATALOG.iter().enumerate() {
        let flag = format!("--{}", entry.name.to_lowercase());
        assert_eq!(initial_choice(&[flag]), Some(index));
    }
    assert_eq!(initial_choice(&["--unknown".into()]), None);
}
