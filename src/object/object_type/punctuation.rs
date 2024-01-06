use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::{
    geometry::{Point, Displacement},
    object::{
        id::Id,
        Hitbox,
        Object,
        Movement,
        NOTCH_PAD,
        NOTCH_WIDTH,
        NOTCH_HEIGHT,
        style::ToStyle, interactables::Lock, Lockable,
    },
    canvas::Draw};

use super::ObjectType;

pub struct Punctuation {
    id: usize,
    position: Point,
    state_lock: Lock,
}

impl Punctuation {
    pub fn new(id: Id) -> Self {
        Self {
            id: id.unwrap(),
            position: Point(0.0, 0.0),
            state_lock: Lock::default(),
        }
    }
}
impl Hitbox for Punctuation {
    fn is_outer(&self, position: Point) -> Option<Id> {
        let style = self.to_style();

        let Point(x, y) = position;

        let Point(x_1, y_1) = self.position;
        let Point(x_2, y_2) = self.position + Displacement(style.width(), style.height());

        let within_x = x_1 <= x && x < x_2;
        let within_y = y_1 <= y && y < y_2;

        if within_x && within_y {
            Some(unsafe{ self.id() })
        } else {
            None
        }
    }

    fn is_inner(&self, _position: Point) -> Option<Id> {
        None
    }
}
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
            
            let fill_color = "#0000ff";
            ctx.set_line_width(0.0);
            ctx.set_fill_style(&JsValue::from(fill_color));
            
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

            let outline_color = "#000000";
            ctx.set_line_width(1.0);
            ctx.set_fill_style(&JsValue::from(outline_color));

            let first = verticies[0];
            ctx.move_to(first.0, first.1);
            for (x, y) in &verticies[1..] {
                ctx.line_to(*x, *y);
            }
            ctx.close_path();
            ctx.stroke();
            
        }
    }
}
impl Movement for Punctuation {
    fn anchor_position(&self) -> Point {
        self.position
    }

    fn set_position(&mut self, new_position: Point) {
        self.position = new_position;
    }

    fn shift_position(&mut self, movement: Displacement) {
        self.position = self.position + movement;
    }

    fn shift_to_exit(&self, next: &mut ObjectType) {
        let height = self.to_style().height();

        use ObjectType::*;
        match next {
            Starter(starter) => starter.set_position(self.position + Displacement(0.0, starter.to_style().height() + height)),
            obj => obj.set_position(self.position + Displacement(0.0, height)),
        }
    }
}
impl Lockable for Punctuation {
    fn parent_locked(&self) -> Option<Id> {
        if self.state_lock.master() || self.state_lock.personal() {
            Some(unsafe{ self.id() })
        } else {
            None
        }
    }

    fn child_locked(&self) -> Option<Id> {
        None
    }

    fn lock_personal(&mut self) {
        self.state_lock.lock_personal()
    }

    fn unlock_personal(&mut self) {
        self.state_lock.unlock_personal()
    }

    fn lock_master(&mut self) {
        self.state_lock.lock_master()
    }

    fn unlock_master(&mut self) {
        self.state_lock.unlock_master()
    }
}
impl Object for Punctuation {
    unsafe fn id(&self) -> Id {
        unsafe{ Id::new(self.id) }
    }

    fn is_child_id(&self, _id: &Id) -> bool {
        false
    }

    fn insert_into(&mut self, object: ObjectType, _position: Point) -> Option<ObjectType> {
        Some(object)
    }

    fn retrieve(&mut self, _id: Id) -> Option<ObjectType> {
        None
    }
}