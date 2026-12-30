//! The default composition and Chromium reference frames are in tests/visual.
//! Regenerate with node tests/visual/generate.cjs. Framefold never generates its own goldens.
//! To check the historical Glossa composition against Hyperframes, set both
//! FRAMEFOLD_COMPOSITION and FRAMEFOLD_REFERENCE. Missing inputs must fail.
#![cfg(feature = "js")]

use framefold::{css, fonts::Fonts, html, layout, paint, timeline, Canvas, Rect};

fn paths() -> (std::path::PathBuf, std::path::PathBuf) {
    match (
        std::env::var_os("FRAMEFOLD_COMPOSITION"),
        std::env::var_os("FRAMEFOLD_REFERENCE"),
    ) {
        (Some(a), Some(b)) => (a.into(), b.into()),
        (None, None) => {
            let a = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/visual");
            let b = a.join("reference");
            (a, b)
        }
        _ => panic!("supply both fixture paths"),
    }
}
const FPS: f32 = 30.0;

/// Frames sampled across the timeline. Spread rather than contiguous: the
/// interesting variation is between scenes and through transitions, not
/// between neighbours.
const SAMPLES: &[usize] = &[
    1, 30, 60, 105, 150, 210, 240, 300, 360, 420, 480, 510, 540, 570, 599,
];

/// Keep the historical acceptance floors for either reference sequence.
const MEAN_FLOOR: f64 = 0.972;

/// No single frame may fall below this, so an average cannot hide one bad frame.
const WORST_FLOOR: f64 = 0.95;

struct Fixture {
    boxes: layout::Boxes,
    fonts: Fonts,
    timeline: timeline::Timeline,
    width: u32,
    height: u32,
}

fn build() -> Option<Fixture> {
    build_from(&paths().0)
}
fn build_from(dir: &std::path::Path) -> Option<Fixture> {
    let src = std::fs::read_to_string(dir.join("index.html")).ok()?;
    let root = html::parse(&src).ok()?;
    let sheet = css::parse(&root.collect_styles());
    let mut fonts = Fonts::load(&sheet.font_faces, dir).ok()?;
    if let Ok(bytes) = std::fs::read("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf") {
        if let Ok(f) = ruler::ttf::Font::parse(bytes) {
            fonts = fonts.with_fallback(f);
        }
    }
    let comp = root.find_with_attr("data-composition-id")?;
    let width: u32 = comp.attr("data-width").and_then(|v| v.parse().ok())?;
    let height: u32 = comp.attr("data-height").and_then(|v| v.parse().ok())?;
    let boxes = layout::Builder::new(&sheet, &fonts)
        .layout(comp, Rect::new(0.0, 0.0, width as f32, height as f32))
        .ok()?;
    let timeline = timeline::extract(comp, &root.collect_inline_scripts()).ok()?;
    Some(Fixture {
        boxes,
        fonts,
        timeline,
        width,
        height,
    })
}

fn render_at(f: &Fixture, frame: usize) -> Canvas {
    let anim = timeline::FrameAnimator {
        timeline: &f.timeline,
        // hyperframes numbers its sequence from 1, and frame N shows time
        // (N-1)/fps. Getting this off by one compares adjacent frames and
        // looks like a small uniform regression.
        time: (frame - 1) as f32 / FPS,
    };
    let mut c = Canvas::new(f.width, f.height);
    paint::paint(&mut c, &f.boxes, &f.fonts, &anim).expect("paint");
    c
}

fn reference(frame: usize) -> Option<transcode::Image> {
    let path = paths().1.join(format!("frame_{frame:06}.png"));
    let bytes = std::fs::read(path).ok()?;
    transcode::png::decode(&bytes).ok()
}

fn as_image(c: Canvas) -> transcode::Image {
    transcode::Image {
        width: c.width,
        height: c.height,
        pixels: c.data,
    }
}

#[test]
fn no_visual_regression_against_reference() {
    let f = build().expect("composition failed to load");
    let mut scores = Vec::new();
    for &frame in SAMPLES {
        let want =
            reference(frame).unwrap_or_else(|| panic!("missing or invalid reference {frame}"));
        let got = as_image(render_at(&f, frame));
        assert_eq!(
            (got.width, got.height),
            (want.width, want.height),
            "frame {frame} rendered at the wrong size"
        );
        let r = transcode::image::ssim::ssim(&want, &got)
            .unwrap_or_else(|| panic!("frame {frame} incomparable"));
        scores.push((frame, r.value));
    }
    assert_eq!(scores.len(), SAMPLES.len());
    assert!(
        reference(1).unwrap().pixels != reference(240).unwrap().pixels,
        "static reference sequence"
    );

    let mean: f64 = scores.iter().map(|(_, s)| s).sum::<f64>() / scores.len() as f64;
    let (worst_frame, worst) = scores
        .iter()
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .copied()
        .unwrap();

    eprintln!(
        "parity over {} frames: mean {mean:.4}, worst {worst:.4} (frame {worst_frame})",
        scores.len()
    );
    for (frame, s) in &scores {
        eprintln!(
            "  frame {frame:>4}  t={:5.2}s  SSIM {s:.4}",
            (*frame - 1) as f32 / FPS
        );
    }

    // On failure, say *where* the worst frame disagrees. A scalar cannot
    // distinguish "text is slightly soft everywhere" from "one card is 40px
    // out of place", and those want completely different fixes.
    if mean < MEAN_FLOOR || worst < WORST_FLOOR {
        let want = reference(worst_frame).unwrap();
        let got = as_image(render_at(&f, worst_frame));
        if let Some(mask) = transcode::image::clusters::diff_mask(&want, &got) {
            let regions = transcode::image::clusters::clusters(&mask, want.width, want.height);
            let differing = mask.iter().filter(|m| **m > 0).count();
            eprintln!(
                "worst frame {worst_frame}: {:.2}% of pixels differ in {} regions",
                differing as f64 / mask.len() as f64 * 100.0,
                regions.len()
            );
            for c in regions.iter().take(8) {
                let b = &c.bbox;
                eprintln!(
                    "  {:>5}x{:<5} at ({:>4},{:>4})",
                    b.x_max - b.x_min + 1,
                    b.y_max - b.y_min + 1,
                    b.x_min,
                    b.y_min
                );
            }
        }
    }

    assert!(
        mean >= MEAN_FLOOR,
        "mean SSIM {mean:.4} below floor {MEAN_FLOOR}"
    );
    assert!(
        worst >= WORST_FLOOR,
        "frame {worst_frame} SSIM {worst:.4} below floor {WORST_FLOOR}"
    );
}

#[test]
fn collapsing_repeat_frames_changes_nothing() {
    // The render plan skips frames it believes cannot differ. If that belief is
    // ever wrong the output is silently incorrect, so it is checked directly:
    // every frame the plan calls a repeat must render bit-identically to the
    // frame it repeats.
    let f = build().expect("composition failed to load");
    let total = 600;
    let plan = f.timeline.plan(total, FPS);
    assert!(plan.distinct() < total, "nothing collapsed — plan is inert");

    let mut checked = 0;
    for i in 1..total {
        if plan.shows[i] != plan.shows[i - 1] {
            continue;
        }
        // Claimed identical. Verify a sample of them rather than all 324,
        // which would take as long as the render this exists to justify.
        if checked >= 12 {
            break;
        }
        let a = render_at(&f, i); // frame numbers are 1-based -> time (i-1)/fps
        let b = render_at(&f, i + 1);
        assert_eq!(
            a.data,
            b.data,
            "plan claims frames {} and {} are identical, but they render differently",
            i,
            i + 1
        );
        checked += 1;
    }
    assert!(checked > 0, "no repeats were sampled");
    eprintln!("verified {checked} claimed-identical frame pairs are bit-identical");
}
/// Separate from historical Glossa. The two text runs come from its pinned
/// multi-framework pseudo-locale catalogue. Chromium supplies all references.
#[test]
fn glossa_catalogue() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/visual/catalogue");
    let f = build_from(&dir).expect("catalogue composition failed to load");
    let mut scores = vec![];
    for frame in [1, 16, 31, 61, 91] {
        let bytes = std::fs::read(dir.join(format!("reference/frame_{frame:06}.png"))).unwrap();
        let want = transcode::png::decode(&bytes).unwrap();
        let got = as_image(render_at(&f, frame));
        if frame == 91 {
            // The pseudo-localised line must actually paint. A moving cursor alone
            // cannot satisfy this comparison, even if the background is identical.
            let ink = |pixels: &[u8]| {
                pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .skip(114 * 480)
                    .take(32 * 480)
                    .filter(|p| p[1] > 150)
                    .count()
            };
            let actual = ink(&got.pixels);
            let expected = ink(&want.pixels);
            assert!(
                expected > 500 && actual.abs_diff(expected) < expected / 4,
                "pseudo-locale ink {actual} vs {expected}"
            );
        }
        let score = transcode::image::ssim::ssim(&want, &got).unwrap().value;
        eprintln!("Glossa catalogue {frame} SSIM {score:.5}");
        scores.push(score);
    }
    assert!(scores.iter().copied().fold(1., f64::min) >= WORST_FLOOR);
    assert!(scores.iter().sum::<f64>() / scores.len() as f64 >= MEAN_FLOOR);
}

/// Run once per thread count so VmHWM belongs to a single configuration.
/// Frame hashes cross-check work distribution. Chromium comparisons run separately.
#[test]
#[ignore = "release throughput benchmark"]
fn catalogue_throughput() {
    use std::{
        hash::{DefaultHasher, Hash, Hasher},
        sync::Barrier,
        time::Instant,
    };
    let count: usize = std::env::var("FRAME_THREADS")
        .unwrap_or_else(|_| "1".into())
        .parse()
        .unwrap();
    assert!(matches!(count, 1 | 2 | 4));
    let barrier = Barrier::new(count + 1);
    let (mut hashes, elapsed) = std::thread::scope(|s| {
        let gate = &barrier;
        let workers: Vec<_> = (0..count)
            .map(|i| {
                s.spawn(move || {
                    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("tests/visual/catalogue");
                    let scene = build_from(&dir);
                    gate.wait();
                    let scene = scene.expect("build catalogue");
                    let mut frame = Canvas::new(scene.width, scene.height);
                    let mut out = Vec::new();
                    for n in (i..360).step_by(count) {
                        frame.clear(framefold::raster::Rgba::TRANSPARENT);
                        let anim = timeline::FrameAnimator {
                            timeline: &scene.timeline,
                            time: (n % 90) as f32 / FPS,
                        };
                        paint::paint(&mut frame, &scene.boxes, &scene.fonts, &anim).unwrap();
                        let mut hasher = DefaultHasher::new();
                        frame.data.hash(&mut hasher);
                        out.push((n, hasher.finish()));
                    }
                    out
                })
            })
            .collect();
        barrier.wait();
        let t = Instant::now();
        let hashes = workers
            .into_iter()
            .flat_map(|w| w.join().unwrap())
            .collect::<Vec<_>>();
        (hashes, t.elapsed().as_secs_f64())
    });
    hashes.sort_unstable();
    assert_eq!(hashes.len(), 360);
    for i in 0..360 {
        assert_eq!(hashes[i], (i, hashes[i % 90].1));
    }
    assert_ne!(hashes[0].1, hashes[89].1);
    let mut h = DefaultHasher::new();
    hashes.hash(&mut h);
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let rss = status.lines().find(|s| s.starts_with("VmHWM:")).unwrap();
    println!(
        "FRAMES threads={count} fps={:.1} {rss} digest={:016x}",
        360. / elapsed,
        h.finish()
    );
}
