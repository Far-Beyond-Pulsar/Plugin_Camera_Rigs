//! The per-frame steps of the rigs that move objects, in the order one feeds
//! the next: rail, then crane, then look-at, so a crane on a rail holds its
//! head from where the rail put it, and a look-at aims from where both left
//! the camera. They run while a session plays.

use crate::{CameraCraneComponent, CameraLookAtComponent, CameraRailComponent};
use pulsar_scene_model::attachments;
use pulsar_scenedb::{Component, Entity, World};
use pulsar_world_registry::systems::{COMPONENTS, System, SystemContext};
use splines_api::SplineCurve;

/// The enabled instances of a rig and the objects they are on.
fn live<T: Component>(world: &World, enabled: fn(&T) -> bool) -> Vec<(Entity, Entity)> {
    world
        .query::<&T>()
        .filter(|(_, rig)| enabled(rig))
        .filter_map(
            |(instance, _)| match attachments::owner_of(world, instance) {
                Some(owner) => {
                    attachments::is_enabled(world, instance).then_some((instance, owner))
                }
                None => Some((instance, instance)),
            },
        )
        .collect()
}

fn rails(cx: &mut SystemContext<'_>) {
    let rigs = live::<CameraRailComponent>(cx.world, |rail| rail.enabled);
    if rigs.is_empty() {
        return;
    }
    // Without the splines plugin there is nothing to ride.
    let Some(splines) = SplineCurve::resolve() else {
        return;
    };
    for (instance, owner) in rigs {
        crate::rail::step(cx.world, &splines, instance, owner, cx.delta_seconds);
    }
}

fn cranes(cx: &mut SystemContext<'_>) {
    for (instance, owner) in live::<CameraCraneComponent>(cx.world, |crane| crane.enabled) {
        crate::crane::step(cx.world, instance, owner, cx.delta_seconds);
    }
}

fn look_ats(cx: &mut SystemContext<'_>) {
    for (instance, owner) in live::<CameraLookAtComponent>(cx.world, |look| look.enabled) {
        crate::look_at::step(cx.world, instance, owner, cx.delta_seconds);
    }
}

// After what rides splines, so a rail on something a follower carries is
// placed where that is now. The label is absent without the splines plugin.
pub const RAIL: System =
    System::new("pulsar.camera_rigs.rail", rails).after(&[COMPONENTS, "pulsar.splines.follow"]);
pub const CRANE: System =
    System::new("pulsar.camera_rigs.crane", cranes).after(&[COMPONENTS, "pulsar.camera_rigs.rail"]);
pub const LOOK_AT: System = System::new("pulsar.camera_rigs.look_at", look_ats)
    .after(&[COMPONENTS, "pulsar.camera_rigs.crane"]);
