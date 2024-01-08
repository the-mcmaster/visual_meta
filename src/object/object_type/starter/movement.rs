use crate::{geometry::{Displacement, Point}, object::{object_type::{Starter, ObjectType}, Movement, style::ToStyle}};

impl Movement for Starter {
    fn anchor_position(&self) -> Point {
        self.position
    }

    fn set_position(&mut self, new_position: Point) {
        let movement = Displacement::from((self.position, new_position));
        self.position = new_position;

        self.state_lock.shift_position(movement);

        self.inner
            .iter_mut()
            .for_each(|obj| obj.shift_position(movement));
    }

    fn shift_position(&mut self, movement: Displacement) {
        self.position = self.position + movement;

        self.state_lock.shift_position(movement);
        
        self.inner
            .iter_mut()
            .for_each(|obj| obj.shift_position(movement));
    }

    fn shift_to_exit(&self, next: &mut ObjectType) {
        let style = self.to_style();

        let exit_anchor = self.position + Displacement(0.0, style.upper_height());
        
        next.set_position(exit_anchor);
    }
}