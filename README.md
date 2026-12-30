# DCC Renderer

Agent-first experimental Rust CPU PBR reference renderer for headless jobs, linear compositing passes and measurable algorithm development.

```sh
cargo build --workspace --release --locked
mkdir out
cargo run --release --locked -p dcc-renderer-cli -- examples/smoke.json out/smoke
```

Core API: `Job::prepare()?.render()` independently of image codecs. CLI always writes EXR and raw RGB; PNG previews can be omitted with `--no-default-features`. See [scene and pass contract](docs/contracts/scene-and-passes.md).

Current reference supports bounded diffuse and isotropic GGX transport, direct rectangle-light sampling and power-heuristic MIS, finite-budget stratification, NDF/VNDF, analytic spheres/quads/triangles and median-split BVH. This is a correctness baseline, not a production renderer. GPU, texture sampling, external scene import, animation, adaptive sampling, transmission, multiple lights, volumetrics, denoising, native host plugins, and web execution are not implemented. No superiority claim.

Research basis (mathematical formulas implemented independently): Eric Heitz, [Sampling the GGX Distribution of Visible Normals](https://jcgt.org/published/0007/04/01/) (2018); Jonathan Dupuy and Anis Benyoub, [Sampling Visible GGX Normals with Spherical Caps](https://doi.org/10.1111/cgf.14867) (2023).

Run `vx just ci` for format, lint, locked tests and release build. MIT licensed.
Release automation is not activated in this initial candidate. Release Please manifest uses the simple strategy and targeted TOML fields for workspace/package lock versions; upstream Rust updater expects a root package manifest. Before the first release, validate the generated release PR with the locked CI and verify artifacts from the actual release tag. No binary assets or packages are published by Checks.
