use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::{object::{NOTCH_PAD, NOTCH_WIDTH, NOTCH_HEIGHT, object_type::Punctuation, style::ToStyle}, geometry::Point, canvas::Draw};

impl Draw for Punctuation {
    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        let style = self.to_style();
        let width = style.width();
        let height = style.height();

        let Point(x, y) = self.position;

        let verticies = [
            (x,                                                                 y), // TOP-LEFT
            
            (x + NOTCH_PAD,                                                     y),                // >>
            (x + NOTCH_PAD,                                                     y + NOTCH_HEIGHT), // Entrance Notch
            (x + NOTCH_PAD + NOTCH_WIDTH,                                       y + NOTCH_HEIGHT), // 
            (x + NOTCH_PAD + NOTCH_WIDTH,                                       y),                // >>
            
            (x + width,                                                         y), // TOP-RIGHT
            
            (x + width,                                                         y + height), // BOTTOM-RIGHT
            
            (x + NOTCH_PAD + NOTCH_WIDTH,                                       y + height),                // >>
            (x + NOTCH_PAD + NOTCH_WIDTH,                                       y + height + NOTCH_HEIGHT), // Exit Notch
            (x + NOTCH_PAD,                                                     y + height + NOTCH_HEIGHT), // 
            (x + NOTCH_PAD,                                                     y + height),                // >>

            (x,                                                                 y + height), // BOTTOM-LEFT
        ];

        // Draw base component
        {

            ctx.begin_path();
            
            ctx.set_line_width(0.0);
            ctx.set_fill_style(&JsValue::from(style.fill_color()));
            
            let first = verticies[0];
            ctx.move_to(first.0, first.1);
            for (x, y) in &verticies[1..] {
                ctx.line_to(*x, *y);
            }
            ctx.close_path();
            
            ctx.fill();

        }

        // Draw outline
        {

            ctx.begin_path();

            ctx.set_line_width(1.0);
            ctx.set_fill_style(&JsValue::from(style.outline_color()));

            let first = verticies[0];
            ctx.move_to(first.0, first.1);
            for (x, y) in &verticies[1..] {
                ctx.line_to(*x, *y);
            }
            ctx.close_path();
            ctx.stroke();
            
        }

        self.state_lock.draw(ctx);
        self.spacing.draw(ctx);
    }
}