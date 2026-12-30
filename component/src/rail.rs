//! A camera on a spline.

use engine_class_derive::{engine_class, world_component};
use pulsar_scene_model::object_ref::NamedObject;
use pulsar_scenedb::{Entity, World};
pub use splines_api::SplineOrient as RailOrient;
use splines_api::{SplineCurve, SplineFrame};

/// Holds its object at a distance along another object's spline.
#[engine_class(category = "Camera", clone, debug, serialize, deserialize)]
#[serde(default)]
pub struct CameraRailComponent {
    #[property]
    pub enabled: bool,
    /// The object with the spline, by id or name.
    #[property]
    pub spline: String,
    /// Metres along the spline.
    #[property(min = -100000.0, max = 100000.0, step = 0.1)]
    pub distance: f32,
    /// Metres a second added to the distance; 0 to leave it to whoever writes
    /// it.
    #[property(min = -1000.0, max = 1000.0, step = 0.1)]
    pub speed: f32,
    #[property]
    pub orient: RailOrient,
}

impl Default for CameraRailComponent {
    fn default() -> Self {
        Self {
            enabled: true,
            spline: String::new(),
            distance: 0.0,
            speed: 0.0,
            orient: RailOrient::Forward,
        }
    }
}

/// What a rail found, beside its component.
#[derive(Default)]
pub(crate) struct RailState {
    found: NamedObject,
    /// That the object refused to move has been said.
    refused: bool,
}

pub(crate) fn step(
    world: &mut World,
    splines: &SplineCurve,
    instance: Entity,
    owner: Entity,
    dt: f32,
) {
    let mut state = world.remove::<RailState>(instance).unwrap_or_default();
    ride(world, splines, instance, owner, dt, &mut state);
    world.insert(instance, state);
}

/// Places `owner`, and keeps the distance when the speed moved it.
fn ride(
    world: &mut World,
    splines: &SplineCurve,
    instance: Entity,
    owner: Entity,
    dt: f32,
    state: &mut RailState,
) {
    let Some(rail) = world.get::<CameraRailComponent>(instance) else {
        return;
    };
    let (distance, speed, orient) = (rail.distance, rail.speed, rail.orient);
    let Some(object) = state.found.find(world, &rail.spline.clone(), dt) else {
        return;
    };
    let Some(frame) = SplineFrame::of(world, splines, object) else {
        return;
    };
    let advanced = (speed != 0.0).then(|| frame.table.wrap(distance + speed * dt));
    match frame.place(world, owner, advanced.unwrap_or(distance), orient) {
        Ok(()) => state.refused = false,
        Err(error) if !state.refused => {
            tracing::warn!(%error, "a camera rail cannot move its object");
            state.refused = true;
        }
        Err(_) => {}
    }
    if let Some(advanced) = advanced
        && let Some(mut rail) = world.get_mut::<CameraRailComponent>(instance)
    {
        rail.distance = advanced;
    }
}

#[world_component]
impl CameraRailComponent {}
