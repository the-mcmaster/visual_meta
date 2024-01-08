use crate::{object::{object_type::{ObjectType, Literal}, id::Id, Object}, geometry::Point};

impl Object for Literal {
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

    fn is_singleton(&self) -> bool {
        true
    }
}