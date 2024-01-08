use crate::{object::{id::Id, object_type::Group, Hitbox, Movement, style::ToStyle, Object}, geometry::{Point, Displacement}};

impl Group {
    fn within_upper(&self, position: Point) -> bool {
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

    fn within_side(&self, position: Point) -> bool {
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

    fn within_lower(&self, position: Point) -> bool {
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