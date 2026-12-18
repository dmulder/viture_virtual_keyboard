use surface_input::*;
fn engine() -> Engine {
    Engine::new(Surface::calibrate(Vec3(0., 0., 0.), Vec3(1., 0., 0.), Vec3(0., 1., 0.)).unwrap())
}
fn frame(t: f64, z: f64) -> Frame {
    let mut f = Frame {
        time: t,
        tips: [None; 10],
    };
    f.tips[6] = Some(Tip {
        position: Vec3(0.08, 0.04, z),
        confidence: 1.,
    });
    f
}
#[test]
fn resting_five_minutes() {
    let mut e = engine();
    for i in 0..18000 {
        assert!(e.process(&frame(i as f64 / 60., 0.001)).is_empty())
    }
}
#[test]
fn tap_release() {
    let mut e = engine();
    e.process(&frame(0., 0.015));
    assert_eq!(
        e.process(&frame(0.03, 0.001)),
        vec![Event::KeyDown("f".into())]
    );
    assert!(e.process(&frame(0.05, 0.001)).is_empty());
    assert_eq!(
        e.process(&frame(0.07, 0.015)),
        vec![Event::KeyUp("f".into())]
    );
}
#[test]
fn loss_releases() {
    let mut e = engine();
    e.process(&frame(0., 0.015));
    e.process(&frame(0.03, 0.001));
    assert_eq!(e.tick(0.3), vec![Event::KeyUp("f".into())]);
    assert!(e.process(&frame(0.31, 0.001)).is_empty());
}
#[test]
fn low_confidence() {
    let mut e = engine();
    e.process(&frame(0., 0.015));
    let mut f = frame(0.03, 0.001);
    f.tips[6].as_mut().unwrap().confidence = 0.2;
    assert!(e.process(&f).is_empty());
}
#[test]
fn mouse_index_tap_drag() {
    let mut e = engine();
    e.set_mode(Mode::Mouse);
    e.process(&frame(0., 0.015));
    assert!(e
        .process(&frame(0.03, 0.001))
        .contains(&Event::ButtonDown(1)));
    let mut f = frame(0.06, 0.001);
    f.tips[6].as_mut().unwrap().position.0 += 0.005;
    assert!(e
        .process(&f)
        .iter()
        .any(|v| matches!(v,Event::Move(x,_) if *x>0.)));
    assert!(e.process(&frame(0.09, 0.015)).contains(&Event::ButtonUp(1)));
}
#[test]
fn invalid_plane() {
    assert!(Surface::calibrate(Vec3::default(), Vec3::default(), Vec3::default()).is_none());
}
#[test]
fn coherent_motion_rejected() {
    let mut e = engine();
    let mut f = frame(0., 0.015);
    for i in 0..10 {
        f.tips[i] = f.tips[6]
    }
    e.process(&f);
    f.time = 0.03;
    for t in f.tips.iter_mut().flatten() {
        t.position.2 = 0.001
    }
    assert!(e.process(&f).is_empty());
}
#[test]
fn pause_releases() {
    let mut e = engine();
    e.process(&frame(0., 0.015));
    e.process(&frame(0.03, 0.001));
    assert_eq!(e.pause(true), vec![Event::KeyUp("f".into())]);
    assert!(e.process(&frame(0.06, 0.001)).is_empty());
}
#[test]
fn simultaneous_keys() {
    let mut e = engine();
    let mut f = frame(0., 0.015);
    f.tips[1] = Some(Tip {
        position: Vec3(0.001, 0.02, 0.015),
        confidence: 1.,
    });
    e.process(&f);
    f.time = 0.03;
    for t in f.tips.iter_mut().flatten() {
        t.position.2 = 0.001
    }
    let out = e.process(&f);
    assert!(
        out.contains(&Event::KeyDown("Shift".into())) && out.contains(&Event::KeyDown("f".into()))
    );
}
#[test]
fn out_of_order_releases() {
    let mut e = engine();
    e.process(&frame(0., 0.015));
    e.process(&frame(0.03, 0.001));
    assert_eq!(
        e.process(&frame(0.02, 0.001)),
        vec![Event::KeyUp("f".into())]
    );
}
