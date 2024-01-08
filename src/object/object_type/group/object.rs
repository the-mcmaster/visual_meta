use crate::{object::{object_type::{ObjectType, Group}, id::Id, Object}, geometry::Point};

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
        todo!()
    }

    fn retrieve(&mut self, id: Id) -> Option<ObjectType> {
        todo!()
    }
}