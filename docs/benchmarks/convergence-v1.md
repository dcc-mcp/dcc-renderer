# Convergence Benchmark v1: Deterministic Sampling and Light Selection

This report documents the reproducible equal-spp, equal-time, and equal-error evaluation of:
- `ndf_random` (baseline NDF microfacet sampling + independent random RNG + uniform light selection)
- `vndf_random` (spherical-cap GGX VNDF + random RNG + uniform light selection)
- `vndf_stratified` (VNDF + per-group finite-budget stratification + uniform light selection)
- `vndf_halton` (VNDF + Cranley-Patterson shifted prime-base Halton + uniform light selection)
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

### `diffuse` (96x72, ref=1024 spp, budget <= 0.0191s, target RMSE <= 0.022421)

| Mode | Equal-Time SPP | RMSE (std) | MAE | Time (s) | Equal-Error SPP | Time (s) |
|---|---:|---:|---:|---:|---:|---:|
| `ndf_random` | 32 | 0.015897 (0.000283) | 0.008255 | 0.0191 | 16 | 0.0105 |
| `vndf_random` | 16 | 0.022255 (0.000458) | 0.011483 | 0.0100 | 16 | 0.0100 |
| `vndf_stratified` | 16 | 0.012523 (0.000349) | 0.005981 | 0.0116 | 8 | 0.0058 |
| `vndf_halton` | 16 | 0.015451 (0.000199) | 0.007720 | 0.0110 | 16 | 0.0110 |

At equal spp (64 spp): `ndf_random` 0.011204, `vndf_halton` 0.006494 (-42.0%), `vndf_stratified` 0.005922 (-47.1%).

### `grazing_conductor` (96x72, ref=1024 spp, budget <= 0.0159s, target RMSE <= 0.331586)

| Mode | Equal-Time SPP | RMSE (std) | MAE | Time (s) | Equal-Error SPP | Time (s) |
|---|---:|---:|---:|---:|---:|---:|
| `ndf_random` | 32 | 0.242014 (0.002295) | 0.098792 | 0.0159 | 16 | 0.0087 |
| `vndf_random` | 16 | 0.314773 (0.001572) | 0.132493 | 0.0101 | 16 | 0.0101 |
| `vndf_stratified` | 16 | 0.170426 (0.004412) | 0.073362 | 0.0142 | 8 | 0.0075 |
| `vndf_halton` | 16 | 0.224622 (0.001544) | 0.097522 | 0.0127 | 16 | 0.0127 |

At equal spp (32 spp): switching NDF to VNDF cuts RMSE from 0.242014 to 0.228879 (-5.4%) and MAE from 0.098792 to 0.095723 (-3.1%). With `vndf_halton` RMSE/MAE drop to 0.144022 (-40.5%) / 0.062034 (-37.2%), and with `vndf_stratified` to 0.113407 (-53.1%) / 0.046295 (-53.1%). At 64 spp: `vndf_halton` 0.077874 (-56.0%) and `vndf_stratified` 0.076807 (-56.6%) vs `ndf_random` 0.177070.

### `multi_light` (96x72, 4 lights, ref=1024 spp, budget <= 0.0304s, target RMSE <= 0.147288)

| Mode | Equal-Time SPP | RMSE (std) | MAE | Time (s) | Equal-Error SPP | Time (s) |
|---|---:|---:|---:|---:|---:|---:|
| `ndf_random` (uniform) | 32 | 0.104584 (0.000257) | 0.052232 | 0.0304 | 16 | 0.0145 |
| `vndf_random` (uniform) | 16 | 0.147121 (0.000869) | 0.073347 | 0.0174 | 16 | 0.0174 |
| `vndf_stratified` (uniform) | 16 | 0.033067 (0.000324) | 0.014108 | 0.0196 | 4 | 0.0050 |
| `vndf_halton` (uniform) | 16 | 0.075655 (0.000256) | 0.036171 | 0.0161 | 8 | 0.0087 |
| `vndf_random_power` | 32 | 0.019280 (0.000608) | 0.009881 | 0.0292 | 4 | 0.0042 |
| `vndf_stratified_power` | 16 | 0.015638 (0.000198) | 0.007904 | 0.0171 | 4 | 0.0050 |
| `vndf_halton_power` | 16 | 0.022781 (0.000489) | 0.012152 | 0.0161 | 4 | 0.0047 |

Compared against the `ndf_random` (uniform, 32 spp) baseline, the `*_power` configurations deliver a **4.6x to 6.7x RMSE reduction** at equal wall time on the skewed 4-light scene and reach the baseline 16-spp error target in **4 spp**. Paired same-sampler equal-spp gains (`uniform` → `power`): `vndf_random` **5.4x** (32 spp: 0.104534 → 0.019280), `vndf_halton` **3.3x** (16 spp: 0.075655 → 0.022781), `vndf_stratified` **2.1x** (16 spp: 0.033067 → 0.015638).

### `indirect` (96x72, max_bounces=5, ref=1024 spp, budget <= 0.0884s, target RMSE <= 0.119600)

| Mode | Equal-Time SPP | RMSE (std) | MAE | Time (s) | Equal-Error SPP | Time (s) |
|---|---:|---:|---:|---:|---:|---:|
| `ndf_random` | 32 | 0.089917 (0.006402) | 0.024736 | 0.0884 | 16 | 0.0446 |
| `vndf_random` | 16 | 0.118083 (0.006291) | 0.031330 | 0.0524 | 16 | 0.0524 |
| `vndf_stratified` | 16 | 0.067067 (0.002611) | 0.024215 | 0.0507 | 8 | 0.0260 |
| `vndf_halton` | 16 | 0.072001 (0.003026) | 0.028996 | 0.0492 | 16 | 0.0492 |

At equal spp (64 spp): `ndf_random` 0.063959, `vndf_halton` 0.033135 (-48.2%), `vndf_stratified` 0.032591 (-49.0%).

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
- **When `halton` helps**: `halton` sharply outperforms `random` at equal spp across all four scenes (-42% to -56% RMSE at 64 spp) and preserves deterministic sample prefixes as sample counts grow without re-stratifying. It carries modest per-ray CPU overhead from radical-inverse evaluation.
- **When `power` light selection helps**: On skewed multi-light scenes it dominates both equal-time (4.6x-6.7x lower RMSE vs `ndf_random` uniform; 2.1x-5.4x same-sampler equal-spp gain) and equal-error (4 spp vs 16 spp) budgets with negligible memory overhead.
- **Limitations**: No adaptive sampling, no Owen-scrambled Sobol, no GPU execution, no denoising, no AOV interchange.
