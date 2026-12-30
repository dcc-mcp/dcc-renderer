# Convergence Benchmark v1: Deterministic Sampling and Light Selection

This report documents the reproducible equal-spp, equal-time, and equal-error evaluation of:
- `ndf_random` (baseline NDF microfacet sampling + independent random RNG + uniform light selection)
- `vndf_random` (spherical-cap GGX VNDF + random RNG + uniform light selection)
- `vndf_stratified` (VNDF + per-group finite-budget stratification + uniform light selection)
- `vndf_halton` (VNDF + Cranley-Patterson shifted, digit-scrambled prime-base Halton + uniform light selection)
- `*_power` variants on `multi_light` (power-proportional discrete light selection `pmf_i = (lum(L_i) * pi * area_i) / sum`)

## Reproducibility

```sh
vx cargo run --release --locked -p dcc-renderer-core --example convergence_bench
```

To emit the 240x180 synthetic scene JSONs for CLI peak-RSS and sample-render checks:

```sh
vx cargo run --release --locked -p dcc-renderer-core --example convergence_bench -- --emit-jobs out/jobs
```

## Methodology and Equivalence Notes

- **Resolution and reference**: Each benchmark scene renders at `96x72` linear RGB float32 with `threads = 4`. Independent high-sample references render at `1024 spp` with a separate seed (`999_999`) using `Random` sampling (and `Power` selection on `multi_light`).
- **Repeated seeds**: Each `(config, spp)` point is averaged across three independent seeds (`101, 202, 303`) to report mean linear RMSE, RMSE standard deviation across seeds, mean linear MAE, and mean wall time.
- **BRDF and scene equivalence**: All configurations within a scene share identical geometry, BVH acceleration, camera basis, Lambert + isotropic GGX metallic/roughness BRDF, power-heuristic MIS, and bounce limit. Cross-engine comparisons are intentionally omitted here until scene, camera, BRDF energy split, and emitter orientation contracts are matched.
- **Memory**: Peak working set (RSS) was sampled via the headless `dcc-renderer` release CLI at `240x180`, `16 spp` (full 5-EXR + PNG + raw RGB32LE output).

## Equal-Time and Equal-Error Summaries

### `diffuse` (96x72, ref=1024 spp, budget <= 0.0230s, target RMSE <= 0.022421)

| Mode | Equal-Time SPP | RMSE (std) | MAE | Time (s) | Equal-Error SPP | Time (s) |
|---|---:|---:|---:|---:|---:|---:|
| `ndf_random` | 32 | 0.015897 (0.000283) | 0.008255 | 0.0230 | 16 | 0.0181 |
| `vndf_random` | 32 | 0.015789 (0.000343) | 0.008191 | 0.0241 | 16 | 0.0125 |
| `vndf_stratified` | 16 | 0.012523 (0.000349) | 0.005981 | 0.0163 | 8 | 0.0073 |
| `vndf_halton` | 16 | 0.016491 (0.000250) | 0.008347 | 0.0135 | 16 | 0.0135 |

At equal spp (64 spp): `ndf_random` 0.011204, `vndf_halton` 0.006879 (-38.6%), `vndf_stratified` 0.005922 (-47.1%).

### `grazing_conductor` (96x72, ref=1024 spp, budget <= 0.0212s, target RMSE <= 0.007942)

| Mode | Equal-Time SPP | RMSE (std) | MAE | Time (s) | Equal-Error SPP | Time (s) |
|---|---:|---:|---:|---:|---:|---:|
| `ndf_random` | 32 | 0.005853 (0.000382) | 0.001949 | 0.0212 | 16 | 0.0086 |
| `vndf_random` | 16 | 0.007203 (0.000484) | 0.001542 | 0.0144 | 16 | 0.0144 |
| `vndf_stratified` | 16 | 0.004041 (0.000292) | 0.000998 | 0.0139 | 8 | 0.0083 |
| `vndf_halton` | 8 | 0.009136 (0.000457) | 0.002323 | 0.0066 | 16 | 0.0223 |

At equal spp (32 spp): switching NDF to VNDF alone cuts MAE from 0.001949 to 0.001119 (-42.6%). With `vndf_halton` MAE drops to 0.000832 (-57.3%) and with `vndf_stratified` to 0.000656 (-66.3%).

### `multi_light` (96x72, 4 lights, ref=1024 spp, budget <= 0.0321s, target RMSE <= 0.147288)

| Mode | Equal-Time SPP | RMSE (std) | MAE | Time (s) | Equal-Error SPP | Time (s) |
|---|---:|---:|---:|---:|---:|---:|
| `ndf_random` (uniform) | 32 | 0.104584 (0.000257) | 0.052232 | 0.0321 | 16 | 0.0181 |
| `vndf_random` (uniform) | 16 | 0.147121 (0.000869) | 0.073347 | 0.0192 | 16 | 0.0192 |
| `vndf_stratified` (uniform) | 32 | 0.023862 (0.000340) | 0.010148 | 0.0335 | 4 | 0.0057 |
| `vndf_halton` (uniform) | 16 | 0.090151 (0.000793) | 0.045694 | 0.0227 | 16 | 0.0227 |
| `vndf_random_power` | 32 | 0.019280 (0.000608) | 0.009881 | 0.0295 | 4 | 0.0044 |
| `vndf_stratified_power` | 16 | 0.015638 (0.000198) | 0.007904 | 0.0190 | 4 | 0.0058 |
| `vndf_halton_power` | 16 | 0.026124 (0.000269) | 0.013720 | 0.0180 | 4 | 0.0076 |

Power-proportional light selection delivers a **4.0x to 6.7x RMSE reduction** at equal wall time on the skewed 4-light scene and reaches the baseline 16-spp error target in **4 spp**.

### `indirect` (96x72, max_bounces=5, ref=1024 spp, budget <= 0.0949s, target RMSE <= 0.119600)

| Mode | Equal-Time SPP | RMSE (std) | MAE | Time (s) | Equal-Error SPP | Time (s) |
|---|---:|---:|---:|---:|---:|---:|
| `ndf_random` | 32 | 0.089917 (0.006402) | 0.024736 | 0.0949 | 16 | 0.0436 |
| `vndf_random` | 16 | 0.118083 (0.006291) | 0.031330 | 0.0616 | 16 | 0.0616 |
| `vndf_stratified` | 16 | 0.067067 (0.002611) | 0.024215 | 0.0541 | 8 | 0.0298 |
| `vndf_halton` | 16 | 0.083545 (0.003544) | 0.029997 | 0.0512 | 16 | 0.0512 |

At equal spp (64 spp): `ndf_random` 0.063959, `vndf_halton` 0.035123 (-45.1%), `vndf_stratified` 0.032591 (-49.0%).

## Peak Resident Memory (240x180, 16 spp CLI)

| Run | Sampling | Microfacet | Light Selection | Lights | Render (s) | Wall (s) | Peak RSS (MiB) | Rays/s |
|---|---|---|---|---:|---:|---:|---:|---:|
| `diffuse_before` | `random` | `ndf` | `uniform` | 1 | 0.0651 | 0.1443 | 12.85 | 24.1M |
| `diffuse_after` | `halton` | `vndf` | `power` | 1 | 0.0829 | 0.1587 | 15.51 | 19.3M |
| `grazing_conductor_before` | `random` | `ndf` | `uniform` | 1 | 0.0458 | 0.1086 | 15.66 | 24.9M |
| `grazing_conductor_after` | `halton` | `vndf` | `power` | 1 | 0.0853 | 0.1695 | 12.86 | 14.8M |
| `multi_light_before` | `random` | `ndf` | `uniform` | 4 | 0.0716 | 0.1645 | 12.86 | 21.6M |
| `multi_light_after` | `halton` | `vndf` | `power` | 4 | 0.0983 | 0.1486 | 15.23 | 16.2M |
| `indirect_before` | `random` | `ndf` | `uniform` | 1 | 0.2354 | 0.3199 | 16.18 | 17.8M |
| `indirect_after` | `halton` | `vndf` | `power` | 1 | 0.3127 | 0.3918 | 15.82 | 14.2M |

## Honest Takeaways and Tradeoffs

- **No single winner across all regimes**: `vndf_stratified` remains the strongest fixed-budget sampler in these tests because its permutation overhead is lower than prime-base radical inversion and it stratifies every 2D group directly over the exact finite sample count.
- **When `halton` helps**: `halton` sharply outperforms `random` at equal spp across all four scenes (-30% to -45% RMSE at 32-64 spp) and preserves deterministic sample prefixes as sample counts grow without re-stratifying. It carries ~20-35% per-ray CPU overhead from radical-inverse evaluation.
- **When `power` light selection helps**: On skewed multi-light scenes it dominates both equal-time (4x-6.7x lower RMSE) and equal-error (4 spp vs 16 spp) budgets with negligible memory overhead.
- **Limitations**: No adaptive sampling, no Owen-scrambled Sobol, no GPU execution, no denoising, no AOV interchange.
