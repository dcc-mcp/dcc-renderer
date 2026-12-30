# Scene and output contract v3

Input is strict typed JSON and unsupported versions or invalid values are refused. Camera uses position/target/up and vertical FOV in degrees. World geometry and depth share scene units. Color/radiance are linear RGB, no spectral or color-management claim. IDs are nonzero exact float32 integer-range values. No arbitrary mesh importer.

The core accepts a typed `Job` or its deserialized representation. An immutable borrowed `PreparedJob` validates once. It renders row-major pixels and actual work counters. Fixed job seed/budget is deterministic across allowed threads within one build; cross-platform bit identity is not promised.

| Pass | Channels | Semantics |
|---|---|---|
| beauty.exr | RGB float32 | Integrated linear radiance, not display mapped |
| albedo.exr | RGB float32 | Center-ray base color; emitter/miss zero |
| normal_world.exr | RGB float32 | Signed world normal oriented toward incoming ray; miss zero |
| depth_camera_z.exr | RGB float32 | Forward-axis depth replicated R/G/B; miss zero |
| object_id.exr | RGB float32 | Exact integer ID replicated R/G/B; zero miss |

Auxiliary passes are unfiltered center-ray values, not coverage-aware or Cryptomatte. Raw beauty.rgb32le is little-endian float32 RGB, row-major top-down. Optional PNG beauty uses simple channel compression and sRGB, normal remaps signed values, ID packs integer bytes. No alpha, motion vectors, layered EXR, or placeholder passes.

receipt.json records actual sampling, seed, limits, counters, timing and pass semantics. Output directory must be new and parent must exist; an unsuccessful write may leave partial files. Require a completed receipt and successful exit.