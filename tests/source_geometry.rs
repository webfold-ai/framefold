use framefold::{glyphcache, Canvas, Path, Rgba, Transform};
use ruler::ttf::Font;

fn local_font(path: &str) -> Option<Font> {
    let Ok(bytes) = std::fs::read(path) else {
        eprintln!("skip optional system font {path}; no bundled font data");
        return None;
    };
    Some(Font::parse(bytes).expect("local fixture font"))
}

#[test]
fn reused_font_slot_cannot_return_previous_face() {
    let Some(one) = local_font("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf") else {
        return;
    };
    let Some(two) = local_font("/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf")
    else {
        return;
    };
    let mut font = Box::new(one);
    let gid = font.glyph_id('A');
    assert_ne!(gid, 0);
    assert_eq!(gid, two.glyph_id('A'));
    glyphcache::clear();
    let draw = |f: &Font| {
        let mut c = Canvas::new(80, 80);
        glyphcache::draw_glyph(&mut c, f, gid, 48., 10., 60., Rgba::BLACK, 1., None).unwrap();
        c.into_rgba()
    };
    let first = draw(&font);
    let addr = &*font as *const Font;
    *font = two;
    assert_eq!(addr, &*font as *const Font);
    let warm = draw(&font);
    glyphcache::clear();
    let cold = draw(&font);
    assert_ne!(first, cold);
    assert_eq!(warm, cold);
}

#[test]
fn exact_phase_size_and_bounded_evidence() {
    let Some(f) = local_font("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf") else {
        return;
    };
    let gid = f.mapped_glyph('A').unwrap();
    assert!(f.mapped_glyph('\u{10ffff}').is_none());
    let instance = f.instance_id();
    let moved = Box::new(f);
    assert_eq!(instance, moved.instance_id());
    glyphcache::clear();
    let mut c = Canvas::new(80, 80);
    for size in [40.0001, 40.0002] {
        glyphcache::draw_glyph(&mut c, &moved, gid, size, 10., 60., Rgba::BLACK, 1., None).unwrap();
    }
    assert_eq!(glyphcache::len(), 2);
    let (size, sx, sy) = (36.25, 0.37, 0.19);
    let m = glyphcache::rasterize_evidence(&moved, gid, size, sx, sy)
        .unwrap()
        .unwrap();
    let outline = moved.outline(gid).unwrap();
    let path = Path::from_glyph(&outline, size / moved.units_per_em() as f32, sx, sy);
    let (left, top) = m.origin();
    let shifted = path.transform(&Transform::translate(-(left as f32), -(top as f32)));
    let mut direct = Canvas::new(m.width() as u32, m.height() as u32);
    direct.fill_path(&shifted, Rgba::WHITE, 1., None);
    let alpha: Vec<_> = direct.data.chunks_exact(4).map(|p| p[3]).collect();
    assert_eq!(m.coverage(), alpha);
    assert!(alpha.iter().any(|&a| a > 0 && a < 255));
    for (g, z, x, y) in [
        (0, size, sx, sy),
        (gid, f32::NAN, sx, sy),
        (gid, size, 1., sy),
        (gid, f32::MAX, sx, sy),
    ] {
        assert!(glyphcache::rasterize_evidence(&moved, g, z, x, y).is_err());
    }
    assert!(glyphcache::draw_glyph(
        &mut c,
        &moved,
        gid,
        size,
        f32::MAX,
        0.,
        Rgba::BLACK,
        1.,
        None
    )
    .is_err());
    assert!(
        glyphcache::rasterize_evidence(&moved, moved.glyph_id(' '), size, sx, sy)
            .unwrap()
            .is_none()
    );
}

#[test]
fn cubic_path_renders_original_endpoint_and_nonzero_coverage() {
    let mut p = Path::new();
    p.move_to(4., 4.);
    p.cubic_to((40., 4.), (40., 40.), (4., 40.));
    p.close();
    let b = p.bounds().unwrap();
    assert_eq!(b.x, 4.);
    assert_eq!(b.bottom(), 40.);
    let mut c = Canvas::new(48, 48);
    c.fill_path(&p, Rgba::WHITE, 1., None);
    assert!(c.data.chunks_exact(4).any(|v| v[3] > 0));
}

#[cfg(feature = "opentype")]
#[test]
fn outline_projection_uses_typed_commands_without_duplicate_rasterizer() {
    use ruler::outline::{Curve, OutlineFace};
    let geometry = [
        Curve::Move(4., 4.),
        Curve::Cubic(40., 4., 40., 40., 4., 40.),
        Curve::Close,
    ];
    let p = Path::from_outline(&geometry, 1., 0., 48.).unwrap();
    let n = p.bounds().unwrap();
    assert_eq!(n.x, 4.);
    assert_eq!(n.y, 8.);
    assert!(Path::from_outline(&geometry, f32::NAN, 0., 0.).is_err());
    assert!(Path::from_outline(&[Curve::Line(1., 1.)], 1., 0., 0.).is_err());
    assert!(Path::from_outline(&[Curve::Move(f32::MAX, 1.)], 1., 0., 0.).is_err());
    let mut c = Canvas::new(48, 48);
    c.fill_path(&p, Rgba::WHITE, 1., None);
    assert!(c.data.chunks_exact(4).any(|v| v[3] > 0));
    if let Ok(bytes) = std::fs::read("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc") {
        let f = OutlineFace::parse(&bytes, 2).unwrap();
        let commands = f.curve(f.glyph('あ').unwrap()).unwrap();
        assert!(commands.iter().any(|c| matches!(c, Curve::Cubic(..))));
        let path = Path::from_outline(&commands, 36. / f.units() as f32, 4., 40.).unwrap();
        let mut canvas = Canvas::new(64, 64);
        canvas.fill_path(&path, Rgba::WHITE, 1., None);
        assert!(canvas.data.chunks_exact(4).any(|p| p[3] > 0));
    }
}
