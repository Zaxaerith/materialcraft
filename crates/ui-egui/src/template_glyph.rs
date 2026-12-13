//! The pictures of template cards whose graphs make no material to show on a sphere, drawn in the theme's ink

use craft_ui::primitives::{ContentPainterCx, StrokeWidth};
use egui::{CornerRadius, Pos2, Rect, Stroke, StrokeKind, pos2, vec2};

/// The share of the card's picture the glyph spans
const GLYPH_SHARE: f32 = 0.6;
/// The corner radius of a glyph's boxes, as a share of the glyph's side
const CORNER_SHARE: f32 = 0.08;
/// The points a wave or curve is drawn through
const CURVE_STEPS: usize = 24;

/// What a template's card shows in place of a rendered material
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TemplateGlyph {
    /// An image box, an arrow, and the changed image
    Filter,
    /// The filter's boxes with the baked maps stacked under its input
    BakedFilter,
    /// A box holding a wave: an image made from nothing
    Generator,
    /// A wide frame with a horizon and a sun
    Panorama,
    /// A frame holding a rising curve: a value worked out from inputs
    Function,
}

impl TemplateGlyph {
    /// Draw the glyph centred in `rect`
    pub(crate) fn paint(self, cx: &ContentPainterCx<'_>, rect: Rect) {
        let side = rect.width().min(rect.height()) * GLYPH_SHARE;
        let room = Rect::from_center_size(rect.center(), vec2(side, side));
        let stroke = Stroke::new(cx.stroke_width(StrokeWidth::Medium), cx.ink());
        let corner = CornerRadius::same((side * CORNER_SHARE).round().clamp(0.0, f32::from(u8::MAX)) as u8);
        let painter = &cx.painter;
        match self {
            TemplateGlyph::Filter | TemplateGlyph::BakedFilter => {
                let box_side = side * 0.36;
                let middle = room.center().y;
                let input = Rect::from_center_size(pos2(room.left() + box_side / 2.0, middle), vec2(box_side, box_side));
                let output = Rect::from_center_size(pos2(room.right() - box_side / 2.0, middle), vec2(box_side, box_side));
                painter.rect_stroke(input, corner, stroke, StrokeKind::Inside);
                painter.rect_stroke(output, corner, stroke, StrokeKind::Inside);
                // The changed image is shaded half way, so the two boxes differ without color
                let shaded = Rect::from_min_max(pos2(output.left(), output.center().y), output.max);
                painter.rect_filled(shaded.shrink(stroke.width), CornerRadius::ZERO, cx.ink().gamma_multiply(0.5));
                arrow(painter, pos2(input.right() + side * 0.06, middle), pos2(output.left() - side * 0.06, middle), stroke);
                if self == TemplateGlyph::BakedFilter {
                    let map_side = box_side * 0.3;
                    for index in 0..3 {
                        let left = input.left() + index as f32 * (map_side + map_side * 0.25);
                        let map = Rect::from_min_size(pos2(left, input.bottom() + side * 0.08), vec2(map_side, map_side));
                        painter.rect_stroke(map, CornerRadius::ZERO, stroke, StrokeKind::Inside);
                    }
                }
            }
            TemplateGlyph::Generator => {
                painter.rect_stroke(room, corner, stroke, StrokeKind::Inside);
                let inner = room.shrink(side * 0.15);
                let wave: Vec<Pos2> = (0..=CURVE_STEPS)
                    .map(|step| {
                        let t = step as f32 / CURVE_STEPS as f32;
                        let phase = t * std::f32::consts::TAU * 1.5;
                        pos2(inner.left() + t * inner.width(), inner.center().y - phase.sin() * inner.height() * 0.3)
                    })
                    .collect();
                painter.line(wave, stroke);
            }
            TemplateGlyph::Panorama => {
                let frame = Rect::from_center_size(room.center(), vec2(side, side / 2.0));
                painter.rect_stroke(frame, corner, stroke, StrokeKind::Inside);
                let horizon = frame.top() + frame.height() * 0.65;
                painter.line_segment([pos2(frame.left(), horizon), pos2(frame.right(), horizon)], stroke);
                painter.circle_stroke(pos2(frame.left() + frame.width() * 0.7, frame.top() + frame.height() * 0.35), frame.height() * 0.14, stroke);
            }
            TemplateGlyph::Function => {
                painter.rect_stroke(room, corner, stroke, StrokeKind::Inside);
                let inner = room.shrink(side * 0.18);
                let curve: Vec<Pos2> = (0..=CURVE_STEPS)
                    .map(|step| {
                        let t = step as f32 / CURVE_STEPS as f32;
                        pos2(inner.left() + t * inner.width(), inner.bottom() - t * t * inner.height())
                    })
                    .collect();
                painter.line(curve, stroke);
            }
        }
    }
}

/// A line from `from` to `to` with a head at `to`
fn arrow(painter: &egui::Painter, from: Pos2, to: Pos2, stroke: Stroke) {
    painter.line_segment([from, to], stroke);
    let head = (to - from).normalized() * (to - from).length().min(stroke.width * 4.0);
    let across = vec2(-head.y, head.x) * 0.6;
    painter.line_segment([to, to - head + across], stroke);
    painter.line_segment([to, to - head - across], stroke);
}
