//! Camera rigs (`pulsar.camera_rigs`): the plugin's root crate, the one place
//! the plugin registers everything it contributes. The code is in
//! `camera_rigs_component`.

// The plugin's descriptor (`pulsar-plugin.toml`): linking this crate installs
// the plugin; a project enables it or not (`pulsar_plugins`).
pulsar_plugins::installed!("pulsar-plugin.toml", build);

pub use camera_rigs_component;

pub mod runtime;

/// Everything the plugin registers, through the builder the kernel hands the
/// plugin's root.
pub fn build(p: &mut pulsar_plugins::PluginBuilder) {
    runtime::build(p);
}

// The plugin as a library of its own, loaded by the editor from `plugins/editor`
// (`cargo build -p <this package> --release --features dll`).
#[cfg(feature = "dll")]
plugin_editor_api::export_library_plugin!();
