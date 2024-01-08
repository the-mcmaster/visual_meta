use crate::{object::{id::Id, object_type::Starter, Hitbox, Object, style::ToStyle}, geometry::{Point, Displacement}};

impl Hitbox for Starter {
    type Response = Id;
    
    fn is_outer(&self, position: Point) -> Option<Id> {
        let style = self.to_style();

        let Point(x, y) = position;

        let Point(x_1, y_1) = self.position;
        let Point(x_2, y_2) = self.position + Displacement(style.width(), style.upper_height());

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