//! What the camera rigs plugin registers for a game (and the editor).

use camera_rigs_component::{
    CameraArmComponent, CameraCraneComponent, CameraLookAtComponent, CameraRailComponent,
    CameraShakeComponent, apply_arm, apply_shakes, systems,
};
use engine_backend::scene::{
    ClassSpec, ComponentsBuilder, view_modifier::ViewModifierRegistration,
};
use pulsar_world_registry::pulsar_component_lifecycle::ActorTable;

/// Everything the camera rigs plugin registers.
pub(crate) fn build(p: &mut pulsar_plugins::PluginBuilder) {
    // ── Component classes ───────────────────────────────────────────────────

    let mut components = p.components();
    components.class::<CameraArmComponent>(ClassSpec::default());
    components.class::<CameraShakeComponent>(ClassSpec {
        actor: Some(ActorTable::of_world::<CameraShakeComponent>()),
        ..ClassSpec::default()
    });
    components.class::<CameraRailComponent>(ClassSpec {
        systems: &[systems::RAIL],
        ..ClassSpec::default()
    });
    components.class::<CameraCraneComponent>(ClassSpec {
        systems: &[systems::CRANE],
        ..ClassSpec::default()
    });
    components.class::<CameraLookAtComponent>(ClassSpec {
        systems: &[systems::LOOK_AT],
        ..ClassSpec::default()
    });

    // Copied with what they name, they name the copy.
    p.add(pulsar_world_registry::ObjectReferenceRegistration {
        origin: p.origin(),
        class_name: "CameraRailComponent",
        visit: |value, visit| {
            if let Some(it) = value.downcast_mut::<CameraRailComponent>() {
                visit(&mut it.spline);
            }
        },
    });
    p.add(pulsar_world_registry::ObjectReferenceRegistration {
        origin: p.origin(),
        class_name: "CameraCraneComponent",
        visit: |value, visit| {
            if let Some(it) = value.downcast_mut::<CameraCraneComponent>() {
                visit(&mut it.head);
            }
        },
    });
    p.add(pulsar_world_registry::ObjectReferenceRegistration {
        origin: p.origin(),
        class_name: "CameraLookAtComponent",
        visit: |value, visit| {
            if let Some(it) = value.downcast_mut::<CameraLookAtComponent>() {
                visit(&mut it.target);
            }
        },
    });

    // ── The view ────────────────────────────────────────────────────────────

    // Both change what is drawn, never a Transform. The arm comes in first (by
    // name), so a shake moves the camera from where the arm left it.
    p.add(ViewModifierRegistration {
        origin: p.origin(),
        name: "pulsar.camera_rigs.arm",
        apply: apply_arm,
    });
    p.add(ViewModifierRegistration {
        origin: p.origin(),
        name: "pulsar.camera_rigs.shake",
        apply: apply_shakes,
    });
}

#[cfg(test)]
mod tests {
    use engine_backend::scene::view_modifier::ViewModifierRegistration;

    #[test]
    fn registers_its_view_modifier() {
        assert!(
            pulsar_plugins::registered::<ViewModifierRegistration>()
                .any(|registration| registration.name == "pulsar.camera_rigs.shake")
        );
    }

    /// Every registration of the plugin names this root, so it resolves to
    /// the plugin's id.
    #[test]
    fn every_registration_resolves_to_the_plugin() {
        let ours: Vec<_> = pulsar_plugins::contributions()
            .into_iter()
            .filter(|summary| summary.origin == pulsar_plugins::origin!())
            .collect();
        assert!(
            ours.iter()
                .any(|summary| summary.category == "component.class")
        );
        for summary in &ours {
            assert_eq!(
                pulsar_plugins::plugin_of(summary.origin).map(|plugin| plugin.id.as_str()),
                Some("pulsar.camera_rigs"),
                "{summary:?}"
            );
        }
    }
}
