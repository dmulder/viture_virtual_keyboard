//! CSV: time_seconds,finger_0_to_9,x_metres,y_metres,z_metres,confidence.
use std::io::{self, BufRead};
use surface_input::*;
fn main() {
    let s = Surface::calibrate(Vec3(0., 0., 0.), Vec3(1., 0., 0.), Vec3(0., 1., 0.)).unwrap();
    let mut e = Engine::new(s);
    if std::env::args().any(|a| a == "--mouse") {
        e.set_mode(Mode::Mouse);
    }
    let mut frame = Frame {
        time: 0.,
        tips: [None; 10],
    };
    let mut started = false;
    for (n, line) in io::stdin().lock().lines().enumerate() {
        let line = line.expect("read");
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let v: Vec<f64> = line
            .split(',')
            .map(|v| {
                v.trim()
                    .parse()
                    .unwrap_or_else(|_| panic!("invalid number on line {}", n + 1))
            })
            .collect();
        assert!(
            v.len() == 6 && v[1] >= 0. && v[1] < 10. && v[1].fract() == 0.,
            "bad record on line {}",
            n + 1
        );
        if started && v[0] != frame.time {
            for event in e.process(&frame) {
                println!("{:.6} {event:?}", frame.time)
            }
            frame.tips = [None; 10];
        }
        frame.time = v[0];
        frame.tips[v[1] as usize] = Some(Tip {
            position: Vec3(v[2], v[3], v[4]),
            confidence: v[5],
        });
        started = true;
    }
    if started {
        for event in e.process(&frame) {
            println!("{:.6} {event:?}", frame.time)
        }
        for event in e.release() {
            println!("end {event:?}")
        }
    }
}
