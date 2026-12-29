//! The math of the rigs, without a world.

use glam::{DQuat, DVec3, EulerRot};

/// A number for `(seed, channel, at)`, in `[-1, 1]`, the same on every
/// machine.
fn hash(seed: u32, channel: u32, at: i64) -> f64 {
    // SplitMix64 over the three.
    let mut x = (u64::from(seed) << 32 | u64::from(channel))
        .wrapping_add((at as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x >> 11) as f64 / (1u64 << 52) as f64 - 1.0
}

/// Seeded value noise in `[-1, 1]`: a new value every `1 / frequency`
/// seconds, smoothly from one to the next.
pub fn noise(seed: u32, channel: u32, time: f64, frequency: f32) -> f32 {
    let x = time * f64::from(frequency);
    let at = x.floor();
    let f = x - at;
    let a = hash(seed, channel, at as i64);
    let b = hash(seed, channel, at as i64 + 1);
    (a + (b - a) * f * f * (3.0 - 2.0 * f)) as f32
}

/// A sine of `frequency` hertz whose phase the seed and channel choose.
pub fn oscillator(seed: u32, channel: u32, time: f64, frequency: f32) -> f32 {
    let phase = hash(seed, channel, 0) * std::f64::consts::PI;
    (std::f64::consts::TAU * f64::from(frequency) * time + phase).sin() as f32
}

/// How much of an effect there is `time` seconds after it started: rising over
/// `attack`, and, when it lasts `duration` (0 for without end), falling over
/// the last `release` of it.
pub fn envelope(time: f64, attack: f32, duration: f32, release: f32) -> f32 {
    if time < 0.0 || (duration > 0.0 && time >= f64::from(duration)) {
        return 0.0;
    }
    let mut level = 1.0f64;
    if attack > 0.0 {
        level = level.min(time / f64::from(attack));
    }
    if duration > 0.0 && release > 0.0 {
        level = level.min((f64::from(duration) - time) / f64::from(release));
    }
    level.clamp(0.0, 1.0) as f32
}

/// 1 within `inner` metres, 0 from `outer`, smooth between.
pub fn falloff(distance: f64, inner: f32, outer: f32) -> f32 {
    let (inner, outer) = (f64::from(inner.max(0.0)), f64::from(outer));
    if distance >= outer {
        return 0.0;
    }
    if distance <= inner {
        return 1.0;
    }
    let f = (outer - distance) / (outer - inner);
    (f * f * (3.0 - 2.0 * f)) as f32
}

/// How far a value moves toward its goal in `dt` with a time constant of
/// `damping` seconds: the same after one long frame as after two short ones.
pub fn damping_step(dt: f32, damping: f32) -> f32 {
    if damping <= 0.0 {
        1.0
    } else {
        1.0 - (-dt.max(0.0) / damping).exp()
    }
}

/// `degrees` in `[-180, 180)`.
pub fn wrap_degrees(degrees: f32) -> f32 {
    (degrees + 180.0).rem_euclid(360.0) - 180.0
}

/// `current` moved toward `goal` by the fraction `step`, both held within
/// `[min, max]` degrees. With a whole turn allowed it goes the short way
/// round; with less it goes through what is allowed.
pub fn approach_angle(current: f32, goal: f32, min: f32, max: f32, step: f32) -> f32 {
    let (min, max) = (min.min(max), min.max(max));
    if max - min >= 360.0 {
        return wrap_degrees(current + wrap_degrees(goal - current) * step);
    }
    let current = wrap_degrees(current).clamp(min, max);
    let goal = wrap_degrees(goal).clamp(min, max);
    current + (goal - current) * step
}

/// The rotation of a `Transform` with these angles in degrees (YXZ).
pub fn rotation(pitch: f32, yaw: f32, roll: f32) -> DQuat {
    DQuat::from_euler(
        EulerRot::YXZ,
        f64::from(yaw).to_radians(),
        f64::from(pitch).to_radians(),
        f64::from(roll).to_radians(),
    )
}

/// `rotation` as `[pitch, yaw, roll]` degrees, pitch within a quarter turn.
pub fn angles(rotation: DQuat) -> [f32; 3] {
    let (yaw, pitch, roll) = rotation.to_euler(EulerRot::YXZ);
    [pitch, yaw, roll].map(|a| a.to_degrees() as f32)
}

/// The `(yaw, pitch)` in degrees that turn -Z to `direction`. `None` for no
/// direction.
pub fn yaw_pitch_to(direction: DVec3) -> Option<(f32, f32)> {
    let d = direction.try_normalize()?;
    let yaw = (-d.x).atan2(-d.z);
    let pitch = d.y.atan2(d.x.hypot(d.z));
    Some((yaw.to_degrees() as f32, pitch.to_degrees() as f32))
}

/// Where a crane's head is from its pivot, and how it is turned, in the space
/// of the base: the arm of `length` swung `swing` degrees and raised
/// `elevation`. A level head keeps the swing and stays level.
pub fn crane_head(length: f32, swing: f32, elevation: f32, level: bool) -> (DVec3, DQuat) {
    let arm = rotation(elevation, swing, 0.0);
    let head = if level {
        rotation(0.0, swing, 0.0)
    } else {
        arm
    };
    (arm * DVec3::new(0.0, 0.0, -f64::from(length)), head)
}
