//! The rigs as a game links them: the classes registered by the plugin,
//! driven by a playing session, with no sequence.

use camera_rigs_component::{
    CameraCraneComponent, CameraLookAtComponent, CameraRailComponent, CameraShakeComponent,
};
use camera_rigs_plugin as _;
use engine_backend::scene::view_modifier::{ModifiedView, modify_view};
use glam::{DVec3, Vec3};
use pulsar_events::EventHub;
use pulsar_scene_model::{
    SceneWorldExt as _, SpawnObject, Transform, TransformValue, attachments,
    attachments::NewInstance,
};
use pulsar_scenedb::{Component, Entity, World};
use pulsar_world_registry::{ComponentRuntimeState, end_session, tick_live_components};
use splines_component::{CurveAlgorithm, SPLINE_CLASS_NAME, SplineComponent, SplinePoint};
use splines_plugin as _;

struct Game {
    store: pulsar_scenedb::SceneDb,
    events: EventHub,
    session: ComponentRuntimeState,
}

impl Game {
    fn new() -> Self {
        Self {
            store: engine_backend::scene::new_scene(),
            events: EventHub::default(),
            session: ComponentRuntimeState::default(),
        }
    }

    fn world(&mut self) -> &mut World {
        &mut self.store.world
    }

    fn object(&mut self, name: &str, position: [f64; 3]) -> Entity {
        let entity = self
            .world()
            .spawn_object(SpawnObject::new(name).with_id(name))
            .unwrap();
        self.world().insert(
            entity,
            Transform::new(TransformValue {
                position,
                rotation: [0.0; 3],
                scale: [1.0; 3],
            }),
        );
        entity
    }

    fn give<T: Component>(&mut self, owner: Entity, class: &str, value: T) -> Entity {
        let instance =
            attachments::spawn_instance(self.world(), owner, NewInstance::new(class)).unwrap();
        self.world().insert(instance, value);
        instance
    }

    fn tick(&mut self, dt: f32) {
        tick_live_components(
            &mut self.store.world,
            &self.events,
            dt,
            1,
            &mut self.session,
        );
    }

    fn transform(&self, entity: Entity) -> TransformValue {
        self.store.world.get::<Transform>(entity).unwrap().load()
    }

    fn view(&self, camera: Entity) -> ModifiedView {
        let start = ModifiedView {
            position: DVec3::from_array(self.transform(camera).position),
            forward: Vec3::NEG_Z,
            up: Vec3::Y,
            fov_y: 1.0,
            camera: Some(camera),
        };
        let mut view = start;
        modify_view(&self.store.world, &mut view);
        view
    }
}

fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    DVec3::from(a).distance(DVec3::from(b)) < 1e-3
}

#[test]
fn a_shake_moves_the_view_and_never_the_camera() {
    let mut game = Game::new();
    let camera = game.object("camera", [1.0, 2.0, 3.0]);
    let other = game.object("other", [500.0, 0.0, 0.0]);
    let shake = game.give(
        camera,
        "CameraShakeComponent",
        CameraShakeComponent {
            duration: 1.0,
            attack: 0.0,
            release: 0.0,
            position_amplitude: [0.5; 3],
            ..Default::default()
        },
    );
    let before = game.transform(camera);
    assert_eq!(
        game.view(camera).position,
        DVec3::new(1.0, 2.0, 3.0),
        "not playing yet"
    );

    for _ in 0..8 {
        game.tick(0.05);
    }
    let shaken = game.view(camera);
    assert_ne!(shaken.position, DVec3::new(1.0, 2.0, 3.0));
    assert!((shaken.forward.length() - 1.0).abs() < 1e-5);
    assert!(shaken.forward.dot(shaken.up).abs() < 1e-5);
    assert_eq!(shaken, game.view(camera), "the same at the same time");
    assert_eq!(game.transform(camera), before);
    assert_eq!(game.view(other).position.x, 500.0, "its own camera only");

    // Past its duration it turns itself off.
    for _ in 0..30 {
        game.tick(0.05);
    }
    let playing = game
        .world()
        .get::<CameraShakeComponent>(shake)
        .unwrap()
        .playing;
    assert!(!playing);
    assert_eq!(game.view(camera).position, DVec3::new(1.0, 2.0, 3.0));

    // Turned on again it starts again.
    game.world()
        .get_mut::<CameraShakeComponent>(shake)
        .unwrap()
        .playing = true;
    game.tick(0.05);
    game.tick(0.05);
    assert_ne!(game.view(camera).position, DVec3::new(1.0, 2.0, 3.0));

    let events = game.events.clone();
    end_session(&mut game.store.world, &events, &mut game.session);
    assert_eq!(game.view(camera).position, DVec3::new(1.0, 2.0, 3.0));
}

#[test]
fn a_shake_in_the_world_fades_with_distance() {
    let mut game = Game::new();
    let blast = game.object("blast", [0.0; 3]);
    let close = game.object("close", [1.0, 0.0, 0.0]);
    let far = game.object("far", [100.0, 0.0, 0.0]);
    game.give(
        blast,
        "CameraShakeComponent",
        CameraShakeComponent {
            attack: 0.0,
            position_amplitude: [1.0; 3],
            outer_radius: 20.0,
            inner_radius: 2.0,
            ..Default::default()
        },
    );
    game.tick(0.05);
    game.tick(0.05);
    assert_ne!(game.view(close).position, DVec3::new(1.0, 0.0, 0.0));
    assert_eq!(game.view(far).position, DVec3::new(100.0, 0.0, 0.0));
}

#[test]
fn a_rail_holds_the_camera_and_a_look_at_aims_from_there() {
    let mut game = Game::new();
    let track = game.object("track", [10.0, 0.0, 0.0]);
    game.give(
        track,
        SPLINE_CLASS_NAME,
        SplineComponent {
            points: vec![
                SplinePoint::new([0.0; 3]),
                SplinePoint::new([0.0, 0.0, -20.0]),
            ],
            algorithm: CurveAlgorithm::Linear,
            ..Default::default()
        },
    );
    game.object("subject", [15.0, 0.0, -5.0]);
    let camera = game.object("camera", [0.0; 3]);
    let rail = game.give(
        camera,
        "CameraRailComponent",
        CameraRailComponent {
            spline: "track".into(),
            distance: 5.0,
            ..Default::default()
        },
    );

    game.tick(0.1);
    let at = game.transform(camera);
    assert!(near(at.position, [10.0, 0.0, -5.0]), "{:?}", at.position);
    assert!(
        at.rotation[1].abs() < 1e-3,
        "along the rail: {:?}",
        at.rotation
    );

    game.give(
        camera,
        "CameraLookAtComponent",
        CameraLookAtComponent {
            target: "subject".into(),
            ..Default::default()
        },
    );
    game.tick(0.1);
    // The subject is due +X: a quarter turn to the right.
    assert!(
        (game.transform(camera).rotation[1] + 90.0).abs() < 1e-2,
        "{:?}",
        game.transform(camera).rotation
    );

    // The speed moves it along.
    game.world()
        .get_mut::<CameraRailComponent>(rail)
        .unwrap()
        .speed = 10.0;
    game.tick(0.5);
    assert!(near(game.transform(camera).position, [10.0, 0.0, -10.0]));
    assert_eq!(
        game.world()
            .get::<CameraRailComponent>(rail)
            .unwrap()
            .distance,
        10.0
    );
}

#[test]
fn a_look_at_keeps_its_limits_and_takes_its_time() {
    let mut game = Game::new();
    game.object("subject", [10.0, 0.0, 0.0]);
    let camera = game.object("camera", [0.0; 3]);
    let look = game.give(
        camera,
        "CameraLookAtComponent",
        CameraLookAtComponent {
            target: "subject".into(),
            damping: 1.0,
            ..Default::default()
        },
    );
    game.tick(1.0);
    let yaw = game.transform(camera).rotation[1];
    let expected = -90.0 * (1.0 - (-1.0f32).exp());
    assert!((yaw - expected).abs() < 0.1, "{yaw} vs {expected}");

    {
        let mut look = game.world().get_mut::<CameraLookAtComponent>(look).unwrap();
        look.damping = 0.0;
        look.yaw_min = -30.0;
        look.yaw_max = 30.0;
    }
    game.tick(0.1);
    assert!((game.transform(camera).rotation[1] + 30.0).abs() < 1e-3);
}

#[test]
fn a_crane_holds_its_child_at_the_end_of_the_arm() {
    let mut game = Game::new();
    let base = game.object("base", [0.0, 1.0, 0.0]);
    let head = game.object("head", [0.0; 3]);
    game.world().reparent(head, Some(base)).unwrap();
    game.give(
        base,
        "CameraCraneComponent",
        CameraCraneComponent {
            arm_length: 4.0,
            elevation: 30.0,
            ..Default::default()
        },
    );
    game.tick(0.1);
    let held = game.transform(head);
    // Local to the base: two up, the rest back along the arm.
    assert!(
        near(held.position, [0.0, 2.0, -(12.0f64.sqrt())]),
        "{:?}",
        held.position
    );
    assert!(held.rotation[0].abs() < 1e-3, "level: {:?}", held.rotation);
}
