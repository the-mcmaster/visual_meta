use crate::{
    object::{
        id::Id, 
        object_type::Group, 
        Hitbox, 
        Object
    }, 
    geometry::Point
};
impl Hitbox for Group {
    type Response = Id;
    
    fn is_outer(&self, position: Point) -> Option<Id> {
        let id = unsafe{ self.id() };
        if self.within_upper(position) 
        || self.within_side(position)
        || self.within_lower(position)
        || self.state_lock.is_hit(position).is_some()
        || self.delimiter.is_hit(position).is_some() {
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