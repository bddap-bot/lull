mod pieces;
use macroquad::{
    audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams},
    prelude::*,
};

#[cfg(target_arch = "wasm32")]
extern "C" {
    fn epoch_seconds() -> f64;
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
fn conf() -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        miniquad_conf: Conf {
            window_title: "lull · Moonlit forest".into(),
            window_width: 1920,
            window_height: 1080,
            high_dpi: false,
            sample_count: 4,
            ..Default::default()
        },
        draw_call_vertex_capacity: 62000,
        draw_call_index_capacity: 62000,
        ..Default::default()
    }
}
#[macroquad::main(conf)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let screensaver = args.iter().any(|x| x == "--screensaver");
    let mut clean = screensaver || args.iter().any(|x| x == "--clean");
    let offset = if args.iter().any(|x| x == "--elk-preview") {
        85.
    } else {
        0.
    };
    if screensaver {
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
    let measure = args.iter().any(|x| x == "--measure");
    let mut frame_times = Vec::<f32>::new();
    let mut measured = false;
    let began = get_time();
    let mut mouse_previous = mouse_position();
    loop {
        show_mouse(!clean);
        let t = (get_time() - began) as f32;
        if measure && !measured && t > 2.0 {
            frame_times.push(get_frame_time() * 1000.0);
            if t >= 32.0 {
                frame_times.sort_by(f32::total_cmp);
                let mean = frame_times.iter().sum::<f32>() / frame_times.len() as f32;
                eprintln!(
                    "Frames: {}; mean {:.2} ms; p95 {:.2} ms",
                    frame_times.len(),
                    mean,
                    frame_times[frame_times.len() * 95 / 100]
                );
                measured = true;
            }
        }
        let pressed = get_last_key_pressed();
        if screensaver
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
        if is_key_pressed(KeyCode::Escape) && !cfg!(target_arch = "wasm32") {
            break;
        }
        let interaction =
            is_mouse_button_pressed(MouseButton::Left) || is_key_pressed(KeyCode::Space);
        let auto = !cfg!(target_arch = "wasm32") && !args.iter().any(|x| x == "--mute");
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
        next_frame().await;
    }
}
