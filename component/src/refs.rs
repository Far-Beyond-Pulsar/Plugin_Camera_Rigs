//! A rig's reference to another object, by id or name, as text in a property.

use pulsar_scene_model::{Name, SceneWorldExt as _};
use pulsar_scenedb::{Entity, World};

/// Seconds between searches for a name nothing has.
const RETRY: f32 = 0.5;

/// What a reference last led to, so a frame does not search the world.
#[derive(Default)]
pub(crate) struct Found {
    text: String,
    object: Option<Entity>,
    wait: f32,
}

impl Found {
    /// The object `text` names: by id, else by name.
    pub(crate) fn find(&mut self, world: &World, text: &str, dt: f32) -> Option<Entity> {
        let text = text.trim();
        if text != self.text {
            *self = Self {
                text: text.to_owned(),
                ..Self::default()
            };
        }
        if text.is_empty() {
            return None;
        }
        if let Some(object) = self.object {
            if world.stable_id_of(object) == Some(text)
                || world.get::<Name>(object).is_some_and(|name| name.0 == text)
            {
                return Some(object);
            }
            self.object = None;
            self.wait = 0.0;
        }
        if let Some(object) = world.entity_for(text) {
            self.object = Some(object);
            return Some(object);
        }
        self.wait -= dt;
        if self.wait <= 0.0 {
            self.wait = RETRY;
            self.object = world
                .query::<&Name>()
                .find(|(_, name)| name.0 == text)
                .map(|(entity, _)| entity);
        }
        self.object
    }
}
