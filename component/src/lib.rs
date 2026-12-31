//! Camera rigs (`pulsar.camera_rigs`): the component crate.
//!
//! - [`CameraShakeComponent`]: a seeded shake of the view. It never writes a
//!   `Transform`: [`apply_shakes`] changes the view a frame is drawn from,
//!   after the camera was chosen.
//! - [`CameraArmComponent`]: keeps a third-person arm out of walls, in the view
//!   only ([`apply_arm`]).
//! - [`CameraLookAtComponent`], [`CameraRailComponent`],
//!   [`CameraCraneComponent`]: they move objects, so they write `Transform`s,
//!   in play only ([`systems`]).
//!
//! Every setting is a reflected property: it is edited in Details, and a
//! sequence or a script keys and writes it like any other. The crate registers
//! nothing; the plugin's root does.

pub mod math;

mod arm;
mod crane;
mod look_at;
mod rail;
mod shake;
pub mod systems;

#[cfg(test)]
mod tests;

pub use arm::{CameraArmComponent, apply_arm};
pub use crane::CameraCraneComponent;
pub use look_at::CameraLookAtComponent;
pub use rail::{CameraRailComponent, RailOrient};
pub use shake::{CameraShakeComponent, ShakeClock, ShakeWave, apply_shakes};
