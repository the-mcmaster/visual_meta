use crate::{
    object::{
        object_type::{
            ObjectType, 
            Group
        }, 
        Movement, 
        style::ToStyle
    }, 
    geometry::{
        Displacement, 
        Point
    }
};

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