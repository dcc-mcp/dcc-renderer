# AGENTS.md

- Keep one host-neutral typed rendering kernel; CLI and adapters own file I/O. Do not duplicate algorithms or put product policy into the core.
- Validate external scene input once at the boundary; avoid speculative abstraction and over-defensive logic.
- Require analytic and numerical PDF/MIS, energy, visibility and deterministic seeded tests for integrator changes. Use independent references, equal budget and actual benchmarks before performance claims.
- Keep raw passes distinct from previews. Do not claim unsupported GPU, native integrations, denoise or production readiness.
- Use only synthetic fixtures; do not commit private assets, machine names, paths, credentials, logs or generated artifacts. Cite research and preserve dependency licenses.
- Use Rust toolchain pin, lockfile, vx version configuration and justfile. Run `vx just ci`; Linux and Windows are ordinary CI; macOS is opt-in.
- Release only from reviewed exact revision with artifact smoke/readback, checksums and normal gates.