use web_sys::CanvasRenderingContext2d;

use crate::{geometry::{Point, Displacement}, object::{Movement, object_type::ObjectType, Hitbox, style::ToStyle}, canvas::Draw};

use super::Textbox;

impl Default for Textbox {
    fn default() -> Self {
        Textbox {
            text: String::new(),
            left_pad: 0,
            cursor: None,
            position: Point(0.0, 0.0),
            width: 20.0,
            height: 10.0,
            round_factor: 0.5,
        }
    }
}

impl Textbox {
    
    
    pub fn display_text(&self) -> &str {
        todo!()
    }
    pub fn width(&self) -> f64 {
        self.width
    }

    pub fn height(&self) -> f64 {
        self.height
    }

    fn left_pad(&self) -> usize {
        self.left_pad
    }

    fn cursor(&self) -> Option<usize> {
        self.cursor
    }

    fn text(&self) -> &str {
        &self.text
    }

    fn radius(&self) -> f64 {
        if self.width() <= self.height() {
            self.width()
        } else {
            self.height()
        }
    }

    fn round_factor(&self) -> f64 {
        self.round_factor
    }

    pub fn cursor_left(&mut self) {
        if self.cursor.is_none() {
            return;
        }

        let cursor = self.cursor.take().unwrap();
        
        self.cursor = Some(match (self.left_pad(), cursor) {
            (0, 0) => 0,
            (_, 0) => {self.left_pad -= 1; 0},
            (_, cursor) => cursor - 1
        });
    }

    pub fn cursor_right(&mut self) {
        const MAX_DISPLAY_CHARS: usize = 32;

        if self.cursor.is_none() {
            return;
        }

        let char_len = self.text.chars().count();

        let cursor = self.cursor.take().unwrap();

        let new_cursor = if char_len <= MAX_DISPLAY_CHARS {
            self.left_pad = 0;

            if cursor < char_len {
                cursor + 1
            } else /* cursor >= char_len */ {
                char_len
            }

        } else /* char_len > MAX_DISPLAY_CHARS */ {

            let max_pad = char_len - MAX_DISPLAY_CHARS;

            if self.left_pad() >= max_pad {
                self.left_pad = max_pad
            }
        
            if cursor < MAX_DISPLAY_CHARS {

                cursor + 1

            } else {
                if self.left_pad() < max_pad {
                    self.left_pad += 1;
                }

                MAX_DISPLAY_CHARS
            }
        };

        self.cursor = Some(new_cursor);
    }
}
impl Textbox {
    pub fn backspace(&mut self) -> Option<char> {
        if Some(0) == self.cursor {
            return None;
        }

        self.cursor_left();

        self.delete()
    }
    pub fn delete(&mut self) -> Option<char> {
        if self.cursor().is_none() {
            return None;
        }

        if self.text.is_empty() {
            return None;
        }

        let cursor = self.cursor().clone().unwrap();

        if self.left_pad() + cursor >= self.text().chars().count() {
            return None;
        }

        let (byte_index, _) = self.text
            .char_indices()
            .skip(self.left_pad() + cursor)
            .take(1).find(|_| true)
            .unwrap();

        Some(self.text.remove(byte_index))
    }
    pub fn insert(&mut self, input: char) -> Option<char> {
        if self.cursor().is_none() {
            return Some(input);
        }

        if self.text.is_empty() {
            self.text.push(input);
        } else {
            let cursor = self.cursor().clone().unwrap();

            let position_data = self.text()
                .char_indices()
                .skip(self.left_pad() + cursor)
                .take(1).find_map(|(index, _)| Some(index));

            if let Some(byte_index) = position_data {
                
                self.text.insert(byte_index, input);
            
            } else {

                self.text.push(input);

            }
        }

        self.cursor_right();

        None
    }
}
impl Movement for Textbox {
    fn anchor_position(&self) -> Point {
        self.position
    }

    fn set_position(&mut self, new_position: Point) {
        self.position = new_position;
    }

    fn shift_position(&mut self, movement: Displacement) {
        self.position = self.position + movement
    }

    fn shift_to_exit(&self, _next: &mut ObjectType) {}
}
impl Hitbox for Textbox {
    type Response = ();

    fn is_outer(&self, position: Point) -> Option<Self::Response> {
        let Point(x, y) = position;
        let Point(x_1, y_1) = self.anchor_position();
        let Point(x_2, y_2) = self.anchor_position() + Displacement(self.width(), self.height());

        let within_x = x_1 <= x && x < x_2;
        let within_y = y_1 <= y && y < y_2;

        (within_x && within_y).then_some(())
    }

    fn is_inner(&self, _position: Point) -> Option<Self::Response> {
        None
    }
}
impl Draw for Textbox {
    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        let width = self.width();
        let height = self.height();

        let Point(x, y) = self.anchor_position();

        const ROUND_FACTOR_ADJ: f64 = 0.5;
        let radius = self.radius() * self.round_factor() * ROUND_FACTOR_ADJ;

        // Code generated by ChatGPT 4.0
        // Simply traces the outer-edge.
        // Whether it is filled or an outline is up to you after this call.
        //
        // The ctx settings, such as stroke style, need to be set beforehand 
        let trace_edge = || {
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

        let style = self.to_style();

        // fill icon background
        {
            ctx.set_fill_style(&style.fill_color().into());
            trace_edge();
            ctx.fill();
        }

        // draw outline
        {
            ctx.set_stroke_style(&style.outline_color().into());
            ctx.set_line_width(1.0);
            trace_edge();
            ctx.stroke();
        }

        /* If you see this and don't know what this is, then delete this comment
        // write text
        {   
            let Point(x, y) = Point(x, y) + Displacement(self.size() * 0.5, self.size() * 0.5);
            ctx.move_to(x, y);
            ctx.set_font(&style.font_style());
            ctx.set_fill_style(&style.symbol_color().into());
            ctx.set_text_align("center");
            ctx.set_text_baseline("middle");
            _ = ctx.fill_text(self.text(), x, y);
        }
        If you see this and don't know what this is, then delete this comment */
    }
}