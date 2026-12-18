//! Offline recognition in calibrated surface coordinates, metres and monotonic seconds.
use std::collections::HashSet;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub f64, pub f64, pub f64);
impl Vec3 {
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
    fn dot(self, b: Self) -> f64 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    fn cross(self, b: Self) -> Self {
        Self(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    fn unit(self) -> Option<Self> {
        let n = self.dot(self).sqrt();
        if !n.is_finite() || n < 1e-6 {
            None
        } else {
            Some(Self(self.0 / n, self.1 / n, self.2 / n))
        }
    }
    fn finite(self) -> bool {
        self.0.is_finite() && self.1.is_finite() && self.2.is_finite()
    }
}
/// Three non-collinear points: origin, keyboard-right, keyboard-away. Normal must point upward.
#[derive(Clone, Copy, Debug)]
pub struct Surface {
    pub origin: Vec3,
    x: Vec3,
    y: Vec3,
    n: Vec3,
}
impl Surface {
    pub fn calibrate(o: Vec3, right: Vec3, away: Vec3) -> Option<Self> {
        if !o.finite() || !right.finite() || !away.finite() {
            return None;
        }
        let x = right.sub(o).unit()?;
        let n = x.cross(away.sub(o)).unit()?;
        let y = n.cross(x);
        Some(Self { origin: o, x, y, n })
    }
    pub fn project(&self, p: Vec3) -> Vec3 {
        let d = p.sub(self.origin);
        Vec3(d.dot(self.x), d.dot(self.y), d.dot(self.n))
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Tip {
    pub position: Vec3,
    pub confidence: f64,
}
#[derive(Clone, Debug)]
pub struct Frame {
    pub time: f64,
    pub tips: [Option<Tip>; 10],
}
/// Providers must normalize into one stable metric space. Missing fingers are None.
pub trait TrackingProvider {
    fn next_frame(&mut self) -> Option<Frame>;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Keyboard,
    Mouse,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    KeyDown(String),
    KeyUp(String),
    Move(f64, f64),
    ButtonDown(u8),
    ButtonUp(u8),
    Scroll(f64, f64),
}
#[derive(Clone, Debug)]
struct Finger {
    previous: Option<(f64, Vec3)>,
    armed: bool,
    down: Option<String>,
    last_tap: f64,
}
impl Default for Finger {
    fn default() -> Self {
        Self {
            previous: None,
            armed: false,
            down: None,
            last_tap: -1.0,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Config {
    pub confidence: f64,
    pub hover: f64,
    pub contact: f64,
    pub speed: f64,
    pub debounce: f64,
    pub timeout: f64,
    pub pitch: f64,
    pub pointer_gain: f64,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            confidence: 0.7,
            hover: 0.009,
            contact: 0.003,
            speed: 0.025,
            debounce: 0.09,
            timeout: 0.15,
            pitch: 0.019,
            pointer_gain: 3000.0,
        }
    }
}
pub struct Engine {
    pub surface: Surface,
    pub config: Config,
    mode: Mode,
    fingers: [Finger; 10],
    last: Option<f64>,
    paused: bool,
    buttons: HashSet<u8>,
}
impl Engine {
    pub fn new(surface: Surface) -> Self {
        Self {
            surface,
            config: Config::default(),
            mode: Mode::Keyboard,
            fingers: std::array::from_fn(|_| Finger::default()),
            last: None,
            paused: false,
            buttons: HashSet::new(),
        }
    }
    pub fn release(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        for f in &mut self.fingers {
            if let Some(k) = f.down.take() {
                out.push(Event::KeyUp(k))
            }
            *f = Finger::default()
        }
        for b in self.buttons.drain() {
            out.push(Event::ButtonUp(b))
        }
        out
    }
    pub fn pause(&mut self, paused: bool) -> Vec<Event> {
        self.paused = paused;
        self.release()
    }
    pub fn set_mode(&mut self, mode: Mode) -> Vec<Event> {
        let out = self.release();
        self.mode = mode;
        out
    }
    pub fn recalibrate(&mut self, surface: Surface) -> Vec<Event> {
        let out = self.release();
        self.surface = surface;
        out
    }
    /// Call on a service watchdog even when the provider stops sending frames.
    pub fn tick(&mut self, now: f64) -> Vec<Event> {
        if self.last.is_some_and(|t| now - t > self.config.timeout) {
            self.last = None;
            self.release()
        } else {
            vec![]
        }
    }
    pub fn process(&mut self, frame: &Frame) -> Vec<Event> {
        if !frame.time.is_finite() {
            return self.release();
        }
        if self.last.is_some_and(|t| frame.time <= t) {
            return self.release();
        }
        let mut out = self.tick(frame.time);
        self.last = Some(frame.time);
        if self.paused {
            return out;
        }
        // Reject coherent surface-normal jumps (camera/table motion), requiring a fresh hover.
        let moving = frame
            .tips
            .iter()
            .enumerate()
            .filter(|(i, t)| {
                t.is_some_and(|t| {
                    self.fingers[*i].previous.is_some_and(|(_, p)| {
                        (self.surface.project(t.position).2 - p.2).abs() > 0.006
                    })
                })
            })
            .count();
        if moving >= 4 {
            out.extend(self.release());
            return out;
        }
        for i in 0..10 {
            let sample = frame.tips[i].filter(|t| {
                t.confidence.is_finite()
                    && t.confidence >= self.config.confidence
                    && t.position.finite()
            });
            let f = &mut self.fingers[i];
            let Some(tip) = sample else {
                if let Some(k) = f.down.take() {
                    if self.mode == Mode::Keyboard {
                        out.push(Event::KeyUp(k))
                    } else if let Some(b) = mouse_button(i) {
                        self.buttons.remove(&b);
                        out.push(Event::ButtonUp(b))
                    }
                }
                *f = Finger::default();
                continue;
            };
            let p = self.surface.project(tip.position);
            if let Some((time, old)) = f.previous {
                let dt = frame.time - time;
                let v = (p.2 - old.2) / dt;
                if self.mode == Mode::Mouse && i == 6 && dt < self.config.timeout {
                    let dx = p.0 - old.0;
                    let dy = p.1 - old.1;
                    if dx.hypot(dy) < 0.025 {
                        out.push(Event::Move(
                            dx * self.config.pointer_gain,
                            -dy * self.config.pointer_gain,
                        ))
                    }
                }
                if p.2 >= self.config.hover {
                    f.armed = true;
                    if let Some(k) = f.down.take() {
                        if self.mode == Mode::Keyboard {
                            out.push(Event::KeyUp(k))
                        } else if let Some(b) = mouse_button(i) {
                            self.buttons.remove(&b);
                            out.push(Event::ButtonUp(b))
                        }
                    }
                }
                if f.armed
                    && f.down.is_none()
                    && p.2 <= self.config.contact
                    && p.2 > -0.008
                    && v < -self.config.speed
                    && frame.time - f.last_tap >= self.config.debounce
                {
                    let key = key_at(p.0, p.1, self.config.pitch);
                    if self.mode == Mode::Keyboard {
                        if let Some(k) = key {
                            out.push(Event::KeyDown(k.clone()));
                            f.down = Some(k)
                        }
                    } else if let Some(b) = mouse_button(i) {
                        self.buttons.insert(b);
                        out.push(Event::ButtonDown(b));
                        f.down = Some(format!("button{b}"))
                    }
                    f.armed = false;
                    f.last_tap = frame.time;
                }
            } else if p.2 >= self.config.hover {
                f.armed = true
            }
            f.previous = Some((frame.time, p));
        }
        out
    }
}
fn mouse_button(finger: usize) -> Option<u8> {
    match finger {
        6 => Some(1),
        7 => Some(2),
        8 => Some(3),
        _ => None,
    }
}
/// Origin is bottom-left of main keys; +y goes toward number row.
pub fn key_at(x: f64, y: f64, pitch: f64) -> Option<String> {
    if !pitch.is_finite() || pitch <= 0.0 || !x.is_finite() || !y.is_finite() || x < 0.0 || y < 0.0
    {
        return None;
    }
    let row = (y / pitch).floor() as usize;
    let col = (x / pitch).floor() as usize;
    let rows: [&[&str]; 6] = [
        &[
            "Ctrl", "Alt", "Meta", "Space", "Space", "Space", "Space", "Space", "Left", "Down",
            "Up", "Right",
        ],
        &[
            "Shift", "z", "x", "c", "v", "b", "n", "m", ",", ".", "/", "Shift",
        ],
        &[
            "Tab", "a", "s", "d", "f", "g", "h", "j", "k", "l", ";", "'", "Enter",
        ],
        &[
            "Tab", "q", "w", "e", "r", "t", "y", "u", "i", "o", "p", "[", "]", "\\",
        ],
        &[
            "Escape",
            "1",
            "2",
            "3",
            "4",
            "5",
            "6",
            "7",
            "8",
            "9",
            "0",
            "-",
            "=",
            "Backspace",
        ],
        &[
            "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "Delete",
            "Home", "End", "PageUp", "PageDown",
        ],
    ];
    rows.get(row)?.get(col).map(|s| s.to_string())
}

mod ffi;
