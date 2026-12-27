use macroquad::prelude::*;

const WARM_UP_SECONDS: f64 = 2.;
const SAMPLE_SECONDS: f64 = 30.;

pub struct Metrics {
    first_frame: bool,
    sample_ends: f64,
    query: u32,
    pending: bool,
    active: bool,
    cpu_started: f64,
    previous_cpu: Option<f64>,
    frame_cpu: Vec<f32>,
    frames: Vec<f32>,
    cpu: Vec<f32>,
    gpu: Vec<f32>,
}
fn thread_seconds() -> f64 {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    unsafe {
        libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut time);
    }
    time.tv_sec as f64 + time.tv_nsec as f64 * 1e-9
}
fn resident_mebibytes() -> Option<f32> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find_map(|l| l.strip_prefix("VmRSS:"))?;
    let kibibytes: f32 = line.split_whitespace().next()?.parse().ok()?;
    Some(kibibytes / 1024.)
}
impl Metrics {
    pub fn new() -> Self {
        let mut query = 0;
        let supported = unsafe {
            let version = miniquad::gl::glGetString(0x1F02);
            let version = if version.is_null() {
                String::new()
            } else {
                std::ffi::CStr::from_ptr(version.cast())
                    .to_string_lossy()
                    .into_owned()
            };
            let parts: Vec<u32> = version
                .split_whitespace()
                .next()
                .unwrap_or("")
                .split('.')
                .filter_map(|x| x.parse().ok())
                .collect();
            if parts.len() >= 2 && (parts[0], parts[1]) >= (3, 3) {
                true
            } else {
                let extensions = miniquad::gl::glGetString(0x1F03);
                !extensions.is_null()
                    && std::ffi::CStr::from_ptr(extensions.cast())
                        .to_string_lossy()
                        .split_whitespace()
                        .any(|x| x == "GL_ARB_timer_query")
            }
        };
        if supported {
            unsafe {
                miniquad::gl::glGenQueries(1, &mut query);
            }
        } else {
            eprintln!("GPU timing unavailable: timer queries unsupported");
        }
        Self {
            first_frame: true,
            sample_ends: WARM_UP_SECONDS + SAMPLE_SECONDS,
            query,
            pending: false,
            active: false,
            cpu_started: 0.0,
            previous_cpu: None,
            frame_cpu: vec![],
            frames: vec![],
            cpu: vec![],
            gpu: vec![],
        }
    }
    pub fn begin(&mut self, t: f64) {
        if t < WARM_UP_SECONDS {
            return;
        }
        let now_cpu = thread_seconds();
        if let Some(previous) = self.previous_cpu {
            self.frame_cpu.push(((now_cpu - previous) * 1000.0) as f32);
        }
        self.previous_cpu = Some(now_cpu);
        if self.pending {
            let mut available = 0;
            unsafe {
                miniquad::gl::glGetQueryObjectiv(self.query, 0x8867, &mut available);
            }
            if available != 0 {
                let mut nanos = 0;
                unsafe {
                    miniquad::gl::glGetQueryObjectui64v(self.query, 0x8866, &mut nanos);
                }
                self.gpu.push(nanos as f32 / 1e6);
                self.pending = false;
            }
        }
        if t >= self.sample_ends {
            eprintln!("Sample ending at {t:.0} s");
            let (width, height) = miniquad::window::screen_size();
            eprintln!("Drawing buffer: {width}x{height}");
            for (label, values) in [
                ("Frame interval", &mut self.frames),
                ("CPU scene submission", &mut self.cpu),
                ("CPU main-thread frame", &mut self.frame_cpu),
                ("GPU elapsed", &mut self.gpu),
            ] {
                if !values.is_empty() {
                    values.sort_by(f32::total_cmp);
                    eprintln!(
                        "{label}: {} samples; mean {:.3} ms; median {:.3} ms; p95 {:.3} ms; p99 {:.3} ms; max {:.3} ms",
                        values.len(),
                        values.iter().sum::<f32>() / values.len() as f32,
                        (values[values.len() / 2] + values[(values.len() - 1) / 2]) / 2.,
                        values[values.len() * 95 / 100],
                        values[values.len() * 99 / 100],
                        values[values.len() - 1]
                    );
                    values.clear();
                }
            }
            if let Some(memory) = resident_mebibytes() {
                eprintln!("Memory held: {memory:.1} MiB");
            }
            self.sample_ends = t + SAMPLE_SECONDS;
        }
        self.frames.push(get_frame_time() * 1000.0);
        self.active = self.query != 0 && !self.pending;
        if self.active {
            unsafe {
                miniquad::gl::glBeginQuery(0x88BF, self.query);
            }
        }
        self.cpu_started = thread_seconds();
    }
    pub fn end(&mut self, t: f64) {
        if self.first_frame {
            unsafe { get_internal_gl().flush() };
            eprintln!(
                "First scene submitted: {:.3} ms since runtime start",
                get_time() * 1000.0
            );
            self.first_frame = false;
        }
        if t < WARM_UP_SECONDS {
            return;
        }
        unsafe {
            get_internal_gl().flush();
        }
        self.cpu
            .push(((thread_seconds() - self.cpu_started) * 1000.0) as f32);
        if self.active {
            unsafe {
                miniquad::gl::glEndQuery(0x88BF);
            }
            self.pending = true;
            self.active = false;
        }
    }
}
impl Drop for Metrics {
    fn drop(&mut self) {
        if self.query != 0 {
            unsafe {
                if self.active {
                    miniquad::gl::glEndQuery(0x88BF);
                }
                miniquad::gl::glDeleteQueries(1, &self.query);
            }
        }
    }
}
