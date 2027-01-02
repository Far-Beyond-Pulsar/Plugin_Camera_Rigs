# Camera Rigs (`pulsar.camera_rigs`)

Give your cameras a third-person arm that stops at walls, shake, look-at, a rail and a crane. No sequence or code is needed.

## Getting started

1. Open your project in the Pulsar editor.
2. Select a camera and use **Add Component** to add a rig, such as `CameraArmComponent`.
3. Change its settings in Details.
4. Play the level. The rigs run while the game plays.

## What you need

- [Pulsar-Native](https://github.com/Far-Beyond-Pulsar/Pulsar-Native). The plugin comes with its source (`plugins/vendor/camera_rigs`), so there is nothing else to download. It is on by default. To turn it off for a project, add `"pulsar.camera_rigs" = false` under `[plugins]` in the project's `Pulsar.toml`.
- Optional: the physics plugin, or a camera arm keeps its length.
- Optional: the splines plugin, or a camera rail stays where it is.

## Components

Every setting is a reflected property, so a script or a sequence writes and keys it like any other.

| Component | Where it goes | What it does |
|---|---|---|
| `CameraArmComponent` | the camera of a third-person rig | Sweeps a ball from the eye back along the camera's `arm_length` and brings the view in before what it meets (`layers`), never the object the camera is on. It changes the drawn view only. Needs the physics plugin. |
| `CameraShakeComponent` | the camera, or the source of a shake | Seeded noise or sines on position, rotation and field of view, with attack, release and duration. With an outer radius of 0 it shakes its own camera; with a radius, any view that near. It changes the drawn view only, never a `Transform`. `drive_time` and `time` let a sequence choose the moment; the result depends on the settings and that time alone. |
| `CameraLookAtComponent` | the camera | Faces the `target` object (by id or name) plus an offset, within yaw and pitch limits, with damping, in the space of the camera's parent. |
| `CameraRailComponent` | the camera | Holds the camera `distance` metres along the spline of the `spline` object, moving at `speed`, and turns it along the rail (`orient`). The object must be movable. |
| `CameraCraneComponent` | the base | Holds `head` (or the first child) at the end of an arm with a swing and an elevation, level or following the arm. |

Each frame the rails step first, then the cranes, then the look-ats.

## For developers

Pulsar-Native vendors this repository as a git submodule at `plugins/vendor/camera_rigs`. It builds only inside a Pulsar-Native checkout.

### Crates

| Crate | Path | What |
|---|---|---|
| `camera_rigs_component` | `component/` | The components, their math and the steps that drive them |
| `camera_rigs_plugin` | `.` | The root: the one place the plugin registers what it contributes |
