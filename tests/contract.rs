//! The types/trait compile, and a tiny toy provider exercises the trait.

use glyph::{FontMetrics, Glyph, GlyphProvider, Point};

/// A minimal in-memory provider: knows a single glyph, `'I'`, a vertical bar.
struct ToyProvider;

impl GlyphProvider for ToyProvider {
    fn glyph(&self, c: char) -> Option<Glyph> {
        match c {
            'I' => Some(Glyph {
                strokes: vec![vec![Point::new(0, 0), Point::new(0, 700)]],
                advance: 200,
            }),
            _ => None,
        }
    }

    fn metrics(&self) -> FontMetrics {
        FontMetrics {
            units_per_em: 1000,
            ascent: 700,
            descent: -200,
            line_gap: 100,
        }
    }
}

#[test]
fn toy_provider_returns_known_glyph() {
    let p = ToyProvider;
    let g = p.glyph('I').expect("'I' is known");
    assert_eq!(g.strokes.len(), 1);
    assert_eq!(g.strokes[0], vec![Point::new(0, 0), Point::new(0, 700)]);
    assert_eq!(g.advance, 200);
}

#[test]
fn toy_provider_returns_none_for_unknown() {
    assert!(ToyProvider.glyph('Z').is_none());
}

#[test]
fn metrics_are_reported() {
    let m = ToyProvider.metrics();
    assert_eq!(m.units_per_em, 1000);
    assert!(m.ascent > 0 && m.descent < 0);
}

#[test]
fn point_is_y_up_and_copy() {
    let a = Point::new(3, 5);
    let b = a; // Copy
    assert_eq!(a, b);
    assert_eq!(a.y, 5);
}
