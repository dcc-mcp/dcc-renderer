# Scene and output contract v3

Input is strict typed JSON and unsupported versions or invalid values are refused. Optional v3 fields `extra_lights` (default `[]`) and `light_selection` (`uniform` default or `power`) keep existing single-light v3 jobs unchanged; coincident or overlapping area lights are unsupported. `sampling` supports `random`, `stratified`, and `halton` (Cranley-Patterson shifted prime-base Halton). Camera uses position/target/up and vertical FOV in degrees. World geometry and depth share scene units. Color/radiance are linear RGB, no spectral or color-management claim. IDs are nonzero exact float32 integer-range values unique across all objects and emitters. No arbitrary mesh importer. Optional `transparent_background` defaults to false; it suppresses only direct camera misses, not secondary environment illumination. Optional `passes` selects a non-empty, duplicate-free subset of the native pass IDs listed below; omitting `passes` writes all 10 supported passes. Unsupported or planned pass names (such as `direct_diffuse`, `indirect_diffuse`, `direct_specular`, `indirect_specular`, `emission`, `cryptomatte`, `motion_vectors`, `deep`, `transmission`, `subsurface`, `volume`, `shadow_catcher`, and `light_groups`) and unknown names are rejected during validation before any output directory is created.

The core accepts a typed `Job` or its deserialized representation. An immutable borrowed `PreparedJob` validates once. It renders row-major pixels and actual work counters. Fixed job seed/budget is deterministic across allowed threads within one build; cross-platform bit identity is not promised.

| Pass | Channels | Semantics |
|---|---|---|
| beauty.exr | RGB float32 | Integrated associated linear radiance, not display mapped; legacy opaque film unchanged |
| beauty_rgba.exr | RGBA float32 | Associated RGB and film alpha (no extra multiplication) |
| alpha.exr | RGB float32 | Film alpha replicated: sampled coverage when transparent; 1 when opaque |
| coverage.exr | RGB float32 | Fraction of actual jittered primary rays hitting opaque surfaces or either side of emitter |
| rectangle_radiance.exr | RGB float32 | Total actual weighted rectangle-light radiance, NEE and MIS emitter hits at all included bounces |
| environment_radiance.exr | RGB float32 | Total actual weighted secondary environment escapes; excludes camera background |
| albedo.exr | RGB float32 | Center-ray base color; emitter/miss zero |
| normal_world.exr | RGB float32 | Signed world normal oriented toward incoming ray; miss zero |
| depth_camera_z.exr | RGB float32 | Forward-axis depth replicated R/G/B; miss zero |
| object_id.exr | RGB float32 | Exact integer ID replicated R/G/B; zero miss |

Auxiliary passes are unfiltered center-ray values, not coverage-aware or Cryptomatte. Raw beauty.rgb32le is little-endian float32 RGB, row-major top-down. Optional PNG beauty uses simple channel compression and sRGB, normal remaps signed values, ID packs integer bytes. Transparent-film beauty reconstructs (within floating-point summation order) as rectangle_radiance + environment_radiance; opaque film additionally includes background * (1 - coverage). Composite associated transparent film using beauty_rgb + destination * (1 - alpha), not beauty_rgb * alpha. Both physical AOVs partition by light source, not BSDF lobes: neither is a standalone diffuse/specular/direct/indirect pass. Film alpha represents opaque camera-ray coverage, not object opacity, holdouts, transmission or deep samples. No motion vectors, layered EXR, or placeholder passes.

receipt.json records actual sampling, seed, limits, counters, timing and pass semantics. Output directory must be new and parent must exist; an unsuccessful write may leave partial files. Require a completed receipt and successful exit.