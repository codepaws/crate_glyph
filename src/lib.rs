//! # glyph — the glyph-provider contract
//!
//! First-principles type/trait definitions for a *stroke* (vector) font stack.
//! **Zero dependencies** (std only), serde-free, and **domain-blind**: this crate
//! knows only glyphs, strokes, and metrics. It names no consuming application.
//!
//! This is the engine-vs-content seam. A *provider* (a concrete font) depends on
//! this contract; a *consumer* (a text-layout or graphics engine) also depends on
//! this contract. Neither ever depends on the other — they rendezvous here.
//!
//! ```text
//! glyph       contract: Point, Glyph, FontMetrics, GlyphProvider   (no deps)
//!    ↑ depends on
//! provider    a concrete font decoded into the contract            (deps: glyph only)
//!    ↑ depends on
//! consumer    a text-layout / graphics engine                      (deps: glyph only)
//! ```

/// An integer coordinate in **glyph (font) units**, `y`-up (positive `y` is up).
///
/// The font stack defines its own minimal point so it pulls in no geometry crate.
/// A consumer converts to its own point type when it scales/draws (typically
/// `pixel = point_size / units_per_em * unit`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    /// Construct a point from raw glyph-unit coordinates.
    pub const fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }
}

/// A single decoded glyph: pen-down strokes plus the pen advance.
///
/// Each inner `Vec<Point>` is one **pen-down polyline** (a stroke): the pen drops at
/// the first point, draws straight segments through the rest, then lifts. There is no
/// fill — this is a stroke font, so the outline *is* the path the pen travels.
///
/// The left side-bearing is already folded into the stroke coordinates; [`advance`]
/// is only the pen step to the origin of the next glyph.
///
/// [`advance`]: Glyph::advance
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Glyph {
    /// One inner `Vec` per pen-down stroke.
    pub strokes: Vec<Vec<Point>>,
    /// Pen step (in glyph units) from this glyph's origin to the next glyph's origin.
    pub advance: i32,
}

/// Font-wide metrics, so a consumer can scale *any* provider to a requested point size.
///
/// All values are in the provider's own glyph units; the consumer normalizes by
/// [`units_per_em`]. Vertical values are baseline-relative (`y`-up): [`ascent`] is
/// positive (above the baseline), [`descent`] is negative (below it).
///
/// [`units_per_em`]: FontMetrics::units_per_em
/// [`ascent`]: FontMetrics::ascent
/// [`descent`]: FontMetrics::descent
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct FontMetrics {
    /// The em square, in glyph units. Consumer scale factor = `point_size / units_per_em`.
    pub units_per_em: i32,
    /// Distance from baseline to the top of the text zone (positive).
    pub ascent: i32,
    /// Distance from baseline to the bottom of the text zone (negative).
    pub descent: i32,
    /// Extra spacing added between lines, beyond `ascent - descent` (non-negative).
    pub line_gap: i32,
}

/// A source of glyphs: maps a `char` to its stroke geometry, and reports font-wide metrics.
///
/// `glyph` returns `None` when the codepoint is **absent from this provider** — including
/// codepoints that the provider maps to its `.notdef` (no real glyph). The missing-glyph
/// *fallback policy* (substitute box, skip, query another provider) is the consumer's concern.
pub trait GlyphProvider {
    /// Decode the glyph for `c`, or `None` if this provider has no real glyph for it.
    fn glyph(&self, c: char) -> Option<Glyph>;
    /// Font-wide metrics for scaling this provider to a point size.
    fn metrics(&self) -> FontMetrics;
}
