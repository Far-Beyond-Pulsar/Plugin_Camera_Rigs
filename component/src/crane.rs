//! A crane: an arm from a base that holds a camera at its end.

use crate::math::{angles, crane_head};
use engine_class_derive::{engine_class, world_component};
use glam::DVec3;
use pulsar_scene_model::{
    SceneWorldExt as _, Transform,
    hierarchy_transform::{parent_matrix, world_matrix_of},
    object_ref::NamedObject,
};
use pulsar_scenedb::{Entity, World};

/// Holds another object (the camera) at the end of an arm from this one.
#[engine_class(category = "Camera", clone, debug, serialize, deserialize)]
#[serde(default)]
pub struct CameraCraneComponent {
    #[property]
    pub enabled: bool,
    /// The object at the end of the arm, by id or name; empty for the first
    /// child of this object.
    #[property]
    pub head: String,
    /// Where the arm turns, in metres from the base along its axes.
    #[property]
    pub pivot: [f32; 3],
    #[property(min = 0.0, max = 1000.0, step = 0.1)]
    pub arm_length: f32,
    /// Degrees the arm turns about the base's up, positive to the left.
    #[property(min = -360.0, max = 360.0, step = 1.0)]
    pub swing: f32,
    /// Degrees the arm is raised.
    #[property(min = -90.0, max = 90.0, step = 1.0)]
    pub elevation: f32,
    /// Keep the head level as the arm goes up and down.
    #[property]
    pub level_head: bool,
}

impl Default for CameraCraneComponent {
    fn default() -> Self {
        Self {
            enabled: true,
            head: String::new(),
            pivot: [0.0; 3],
            arm_length: 5.0,
            swing: 0.0,
            elevation: 0.0,
            level_head: true,
        }
    }
}

/// What a crane found, beside its component.
#[derive(Default)]
pub(crate) struct CraneState(NamedObject);

pub(crate) fn step(world: &mut World, instance: Entity, owner: Entity, dt: f32) {
    let mut state = world.remove::<CraneState>(instance).unwrap_or_default();
    hold(world, instance, owner, dt, &mut state);
    world.insert(instance, state);
}

fn hold(world: &World, instance: Entity, owner: Entity, dt: f32, state: &mut CraneState) {
    let Some(crane) = world.get::<CameraCraneComponent>(instance) else {
        return;
    };
    let head = if crane.head.trim().is_empty() {
        world.children_of(Some(owner)).first().copied()
    } else {
        state.0.find(world, &crane.head, dt)
    };
    // A crane holding itself would walk away.
    let Some(head) = head.filter(|head| *head != owner) else {
        return;
    };
    let Some(base) = world_matrix_of(world, owner) else {
        return;
    };
    let (_, level, origin) = base.to_scale_rotation_translation();
    let (arm, turned) = crane_head(
        crane.arm_length,
        crane.swing,
        crane.elevation,
        crane.level_head,
    );
    let position = origin + level * (DVec3::from(crane.pivot.map(f64::from)) + arm);
    let parent = parent_matrix(world, world.parent_of(head));
    let Some(transform) = world.get::<Transform>(head).map(|t| t.load()) else {
        return;
    };
    let (_, parent_rotation, _) = parent.to_scale_rotation_translation();
    let mut moved = transform;
    moved.position = parent.inverse().transform_point3(position).to_array();
    moved.rotation = angles(parent_rotation.inverse() * level * turned);
    if moved.rotation != transform.rotation
        || DVec3::from(moved.position).distance(DVec3::from(transform.position)) > 1e-7
    {
        let _ = world.shared_view().write::<Transform>(head, moved);
    }
}

#[world_component]
impl CameraCraneComponent {}
