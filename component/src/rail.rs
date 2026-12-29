//! A camera on a spline.

use crate::math::{angles, rotation, yaw_pitch_to};
use crate::refs::Found;
use engine_class_derive::{engine_class, world_component};
use glam::{DVec3, Mat3};
use pulsar_reflection::Reflectable;
use pulsar_scene_model::{
    SceneWorldExt as _, Transform,
    hierarchy_transform::{parent_matrix, world_matrix_of},
};
use pulsar_scenedb::{Entity, World};
use serde::{Deserialize, Deserializer, Serialize};
use splines_api::{ArcTable, Curve, SplineCurve};

/// How a camera on a rail is turned.
#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq, Eq, Reflectable)]
pub enum RailOrient {
    /// Left as it is.
    Keep,
    /// Along the rail.
    #[default]
    Forward,
    /// Along the rail, level with the spline's object.
    Level,
}

/// Accepts the variant name and the variant index (the reflection JSON form).
impl<'de> Deserialize<'de> for RailOrient {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Repr {
            Name(String),
            Index(u64),
        }
        match Repr::deserialize(deserializer)? {
            Repr::Name(name) if name == "Keep" => Ok(Self::Keep),
            Repr::Name(name) if name == "Forward" => Ok(Self::Forward),
            Repr::Name(name) if name == "Level" => Ok(Self::Level),
            Repr::Index(0) => Ok(Self::Keep),
            Repr::Index(1) => Ok(Self::Forward),
            Repr::Index(2) => Ok(Self::Level),
            _ => Err(serde::de::Error::custom("unknown rail orientation")),
        }
    }
}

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

/// What a rail found and measured, beside its component.
#[derive(Default)]
pub(crate) struct RailState {
    found: Found,
    table: Option<ArcTable>,
}

pub(crate) fn step(
    world: &mut World,
    splines: &SplineCurve,
    instance: Entity,
    owner: Entity,
    dt: f32,
) {
    let mut state = world.remove::<RailState>(instance).unwrap_or_default();
    let advanced = ride(world, splines, instance, owner, dt, &mut state);
    world.insert(instance, state);
    if let Some(distance) = advanced
        && let Some(mut rail) = world.get_mut::<CameraRailComponent>(instance)
    {
        rail.distance = distance;
    }
}

/// Places `owner`; returns the distance when the speed moved it.
fn ride(
    world: &World,
    splines: &SplineCurve,
    instance: Entity,
    owner: Entity,
    dt: f32,
    state: &mut RailState,
) -> Option<f32> {
    let rail = world.get::<CameraRailComponent>(instance)?;
    let object = state.found.find(world, &rail.spline, dt)?;
    let spline = splines.on(world, object)?;
    let curve = Curve {
        points: splines.points.get(world, spline)?,
        algorithm: *splines.algorithm.get(world, spline)?,
        closed: *splines.closed.get(world, spline)?,
        tension: *splines.tension.get(world, spline)?,
    };
    let resolution = *splines.resolution.get(world, spline)?;
    let matrix = world_matrix_of(world, object)?;
    let linear = Mat3::from_mat4(matrix.as_mat4());
    if !state
        .table
        .as_ref()
        .is_some_and(|table| table.is_of(&curve, resolution, linear))
    {
        state.table = Some(ArcTable::new(&curve, resolution, linear));
    }
    let table = state.table.as_ref()?;
    let advanced = (rail.speed != 0.0).then(|| table.wrap(rail.distance + rail.speed * dt));
    let (at, tangent) = table.at(advanced.unwrap_or(rail.distance))?;
    let position = matrix.w_axis.truncate() + at.as_dvec3();

    let parent = parent_matrix(world, world.parent_of(owner));
    let transform = world.get::<Transform>(owner)?.load();
    let mut moved = transform;
    moved.position = parent.inverse().transform_point3(position).to_array();
    if rail.orient != RailOrient::Keep {
        let (_, level, _) = matrix.to_scale_rotation_translation();
        if let Some((yaw, pitch)) = yaw_pitch_to(level.inverse() * tangent.as_dvec3()) {
            let pitch = if rail.orient == RailOrient::Level {
                0.0
            } else {
                pitch
            };
            let (_, parent_rotation, _) = parent.to_scale_rotation_translation();
            moved.rotation = angles(parent_rotation.inverse() * level * rotation(pitch, yaw, 0.0));
        }
    }
    // Within a tenth of a micrometre it has not moved.
    if moved.rotation != transform.rotation
        || DVec3::from(moved.position).distance(DVec3::from(transform.position)) > 1e-7
    {
        let _ = world.shared_view().write::<Transform>(owner, moved);
    }
    advanced
}

#[world_component]
impl CameraRailComponent {}
