//! Extra path primitives. Reuse the same scanline coverage, winding and clip rules.
use super::{Canvas, Path, Rect, Rgba};
use std::f32::consts::TAU;
type Point = (f32, f32);
impl Path {
    pub fn polygon(vertices: &[Point]) -> Self {
        let mut path = Self::new();
        path.current.extend_from_slice(vertices);
        path.close();
        path
    }
    /// Append a cubic Bézier using the second derivative to bound chord error.
    pub fn cubic_to(&mut self, p1: Point, p2: Point, end: Point) {
        let Some(&p0) = self.current.last() else {
            self.move_to(end.0, end.1);
            return;
        };
        let delta =
            |a: Point, b: Point, c: Point| (a.0 - 2. * b.0 + c.0).hypot(a.1 - 2. * b.1 + c.1);
        let steps = (3. * delta(p0, p1, p2).max(delta(p1, p2, end)))
            .sqrt()
            .ceil()
            .clamp(1., 1024.) as usize;
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let s = 1. - t;
            let eval = |a, b, c, d| {
                s * s * s * a + 3. * s * s * t * b + 3. * s * t * t * c + t * t * t * d
            };
            self.line_to(eval(p0.0, p1.0, p2.0, end.0), eval(p0.1, p1.1, p2.1, end.1));
        }
    }
    /// Append a clockwise elliptical arc in screen coordinates, angles in radians.
    pub fn arc(&mut self, center: Point, radii: Point, start: f32, sweep: f32) {
        let (a, b) = radii;
        if !(a > 0.
            && b > 0.
            && a.is_finite()
            && b.is_finite()
            && start.is_finite()
            && sweep.is_finite())
            || sweep == 0.
        {
            return;
        }
        let angle = sweep.clamp(-TAU, TAU);
        let n = (angle.abs() * a.max(b).sqrt()).ceil().clamp(4., 2048.) as usize;
        for i in 0..=n {
            let (s, c) = (start + angle * i as f32 / n as f32).sin_cos();
            self.line_to(center.0 + a * c, center.1 + b * s);
        }
    }
    pub fn ellipse(center: Point, radii: Point) -> Self {
        let mut path = Self::new();
        path.arc(center, radii, 0., TAU);
        path.close();
        path
    }
}
impl Canvas {
    /// Round caps and joins. Closed contours receive a closing segment, the
    /// current contour remains open. Paint the combined outline only once.
    pub fn stroke_path(
        &mut self,
        path: &Path,
        width: f32,
        color: Rgba,
        alpha: f32,
        clip: Option<Rect>,
    ) {
        if width <= 0. || !width.is_finite() {
            return;
        }
        let r = width / 2.;
        let mut outline = Path::new();
        for (points, closed) in path
            .contours
            .iter()
            .map(|v| (v, true))
            .chain(std::iter::once((&path.current, false)))
        {
            for (i, &(x, y)) in points.iter().enumerate() {
                outline.arc((x, y), (r, r), 0., TAU);
                outline.close();
                if !closed && i + 1 == points.len() {
                    break;
                }
                let (xx, yy) = points[(i + 1) % points.len()];
                let (dx, dy) = (xx - x, yy - y);
                let len = dx.hypot(dy);
                if len == 0. {
                    continue;
                }
                let (u, v) = (-dy / len * r, dx / len * r);
                outline.move_to(x - u, y - v);
                outline.line_to(xx - u, yy - v);
                outline.line_to(xx + u, yy + v);
                outline.line_to(x + u, y + v);
                outline.close();
            }
        }
        self.fill_path(&outline, color, alpha, clip)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn open_and_closed() {
        let mut p = Path::new();
        p.move_to(4., 4.);
        p.line_to(16., 4.);
        p.line_to(16., 16.);
        let mut c = Canvas::new(20, 20);
        c.stroke_path(&p, 4., Rgba::WHITE, 0.5, None);
        assert_eq!(c.pixel(10, 10).a, 0);
        assert!(matches!(c.pixel(15, 4).a, 127 | 128));
        p.close();
        c.stroke_path(&p, 4., Rgba::WHITE, 1., Some(Rect::new(0., 0., 12., 20.)));
        assert_eq!(c.pixel(10, 10).a, 255);
        assert_eq!(c.pixel(13, 13).a, 0);
    }
    #[test]
    fn curves_and_fill() {
        let mut c = Canvas::new(24, 24);
        let e = Path::ellipse((12., 12.), (10., 4.));
        c.fill_path(&e, Rgba::WHITE, 1., None);
        assert_eq!(c.pixel(12, 12).a, 255);
        assert_eq!(c.pixel(12, 6).a, 0);
        let mut p = Path::new();
        p.move_to(0., 12.);
        p.cubic_to((0., 0.), (24., 0.), (24., 12.));
        c.stroke_path(&p, 3., Rgba::WHITE, 1., None);
        assert!(c.pixel(12, 3).a > 200);
    }
}
