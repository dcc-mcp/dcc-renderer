# Scene and output contract v3

Input is strict typed JSON and unsupported versions or invalid values are refused. Optional v3 fields `extra_lights` (default `[]`) and `light_selection` (`uniform` default or `power`) keep existing single-light v3 jobs unchanged; coincident or overlapping area lights are unsupported. `sampling` supports `random`, `stratified`, and `halton` (Cranley-Patterson shifted prime-base Halton). Camera uses position/target/up and vertical FOV in degrees. World geometry and depth share scene units. Color/radiance are linear RGB, no spectral or color-management claim. IDs are nonzero exact float32 integer-range values unique across all objects and emitters. No arbitrary mesh importer. Optional `transparent_background` defaults to false; it suppresses only direct camera misses, not secondary environment illumination. Optional `passes` selects a non-empty, duplicate-free subset of the 15 native pass IDs listed below; omitting `passes` writes the default 10 legacy passes (`beauty`, `beauty_rgba`, `alpha`, `coverage`, `rectangle_radiance`, `environment_radiance`, `albedo`, `normal_world`, `depth_camera_z`, `object_id`) for v3 backward compatibility. Unsupported or planned pass names (such as `cryptomatte`, `motion_vectors`, `deep`, `transmission`, `subsurface`, `volume`, `shadow_catcher`, and `light_groups`) and unknown names are rejected during validation before any output directory is created.

The core accepts a typed `Job` or its deserialized representation. An immutable borrowed `PreparedJob` validates once. It renders row-major pixels and actual work counters. Fixed job seed/budget is deterministic across allowed threads within one build; cross-platform bit identity is not promised.

| Pass | Channels | Semantics |
|---|---|---|
| beauty.exr | RGB float32 | Integrated associated linear radiance, not display mapped; legacy opaque film unchanged |
| beauty_rgba.exr | RGBA float32 | Associated RGB and film alpha (no extra multiplication) |
| alpha.exr | RGB float32 | Film alpha replicated: sampled coverage when transparent; 1 when opaque |
| coverage.exr | RGB float32 | Fraction of actual jittered primary rays hitting opaque surfaces or either side of emitter |
| rectangle_radiance.exr | RGB float32 | Total actual weighted rectangle-light radiance, NEE and MIS emitter hits at all included bounces |
| environment_radiance.exr | RGB float32 | Total actual weighted secondary environment escapes; excludes camera background |
| direct_diffuse.exr | RGB float32 | Opt-in weighted additive direct diffuse rectangle-light radiance (depth-0 NEE and depth-1 MIS emitter hits); no albedo division |
| indirect_diffuse.exr | RGB float32 | Opt-in weighted additive indirect diffuse rectangle-light radiance classified by first bounce (depth>=1 NEE and depth>=2 MIS emitter hits); no albedo division |
| direct_specular.exr | RGB float32 | Opt-in weighted additive direct specular rectangle-light radiance (depth-0 NEE and depth-1 MIS emitter hits); no albedo division |
| indirect_specular.exr | RGB float32 | Opt-in weighted additive indirect specular rectangle-light radiance classified by first bounce (depth>=1 NEE and depth>=2 MIS emitter hits); no albedo division |
| emission.exr | RGB float32 | Opt-in weighted additive primary-ray emission from oriented front faces of rectangle emitters (depth 0) |
| albedo.exr | RGB float32 | Center-ray base color; emitter/miss zero |
| normal_world.exr | RGB float32 | Signed world normal oriented toward incoming ray; miss zero |
| depth_camera_z.exr | RGB float32 | Forward-axis depth replicated R/G/B; miss zero |
| object_id.exr | RGB float32 | Exact integer ID replicated R/G/B; zero miss |

Auxiliary passes are unfiltered center-ray values, not coverage-aware or Cryptomatte. Raw beauty.rgb32le is little-endian float32 RGB, row-major top-down. Optional PNG beauty uses simple channel compression and sRGB, normal remaps signed values, ID packs integer bytes. All five lobe AOVs are weighted, directly additive scene-linear associated RGB float32 buffers requiring no albedo multiplication and no division by dark albedo; `direct_diffuse + indirect_diffuse + direct_specular + indirect_specular + emission` reconstructs `rectangle_radiance`. Transparent-film beauty reconstructs (within floating-point summation order) both as `rectangle_radiance + environment_radiance` and as `direct_diffuse + indirect_diffuse + direct_specular + indirect_specular + emission + environment_radiance`; opaque film additionally includes `background * (1 - coverage)`. Composite associated transparent film using `beauty_rgb + destination * (1 - alpha)`, not `beauty_rgb * alpha`. Film alpha represents opaque camera-ray coverage, not object opacity, holdouts, transmission or deep samples. No motion vectors, layered EXR, or placeholder passes.

receipt.json records actual sampling, seed, limits, counters, timing and pass semantics. Output directory must be new and parent must exist; an unsuccessful write may leave partial files. Require a completed receipt and successful exit.