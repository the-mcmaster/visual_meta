use js_sys::Math::min;
use proc_macro2::Delimiter;
use web_sys::CanvasRenderingContext2d;

use crate::{object::{interactables::{DropDown, FromIndex, AsIndex}, style::ToStyle, Movement}, geometry::{Point, Displacement}, canvas::Draw};

impl DropDown<Delimiter> {
    fn label_from_index(index: usize) -> String {
        use Delimiter::*;
        match Delimiter::from_index(index) {
            Brace => "{ ... }",
            Bracket => "[ ... ]",
            Parenthesis => "( ... )",
            None => "  ...  ",
        }.into()
    }

    fn trace_outline_expanded(&self, ctx: &CanvasRenderingContext2d) {
        let style = self.to_style();
        let width = style.width();
        let height = style.outer_height();

        let Point(x, y) = self.anchor_position();

        const ROUND_FACTOR_ADJ: f64 = 0.25;
        let radius = min(style.outer_height(), style.width()) * ROUND_FACTOR_ADJ;

        ctx.begin_path();
        ctx.move_to(x + radius, y);
        ctx.line_to(x + width - radius, y);
        _ = ctx.arc_to(x + width, y, x + width, y + radius, radius);
        
        ctx.line_to(x + width, y + height);
        ctx.line_to(x, y + height);

        ctx.line_to(x, y + radius);
        _ = ctx.arc_to(x, y, x + radius, y, radius);
        ctx.close_path();
    }

    fn trace_outline_compressed(&self, ctx: &CanvasRenderingContext2d) {
        let style = self.to_style();
        let width = style.width();
        let height = style.outer_height();

        let Point(x, y) = self.anchor_position();

        const ROUND_FACTOR_ADJ: f64 = 0.25;
        let radius = min(style.outer_height(), style.width()) * ROUND_FACTOR_ADJ;

        ctx.begin_path();
        ctx.move_to(x + radius, y);
        ctx.line_to(x + width - radius, y);
        _ = ctx.arc_to(x + width, y, x + width, y + radius, radius);
        ctx.line_to(x + width, y + height - radius);
        _ = ctx.arc_to(x + width, y + height, x + width - radius, y + height, radius);
        ctx.line_to(x + radius, y + height);
        _ = ctx.arc_to(x, y + height, x, y + height - radius, radius);
        ctx.line_to(x, y + radius);
        _ = ctx.arc_to(x, y, x + radius, y, radius);
        ctx.close_path();
    }
}
impl Draw for DropDown<Delimiter> {
    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        let style = self.to_style();
        let width = style.width();
        let height = style.outer_height();

        let Point(x, y) = self.anchor_position();

        const ROUND_FACTOR_ADJ: f64 = 0.25;
        let radius = min(style.outer_height(), style.width()) * ROUND_FACTOR_ADJ;

        let trace_outer = |ctx: &CanvasRenderingContext2d| if self.is_expanded() {
            self.trace_outline_expanded(ctx)
        } else {
            self.trace_outline_compressed(ctx)
        };

        let _trace_edge = || {
            ctx.begin_path();
            ctx.move_to(x + radius, y);
            ctx.line_to(x + width - radius, y);
            _ = ctx.arc_to(x + width, y, x + width, y + radius, radius);
            ctx.line_to(x + width, y + height - radius);
            _ = ctx.arc_to(x + width, y + height, x + width - radius, y + height, radius);
            ctx.line_to(x + radius, y + height);
            _ = ctx.arc_to(x, y + height, x, y + height - radius, radius);
            ctx.line_to(x, y + radius);
            _ = ctx.arc_to(x, y, x + radius, y, radius);
            ctx.close_path();
        };

        // fill outer background
        {
            ctx.set_fill_style(&style.outer_fill_color().into());
            trace_outer(ctx);
            ctx.fill();
        }

        // fill inner backgrounds
        if self.is_expanded() {
            let inner_anchor = self.inner_anchor();
            let option_height = style.option_height();
            let option_width = style.width();

            let fill_colors = style.inner_fill_colors();
            let font_colors = style.inner_text_colors();
            let indexes = 0..self.vairants();

            indexes.into_iter()
                .for_each(|index| {
                    let Point(x_1, y_1) = inner_anchor + Displacement(0.0, (index as f64) * option_height);
                    let Point(x_2, y_2) = Point(x_1, y_1) + Displacement(option_width, option_height);
                    
                    
                    // fill background
                    {
                        ctx.set_fill_style(&fill_colors[index].into());
                        ctx.begin_path();
                        ctx.move_to(x_1, y_1);
                        ctx.line_to(x_2, y_1);
                        ctx.line_to(x_2, y_2);
                        ctx.line_to(x_1, y_2);
                        ctx.close_path();
                        ctx.fill();
                    }

                    // write text
                    {
                        ctx.set_fill_style(&font_colors[index].into());
                        ctx.move_to((x_1+x_2)/2.0, (y_1+y_2)/2.0);
                        ctx.set_text_align("center");
                        ctx.set_text_baseline("middle");
                        let option_text = &Self::label_from_index(index);
                        _ = ctx.fill_text(option_text, (x_1+x_2)/2.0, (y_1+y_2)/2.0);
                    }
                })
        }

        // draw outer outline
        {
            ctx.set_stroke_style(&style.outline_color().into());
            ctx.set_line_width(1.0);
            trace_outer(ctx);
            ctx.stroke();
        }

        // write outer text
        {
            let selected = style.to_string();

            let Point(x, y) = self.anchor_position() + style.to_outer_text();
            ctx.move_to(x, y);
            ctx.set_font(&style.font_style());
            ctx.set_fill_style(&style.outer_font_color().into());
            ctx.set_text_align("center");
            ctx.set_text_baseline("middle");
            _ = ctx.fill_text(&selected, x, y);
        }

    }
}

/// # Index-to-Delimiter
/// 0 => Brace,
/// 1 => Bracket,
/// 2 => Parenthesis,
/// 3.. => None
impl FromIndex for Delimiter {
    fn from_index(index: usize) -> Self {
        use Delimiter::*;
        match index {
            0 => Brace,
            1 => Bracket,
            2 => Parenthesis,
            3.. => None
        }
    }
}

/// Brace => 0,
/// Bracket => 1,
/// Parenthesis => 2,
/// None => 3
impl AsIndex for Delimiter {
    fn as_index(&self) -> usize {
        use Delimiter::*;
        match self {
            Brace => 0,
            Bracket => 1,
            Parenthesis => 2,
            None => 3
        }
    }
}

impl Default for DropDown<Delimiter> {
    fn default() -> Self {
        use Delimiter::*;
        Self {
            selected: Brace,
            position: Point(0.0, 0.0),
            expand: false,
            width: 8.0,
            height: 8.0,
        }
    }
}