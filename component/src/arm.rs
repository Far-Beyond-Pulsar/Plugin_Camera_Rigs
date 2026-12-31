//! A third-person arm that does not go through walls.

use engine_backend::scene::view_modifier::ModifiedView;
use engine_class_derive::{engine_class, world_component};
use helio_component::components::{CameraRig, camera_on_object};
use physics_api::world::{Filter, Physics, Placed, Shape};
use pulsar_scene_model::{
    SceneWorldExt as _, attachments, hierarchy_transform::world_matrix_of, motion::Stance,
};
use pulsar_scenedb::{Entity, World};

/// How far the eye a view looks from may be from the camera's own, metres. A
/// look that no tick has applied yet turns the eye's offset by a little.
const OWN_EYE: f64 = 0.25;

/// Brings the camera of its object in along its arm (`arm_length`) when a
/// collider is between the eye and the camera. It changes the view a frame is
/// drawn from and no `Transform`.
#[engine_class(category = "Camera", clone, debug, serialize, deserialize)]
#[serde(default)]
pub struct CameraArmComponent {
    #[property]
    pub enabled: bool,
    /// The radius of the ball swept along the arm, metres: how far the camera
    /// stays from what it would go into.
    #[property(min = 0.01, max = 5.0, step = 0.01)]
    pub probe_radius: f32,
    /// The physics layers that block the arm, separated by commas; empty: all.
    #[property]
    pub layers: String,
}

impl Default for CameraArmComponent {
    fn default() -> Self {
        Self {
            enabled: true,
            probe_radius: 0.2,
            layers: String::new(),
        }
    }
}

/// The objects the arm passes through: the camera's object, or else the
/// nearest object above it that collides, with everything on it.
fn own_body(world: &World, physics: &dyn Physics, camera: Entity) -> Vec<Entity> {
    let mut at = Some(camera);
    while let Some(object) = at {
        if physics.bulk(object).is_some() {
            let mut body = vec![object];
            body.extend(world.descendants_of(Some(object)));
            return body;
        }
        at = world.parent_of(object);
    }
    vec![camera]
}

/// Shortens the arm of the view's camera to the first collider behind the eye.
/// A view that is not at the end of that arm (a blend between two cameras, a
/// view a game pushed) is left alone.
pub fn apply_arm(world: &World, view: &mut ModifiedView) {
    let Some(object) = view.camera else {
        return;
    };
    let arms = attachments::enabled_components_of::<CameraArmComponent>(world, object);
    let Some((_, arm)) = arms.into_iter().find(|(_, arm)| arm.enabled) else {
        return;
    };
    let Some(physics) = physics_api::world::of(world) else {
        return;
    };
    let Some(selected) = camera_on_object(world, object) else {
        return;
    };
    let rig = selected.camera.rig();
    if rig.arm_length <= 0.0 {
        return;
    }
    let Some(matrix) = world_matrix_of(world, selected.owner) else {
        return;
    };
    let (_, rotation, position) = matrix.to_scale_rotation_translation();
    let at_the_eye = CameraRig {
        arm_length: 0.0,
        ..rig
    };
    let (_, eye) = at_the_eye.stand(
        Stance::around(world, selected.owner),
        rotation.as_quat(),
        position,
    );
    let end = eye - view.forward.as_dvec3() * f64::from(rig.arm_length);
    if view.position.distance(end) > OWN_EYE {
        return;
    }
    let back = view.position - eye;
    let length = back.length();
    let Some(way) = back.try_normalize() else {
        return;
    };
    let ignore = own_body(world, physics, selected.owner);
    let filter = Filter {
        ignore: &ignore,
        ..Filter::on(physics.layers(&arm.layers))
    };
    let radius = arm.probe_radius.max(0.01);
    let probe = Placed::at(Shape::Sphere { radius }, eye);
    if let Some(hit) = physics.sweep(&probe, way.as_vec3(), length as f32, &filter) {
        view.position = eye + way * f64::from(hit.distance).min(length);
    }
}

#[world_component]
impl CameraArmComponent {}
