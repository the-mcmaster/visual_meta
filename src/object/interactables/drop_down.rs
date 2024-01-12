use std::mem;

use proc_macro2::Delimiter;
use web_sys::CanvasRenderingContext2d;

use crate::{object::{Hitbox, Movement, object_type::ObjectType, style::ToStyle}, geometry::{Point, Displacement}, canvas::Draw};

use super::{DropDown, FromIndex, AsIndex};

impl<T: Clone + FromIndex + AsIndex> DropDown<T> {
    pub fn size(&self) -> f64 {
        self.size
    }

    pub fn set_size(&mut self, size: f64) {
        self.size = size
    }

    pub fn is_expanded(&self) -> bool {
        self.expand
    }

    pub fn vairants(&self) -> usize {
        mem::variant_count::<T>()
    }

    pub fn selected(&self) -> T {
        self.selected.clone()
    }

    fn inner_anchor(&self) -> Point {
        let outer_height = self.to_style().outer_height();
        self.anchor_position() + Displacement(0.0, outer_height)
    }

    /// Gives "best-fit" index for an internal option at the position 
    /// and returns `None` if nothing was selected. Also, this ignores
    /// left and right
    pub fn inner_index(&self, position: Point) -> Option<usize> {
        let style = self.to_style();

        let Point(_, inner_anchor_y) = self.inner_anchor();
        let Point(_x, y) = position;

        let option_height = style.option_height();
        let within_vertical = |index: usize| {
            let to_sector_anchor_y = option_height * (index as f64);
            let y_1 = inner_anchor_y + to_sector_anchor_y;
            let y_2 = y_1 + option_height;

            y_1 <= y && y < y_2

        };

        let inner_bottom_y = inner_anchor_y + style.inner_height();

        if y < inner_anchor_y || inner_bottom_y <= y {

            gloo_console::log!("Oh nooo... :(");

            None

        } else /* within the inside */ {

            (0..self.vairants()).into_iter().find(|index| within_vertical(*index))
                .map(|var| {
                    gloo_console::log!(format!("selected index {var}?"));

                    var
                })

        }
    }

    /// Switches the option list on/off
    fn toggle_options(&mut self) {
        self.expand = !self.expand
    }

    /// Hides the options list.
    pub fn hide_options(&mut self) {
        self.expand = false;
    }

    /// By default, if the position is a "miss", then default behavior is 
    /// hiding the options.
    pub fn action(&mut self, position: Point) {
        if self.is_outer(position).is_some() {
            
            self.toggle_options()

        } else if self.is_inner(position).is_some() {
            if let Some(option_index) = self.inner_index(position) {

                self.selected = T::from_index(option_index);

            } else {
                gloo_console::warn!("Somehow hit inner without selecting an option?");
                
                self.hide_options()

            }
        } else {

            self.hide_options()

        }
    }
}

impl<T: Clone + FromIndex + AsIndex> Movement for DropDown<T> {
    fn anchor_position(&self) -> Point {
        self.position
    }

    fn set_position(&mut self, new_position: Point) {
        self.position = new_position;
    }

    fn shift_position(&mut self, movement: Displacement) {
        self.position = self.position + movement;
    }

    fn shift_to_exit(&self, _next: &mut ObjectType) {}
}

impl<T: Clone + FromIndex + AsIndex> Hitbox for DropDown<T> {
    type Response = ();

    fn is_outer(&self, position: Point) -> Option<Self::Response> {
        let style = self.to_style();
        let Point(x, y) = position;
        let Point(x_1, y_1) = self.anchor_position();
        let Point(x_2, y_2) = self.anchor_position() + Displacement(style.width(), style.outer_height());

        let within_x = x_1 <= x && x < x_2;
        let within_y = y_1 <= y && y < y_2;

        (within_x && within_y).then_some(())
    }

    /// ## Panic!
    /// This function will panic if the generic type is not an enum.
    fn is_inner(&self, position: Point) -> Option<Self::Response> {
        let style = self.to_style();
        let anchor = self.anchor_position();

        let Point(x, y) = position;
        let Point(x_1, y_1) = anchor + Displacement(0.0, style.outer_height());
        let Point(x_2, y_2) = anchor + Displacement(style.width(), style.total_height());

        let within_x = x_1 <= x && x < x_2;
        let within_y = y_1 <= y && y < y_2;

        (within_x && within_y).then_some(())
    }
}

impl DropDown<Delimiter> {
    fn trace_outline_expanded(&self, ctx: &CanvasRenderingContext2d) {
        let style = self.to_style();
        let width = style.width();
        let height = style.outer_height();

        let Point(x, y) = self.anchor_position();

        const ROUND_FACTOR_ADJ: f64 = 0.25;
        let radius = self.size() * ROUND_FACTOR_ADJ;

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
        let radius = self.size() * ROUND_FACTOR_ADJ;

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
        let radius = self.size() * ROUND_FACTOR_ADJ;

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

        // draw outer outline
        {
            ctx.set_stroke_style(&style.outline_color().into());
            ctx.set_line_width(1.0);
            trace_outer(ctx);
            ctx.stroke();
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

                    {
                        ctx.set_fill_style(&font_colors[index].into());
                        ctx.move_to((x_1+x_2)/2.0, (y_1+y_2)/2.0);
                        ctx.set_text_align("center");
                        ctx.set_text_baseline("middle");
                        let option_text = {
                            use Delimiter::*;
                            match Delimiter::from_index(index) {
                                Brace => "{ ... }",
                                Bracket => "[ ... ]",
                                Parenthesis => "( ... )",
                                None => "  ...  ",
                            }
                        };
                        _ = ctx.fill_text(option_text, (x_1+x_2)/2.0, (y_1+y_2)/2.0);
                    }
                })
        }

        // write outer text
        {
            let selected = style.to_string();

            let Point(x, y) = self.anchor_position() + style.to_outer_text();
            ctx.move_to(x, y);
            ctx.set_font(&style.font_style());
            ctx.set_fill_style(&style.outer_font_color().into());
            ctx.set_text_align("left");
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
            size: 8.0,
            position: Point(0.0, 0.0),
            expand: false,
        }
    }
}