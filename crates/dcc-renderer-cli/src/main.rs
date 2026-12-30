use dcc_renderer_core::{Job, Pixel, V};
use std::{fs, path::Path, time::Instant};
#[cfg(feature = "png-preview")]
fn tone(x: f32) -> u8 {
    let y = x.max(0.) / (1. + x.max(0.));
    let y = if y <= 0.0031308 {
        12.92 * y
    } else {
        1.055 * y.powf(1. / 2.4) - 0.055
    };
    (y * 255. + 0.5) as u8
}
#[cfg(feature = "png-preview")]
fn preview(x: f32) -> u8 {
    let y = x.clamp(0., 1.);
    (255. * y + 0.5) as u8
}
fn write_passes(job: &Job, p: &[Pixel], out: &Path) -> Result<(), Box<dyn std::error::Error>> {
    use exr::prelude::{write_rgb_file, write_rgba_file};
    let w = job.width;
    let h = job.height;
    type Pass = (&'static str, fn(&Pixel) -> V);
    let passes: [Pass; 9] = [
        ("beauty", |px: &Pixel| px.beauty),
        ("alpha", |px| V([px.alpha; 3])),
        ("coverage", |px| V([px.coverage; 3])),
        ("rectangle_radiance", |px| px.rectangle_radiance),
        ("environment_radiance", |px| px.environment_radiance),
        ("albedo", |px: &Pixel| px.albedo),
        ("normal_world", |px: &Pixel| px.normal),
        ("depth_camera_z", |px: &Pixel| V([px.depth; 3])),
        ("object_id", |px: &Pixel| V([px.id as f32; 3])),
    ];
    for (name, select) in passes {
        write_rgb_file(out.join(format!("{name}.exr")), w, h, |x, y| {
            let v = select(&p[y * w + x]);
            (v.0[0], v.0[1], v.0[2])
        })?
    }
    write_rgba_file(out.join("beauty_rgba.exr"), w, h, |x, y| {
        let px = &p[y * w + x];
        (px.beauty.0[0], px.beauty.0[1], px.beauty.0[2], px.alpha)
    })?;
    #[cfg(feature = "png-preview")]
    {
        let mut png = vec![];
        let mut n = vec![];
        let mut a = vec![];
        let mut ids = vec![];
        for px in p {
            png.extend(px.beauty.0.map(tone));
            n.extend(px.normal.0.map(|x| preview(x * 0.5 + 0.5)));
            a.extend(px.albedo.0.map(preview));
            ids.extend([
                ((px.id >> 16) & 255) as u8,
                ((px.id >> 8) & 255) as u8,
                (px.id & 255) as u8,
            ]);
        }
        for (name, buf) in [
            ("beauty", png),
            ("normal_world", n),
            ("albedo", a),
            ("object_id", ids),
        ] {
            image::save_buffer(
                out.join(format!("{name}.png")),
                &buf,
                w as u32,
                h as u32,
                image::ColorType::Rgb8,
            )?
        }
    }
    let mut linear = Vec::with_capacity(p.len() * 12);
    for px in p {
        for v in px.beauty.0 {
            linear.extend(v.to_le_bytes())
        }
    }
    fs::write(out.join("beauty.rgb32le"), linear)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() == 2 && args[1] == "--version" {
        println!("dcc-renderer {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.len() == 2 && args[1] == "--help" {
        println!("dcc-renderer <job-json> <new-output-dir>");
        return Ok(());
    }
    if args.len() != 3 {
        eprintln!("dcc-renderer <job-json> <new-output-dir>");
        std::process::exit(2)
    }
    let start = Instant::now();
    let job: Job = serde_json::from_slice(&fs::read(&args[1])?)?;
    let prepared = job.prepare()?;
    let out = Path::new(&args[2]);
    fs::create_dir(out)?;
    let now = Instant::now();
    let rendered = prepared.render();
    let p = rendered.pixels;
    let c = rendered.counters;
    let render_s = now.elapsed().as_secs_f64();
    let io = Instant::now();
    write_passes(&job, &p, out)?;
    let io_s = io.elapsed().as_secs_f64();
    let light_count = 1 + job.extra_lights.len();
    let receipt = serde_json::json!({"schema_version":3,"backend":"cpu_path_reference_nee_mis","transparent_background":job.transparent_background,"alpha_association":"associated_scene_linear","sampling":job.sampling,"microfacet_sampling":job.microfacet_sampling,"light_selection":job.light_selection,"light_count":light_count,"strata":rendered.strata,"max_bounces":job.max_bounces,"acceleration":job.acceleration,"limitations":["Lambert+GGX isotropic metallic/roughness; selectable NDF or spherical-cap VNDF; unchanged approximate dielectric diffuse energy split","opaque one-sided rectangle emitter(s) sampled with NEE and power heuristic MIS using uniform or power-proportional discrete selection; constant environment BSDF-only","fixed sample budget with random, per-group stratified, or Cranley-Patterson shifted digit-scrambled Halton sampling; no adaptive/Owen-Sobol/progressive claim; bounded scattering depth; no roulette; no spectral, transmission, subsurface, volumes or denoise","analytic spheres, quads, triangles; median split BVH; no GPU, texture, animation or temporal reuse","center-ray unfiltered auxiliary EXR RGB replicated scalar depth/ID, not Cryptomatte"],"resolution":[job.width,job.height],"samples":job.samples,"seed":job.seed,"threads":job.threads,"pass_semantics":{"beauty":"linear RGB float32 radiance, associated with film alpha; legacy opaque beauty unchanged","beauty_rgba":"linear associated RGBA float32; alpha is one for opaque film, sampled coverage for transparent film","alpha":"film alpha replicated RGB float32","coverage":"screen-space opaque primary-hit probability, including dark emitter backs, replicated RGB float32","rectangle_radiance":"weighted NEE and emitter-hit contributions from rectangle light(s), all included bounces","environment_radiance":"weighted secondary-ray environment misses only; direct visible camera background is background*(1-coverage) for opaque film","albedo":"linear base color, center ray; emitter zero","normal_world":"signed world-space normal oriented toward ray, miss=0","depth_camera_z":"positive forward-axis scene-unit distance, miss=0","object_id":"integer-valued float32 exact object/emitter ID; miss=0"},"render_seconds":render_s,"write_seconds":io_s,"total_seconds":start.elapsed().as_secs_f64(),"rays_per_second":(c.primary_rays+c.secondary_rays+c.shadow_rays)as f64/render_s,"counters":c,"visible_object_pixels":p.iter().filter(|x|x.id>0).count()});
    fs::write(
        out.join("receipt.json"),
        serde_json::to_vec_pretty(&receipt)?,
    )?;
    println!("{}", receipt);
    Ok(())
}
