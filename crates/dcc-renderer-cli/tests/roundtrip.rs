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
    let passes: [Pass; 5] = [
        ("beauty", |p| p.beauty.0),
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
    fs::remove_dir_all(root).unwrap();
}
