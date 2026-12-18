//! Minimal owned-handle C API. Caller serializes calls; buffers must have documented lengths.
use crate::*;
use std::ffi::{c_char, CString};
fn encode(events: Vec<Event>) -> *mut c_char {
    CString::new(
        events
            .into_iter()
            .map(|e| match e {
                Event::KeyDown(k) => format!("down\t{k}"),
                Event::KeyUp(k) => format!("up\t{k}"),
                Event::Move(x, y) => format!("move\t{x}\t{y}"),
                Event::ButtonDown(b) => format!("press\t{b}"),
                Event::ButtonUp(b) => format!("release\t{b}"),
                Event::Scroll(x, y) => format!("scroll\t{x}\t{y}"),
            })
            .collect::<Vec<_>>()
            .join("\n"),
    )
    .unwrap()
    .into_raw()
}
/// # Safety
/// Returned handle must be freed exactly once with si_destroy; no concurrent use.
#[no_mangle]
pub unsafe extern "C" fn si_create() -> *mut Engine {
    Box::into_raw(Box::new(Engine::new(
        Surface::calibrate(Vec3::default(), Vec3(1., 0., 0.), Vec3(0., 1., 0.)).unwrap(),
    )))
}
/// # Safety
/// h must be a live handle or null.
#[no_mangle]
pub unsafe extern "C" fn si_destroy(h: *mut Engine) {
    if !h.is_null() {
        drop(Box::from_raw(h))
    }
}
/// # Safety
/// h must be live; samples points to 40 doubles (x,y,z,confidence for each finger).
#[no_mangle]
pub unsafe extern "C" fn si_frame(h: *mut Engine, time: f64, samples: *const f64) -> *mut c_char {
    if h.is_null() || samples.is_null() {
        return encode(vec![]);
    }
    let a = std::slice::from_raw_parts(samples, 40);
    let tips = std::array::from_fn(|i| {
        let b = i * 4;
        if a[b + 3] > 0. {
            Some(Tip {
                position: Vec3(a[b], a[b + 1], a[b + 2]),
                confidence: a[b + 3],
            })
        } else {
            None
        }
    });
    encode((*h).process(&Frame { time, tips }))
}
/// # Safety
/// h must be live. Commands: 0 release, 1 keyboard, 2 mouse, 3 pause, 4 resume, 5 watchdog.
#[no_mangle]
pub unsafe extern "C" fn si_control(h: *mut Engine, command: i32, time: f64) -> *mut c_char {
    if h.is_null() {
        return encode(vec![]);
    }
    encode(match command {
        1 => (*h).set_mode(Mode::Keyboard),
        2 => (*h).set_mode(Mode::Mouse),
        3 => (*h).pause(true),
        4 => (*h).pause(false),
        5 => (*h).tick(time),
        _ => (*h).release(),
    })
}
/// # Safety
/// p must be a string returned by this API and not previously freed.
#[no_mangle]
pub unsafe extern "C" fn si_string_free(p: *mut c_char) {
    if !p.is_null() {
        drop(CString::from_raw(p))
    }
}
