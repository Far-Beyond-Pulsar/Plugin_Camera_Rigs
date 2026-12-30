# Plugin_CameraRigs

`pulsar.camera_rigs` ("Camera Rigs") is a plugin of
[Pulsar-Native](https://github.com/Far-Beyond-Pulsar/Pulsar-Native). Pulsar-Native vendors this repository as a git
submodule at `plugins/vendor/camera_rigs`.

Gameplay uses the rigs with no sequence: add a component to an object and edit it in Details. Every setting is a
reflected property, so a script or a sequence writes and keys it like any other. The rigs run while the game plays.

| Component | Where it goes | What it does |
|---|---|---|
| `CameraShakeComponent` | the camera, or the source of a shake | Seeded noise or sines on position, rotation and field of view, with attack, release and duration. With an outer radius of 0 it shakes its own camera; with a radius, any view that near. It changes the drawn view only, never a `Transform`. `drive_time` and `time` let a sequence choose the moment; the result depends on the settings and that time alone. |
| `CameraLookAtComponent` | the camera | Faces the `target` object (by id or name) plus an offset, within yaw and pitch limits, with damping, in the space of the camera's parent. |
| `CameraRailComponent` | the camera | Holds the camera `distance` metres along the spline of the `spline` object, moving at `speed`, and turns it along the rail (`orient`). The object must be movable. |
| `CameraCraneComponent` | the base | Holds `head` (or the first child) at the end of an arm with a swing and an elevation, level or following the arm. |

Each frame the rails step first, then the cranes, then the look-ats.

## Crates

| Crate | Path | What |
|---|---|---|
| `camera_rigs_component` | `component/` | The components, their math and the steps that drive them |
| `camera_rigs_plugin` | `.` | The root: the one place the plugin registers what it contributes |

Requires `pulsar.splines.api` (optional): without the splines plugin a rail stays where it is.
