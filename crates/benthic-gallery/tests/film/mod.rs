//! Films from the kit: each frame drawn by the real kit (glass on the GPU) and piped straight
//! into ffmpeg, so no frame touches the disk. Shared by the site's clips and the promo.

#![allow(dead_code)]

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use benthic::glass;
use egui::{Ui, Vec2};
use egui_kittest::Harness;

/// Records `seconds` of `draw(ui, time)` at `fps` into `out` (an `.mp4`, H.264), and a WebM
/// beside it when `webm` is set. `draw` paints the whole frame; `time` is the film's clock.
pub fn record(
    out: &Path,
    size: Vec2,
    seconds: f32,
    fps: u32,
    webm: bool,
    draw: impl Fn(&mut Ui, f64) + 'static,
) {
    record_scripted(out, size, 1.0, seconds, fps, webm, |_, _| {}, draw);
}

/// The same at `pixels_per_point` (the film is `size` times it), with `script(harness, frame)`
/// called before each frame: it may send input (a
/// pointer, two fingers on a trackpad) and read where things are.
pub fn record_scripted(
    out: &Path,
    size: Vec2,
    pixels_per_point: f32,
    seconds: f32,
    fps: u32,
    webm: bool,
    mut script: impl FnMut(&mut Harness<'static, f64>, u32),
    draw: impl Fn(&mut Ui, f64) + 'static,
) {
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    let render_state = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        Default::default(),
    );
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(render_state.clone());
    let for_install = render_state.clone();
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(pixels_per_point)
        .with_step_dt(1.0 / fps as f32)
        .with_accessibility_check(false)
        .renderer(renderer)
        .build_ui_state(
            move |ui: &mut Ui, time: &mut f64| {
                glass::install(ui.ctx(), &for_install);
                draw(ui, *time);
            },
            0.0_f64,
        );
    let frames = (seconds * fps as f32).round() as u32;
    let mut ffmpeg = Command::new("ffmpeg")
        .args([
            "-y",
            "-loglevel",
            "error",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
        ])
        .arg(format!(
            "{}x{}",
            (size.x * pixels_per_point).round() as u32,
            (size.y * pixels_per_point).round() as u32
        ))
        .args(["-r", &fps.to_string(), "-i", "-"])
        .args([
            "-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "20", "-preset", "slow",
        ])
        .args(["-movflags", "+faststart"])
        .arg(out)
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg");
    {
        let stdin = ffmpeg.stdin.as_mut().unwrap();
        for i in 0..frames {
            *harness.state_mut() = i as f64 / fps as f64;
            script(&mut harness, i);
            harness.step();
            let image = harness.render().expect("render");
            stdin.write_all(image.as_raw()).expect("to ffmpeg");
        }
    }
    assert!(ffmpeg.wait().unwrap().success(), "ffmpeg");
    if webm {
        let status = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-i"])
            .arg(out)
            .args([
                "-c:v",
                "libvpx-vp9",
                "-b:v",
                "0",
                "-crf",
                "34",
                "-row-mt",
                "1",
            ])
            .arg(out.with_extension("webm"))
            .status()
            .unwrap();
        assert!(status.success(), "ffmpeg webm");
    }
}

/// The length in seconds and the frame size of a film, from ffprobe.
pub fn probe(file: &Path) -> (f32, u32, u32) {
    let out = Command::new("ffprobe")
        .args(["-v", "error", "-select_streams", "v:0", "-show_entries"])
        .args(["stream=width,height:format=duration", "-of", "csv=p=0:s=,"])
        .arg(file)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    let nums: Vec<f32> = text
        .split([',', '\n'])
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    (nums[2], nums[0] as u32, nums[1] as u32)
}
