use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::{
    object::{
        NOTCH_PAD, 
        NOTCH_WIDTH, 
        NOTCH_HEIGHT, 
        object_type::Group, 
        style::ToStyle
    }, 
    geometry::Point, 
    canvas::Draw
};

impl Draw for Group {
    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        let style = self.to_style();
        
        let upper_width = style.upper_width();
        let side_width = style.side_width();
        let lower_width = style.lower_width();

        let upper_height = style.upper_height();
        let inner_height = style.inner_height();
        let lower_height = style.lower_height();
        let outer_height = upper_height + inner_height + lower_height;

        let Point(x, y) = self.position;

        let verticies = [
            (x,                                                                 y), // TOP-LEFT
            
            (x + NOTCH_PAD,                                                     y),                // >>
            (x + NOTCH_PAD,                                                     y + NOTCH_HEIGHT), // Entrance Notch
            (x + NOTCH_PAD + NOTCH_WIDTH,                                       y + NOTCH_HEIGHT), // 
            (x + NOTCH_PAD + NOTCH_WIDTH,                                       y),                // >>
            
            (x + upper_width,                                                   y), // TOP-RIGHT
            
            (x + upper_width,                                                   y + upper_height), // Internal TOP-RIGHT

            (x + side_width + NOTCH_PAD + NOTCH_WIDTH,                          y + upper_height),                // >>
            (x + side_width + NOTCH_PAD + NOTCH_WIDTH,                          y + upper_height + NOTCH_HEIGHT), // Inner
            (x + side_width + NOTCH_PAD,                                        y + upper_height + NOTCH_HEIGHT), // Entrance Notch
            (x + side_width + NOTCH_PAD,                                        y + upper_height),                // >>

            (x + side_width,                                                    y + upper_height), // Inernal TOP-LEFT

            (x + side_width,                                                    y + upper_height + inner_height), // Internal BOTTOM-LEFT
            
            (x + side_width + NOTCH_PAD,                                        y + upper_height + inner_height),                // >>
            (x + side_width + NOTCH_PAD,                                        y + upper_height + inner_height + NOTCH_HEIGHT), // Inernal
            (x + side_width + NOTCH_PAD + NOTCH_WIDTH,                          y + upper_height + inner_height + NOTCH_HEIGHT), // Exit Notch
            (x + side_width + NOTCH_PAD + NOTCH_WIDTH,                          y + upper_height + inner_height),                // >>

            (x + lower_width,                                                   y + upper_height + inner_height), // Internal BOTTOM-RIGHT

            (x + lower_width,                                                   y + outer_height), // BOTTOM-RIGHT

            (x + NOTCH_PAD + NOTCH_WIDTH,                                       y + outer_height),                // >>
            (x + NOTCH_PAD + NOTCH_WIDTH,                                       y + outer_height + NOTCH_HEIGHT), // Exit Notch
            (x + NOTCH_PAD,                                                     y + outer_height + NOTCH_HEIGHT), // 
            (x + NOTCH_PAD,                                                     y + outer_height),                // >>

            (x,                                                                 y + outer_height), // BOTTOM-LEFT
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

        self.inner
            .iter()
            .for_each(|obj| obj.draw(ctx));

        self.state_lock.draw(ctx);
        self.delimiter.draw(ctx);
    }
}