//! Visual layout for a single horizontal FTE line backed by an OpenType font.
use super::{EvalParameters, Font, FontSet, GlyphSource};
use crate::context::RenderContext;
use crate::string::WStr;
use harfrust::{Buffer, BufferFlags, Direction, ShaperFont};
use ruffle_render::transform::Transform;
use swf::Twips;
use unicode_bidi::{Level, utf16::ParagraphBidiInfo};

struct PositionedGlyph {
    id: ttf_parser::GlyphId,
    character: char,
    x: Twips,
    y: Twips,
}

#[derive(gc_arena::Collect)]
#[collect(no_drop)]
pub(crate) struct ShapedLine<'gc> {
    #[collect(require_static)]
    glyphs: Vec<PositionedGlyph>,
    font: Font<'gc>,
    #[collect(require_static)]
    params: EvalParameters,
    #[collect(require_static)]
    pub width: Twips,
}

fn runs(text: &[u16], level: i32) -> Vec<(std::ops::Range<usize>, Direction)> {
    // FTE supplies an explicit paragraph direction, even for Latin-leading RTL.
    let base = if level & 1 == 1 {
        Level::rtl()
    } else {
        Level::ltr()
    };
    let bidi = ParagraphBidiInfo::new(text, Some(base));
    let (levels, ranges) = bidi.visual_runs(0..text.len());
    ranges
        .into_iter()
        .map(|range| {
            let direction = if levels[range.start].is_rtl() {
                Direction::RightToLeft
            } else {
                Direction::LeftToRight
            };
            (range, direction)
        })
        .collect()
}

impl<'gc> ShapedLine<'gc> {
    pub fn new(
        text: &WStr,
        level: i32,
        fonts: FontSet<'gc>,
        params: EvalParameters,
    ) -> Option<Self> {
        // FTE includes the line terminator in rawTextLength. It must not be
        // sent to the shaper as a missing glyph or consume any advance.
        let text = text.trim_end_matches(|c: u16| matches!(c, 10 | 13 | 0x2028 | 0x2029));
        if text.is_empty() || text.contains(b'\t') || params.letter_spacing != Twips::ZERO {
            return None;
        }
        let units: Vec<_> = text.iter().collect();
        let visual = runs(&units, level);
        if level & 1 == 0 && visual.iter().all(|(_, d)| *d == Direction::LeftToRight) {
            return None;
        }
        for font in std::iter::once(fonts.main_font()).chain(fonts.fallback_fonts().iter().copied())
        {
            let GlyphSource::FontFace { face, .. } = &font.0.glyphs else {
                continue;
            };
            let Some(source) = face.shaping_font() else {
                continue;
            };
            let shaper = ShaperFont::new(source).with_scale(params.height.get());
            let mut glyphs = Vec::new();
            let mut width = Twips::ZERO;
            for (range, direction) in &visual {
                let mut buffer = Buffer::new();
                buffer.set_direction(*direction);
                buffer.set_flags(BufferFlags::REMOVE_DEFAULT_IGNORABLES);
                for (index, c) in text[range.clone()].char_indices() {
                    buffer.push(c.ok()? as u32, (index + range.start) as u32);
                }
                buffer.guess_segment_properties();
                harfrust::shape(&shaper, &mut buffer, Default::default()).ok()?;
                for (info, pos) in buffer.glyph_infos().iter().zip(buffer.glyph_positions()) {
                    glyphs.push(PositionedGlyph {
                        id: ttf_parser::GlyphId(info.glyph_id.try_into().ok()?),
                        character: text[info.cluster as usize..].chars().next()?.ok()?,
                        x: width + Twips::new(pos.x_offset),
                        y: face.metrics().ascent(params.height) - Twips::new(pos.y_offset),
                    });
                    width += Twips::new(pos.x_advance);
                }
            }
            // Fall back to the original layout if no face covers the entire line.
            if glyphs.iter().all(|g| g.id.0 != 0) {
                return Some(Self {
                    glyphs,
                    width,
                    font,
                    params,
                });
            }
        }
        None
    }

    pub fn render(&self, context: &mut RenderContext<'_, '_>) {
        let GlyphSource::FontFace { face, .. } = &self.font.0.glyphs else {
            return;
        };
        let mut transform = Transform::default();
        transform.color_transform.set_mult_color(self.params.color);
        let scale = self.params.height.get() as f32 / face.metrics().scale;
        transform.matrix.a = scale;
        transform.matrix.d = scale;
        for g in &self.glyphs {
            if let Some(glyph) = face.glyph_by_id(g.id, g.character) {
                transform.matrix.tx = g.x;
                transform.matrix.ty = g.y;
                context.transform_stack.push(&transform);
                glyph.render(context);
                context.transform_stack.pop();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Project run boundaries onto logical UTF-16 offsets. HarfRust handles
    // glyph order inside each run, including surrogate pairs and marks.
    fn visual_runs(text: &str, level: i32) -> Vec<(String, Direction)> {
        let units: Vec<_> = text.encode_utf16().collect();
        runs(&units, level)
            .into_iter()
            .map(|(range, direction)| (String::from_utf16(&units[range]).unwrap(), direction))
            .collect()
    }

    #[test]
    fn paragraph_level_overrides_latin_prefix() {
        use Direction::{LeftToRight as Ltr, RightToLeft as Rtl};
        let text = "Ali مرحبا B.";
        assert_eq!(
            visual_runs(text, 0),
            [
                ("Ali ".into(), Ltr),
                ("مرحبا".into(), Rtl),
                (" B.".into(), Ltr)
            ]
        );
        assert_eq!(
            visual_runs(text, 1),
            [
                (".".into(), Rtl),
                ("B".into(), Ltr),
                (" مرحبا ".into(), Rtl),
                ("Ali".into(), Ltr)
            ]
        );
        assert_eq!(visual_runs(text, 1), visual_runs(text, 5));
        assert_eq!(visual_runs(text, 0), visual_runs(text, 2));
    }

    #[test]
    fn rtl_preserves_isolated_identifier_and_utf16_pairs() {
        let runs = visual_runs("A 😀 سَلَام \u{2066}SKU-42\u{2069} ١٢", 1);
        assert!(
            runs.iter()
                .any(|(s, d)| s == "SKU-42" && *d == Direction::LeftToRight)
        );
        assert!(
            runs.iter()
                .any(|(s, d)| s.contains("سَلَام") && *d == Direction::RightToLeft)
        );
        assert!(
            runs.iter()
                .any(|(s, d)| s == "١٢" && *d == Direction::LeftToRight)
        );
    }
}
