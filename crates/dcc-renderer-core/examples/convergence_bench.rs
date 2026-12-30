use dcc_renderer_core::{
    Acceleration, Camera, Job, Light, LightSelection, Material, MicrofacetSampling, Object,
    Sampling, Shape, V,
};
use std::{fs, path::Path, time::Instant};

#[derive(Clone, Copy)]
struct Config {
    name: &'static str,
    sampling: Sampling,
    microfacet: MicrofacetSampling,
    light_selection: LightSelection,
}

fn rmse_mae(
    pixels: &[dcc_renderer_core::Pixel],
    reference: &[dcc_renderer_core::Pixel],
) -> (f64, f64) {
    let mut sq = 0.0f64;
    let mut abs = 0.0f64;
    let mut count = 0usize;
    for (p, r) in pixels.iter().zip(reference.iter()) {
        for c in 0..3 {
            let d = (p.beauty.0[c] - r.beauty.0[c]) as f64;
            sq += d * d;
            abs += d.abs();
            count += 1;
        }
    }
    ((sq / count as f64).sqrt(), abs / count as f64)
}

fn scene_diffuse(width: usize, height: usize, samples: u32, seed: u64) -> Job {
    Job {
        schema_version: 3,
        max_bounces: 3,
        sampling: Sampling::Random,
        microfacet_sampling: MicrofacetSampling::Ndf,
        acceleration: Acceleration::Bvh,
        environment: V::new(0.005, 0.007, 0.01),
        background: V::new(0.005, 0.007, 0.01),
        transparent_background: false,
        passes: None,
        camera: Camera {
            position: V::new(0.0, 2.0, 5.8),
            target: V::new(0.0, 0.7, 0.0),
            up: V::new(0.0, 1.0, 0.0),
            vertical_fov_deg: 40.0,
        },
        width,
        height,
        samples,
        seed,
        threads: 4,
        materials: vec![
            Material {
                base_color: V::new(0.6, 0.6, 0.58),
                metallic: 0.0,
                roughness: 0.9,
            },
            Material {
                base_color: V::new(0.75, 0.22, 0.14),
                metallic: 0.0,
                roughness: 0.85,
            },
            Material {
                base_color: V::new(0.18, 0.45, 0.72),
                metallic: 0.0,
                roughness: 0.85,
            },
        ],
        objects: vec![
            Object {
                id: 1,
                material: 0,
                shape: Shape::Quad {
                    center: V::new(0.0, 0.0, 0.0),
                    u: V::new(5.0, 0.0, 0.0),
                    v: V::new(0.0, 0.0, 5.0),
                },
            },
            Object {
                id: 2,
                material: 1,
                shape: Shape::Sphere {
                    center: V::new(-1.1, 0.75, 0.0),
                    radius: 0.75,
                },
            },
            Object {
                id: 3,
                material: 2,
                shape: Shape::Sphere {
                    center: V::new(1.0, 0.65, 0.2),
                    radius: 0.65,
                },
            },
        ],
        light: Light {
            id: 9,
            center: V::new(-1.2, 4.2, 1.2),
            u: V::new(1.1, 0.0, 0.0),
            v: V::new(0.0, 0.0, 0.9),
            radiance: V::new(18.0, 16.5, 14.0),
        },
        extra_lights: vec![],
        light_selection: LightSelection::Uniform,
    }
}

fn scene_grazing_conductor(width: usize, height: usize, samples: u32, seed: u64) -> Job {
    Job {
        schema_version: 3,
        max_bounces: 3,
        sampling: Sampling::Random,
        microfacet_sampling: MicrofacetSampling::Ndf,
        acceleration: Acceleration::Bvh,
        environment: V::new(0.02, 0.025, 0.03),
        background: V::new(0.02, 0.025, 0.03),
        transparent_background: false,
        passes: None,
        camera: Camera {
            position: V::new(-3.8, 0.55, 0.0),
            target: V::new(1.2, 0.05, 0.0),
            up: V::new(0.0, 1.0, 0.0),
            vertical_fov_deg: 36.0,
        },
        width,
        height,
        samples,
        seed,
        threads: 4,
        materials: vec![
            Material {
                base_color: V::new(0.82, 0.66, 0.38),
                metallic: 1.0,
                roughness: 0.52,
            },
            Material {
                base_color: V::new(0.75, 0.76, 0.78),
                metallic: 1.0,
                roughness: 0.42,
            },
        ],
        objects: vec![
            Object {
                id: 1,
                material: 0,
                shape: Shape::Quad {
                    center: V::new(0.0, 0.0, 0.0),
                    u: V::new(6.0, 0.0, 0.0),
                    v: V::new(0.0, 0.0, 4.0),
                },
            },
            Object {
                id: 2,
                material: 1,
                shape: Shape::Sphere {
                    center: V::new(0.8, 0.7, 0.0),
                    radius: 0.7,
                },
            },
        ],
        light: Light {
            id: 9,
            center: V::new(3.2, 1.6, 0.0),
            u: V::new(0.0, 0.9, 0.0),
            // Orient u x v toward -X so the one-sided emitter illuminates the sphere and camera.
            v: V::new(0.0, 0.0, -1.8),
            radiance: V::new(16.0, 14.5, 12.0),
        },
        extra_lights: vec![],
        light_selection: LightSelection::Uniform,
    }
}

fn scene_multi_light(width: usize, height: usize, samples: u32, seed: u64) -> Job {
    let mut job = scene_diffuse(width, height, samples, seed);
    job.light = Light {
        id: 9,
        center: V::new(-1.3, 3.6, 1.0),
        u: V::new(0.35, 0.0, 0.0),
        v: V::new(0.0, 0.0, 0.35),
        radiance: V::new(120.0, 108.0, 90.0),
    };
    job.extra_lights = vec![
        Light {
            id: 10,
            center: V::new(2.2, 3.8, 0.8),
            u: V::new(1.0, 0.0, 0.0),
            v: V::new(0.0, 0.0, 1.0),
            radiance: V::new(0.35, 0.38, 0.45),
        },
        Light {
            id: 11,
            center: V::new(0.0, 3.9, -2.0),
            u: V::new(1.2, 0.0, 0.0),
            v: V::new(0.0, 0.0, 0.8),
            radiance: V::new(0.25, 0.25, 0.28),
        },
        Light {
            id: 12,
            center: V::new(-2.8, 3.5, -1.5),
            u: V::new(0.9, 0.0, 0.0),
            v: V::new(0.0, 0.0, 0.9),
            radiance: V::new(0.2, 0.24, 0.22),
        },
    ];
    job
}

fn scene_indirect(width: usize, height: usize, samples: u32, seed: u64) -> Job {
    Job {
        schema_version: 3,
        max_bounces: 5,
        sampling: Sampling::Random,
        microfacet_sampling: MicrofacetSampling::Ndf,
        acceleration: Acceleration::Bvh,
        environment: V::new(0.0, 0.0, 0.0),
        background: V::new(0.0, 0.0, 0.0),
        transparent_background: false,
        passes: None,
        camera: Camera {
            position: V::new(0.0, 1.8, 6.8),
            target: V::new(0.0, 1.55, 0.0),
            up: V::new(0.0, 1.0, 0.0),
            vertical_fov_deg: 38.0,
        },
        width,
        height,
        samples,
        seed,
        threads: 4,
        materials: vec![
            Material {
                base_color: V::new(0.72, 0.73, 0.72),
                metallic: 0.0,
                roughness: 0.85,
            },
            Material {
                base_color: V::new(0.68, 0.12, 0.08),
                metallic: 0.0,
                roughness: 0.85,
            },
            Material {
                base_color: V::new(0.08, 0.42, 0.26),
                metallic: 0.0,
                roughness: 0.85,
            },
            Material {
                base_color: V::new(0.8, 0.56, 0.22),
                metallic: 1.0,
                roughness: 0.24,
            },
        ],
        objects: vec![
            Object {
                id: 1,
                material: 0,
                shape: Shape::Quad {
                    center: V::new(0.0, 0.0, 0.0),
                    u: V::new(2.5, 0.0, 0.0),
                    v: V::new(0.0, 0.0, 2.5),
                },
            },
            Object {
                id: 2,
                material: 0,
                shape: Shape::Quad {
                    center: V::new(0.0, 4.0, 0.0),
                    u: V::new(2.5, 0.0, 0.0),
                    v: V::new(0.0, 0.0, 2.5),
                },
            },
            Object {
                id: 3,
                material: 0,
                shape: Shape::Quad {
                    center: V::new(0.0, 2.0, -2.5),
                    u: V::new(2.5, 0.0, 0.0),
                    v: V::new(0.0, 2.0, 0.0),
                },
            },
            Object {
                id: 4,
                material: 1,
                shape: Shape::Quad {
                    center: V::new(-2.5, 2.0, 0.0),
                    u: V::new(0.0, 2.0, 0.0),
                    v: V::new(0.0, 0.0, 2.5),
                },
            },
            Object {
                id: 5,
                material: 2,
                shape: Shape::Quad {
                    center: V::new(2.5, 2.0, 0.0),
                    u: V::new(0.0, 2.0, 0.0),
                    v: V::new(0.0, 0.0, 2.5),
                },
            },
            Object {
                id: 6,
                material: 3,
                shape: Shape::Sphere {
                    center: V::new(0.6, 0.85, -0.5),
                    radius: 0.85,
                },
            },
            Object {
                id: 7,
                material: 0,
                shape: Shape::Sphere {
                    center: V::new(-1.0, 0.7, 0.3),
                    radius: 0.7,
                },
            },
        ],
        light: Light {
            id: 9,
            center: V::new(0.0, 3.96, -0.25),
            u: V::new(0.8, 0.0, 0.0),
            v: V::new(0.0, 0.0, 0.65),
            radiance: V::new(14.0, 13.0, 11.5),
        },
        extra_lights: vec![],
        light_selection: LightSelection::Uniform,
    }
}

struct BenchRow {
    config: &'static str,
    spp: u32,
    mean_rmse: f64,
    std_rmse: f64,
    mean_mae: f64,
    mean_sec: f64,
}

fn emit_jobs(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    let specs: [(&str, Job, Config, Config); 4] = [
        (
            "diffuse",
            scene_diffuse(240, 180, 16, 101),
            Config {
                name: "before",
                sampling: Sampling::Random,
                microfacet: MicrofacetSampling::Ndf,
                light_selection: LightSelection::Uniform,
            },
            Config {
                name: "after",
                sampling: Sampling::Halton,
                microfacet: MicrofacetSampling::Vndf,
                light_selection: LightSelection::Power,
            },
        ),
        (
            "grazing_conductor",
            scene_grazing_conductor(240, 180, 16, 101),
            Config {
                name: "before",
                sampling: Sampling::Random,
                microfacet: MicrofacetSampling::Ndf,
                light_selection: LightSelection::Uniform,
            },
            Config {
                name: "after",
                sampling: Sampling::Halton,
                microfacet: MicrofacetSampling::Vndf,
                light_selection: LightSelection::Power,
            },
        ),
        (
            "multi_light",
            scene_multi_light(240, 180, 16, 101),
            Config {
                name: "before",
                sampling: Sampling::Random,
                microfacet: MicrofacetSampling::Ndf,
                light_selection: LightSelection::Uniform,
            },
            Config {
                name: "after",
                sampling: Sampling::Halton,
                microfacet: MicrofacetSampling::Vndf,
                light_selection: LightSelection::Power,
            },
        ),
        (
            "indirect",
            scene_indirect(240, 180, 16, 101),
            Config {
                name: "before",
                sampling: Sampling::Random,
                microfacet: MicrofacetSampling::Ndf,
                light_selection: LightSelection::Uniform,
            },
            Config {
                name: "after",
                sampling: Sampling::Halton,
                microfacet: MicrofacetSampling::Vndf,
                light_selection: LightSelection::Power,
            },
        ),
    ];
    for (scene_name, base, before, after) in specs {
        for cfg in [before, after] {
            let mut job = base.clone();
            job.sampling = cfg.sampling;
            job.microfacet_sampling = cfg.microfacet;
            job.light_selection = cfg.light_selection;
            let path = dir.join(format!("{scene_name}_{}.json", cfg.name));
            fs::write(path, serde_json::to_vec_pretty(&job).unwrap()).unwrap();
        }
    }
    println!("emitted sample job JSONs into {}", dir.display());
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 3 && args[1] == "--emit-jobs" {
        emit_jobs(Path::new(&args[2]));
        return;
    }

    let width = 96usize;
    let height = 72usize;
    let ref_spp = 1024u32;
    let seeds = [101u64, 202, 303];
    let spps = [4u32, 8, 16, 32, 64];

    type SceneSpec = (&'static str, fn(usize, usize, u32, u64) -> Job, bool);
    let scenes: Vec<SceneSpec> = vec![
        ("diffuse", scene_diffuse, false),
        ("grazing_conductor", scene_grazing_conductor, false),
        ("multi_light", scene_multi_light, true),
        ("indirect", scene_indirect, false),
    ];

    for (scene_name, builder, is_multi) in scenes {
        let mut ref_job = builder(width, height, ref_spp, 999_999);
        ref_job.sampling = Sampling::Random;
        ref_job.microfacet_sampling = MicrofacetSampling::Vndf;
        ref_job.light_selection = if is_multi {
            LightSelection::Power
        } else {
            LightSelection::Uniform
        };
        let t_ref = Instant::now();
        let reference = ref_job.prepare().unwrap().render().pixels;
        let ref_sec = t_ref.elapsed().as_secs_f64();

        let mut configs = vec![
            Config {
                name: "ndf_random",
                sampling: Sampling::Random,
                microfacet: MicrofacetSampling::Ndf,
                light_selection: LightSelection::Uniform,
            },
            Config {
                name: "vndf_random",
                sampling: Sampling::Random,
                microfacet: MicrofacetSampling::Vndf,
                light_selection: LightSelection::Uniform,
            },
            Config {
                name: "vndf_stratified",
                sampling: Sampling::Stratified,
                microfacet: MicrofacetSampling::Vndf,
                light_selection: LightSelection::Uniform,
            },
            Config {
                name: "vndf_halton",
                sampling: Sampling::Halton,
                microfacet: MicrofacetSampling::Vndf,
                light_selection: LightSelection::Uniform,
            },
        ];
        if is_multi {
            configs.push(Config {
                name: "vndf_random_power",
                sampling: Sampling::Random,
                microfacet: MicrofacetSampling::Vndf,
                light_selection: LightSelection::Power,
            });
            configs.push(Config {
                name: "vndf_stratified_power",
                sampling: Sampling::Stratified,
                microfacet: MicrofacetSampling::Vndf,
                light_selection: LightSelection::Power,
            });
            configs.push(Config {
                name: "vndf_halton_power",
                sampling: Sampling::Halton,
                microfacet: MicrofacetSampling::Vndf,
                light_selection: LightSelection::Power,
            });
        }

        println!(
            "\n=== Scene: {scene_name} ({width}x{height}, ref={ref_spp} spp, ref_time={ref_sec:.3}s) ==="
        );
        println!("| Config | SPP | RMSE mean | RMSE std | MAE mean | Time (s) |");
        println!("|---|---:|---:|---:|---:|---:|");

        let mut rows = Vec::new();
        for cfg in &configs {
            for &spp in &spps {
                let mut rmses = Vec::with_capacity(seeds.len());
                let mut maes = Vec::with_capacity(seeds.len());
                let mut secs = Vec::with_capacity(seeds.len());
                for &seed in &seeds {
                    let mut job = builder(width, height, spp, seed);
                    job.sampling = cfg.sampling;
                    job.microfacet_sampling = cfg.microfacet;
                    job.light_selection = cfg.light_selection;
                    let prepared = job.prepare().unwrap();
                    let t0 = Instant::now();
                    let out = prepared.render();
                    secs.push(t0.elapsed().as_secs_f64());
                    let (rmse, mae) = rmse_mae(&out.pixels, &reference);
                    rmses.push(rmse);
                    maes.push(mae);
                }
                let mean_rmse = rmses.iter().sum::<f64>() / rmses.len() as f64;
                let var = rmses
                    .iter()
                    .map(|x| (x - mean_rmse) * (x - mean_rmse))
                    .sum::<f64>()
                    / rmses.len() as f64;
                let std_rmse = var.sqrt();
                let mean_mae = maes.iter().sum::<f64>() / maes.len() as f64;
                let mean_sec = secs.iter().sum::<f64>() / secs.len() as f64;
                println!(
                    "| {} | {} | {:.6} | {:.6} | {:.6} | {:.4} |",
                    cfg.name, spp, mean_rmse, std_rmse, mean_mae, mean_sec
                );
                rows.push(BenchRow {
                    config: cfg.name,
                    spp,
                    mean_rmse,
                    std_rmse,
                    mean_mae,
                    mean_sec,
                });
            }
        }

        // Equal-time summary: pick the median 32-spp wall time of ndf_random as the budget.
        let budget_sec = rows
            .iter()
            .find(|r| r.config == "ndf_random" && r.spp == 32)
            .map(|r| r.mean_sec)
            .unwrap_or(0.05);
        println!("\nEqual-time summary (budget <= {budget_sec:.4}s):");
        for cfg in &configs {
            let best = rows
                .iter()
                .filter(|r| r.config == cfg.name && r.mean_sec <= budget_sec)
                .max_by_key(|r| r.spp);
            if let Some(b) = best {
                println!(
                    "  - {:22} spp={:3}  RMSE={:.6} (std {:.6})  MAE={:.6}  time={:.4}s",
                    b.config, b.spp, b.mean_rmse, b.std_rmse, b.mean_mae, b.mean_sec
                );
            } else {
                println!("  - {:22} (exceeded budget at lowest spp)", cfg.name);
            }
        }

        // Equal-error summary: target = ndf_random 16-spp RMSE.
        let target_rmse = rows
            .iter()
            .find(|r| r.config == "ndf_random" && r.spp == 16)
            .map(|r| r.mean_rmse)
            .unwrap_or(0.05);
        println!("\nEqual-error summary (target RMSE <= {target_rmse:.6}):");
        for cfg in &configs {
            let best = rows
                .iter()
                .filter(|r| r.config == cfg.name && r.mean_rmse <= target_rmse)
                .min_by_key(|r| r.spp);
            if let Some(b) = best {
                println!(
                    "  - {:22} spp={:3}  RMSE={:.6}  MAE={:.6}  time={:.4}s",
                    b.config, b.spp, b.mean_rmse, b.mean_mae, b.mean_sec
                );
            } else {
                println!("  - {:22} (did not reach target by max spp)", cfg.name);
            }
        }
    }
}
