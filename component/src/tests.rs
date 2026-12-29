use crate::CameraShakeComponent;
use crate::math::*;
use glam::DVec3;

#[test]
fn noise_is_seeded_bounded_and_repeatable() {
    let mut differs = false;
    for i in 0..2000 {
        let t = f64::from(i) * 0.013;
        let value = noise(7, 1, t, 8.0);
        assert!((-1.0..=1.0).contains(&value), "{value}");
        assert_eq!(value, noise(7, 1, t, 8.0));
        differs |= value != noise(8, 1, t, 8.0);
        // Continuous: a millisecond at 8 Hz moves at most 1.5 * 2 * 0.008.
        assert!((noise(7, 1, t + 0.001, 8.0) - value).abs() < 0.025);
    }
    assert!(differs);
    assert!(oscillator(1, 0, 0.3, 2.0).abs() <= 1.0);
}

#[test]
fn the_envelope_rises_and_falls() {
    assert_eq!(envelope(0.0, 1.0, 4.0, 2.0), 0.0);
    assert_eq!(envelope(0.5, 1.0, 4.0, 2.0), 0.5);
    assert_eq!(envelope(1.5, 1.0, 4.0, 2.0), 1.0);
    assert_eq!(envelope(3.0, 1.0, 4.0, 2.0), 0.5);
    assert_eq!(envelope(4.0, 1.0, 4.0, 2.0), 0.0);
    assert_eq!(envelope(1.0e6, 0.0, 0.0, 2.0), 1.0, "without end");
}

#[test]
fn falloff_and_damping() {
    assert_eq!(falloff(1.0, 2.0, 10.0), 1.0);
    assert_eq!(falloff(6.0, 2.0, 10.0), 0.5);
    assert_eq!(falloff(10.0, 2.0, 10.0), 0.0);
    assert_eq!(damping_step(0.1, 0.0), 1.0);
    // Two half steps are one whole one.
    let half = damping_step(0.05, 0.5);
    let both = 1.0 - (1.0 - half) * (1.0 - half);
    assert!((both - damping_step(0.1, 0.5)).abs() < 1e-6);
}

#[test]
fn angles_go_the_short_way_unless_limited() {
    assert!((approach_angle(170.0, -170.0, -180.0, 180.0, 0.5).abs() - 180.0).abs() < 1e-4);
    // Limited: through what is allowed, and held at the limits.
    assert_eq!(approach_angle(80.0, -80.0, -90.0, 90.0, 0.5), 0.0);
    assert_eq!(approach_angle(0.0, 120.0, -45.0, 45.0, 1.0), 45.0);
}

#[test]
fn a_direction_and_its_angles_agree() {
    for direction in [
        DVec3::NEG_Z,
        DVec3::X,
        DVec3::new(1.0, 2.0, 3.0),
        DVec3::new(-4.0, -1.0, 0.5),
    ] {
        let (yaw, pitch) = yaw_pitch_to(direction).unwrap();
        let forward = rotation(pitch, yaw, 0.0) * DVec3::NEG_Z;
        assert!(
            forward.abs_diff_eq(direction.normalize(), 1e-6),
            "{forward}"
        );
    }
    assert!(yaw_pitch_to(DVec3::ZERO).is_none());
}

#[test]
fn a_crane_head_swings_and_rises() {
    let (at, turned) = crane_head(2.0, 90.0, 0.0, true);
    assert!(at.abs_diff_eq(DVec3::new(-2.0, 0.0, 0.0), 1e-9), "{at}");
    assert!((turned * DVec3::NEG_Z).abs_diff_eq(DVec3::NEG_X, 1e-9));
    let (at, level) = crane_head(2.0, 0.0, 30.0, true);
    assert!((at.y - 1.0).abs() < 1e-9);
    assert!((level * DVec3::NEG_Z).abs_diff_eq(DVec3::NEG_Z, 1e-9));
    let (_, along) = crane_head(2.0, 0.0, 30.0, false);
    assert!(((along * DVec3::NEG_Z).y - 0.5).abs() < 1e-9);
}

#[test]
fn a_shake_is_a_function_of_its_settings_and_the_time() {
    let shake = CameraShakeComponent {
        seed: 3,
        duration: 2.0,
        attack: 0.0,
        release: 0.0,
        fov_amplitude: 2.0,
        ..Default::default()
    };
    let at = shake.offset(0.7);
    assert_eq!(at, shake.clone().offset(0.7));
    assert!(at.position.x.abs() <= 0.02 && at.rotation.x.abs() <= 0.5 && at.fov.abs() <= 2.0);
    assert_ne!(at, shake.offset(0.9));
    assert_eq!(shake.offset(2.5), Default::default());
    let mut quiet = shake.clone();
    quiet.intensity = 0.0;
    assert_eq!(quiet.offset(0.7), Default::default());
}
