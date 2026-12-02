//! Shapes, wide lines and triangles on a `DrawTarget`, in any of the three inks.
//!
//! embedded-graphics draws each primitive natively. Grey has no colour of its
//! own on a 1-bit panel, so a grey shape is the same primitive's points painted
//! by parity: ink on one checkerboard, background on the other, which is what
//! `fill_rect_dither` paints for a rectangle.

use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{
    ContainsPoint, CornerRadii, Line, PrimitiveStyle, PrimitiveStyleBuilder, RoundedRectangle,
    StrokeAlignment, StyledDrawable, Triangle,
};

use xpui::host::{Ink, Shape};
use xpui::{Point, Rect};

use crate::backend::Backend;
use crate::clip::{EgPoint, to_eg_rect, with_clip};

/// The outline `shape` follows inside `rect`, inset by `by` on every side.
///
/// A rounded rect with no radius is the rect itself, so one type covers
/// every shape.
fn outline(rect: Rect, shape: Shape, by: i32) -> RoundedRectangle {
    let (area, radius) = shape.fit(rect);
    let inner = Rect::new(
        area.x() + by,
        area.y() + by,
        (area.width() - 2 * by).max(0),
        (area.height() - 2 * by).max(0),
    );
    let radius = (radius - by).max(0) as u32;
    RoundedRectangle::new(
        to_eg_rect(inner),
        CornerRadii::new(Size::new(radius, radius)),
    )
}

/// Whether `point` takes ink in a grey fill: parity 1, the one
/// `fill_rect_dither(rect, true)` inks.
fn grey_inks(point: EgPoint) -> bool {
    (point.x as u32).wrapping_add(point.y as u32) % 2 == 1
}

impl<D: DrawTarget> Backend<D> {
    /// The colour a solid ink paints with; grey has none.
    fn solid(&self, ink: Ink) -> D::Color {
        match ink {
            Ink::White => self.palette.background,
            Ink::Black | Ink::Grey => self.palette.ink,
        }
    }

    /// Draws `primitive` in `style`, unless the clip misses `bounds`.
    fn draw_styled<P>(&self, primitive: &P, style: PrimitiveStyle<D::Color>, bounds: Rect)
    where
        P: StyledDrawable<PrimitiveStyle<D::Color>, Color = D::Color>,
    {
        self.frame.with(|frame| {
            if self.intersects_clip(frame, bounds) {
                with_clip!(frame, |target| primitive.draw_styled(&style, target));
            }
        });
    }

    /// Paints the points `inside` picks from `bounds` in the grey checkerboard.
    fn grey(&self, bounds: Rect, inside: impl Fn(EgPoint) -> bool) {
        let (ink, paper) = (self.palette.ink, self.palette.background);
        self.frame.with(|frame| {
            if !self.intersects_clip(frame, bounds) {
                return;
            }
            let pixels = to_eg_rect(bounds)
                .points()
                .filter(|point| inside(*point))
                .map(|point| Pixel(point, if grey_inks(point) { ink } else { paper }));
            with_clip!(frame, |target| target.draw_iter(pixels));
        });
    }

    /// Fills or strokes `shape`: a stroke of `None` fills it.
    pub(crate) fn paint_shape(&self, rect: Rect, shape: Shape, stroke: Option<i32>, ink: Ink) {
        let outer = outline(rect, shape, 0);
        if ink == Ink::Grey {
            let inner = stroke.map(|width| outline(rect, shape, width.max(1)));
            return self.grey(rect, |point| {
                outer.contains(point) && !inner.is_some_and(|inner| inner.contains(point))
            });
        }
        let style = match stroke {
            None => PrimitiveStyle::with_fill(self.solid(ink)),
            Some(width) => PrimitiveStyleBuilder::new()
                .stroke_color(self.solid(ink))
                .stroke_width(width.max(1) as u32)
                .stroke_alignment(StrokeAlignment::Inside)
                .build(),
        };
        self.draw_styled(&outer, style, rect);
    }

    /// A line `width` pixels wide, in ink.
    pub(crate) fn wide_line(&self, from: Point, to: Point, width: i32, ink: Ink) {
        let width = width.max(1);
        let line = Line::new(EgPoint::new(from.x, from.y), EgPoint::new(to.x, to.y));
        let bounds = Rect::new(
            from.x.min(to.x) - width,
            from.y.min(to.y) - width,
            (from.x - to.x).abs() + 2 * width,
            (from.y - to.y).abs() + 2 * width,
        );
        let style = PrimitiveStyle::with_stroke(self.solid(ink), width as u32);
        if ink != Ink::Grey {
            return self.draw_styled(&line, style, bounds);
        }
        // The line's own pixels, each in the checkerboard's ink or paper.
        let (on, paper) = (self.palette.ink, self.palette.background);
        self.frame.with(|frame| {
            if !self.intersects_clip(frame, bounds) {
                return;
            }
            let pixels = line
                .into_styled(style)
                .pixels()
                .map(|Pixel(point, _)| Pixel(point, if grey_inks(point) { on } else { paper }));
            with_clip!(frame, |target| target.draw_iter(pixels));
        });
    }

    /// A filled triangle in `ink`.
    pub(crate) fn triangle(&self, a: Point, b: Point, c: Point, ink: Ink) {
        let eg = |p: Point| EgPoint::new(p.x, p.y);
        let triangle = Triangle::new(eg(a), eg(b), eg(c));
        let left = a.x.min(b.x).min(c.x);
        let top = a.y.min(b.y).min(c.y);
        let bounds = Rect::new(
            left,
            top,
            a.x.max(b.x).max(c.x) - left + 1,
            a.y.max(b.y).max(c.y) - top + 1,
        );
        if ink == Ink::Grey {
            return self.grey(bounds, |point| triangle.contains(point));
        }
        let style = PrimitiveStyle::with_fill(self.solid(ink));
        self.draw_styled(&triangle, style, bounds);
    }
}
