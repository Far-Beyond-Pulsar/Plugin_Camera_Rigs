//! Camera shake.

use crate::math::{envelope, falloff, noise, oscillator};
use engine_backend::scene::view_modifier::ModifiedView;
use engine_class_derive::{engine_class, world_component};
use glam::{Quat, Vec3};
use pulsar_reflection::Reflectable;
use pulsar_scene_model::{SceneWorldExt as _, attachments, hierarchy_transform::world_matrix_of};
use pulsar_scenedb::{Entity, World};
use pulsar_world_registry::pulsar_component_lifecycle::{ActorCx, WorldActor};
use serde::{Deserialize, Deserializer, Serialize};

/// What moves a shake.
#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq, Eq, Reflectable)]
pub enum ShakeWave {
    /// Seeded smooth noise.
    #[default]
    Noise,
    /// Sines, each axis with a phase of its own.
    Sine,
}

/// Accepts the variant name and the variant index (the reflection JSON form).
impl<'de> Deserialize<'de> for ShakeWave {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Repr {
            Name(String),
            Index(u64),
        }
        match Repr::deserialize(deserializer)? {
            Repr::Name(name) if name == "Noise" => Ok(Self::Noise),
            Repr::Name(name) if name == "Sine" => Ok(Self::Sine),
            Repr::Index(0) => Ok(Self::Noise),
            Repr::Index(1) => Ok(Self::Sine),
            _ => Err(serde::de::Error::custom("unknown shake wave")),
        }
    }
}

/// Shakes the view. With an outer radius of 0 it shakes the camera on its own
/// object (or beneath it); with a larger one, any view that near its object,
/// less with distance.
#[engine_class(category = "Camera", clone, debug, serialize, deserialize)]
#[serde(default)]
pub struct CameraShakeComponent {
    /// Whether it shakes. Turning it on starts it again; one with a duration
    /// turns itself off at its end.
    #[property]
    pub playing: bool,
    #[property(min = 0.0, max = 10.0, step = 0.01)]
    pub intensity: f32,
    #[property]
    pub wave: ShakeWave,
    #[property]
    pub seed: u32,
    /// Changes of direction each second.
    #[property(min = 0.0, max = 60.0, step = 0.1)]
    pub frequency: f32,
    /// Metres right, up and back, as the camera sees them.
    #[property]
    pub position_amplitude: [f32; 3],
    /// Degrees of pitch, yaw and roll.
    #[property]
    pub rotation_amplitude: [f32; 3],
    /// Degrees of vertical field of view.
    #[property(min = 0.0, max = 45.0, step = 0.1)]
    pub fov_amplitude: f32,
    /// Seconds to full strength.
    #[property(min = 0.0, max = 60.0, step = 0.01)]
    pub attack: f32,
    /// Seconds of fading out before the end.
    #[property(min = 0.0, max = 60.0, step = 0.01)]
    pub release: f32,
    /// Seconds it lasts; 0 until it is turned off.
    #[property(min = 0.0, max = 600.0, step = 0.01)]
    pub duration: f32,
    /// Metres within which it has full strength.
    #[property(min = 0.0, max = 100000.0, step = 0.1)]
    pub inner_radius: f32,
    /// Metres from which it has none; 0 for its own camera only.
    #[property(min = 0.0, max = 100000.0, step = 0.1)]
    pub outer_radius: f32,
    /// Take the time from `time`, which a sequence keys, not from the clock.
    #[property]
    pub drive_time: bool,
    #[property(min = 0.0, max = 100000.0, step = 0.01)]
    pub time: f32,
}

impl Default for CameraShakeComponent {
    fn default() -> Self {
        Self {
            playing: true,
            intensity: 1.0,
            wave: ShakeWave::Noise,
            seed: 0,
            frequency: 8.0,
            position_amplitude: [0.02, 0.02, 0.0],
            rotation_amplitude: [0.5, 0.5, 0.25],
            fov_amplitude: 0.0,
            attack: 0.1,
            release: 0.3,
            duration: 0.0,
            inner_radius: 0.0,
            outer_radius: 0.0,
            drive_time: false,
            time: 0.0,
        }
    }
}

/// What a shake does to a view at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Offset {
    /// Metres right, up and back.
    pub position: Vec3,
    /// Degrees of pitch, yaw and roll.
    pub rotation: Vec3,
    pub fov: f32,
}

impl CameraShakeComponent {
    /// The shake `time` seconds after it started: a function of the settings
    /// and the time alone.
    pub(crate) fn offset(&self, time: f64) -> Offset {
        let level = self.intensity * envelope(time, self.attack, self.duration, self.release);
        if level == 0.0 {
            return Offset::default();
        }
        let wave = |channel| match self.wave {
            ShakeWave::Noise => noise(self.seed, channel, time, self.frequency),
            ShakeWave::Sine => oscillator(self.seed, channel, time, self.frequency),
        };
        Offset {
            position: Vec3::from(self.position_amplitude)
                * Vec3::new(wave(0), wave(1), wave(2))
                * level,
            rotation: Vec3::from(self.rotation_amplitude)
                * Vec3::new(wave(3), wave(4), wave(5))
                * level,
            fov: self.fov_amplitude * wave(6) * level,
        }
    }
}

/// How long a playing shake has been playing, beside its component.
#[derive(Clone, Copy, Debug, Default)]
pub struct ShakeClock {
    pub seconds: f64,
    playing: bool,
}

fn advance(world: &mut World, instance: Entity, dt: f32) {
    let Some(shake) = world.get::<CameraShakeComponent>(instance) else {
        return;
    };
    let (playing, duration, driven) = (shake.playing, shake.duration, shake.drive_time);
    let mut clock = world
        .get::<ShakeClock>(instance)
        .copied()
        .unwrap_or_default();
    if playing {
        clock.seconds = if clock.playing {
            clock.seconds + f64::from(dt)
        } else {
            0.0
        };
    }
    clock.playing = playing;
    world.insert(instance, clock);
    let over = duration > 0.0 && clock.seconds >= f64::from(duration);
    if playing
        && !driven
        && over
        && let Some(mut shake) = world.get_mut::<CameraShakeComponent>(instance)
    {
        shake.playing = false;
    }
}

impl WorldActor for CameraShakeComponent {
    fn begin_play(world: &mut World, _cx: &mut ActorCx<'_>, instance: Entity) {
        world.insert(instance, ShakeClock::default());
    }

    fn tick(world: &mut World, _cx: &mut ActorCx<'_>, instance: Entity, dt: f32) {
        advance(world, instance, dt);
    }

    fn end_play(world: &mut World, cx: &mut ActorCx<'_>) {
        if let Some(instance) = cx.instance {
            world.remove::<ShakeClock>(instance);
        }
    }
}

/// How strongly the shake on `owner` acts on the view.
fn reach(world: &World, shake: &CameraShakeComponent, owner: Entity, view: &ModifiedView) -> f32 {
    if shake.outer_radius > 0.0 {
        return world_matrix_of(world, owner).map_or(0.0, |matrix| {
            let distance = matrix.w_axis.truncate().distance(view.position);
            falloff(distance, shake.inner_radius, shake.outer_radius)
        });
    }
    let mut at = view.camera;
    while let Some(object) = at {
        if object == owner {
            return 1.0;
        }
        at = world.parent_of(object);
    }
    0.0
}

/// Every running shake that reaches the view, added to it. Reads the world
/// only.
pub fn apply_shakes(world: &World, view: &mut ModifiedView) {
    let mut total = Offset::default();
    for (instance, shake) in world.query::<&CameraShakeComponent>() {
        // A clock exists while a session plays the component.
        let Some(clock) = world.get::<ShakeClock>(instance) else {
            continue;
        };
        if !shake.playing {
            continue;
        }
        let owner = match attachments::owner_of(world, instance) {
            Some(owner) if attachments::is_enabled(world, instance) => owner,
            Some(_) => continue,
            None => instance,
        };
        let weight = reach(world, shake, owner, view);
        if weight <= 0.0 {
            continue;
        }
        let time = if shake.drive_time {
            f64::from(shake.time)
        } else {
            clock.seconds
        };
        let offset = shake.offset(time);
        total.position += offset.position * weight;
        total.rotation += offset.rotation * weight;
        total.fov += offset.fov * weight;
    }
    if total == Offset::default() {
        return;
    }
    let right = view.forward.cross(view.up).normalize_or_zero();
    view.position += (right * total.position.x + view.up * total.position.y
        - view.forward * total.position.z)
        .as_dvec3();
    let [pitch, yaw, roll] = total.rotation.to_array().map(f32::to_radians);
    let turn = Quat::from_axis_angle(view.up, yaw) * Quat::from_axis_angle(right, pitch);
    let forward = (turn * view.forward).normalize_or_zero();
    // Roll as a Transform has it: about the axis behind the camera.
    let roll = Quat::from_axis_angle(-forward, roll);
    view.up = (roll * turn * view.up).normalize_or_zero();
    view.forward = forward;
    view.fov_y = (view.fov_y + total.fov.to_radians()).clamp(0.01, 3.1);
}

#[world_component]
impl CameraShakeComponent {}
