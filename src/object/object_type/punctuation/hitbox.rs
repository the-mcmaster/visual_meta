use crate::{object::{id::Id, object_type::Punctuation, Hitbox, style::ToStyle, Object}, geometry::{Point, Displacement}};

impl Hitbox for Punctuation {
    type Response = Id;
    
    fn is_outer(&self, position: Point) -> Option<Id> {
        let style = self.to_style();

        let Point(x, y) = position;

        let Point(x_1, y_1) = self.position;
        let Point(x_2, y_2) = self.position + Displacement(style.width(), style.height());

        let within_x = x_1 <= x && x < x_2;
        let within_y = y_1 <= y && y < y_2;

        if (within_x && within_y)
        || self.state_lock.is_hit(position).is_some()
        || self.spacing.is_hit(position).is_some() {
            Some(unsafe{ self.id() })
        } else {
            None
        }
    }

    fn is_inner(&self, _position: Point) -> Option<Id> {
        None
    }
}