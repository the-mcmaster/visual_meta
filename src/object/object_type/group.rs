use std::slice::{Iter, IterMut};

use wasm_bindgen::JsValue;
use web_sys::CanvasRenderingContext2d;

use crate::{
    geometry::{
        Point, 
        Displacement
    },
    object::{
        Object, 
        Hitbox, 
        Movement, 
        id::Id, 
        style::ToStyle, 
        NOTCH_PAD, 
        NOTCH_WIDTH, 
        NOTCH_HEIGHT, 
        Lockable, interactables::Lock
    }, 
    canvas::Draw
};

use super::ObjectType;

pub struct Group {
    id: usize,
    position: Point,
    inner: Vec<ObjectType>,
    state_lock: Lock,
}
impl Group {
    pub fn new(id: Id) -> Self {
        let mut group = Group {
            id: id.unwrap(),
            position: Point(0.0, 0.0),
            inner: vec![],
            state_lock: Lock::default()
        };
        
        // size and position the lock correctly
        {
            let lock_size = group.to_style().state_lock_size();
            group.state_lock.set_size(lock_size);

            let state_lock_position = group.to_style().state_lock_position();
            group.state_lock.set_position(state_lock_position);
        }
        
        group
    }

    pub fn iter(&self) -> Iter<'_, ObjectType> {
        self.inner.iter()
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, ObjectType> {
        self.inner.iter_mut()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn first(&self) -> Option<&ObjectType> {
        self.inner.first()
    }

    pub fn last(&self) -> Option<&ObjectType> {
        self.inner.last()
    }
}
impl Group {

    pub fn shift_first_to_inner(&mut self) {
        let upper_height = self.to_style().upper_height();
        let side_width = self.to_style().side_width();

        if self.inner.is_empty() {
            return
        }

        let entrance_position = self.anchor_position();
        let inner_entrance_position = entrance_position + Displacement(side_width, upper_height);

        let first = self.inner.first_mut().unwrap();

        use ObjectType::*;
        match first {
            Starter(starter) => {
                let starter_displacement = Displacement(0.0, starter.to_style().height());
                starter.set_position(inner_entrance_position + starter_displacement);
            },
            obj => obj.set_position(inner_entrance_position),
        }
    }

    pub fn refresh_positions(&mut self) {
        if self.inner.is_empty() {
            return
        }

        self.shift_first_to_inner();

        let mut prev: Option<&mut ObjectType> = None;
        for next in self.iter_mut() {
            if let Some(prev) = prev {
                prev.shift_to_exit(next);
            }
            prev = Some(next);
        }
    }

    pub fn insert_index(&self, position: Point) -> usize {
        let style = self.to_style();

        let block_half = |obj: &ObjectType, base_y: &mut f64, index: usize| {
            let height = match obj {
                ObjectType::Starter(obj) => obj.to_style().height(),
                ObjectType::Punctuation(obj) => obj.to_style().height(),
                ObjectType::Literal(obj) => obj.to_style().height(),
                ObjectType::Group(obj) => obj.to_style().outer_height(),
            };

            let Point(_, y) = position;
            let y_2 = *base_y + (height / 2.0);
            let y_3 = *base_y + height;

            let insert_index = if *base_y <= y && y < y_2 {
                Some(index)
            } else if y_2 <= y && y < y_3 {
                Some(index + 1)
            } else {
                None
            };

            *base_y += height;

            insert_index
        };

        if self.within_upper(position) {
            return 0;
        }
        
        let mut base_y = style.upper_height();
        let output_index = self.iter()
            .enumerate()
            .find_map(|(index, obj)| {
                block_half(obj, &mut base_y, index)
            });
        
        if let Some(index) = output_index {
            return index;
        } else {
            self.inner.len()
        }
    }

    pub fn within_upper(&self, position: Point) -> bool {
        let style = self.to_style();
        
        let upper_width = style.upper_width();
        let upper_height = style.upper_height();

        let Point(x, y) = position;
        let Point(x_1, y_1) = self.anchor_position();
        let Point(x_2, y_2) = self.anchor_position() + Displacement(upper_width, upper_height);

        let within_x = x_1 <= x && x < x_2;
        let within_y = y_1 <= y && y < y_2;

        within_x && within_y
    }

    pub fn within_side(&self, position: Point) -> bool {
        let style = self.to_style();
        
        let side_width = style.side_width();
        let upper_height = style.upper_height();
        let inner_height = style.inner_height();

        let Point(x, y) = position;
        let Point(x_1, y_1) = self.anchor_position() + Displacement(0.0, upper_height);
        let Point(x_2, y_2) = self.anchor_position() + Displacement(side_width, upper_height + inner_height);

        let within_x = x_1 <= x && x < x_2;
        let within_y = y_1 <= y && y < y_2;

        within_x && within_y
    }

    pub fn within_lower(&self, position: Point) -> bool {
        let style = self.to_style();
        
        let lower_width = style.lower_width();
        let upper_height = style.upper_height();
        let inner_height = style.inner_height();
        let lower_height = style.lower_height();

        let Point(x, y) = position;

        let Point(x_1, y_1) = self.anchor_position() + Displacement(0.0, upper_height + inner_height);
        let Point(x_2, y_2) = self.anchor_position() + Displacement(lower_width, upper_height + inner_height + lower_height);

        let within_x = x_1 <= x && x < x_2;
        let within_y = y_1 <= y && y < y_2;

        within_x && within_y
    }
}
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

        self.state_lock.draw(ctx);

        self.inner
            .iter()
            .for_each(|obj| obj.draw(ctx));
    }
}
impl Movement for Group {
    fn anchor_position(&self) -> Point {
        self.position
    }

    fn set_position(&mut self, new_position: Point) {
        let movement = Displacement::from((self.anchor_position(), new_position));
        
        self.position = new_position;

        self.state_lock.shift_position(movement);

        self.inner
            .iter_mut()
            .for_each(|obj| obj.shift_position(movement));
    }

    fn shift_position(&mut self, movement: Displacement) {
        self.position = self.anchor_position() + movement;

        self.state_lock.shift_position(movement);

        self.inner
            .iter_mut()
            .for_each(|obj| obj.shift_position(movement));
    }

    fn shift_to_exit(&self, next: &mut ObjectType) {
        let style = self.to_style();

        let outer_height = style.outer_height();

        let exit_anchor = self.anchor_position() + Displacement(0.0, outer_height);

        use ObjectType::*;
        match next {
            Starter(starter) => starter.set_position(exit_anchor + Displacement(0.0, starter.to_style().height())),
            Punctuation(obj) => obj.set_position(exit_anchor),
            Literal(obj) => obj.set_position(exit_anchor),
            Group(obj) => obj.set_position(exit_anchor),
        }
    }
}
impl Hitbox for Group {
    type Response = Id;
    
    fn is_outer(&self, position: Point) -> Option<Id> {
        let id = unsafe{ self.id() };
        if self.within_upper(position) || self.within_side(position) || self.within_lower(position) {
            Some(id)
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
impl Lockable for Group {
    fn parent_locked(&self) -> Option<Id> {
        if self.state_lock.master_locked() || self.state_lock.personal_locked() {
            Some(unsafe{ self.id() })
        } else {
            None
        }
    }

    fn child_locked(&self) -> Option<Id> {
        self.iter().find_map(|obj| obj.has_locked())
    }

    fn lock_personal(&mut self) {
        self.state_lock.lock_personal();

        self.iter_mut()
            .for_each(|obj| obj.lock_master())
    }

    fn unlock_personal(&mut self) {
        self.state_lock.unlock_personal();

        self.iter_mut()
            .for_each(|obj| obj.unlock_master())
    }

    fn lock_master(&mut self) {
        self.state_lock.lock_master();

        self.iter_mut()
            .for_each(|obj| obj.lock_master())
    }

    fn unlock_master(&mut self) {
        self.state_lock.unlock_master();

        if self.state_lock.personal_locked() {
            return
        }

        self.iter_mut()
            .for_each(|obj| obj.unlock_master())
    }
}
impl Object for Group {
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

        if self.parent_locked().is_some() {
            return Some(object)
        }

        match object {
            ObjectType::Starter(_) => return Some(object),
            _ => ()
        }

        let failed_insert = if self.is_outer(position).is_some() {

            let insert_index = self.insert_index(position);
            self.inner.insert(insert_index, object);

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
                .find(|(_index, obj)| obj.is_parent_id(&id));

            if found_parent_data.is_none() {

                let found_child_data = self.inner
                    .iter()
                    .enumerate()
                    .find(|(_index, obj)| obj.is_child_id(&id));

                if found_child_data.is_none() {
                    return Some(object);
                }

                let (index, child) = found_child_data.unwrap();
                use ObjectType::*;
                match child {
                    Starter(_) => return Some(object),
                    _ => self.inner.insert(index + 1, object),
                }

                return None;

            }

            let (index, parent) = found_parent_data.unwrap();
            let failed_insert = parent.insert_into(object, position)?;
            self.inner.insert(index + 1, failed_insert);
            None

        };

        self.refresh_positions();

        failed_insert

    }

    fn retrieve(&mut self, id: Id) -> Option<ObjectType> {
        if self.parent_locked().is_some() {
            return None;
        }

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