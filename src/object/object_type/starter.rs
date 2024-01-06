use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::{object::{Hitbox, Object, id::Id, Movement, NOTCH_PAD, NOTCH_WIDTH, NOTCH_HEIGHT, style::ToStyle, interactables::Lock, Lockable}, geometry::{Point, Displacement}, canvas::Draw};

use super::ObjectType;

/// The block for starting a parse stream.
/// 
/// The `position` is the bottom-left corner of the parent-block.
pub struct Starter {
    id: usize,
    position: Point,
    inner: Vec<ObjectType>,
    state_lock: Lock,
}
impl Starter {
    pub const STARTER_HEIGHT: f64 = 30.0;

    pub fn new(id: Id) -> Starter {
        let id = id.unwrap();

        Starter {
            id,
            // BOTTOM-LEFT
            position: Point(0.0, Self::STARTER_HEIGHT),
            inner: vec![],
            state_lock: Lock::default()
        }
    }
}
impl Starter {
    fn shift_first_to_exit(&mut self) {

        let height = self.to_style().height();

        if self.inner.is_empty() {
            return
        }

        let anchor = self.anchor_position();

        use ObjectType::*;
        match self.inner.first_mut().unwrap() {
            Starter(starter) => starter.set_position(anchor + Displacement(0.0, height)),
            obj => obj.set_position(anchor),
        }

    }

    fn refresh_positions(&mut self) {
        if self.inner.is_empty() {
            return
        }

        self.shift_first_to_exit();

        let mut prev: Option<&mut ObjectType> = None;
        for next in self.inner.iter_mut() {
            if let Some(prev) = prev {
                prev.shift_to_exit(next);
            }
            prev = Some(next);
        }
    }
}
impl Hitbox for Starter {
    fn is_outer(&self, position: Point) -> Option<Id> {
        let style = self.to_style();

        let Point(x, y) = position;

        let Point(x_1, y_1) = self.position + Displacement(0.0, -style.height());
        let Point(x_2, y_2) = self.position + Displacement(style.width(), 0.0);

        let within_x = x_1 <= x && x < x_2;
        let within_y = y_1 <= y && y < y_2;

        if within_x && within_y {
            Some(unsafe{ self.id() })
        } else {
            None
        }
    }

    fn is_inner(&self, position: Point) -> Option<Id> {
        self.inner
            .iter()
            .find_map(|obj| {
                
                obj.is_hit(position)
            
            })
    }
}
impl Movement for Starter {
    fn anchor_position(&self) -> Point {
        self.position
    }

    fn set_position(&mut self, new_position: Point) {
        let displacement = Displacement::from((self.position, new_position));
        self.position = new_position;

        self.inner
            .iter_mut()
            .for_each(|obj| obj.shift_position(displacement));
    }

    fn shift_position(&mut self, movement: Displacement) {
        self.position = self.position + movement;
        
        self.inner
            .iter_mut()
            .for_each(|obj| obj.shift_position(movement));
    }

    fn shift_to_exit(&self, next: &mut ObjectType) {
        let style = self.to_style();

        use ObjectType::*;
        match next {
            Starter(obj) => obj.set_position(self.anchor_position() + Displacement(0.0, style.height())),
            obj => obj.set_position(self.anchor_position()),
        }
    }
}
impl Draw for Starter {
    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        let style = self.to_style();

        let Point(x, y) = self.position;

        let verticies = [
            (x,                                                                 y), // BOTTOM-LEFT
            
            (x + NOTCH_PAD,                                                     y),                // >>
            (x + NOTCH_PAD,                                                     y + NOTCH_HEIGHT), // Exit Notch
            (x + NOTCH_PAD + NOTCH_WIDTH,                                       y + NOTCH_HEIGHT), // 
            (x + NOTCH_PAD + NOTCH_WIDTH,                                       y),                // >>
            
            (x + style.width(),                                                 y), // BOTTOM-RIGHT
            
            (x + style.width(),                                                 y - style.height()), // TOP-RIGHT
            
            (x,                                                                 y - style.height()), // TOP-LEFT
        ];

        // Draw base component
        {
            ctx.begin_path();
            
            let starter_color = "#00ffff";
            ctx.set_line_width(0.0);
            ctx.set_fill_style(&JsValue::from(starter_color));
            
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

        self.inner
            .iter()
            .for_each(|obj| obj.draw(ctx));

    }
}
impl Lockable for Starter {
    fn parent_locked(&self) -> Option<Id> {
        if self.state_lock.master() || self.state_lock.personal() {
            Some(unsafe{ self.id() })
        } else {
            None
        }
    }

    fn child_locked(&self) -> Option<Id> {
        self.inner.iter().find_map(|obj| obj.has_locked())
    }

    fn lock_personal(&mut self) {
        self.state_lock.lock_personal();

        self.inner
            .iter_mut()
            .for_each(|obj| obj.lock_master())
    }

    fn unlock_personal(&mut self) {
        self.state_lock.unlock_personal();

        self.inner
            .iter_mut()
            .for_each(|obj| obj.unlock_master())
    }

    fn lock_master(&mut self) {
        self.state_lock.lock_master();

        self.inner
            .iter_mut()
            .for_each(|obj| obj.lock_master())
    }

    fn unlock_master(&mut self) {
        self.state_lock.unlock_master();

        if self.state_lock.personal() {
            return
        }

        self.inner
            .iter_mut()
            .for_each(|obj| obj.unlock_master())
    }
}
impl Object for Starter {
    unsafe fn id(&self) -> Id {
        unsafe{ Id::new(self.id) }
    }

    fn is_child_id(&self, id: &Id) -> bool {
        let found_child = self.inner
            .iter()
            .find(|obj| obj.is_parent_id(id));

        if found_child.is_some() {
            true
        } else {
            self.inner
                .iter()
                .find(|obj| obj.is_child_id(id))
                .is_some()
        }
    }

    fn insert_into(&mut self, object: ObjectType, position: Point) -> Option<ObjectType> {

        match object {
            ObjectType::Starter(_) => return Some(object),
            _ => ()
        }

        let failed_insert = if self.is_outer(position).is_some() {

            self.inner.insert(0, object);

            None

        } else /* is inner */ {

            let id = self.inner
                .iter()
                .find_map(|obj| {
                    obj.is_hit(position)
                })?;

            let found_parent_data = self.inner
                .iter_mut()
                .enumerate()
                .find(|(_, obj)| obj.is_parent_id(&id));

            if found_parent_data.is_none() {

                let found_child_data = self.inner
                    .iter_mut()
                    .enumerate()
                    .find(|(_index, obj)| obj.is_child_id(&id));

                if found_child_data.is_none() {
                    return Some(object);
                }

                let (index, child) = found_child_data.unwrap();
                use ObjectType::*;
                let failed_insert = match child {
                    Starter(_) => Some(object),
                    Group(group) => group.insert_into(object, position),
                    _ => {
                        self.inner.insert(index + 1, object);
                        None
                    },
                };

                return failed_insert;

            } else /* some parent data */ {
                let (parent_index, parent) = found_parent_data.unwrap();
                let insert_object = match parent {
                    ObjectType::Group(group) if group.within_upper(position) || group.within_side(position) => {
                        group.insert_into(object, position)?
                    },
                    _ => object
                };

                self.inner.insert(parent_index + 1, insert_object);
                
                None
            }

        };

        self.refresh_positions();

        failed_insert
    }

    fn retrieve(&mut self, id: Id) -> Option<ObjectType> {
        if self.is_parent_id(&id) {
            return None;
        }

        let found_parent_index = self.inner
            .iter()
            .enumerate()
            .find_map(|(index, obj)| {
                if obj.is_parent_id(&id) {
                    Some(index)
                } else {
                    None
                }
            });

        let retrieved = match found_parent_index {
            Some(index) => Some(self.inner.remove(index)),
            None => {
                
                let found_object_index = self.inner
                    .iter_mut()
                    .enumerate()
                    .find_map(|(index, obj)| {
                        if obj.is_child_id(&id) {
                            Some(index)
                        } else {
                            None
                        }
                    })?;

                self.inner[found_object_index].retrieve(id)

            },
        };

        self.refresh_positions();

        retrieved

    }
}