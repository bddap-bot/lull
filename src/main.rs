mod audio;
mod geometry;
mod gpu;
#[cfg(target_os = "linux")]
mod metrics;
mod pieces;
mod slowly;
mod transition;
use audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams};
use macroquad::prelude::*;

#[cfg(target_arch = "wasm32")]
extern "C" {
    fn epoch_seconds() -> f64;
    fn screensaver_page() -> i32;
    fn initial_piece() -> i32;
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
/// By place in the catalog.
const KEYS: [KeyCode; lull::PIECES.len()] = [
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
];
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
    let offset = if args.iter().any(|x| x == "--elk-preview") {
        pieces::forest::ELK_SOON
    } else {
        0.
    };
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
    let mut forest = pieces::forest::Forest::new(device_rate(), epoch() as u32);
    let mut dice = pieces::dice::Dice::new();
    let mut nacre: Option<pieces::nacre::Nacre> = None;
    let mut ember: Option<pieces::ember::Ember> = None;
    let dice_sound = load_sound_from_bytes(&lull::dice_audio::soundscape())
        .await
        .ok();
    let mut ribbons = pieces::ribbons::Ribbons::new(epoch() / 3600);
    #[cfg(target_arch = "wasm32")]
    let initial = unsafe { initial_piece() };
    #[cfg(not(target_arch = "wasm32"))]
    let initial = lull::PIECES
        .iter()
        .position(|piece| args.contains(&format!("--{}", piece.name().to_lowercase())))
        .map_or(-1, |i| i as i32);
    let mut manual = initial.max(0) as usize;
    let mut active: Option<usize> = None;
    let mut sound = Sound::Waiting;
    let mut sound_moved = (sound_clock(), f64::NEG_INFINITY);
    let mut shuffle = initial < 0;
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
        for (i, key) in KEYS.iter().enumerate() {
            let clicked = !clean && pointer.is_some_and(|p| picker_rect(i).contains(p));
            if is_key_pressed(*key) || clicked {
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
                match lull::PIECES[i] {
                    lull::Piece::Forest => forest.hush(),
                    lull::Piece::Ribbons => ribbons.hush(),
                    lull::Piece::Nacre => {
                        if let Some(nacre) = &nacre {
                            nacre.hush();
                        }
                    }
                    lull::Piece::Ember => {
                        if let Some(ember) = &mut ember {
                            ember.hush();
                        }
                    }
                    lull::Piece::Dice => {
                        if let Some(sound) = &dice_sound {
                            stop_sound(sound);
                        }
                    }
                }
            }
        }
        audio::fade(fade.gain());
        if active != requested {
            if requested.map(|i| lull::PIECES[i]) == Some(lull::Piece::Dice) {
                if let Some(sound) = &dice_sound {
                    play_sound(
                        sound,
                        PlaySoundParams {
                            looped: true,
                            volume: 0.45,
                        },
                    );
                }
            }
            active = requested;
        }
        let now = sound_clock();
        if now != sound_moved.0 {
            sound_moved = (now, t);
        }
        let heard = active.is_some() && t - sound_moved.1 < 0.3;
        match lull::PIECES[selected] {
            lull::Piece::Forest => forest.draw(t + offset, heard),
            lull::Piece::Dice => dice.draw(get_frame_time()),
            lull::Piece::Nacre => nacre
                .get_or_insert_with(pieces::nacre::Nacre::new)
                .draw(get_frame_time(), heard),
            lull::Piece::Ember => ember
                .get_or_insert_with(|| pieces::ember::Ember::new(device_rate(), epoch() as u32))
                .draw(get_frame_time(), heard),
            lull::Piece::Ribbons => {
                ribbons.draw(get_frame_time(), heard);
            }
        }
        fade.draw();
        if !clean {
            let mode = if shuffle {
                "UTC hourly shuffle"
            } else {
                "Selected piece"
            };
            let audio = if lull::PIECES[selected] == lull::Piece::Dice && dice_sound.is_none() {
                "Audio unavailable"
            } else if sound == Sound::On {
                "Sound on · M mute"
            } else {
                "Click / Space for sound · M toggle"
            };
            let footer = "S Shuffle   F Fullscreen   H Hide";
            let status = format!("{mode}   {audio}");
            let font_size = (screen_width() / 34.0).clamp(10.0, 18.0);
            let title = match lull::PIECES[selected] {
                lull::Piece::Forest => "MOONLIT FOREST",
                lull::Piece::Dice => "DICE · INNER LIGHT",
                lull::Piece::Ribbons => "RIBBONS",
                lull::Piece::Nacre => "NACRE · CYLINDER GARDEN",
                lull::Piece::Ember => "EMBER · HOLLOW WORLD",
            };
            let labels: Vec<String> = lull::PIECES
                .iter()
                .enumerate()
                .map(|(i, piece)| format!("{}  {}", i + 1, piece.name()))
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
            let pale = lull::PIECES[selected] == lull::Piece::Ribbons && fade.gain() > 0.4;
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
    Rect::new(28. + index as f32 * 132., 92., 124., 44.)
}
