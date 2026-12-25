mod geometry;
#[cfg(target_os = "linux")]
mod metrics;
mod pieces;
use macroquad::{
    audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams},
    prelude::*,
};

#[cfg(target_arch = "wasm32")]
extern "C" {
    fn epoch_seconds() -> f64;
    fn screensaver_page() -> i32;
}
fn epoch() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { epoch_seconds() as u64 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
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
            window_title: "lull · Moonlit forest".into(),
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
    let mut clean = screensaver || args.iter().any(|x| x == "--clean");
    let offset = if args.iter().any(|x| x == "--elk-preview") {
        85.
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
    let forest = pieces::forest::Forest::new();
    let wav = forest.soundscape();
    let sound = load_sound_from_bytes(&wav).await.ok();
    let mut playing = false;
    let mut started = false;
    let mut shuffle = true;
    let mut full = screensaver;
    #[cfg(target_os = "linux")]
    let mut metrics = args
        .iter()
        .any(|x| x == "--measure")
        .then(metrics::Metrics::new);
    let began = get_time();
    let mut mouse_previous = mouse_position();
    loop {
        show_mouse(!clean);
        let t = (get_time() - began) as f32;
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
        let interaction =
            is_mouse_button_pressed(MouseButton::Left) || is_key_pressed(KeyCode::Space);
        let auto = (native || screensaver) && !args.iter().any(|x| x == "--mute");
        if (!started && auto) || (!playing && interaction) || is_key_pressed(KeyCode::M) {
            started = true;
            if let Some(ref sound) = sound {
                if playing {
                    stop_sound(sound);
                } else {
                    play_sound(
                        sound,
                        PlaySoundParams {
                            looped: true,
                            volume: 0.45,
                        },
                    );
                }
                playing = !playing;
            }
        }
        if is_key_pressed(KeyCode::H) {
            clean = !clean;
        }
        if is_key_pressed(KeyCode::S) {
            shuffle = true;
        }
        if is_key_pressed(KeyCode::Key1) {
            shuffle = false;
        }
        if is_key_pressed(KeyCode::F) {
            full = !full;
            set_fullscreen(full);
        }
        let selected = if shuffle {
            lull::hourly_piece(epoch(), lull::PIECES.len()).unwrap()
        } else {
            0
        };
        match lull::PIECES[selected] {
            lull::Piece::Forest => forest.draw(t + offset),
        }
        if !clean {
            draw_text("lull", 35., 48., 30., Color::new(0.85, 0.91, 0.95, 0.85));
            draw_text(
                "MOONLIT FOREST",
                36.,
                73.,
                16.,
                Color::new(0.65, 0.76, 0.84, 0.8),
            );
            let mode = if shuffle {
                "UTC hourly shuffle"
            } else {
                "Selected piece"
            };
            let audio = if sound.is_none() {
                "Audio unavailable"
            } else if playing {
                "Sound on · M mute"
            } else {
                "Click / Space for sound · M toggle"
            };
            let footer = "1 Forest   S Shuffle   F Fullscreen   H Hide";
            let status = format!("{mode}   {audio}");
            let font_size = (screen_width() / 34.0).clamp(10.0, 18.0);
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
