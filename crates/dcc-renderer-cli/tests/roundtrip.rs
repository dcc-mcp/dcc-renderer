use dcc_renderer_core::{Job, Pixel};
use exr::prelude::read_first_rgba_layer_from_file;
use std::{fs, path::Path, process::Command};
#[test]
fn cli_roundtrip() {
    let root = std::env::temp_dir().join(format!("dcc-renderer-smoke-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let job_path = root.join("job.json");
    let scene = include_str!("../../../examples/smoke.json");
    fs::write(&job_path, scene).unwrap();
    let out = root.join("render");
    let exe = env!("CARGO_BIN_EXE_dcc-renderer");
    let status = Command::new(exe).arg(&job_path).arg(&out).output().unwrap();
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );
    let job: Job = serde_json::from_str(scene).unwrap();
    let result = job.prepare().unwrap().render();
    type Pass = (&'static str, fn(&Pixel) -> [f32; 3]);
    let passes: [Pass; 9] = [
        ("beauty", |p| p.beauty.0),
        ("alpha", |p| [p.alpha; 3]),
        ("coverage", |p| [p.coverage; 3]),
        ("rectangle_radiance", |p| p.rectangle_radiance.0),
        ("environment_radiance", |p| p.environment_radiance.0),
        ("albedo", |p| p.albedo.0),
        ("normal_world", |p| p.normal.0),
        ("depth_camera_z", |p| [p.depth; 3]),
        ("object_id", |p| [p.id as f32; 3]),
    ];
    for (name, select) in passes {
        let image = read_first_rgba_layer_from_file(
            out.join(format!("{name}.exr")),
            |size, _| vec![vec![[0f32; 3]; size.width()]; size.height()],
            |pixels, pos, (r, g, b, _): (f32, f32, f32, f32)| pixels[pos.y()][pos.x()] = [r, g, b],
        )
        .unwrap();
        let rows = image.layer_data.channel_data.pixels;
        assert_eq!(rows.len(), job.height);
        assert_eq!(rows[0].len(), job.width);
        for (actual, expected) in rows.iter().flatten().zip(&result.pixels) {
            assert_eq!(*actual, select(expected), "{name}");
        }
    }
    let rgba = read_first_rgba_layer_from_file(
        out.join("beauty_rgba.exr"),
        |size, _| vec![vec![[0f32; 4]; size.width()]; size.height()],
        |pixels, pos, (r, g, b, a): (f32, f32, f32, f32)| pixels[pos.y()][pos.x()] = [r, g, b, a],
    )
    .unwrap();
    for (actual, p) in rgba
        .layer_data
        .channel_data
        .pixels
        .iter()
        .flatten()
        .zip(&result.pixels)
    {
        assert_eq!(
            *actual,
            [p.beauty.0[0], p.beauty.0[1], p.beauty.0[2], p.alpha]
        );
    }
    let bytes = fs::read(out.join("beauty.rgb32le")).unwrap();
    let expected: Vec<u8> = result
        .pixels
        .iter()
        .flat_map(|p| p.beauty.0.into_iter().flat_map(f32::to_le_bytes))
        .collect();
    assert_eq!(bytes, expected);
    let receipt: serde_json::Value =
        serde_json::from_slice(&fs::read(out.join("receipt.json")).unwrap()).unwrap();
    assert_eq!(receipt["samples"], job.samples);
    assert_eq!(receipt["light_selection"], "uniform");
    assert_eq!(receipt["light_count"], 1);
    assert_eq!(receipt["transparent_background"], false);
    assert_eq!(receipt["requested_passes"], serde_json::Value::Null);
    assert_eq!(receipt["passes"].as_array().unwrap().len(), 10);
    let mut transparent_job = job.clone();
    transparent_job.transparent_background = true;
    fs::write(&job_path, serde_json::to_vec(&transparent_job).unwrap()).unwrap();
    let transparent_out = root.join("transparent");
    assert!(
        Command::new(exe)
            .arg(&job_path)
            .arg(&transparent_out)
            .output()
            .unwrap()
            .status
            .success()
    );
    let transparent = transparent_job.prepare().unwrap().render();
    let rgba = read_first_rgba_layer_from_file(
        transparent_out.join("beauty_rgba.exr"),
        |size, _| vec![vec![[0f32; 4]; size.width()]; size.height()],
        |pixels, pos, (r, g, b, a): (f32, f32, f32, f32)| pixels[pos.y()][pos.x()] = [r, g, b, a],
    )
    .unwrap();
    assert!(transparent.pixels.iter().any(|p| p.alpha < 1.));
    for (actual, p) in rgba
        .layer_data
        .channel_data
        .pixels
        .iter()
        .flatten()
        .zip(&transparent.pixels)
    {
        assert_eq!(
            *actual,
            [p.beauty.0[0], p.beauty.0[1], p.beauty.0[2], p.alpha]
        );
    }
    let receipt: serde_json::Value =
        serde_json::from_slice(&fs::read(transparent_out.join("receipt.json")).unwrap()).unwrap();
    assert_eq!(receipt["transparent_background"], true);
    assert_eq!(receipt["alpha_association"], "associated_scene_linear");
    assert_eq!(
        out.join("beauty.png").exists(),
        cfg!(feature = "png-preview")
    );
    assert!(
        !Command::new(exe)
            .arg(&job_path)
            .arg(&out)
            .output()
            .unwrap()
            .status
            .success()
    );
    let bad = root.join("invalid.json");
    fs::write(&bad, "{}").unwrap();
    let bad_out = root.join("invalid-output");
    assert!(
        !Command::new(exe)
            .arg(&bad)
            .arg(&bad_out)
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(!Path::new(&bad_out).exists());
    // Multi-light + Halton + power-proportional selection roundtrip.
    let mut ml: serde_json::Value = serde_json::from_str(scene).unwrap();
    ml["sampling"] = serde_json::json!("halton");
    ml["light_selection"] = serde_json::json!("power");
    ml["extra_lights"] = serde_json::json!([{
        "id": 10,
        "center": [2.2, 3.8, 0.8],
        "u": [0.9, 0.0, 0.0],
        "v": [0.0, 0.0, 0.9],
        "radiance": [1.5, 1.8, 2.2]
    }]);
    let ml_path = root.join("ml_job.json");
    fs::write(&ml_path, serde_json::to_vec(&ml).unwrap()).unwrap();
    let ml_out = root.join("ml_render");
    let ml_status = Command::new(exe)
        .arg(&ml_path)
        .arg(&ml_out)
        .output()
        .unwrap();
    assert!(
        ml_status.status.success(),
        "{}",
        String::from_utf8_lossy(&ml_status.stderr)
    );
    let ml_receipt: serde_json::Value =
        serde_json::from_slice(&fs::read(ml_out.join("receipt.json")).unwrap()).unwrap();
    assert_eq!(ml_receipt["sampling"], "halton");
    assert_eq!(ml_receipt["light_selection"], "power");
    assert_eq!(ml_receipt["light_count"], 2);
    let ml_job: Job = serde_json::from_value(ml).unwrap();
    let ml_expected = ml_job.prepare().unwrap().render();
    let ml_beauty = read_first_rgba_layer_from_file(
        ml_out.join("beauty.exr"),
        |size, _| vec![vec![[0f32; 3]; size.width()]; size.height()],
        |pixels, pos, (r, g, b, _): (f32, f32, f32, f32)| pixels[pos.y()][pos.x()] = [r, g, b],
    )
    .unwrap();
    for (actual, expected) in ml_beauty
        .layer_data
        .channel_data
        .pixels
        .iter()
        .flatten()
        .zip(&ml_expected.pixels)
    {
        assert_eq!(*actual, expected.beauty.0, "multi-light beauty");
    }
    // Selective native pass output writes only requested passes.
    let mut selective_job = transparent_job.clone();
    selective_job.passes = Some(vec!["beauty_rgba".into(), "coverage".into()]);
    let selective_path = root.join("selective_job.json");
    fs::write(&selective_path, serde_json::to_vec(&selective_job).unwrap()).unwrap();
    let selective_out = root.join("selective_render");
    let selective_status = Command::new(exe)
        .arg(&selective_path)
        .arg(&selective_out)
        .output()
        .unwrap();
    assert!(
        selective_status.status.success(),
        "{}",
        String::from_utf8_lossy(&selective_status.stderr)
    );
    assert!(selective_out.join("beauty_rgba.exr").exists());
    assert!(selective_out.join("coverage.exr").exists());
    assert!(!selective_out.join("beauty.exr").exists());
    assert!(!selective_out.join("alpha.exr").exists());
    assert!(!selective_out.join("beauty.rgb32le").exists());
    assert!(!selective_out.join("beauty.png").exists());
    let selective_receipt: serde_json::Value =
        serde_json::from_slice(&fs::read(selective_out.join("receipt.json")).unwrap()).unwrap();
    assert_eq!(
        selective_receipt["requested_passes"],
        serde_json::json!(["beauty_rgba", "coverage"])
    );
    assert_eq!(
        selective_receipt["passes"],
        serde_json::json!(["beauty_rgba", "coverage"])
    );
    // Explicit additive lobe AOVs write real EXR buffers that reconstruct beauty.
    let mut lobe_job = transparent_job.clone();
    lobe_job.passes = Some(vec![
        "beauty".into(),
        "direct_diffuse".into(),
        "indirect_diffuse".into(),
        "direct_specular".into(),
        "indirect_specular".into(),
        "emission".into(),
        "environment_radiance".into(),
    ]);
    let lobe_path = root.join("lobe_job.json");
    fs::write(&lobe_path, serde_json::to_vec(&lobe_job).unwrap()).unwrap();
    let lobe_out = root.join("lobe_render");
    let lobe_status = Command::new(exe)
        .arg(&lobe_path)
        .arg(&lobe_out)
        .output()
        .unwrap();
    assert!(
        lobe_status.status.success(),
        "{}",
        String::from_utf8_lossy(&lobe_status.stderr)
    );
    let lobe_expected = lobe_job.prepare().unwrap().render();
    let read_rgb = |name: &str| {
        read_first_rgba_layer_from_file(
            lobe_out.join(format!("{name}.exr")),
            |size, _| vec![vec![[0f32; 3]; size.width()]; size.height()],
            |pixels, pos, (r, g, b, _): (f32, f32, f32, f32)| pixels[pos.y()][pos.x()] = [r, g, b],
        )
        .unwrap()
        .layer_data
        .channel_data
        .pixels
    };
    let lobe_passes: [Pass; 7] = [
        ("beauty", |p| p.beauty.0),
        ("direct_diffuse", |p| p.direct_diffuse.0),
        ("indirect_diffuse", |p| p.indirect_diffuse.0),
        ("direct_specular", |p| p.direct_specular.0),
        ("indirect_specular", |p| p.indirect_specular.0),
        ("emission", |p| p.emission.0),
        ("environment_radiance", |p| p.environment_radiance.0),
    ];
    let mut buffers = Vec::with_capacity(lobe_passes.len());
    for (name, select) in lobe_passes {
        let rows = read_rgb(name);
        for (actual, expected) in rows.iter().flatten().zip(&lobe_expected.pixels) {
            assert_eq!(*actual, select(expected), "{name}");
        }
        buffers.push(rows.into_iter().flatten().collect::<Vec<_>>());
    }
    let mut max_residual = 0f32;
    for (i, beauty_px) in buffers[0].iter().enumerate() {
        for (c, &expected) in beauty_px.iter().enumerate() {
            let sum: f32 = buffers[1..].iter().map(|buf| buf[i][c]).sum();
            max_residual = max_residual.max((sum - expected).abs());
        }
    }
    assert!(max_residual < 1e-4, "max lobe residual {max_residual}");
    let lobe_receipt: serde_json::Value =
        serde_json::from_slice(&fs::read(lobe_out.join("receipt.json")).unwrap()).unwrap();
    assert_eq!(lobe_receipt["passes"].as_array().unwrap().len(), 7);
    // Unsupported passes are rejected before creating the output directory.
    for unsupported in ["cryptomatte", "motion_vectors"] {
        let mut unsupported_job = job.clone();
        unsupported_job.passes = Some(vec![unsupported.into()]);
        let unsupported_path = root.join(format!("unsupported_{unsupported}.json"));
        fs::write(
            &unsupported_path,
            serde_json::to_vec(&unsupported_job).unwrap(),
        )
        .unwrap();
        let unsupported_out = root.join(format!("unsupported_{unsupported}_out"));
        let status = Command::new(exe)
            .arg(&unsupported_path)
            .arg(&unsupported_out)
            .output()
            .unwrap();
        assert!(!status.status.success());
        assert!(
            String::from_utf8_lossy(&status.stderr).contains(unsupported),
            "{}",
            String::from_utf8_lossy(&status.stderr)
        );
        assert!(!unsupported_out.exists());
    }
    fs::remove_dir_all(root).unwrap();
}
