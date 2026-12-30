//! A camera that turns to face an object.

use crate::math::{angles, approach_angle, damping_step, rotation, yaw_pitch_to};
use engine_class_derive::{engine_class, world_component};
use glam::DVec3;
use pulsar_scene_model::{
    SceneWorldExt as _, Transform,
    hierarchy_transform::{parent_matrix, world_matrix_of},
    object_ref::NamedObject,
};
use pulsar_scenedb::{Entity, World};

/// Turns its object to face another, level in the space of its parent, within
/// limits, with no roll.
#[engine_class(category = "Camera", clone, debug, serialize, deserialize)]
#[serde(default)]
pub struct CameraLookAtComponent {
    #[property]
    pub enabled: bool,
    /// The object looked at, by id or name.
    #[property]
    pub target: String,
    /// Metres from the target's origin, along its own axes.
    #[property]
    pub offset: [f32; 3],
    #[property(min = -180.0, max = 180.0, step = 1.0)]
    pub yaw_min: f32,
    #[property(min = -180.0, max = 180.0, step = 1.0)]
    pub yaw_max: f32,
    #[property(min = -90.0, max = 90.0, step = 1.0)]
    pub pitch_min: f32,
    #[property(min = -90.0, max = 90.0, step = 1.0)]
    pub pitch_max: f32,
    /// Seconds it takes to cover most of the way (a time constant); 0 is at
    /// once.
    #[property(min = 0.0, max = 10.0, step = 0.01)]
    pub damping: f32,
}

impl Default for CameraLookAtComponent {
    fn default() -> Self {
        Self {
            enabled: true,
            target: String::new(),
            offset: [0.0; 3],
            yaw_min: -180.0,
            yaw_max: 180.0,
            pitch_min: -89.0,
            pitch_max: 89.0,
            damping: 0.0,
        }
    }
}

/// What a look-at found, beside its component.
#[derive(Default)]
pub(crate) struct LookAtState(NamedObject);

pub(crate) fn step(world: &mut World, instance: Entity, owner: Entity, dt: f32) {
    let mut state = world.remove::<LookAtState>(instance).unwrap_or_default();
    aim(world, instance, owner, dt, &mut state);
    world.insert(instance, state);
}

fn aim(world: &World, instance: Entity, owner: Entity, dt: f32, state: &mut LookAtState) {
    let Some(look) = world.get::<CameraLookAtComponent>(instance) else {
        return;
    };
    let Some(target) = state.0.find(world, &look.target, dt) else {
        return;
    };
    let (Some(target), Some(own)) = (
        world_matrix_of(world, target),
        world_matrix_of(world, owner),
    ) else {
        return;
    };
    let (_, turned, at) = target.to_scale_rotation_translation();
    let point = at + turned * DVec3::from(look.offset.map(f64::from));
    let (_, parent, _) =
        parent_matrix(world, world.parent_of(owner)).to_scale_rotation_translation();
    let Some((yaw, pitch)) = yaw_pitch_to(parent.inverse() * (point - own.w_axis.truncate()))
    else {
        return;
    };
    let Some(transform) = world.get::<Transform>(owner).map(|t| t.load()) else {
        return;
    };
    let [x, y, z] = transform.rotation;
    let [from_pitch, from_yaw, _] = angles(rotation(x, y, z));
    let step = damping_step(dt, look.damping);
    let yaw = approach_angle(from_yaw, yaw, look.yaw_min, look.yaw_max, step);
    let pitch = approach_angle(from_pitch, pitch, look.pitch_min, look.pitch_max, step);
    let turned = [pitch, yaw, 0.0];
    if turned != transform.rotation {
        let mut moved = transform;
        moved.rotation = turned;
        let _ = world.shared_view().write::<Transform>(owner, moved);
    }
}

#[world_component]
impl CameraLookAtComponent {}
