use crate::{geometry::{Displacement, Point}, object::{object_type::{ObjectType, Literal}, Movement, style::ToStyle}};

impl Movement for Literal {
    fn anchor_position(&self) -> Point {
        self.position
    }

    fn set_position(&mut self, new_position: Point) {
        let movement = Displacement::from((self.anchor_position(), new_position));
        
        self.position = new_position;

        self.state_lock.shift_position(movement);
    }

    fn shift_position(&mut self, movement: Displacement) {
        self.position = self.position + movement;

        self.state_lock.shift_position(movement);
    }

    fn shift_to_exit(&self, next: &mut ObjectType) {
        let height = self.to_style().height();

        let exit_anchor = self.anchor_position() + Displacement(0.0, height);

        next.set_position(exit_anchor);
    }
}