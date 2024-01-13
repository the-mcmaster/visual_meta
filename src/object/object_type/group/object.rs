use crate::{
    object::{
        object_type::{
            ObjectType, 
            Group
        }, 
        id::Id, 
        Object, 
        Movement, 
        style::ToStyle,
        Lockable, Hitbox
    }, 
    geometry::{
        Point, 
        Displacement
    }
};

impl Group {
    fn refresh_interactables(&mut self) {
        let style = self.to_style();

        let lock_position = style.state_lock_position();
        let delimiter_position = style.delimiter_list_position();

        self.state_lock.set_position(lock_position);
        self.delimiter.set_position(delimiter_position);
    }
    fn refresh_inner(&mut self) {
        let style = self.to_style();
        let anchor = self.anchor_position();

        if self.is_empty() {
            return
        }

        let top_inner_anchor = anchor + Displacement(style.side_width(), style.upper_height());
        let mut additional_height = 0.0;

        let inner_anchors = self.iter()
            .map(|obj| match obj {
                ObjectType::Group(obj) => obj.to_style().outer_height(),
                ObjectType::Starter(obj) => obj.to_style().outer_height(),
                ObjectType::Punctuation(obj) => obj.to_style().height(),
                ObjectType::Literal(obj) => obj.to_style().height(),
            })
            .map(|height| {
                let output = top_inner_anchor + Displacement(0.0, additional_height);
                
                additional_height += height;
                
                output
            })
            .collect::<Vec<Point>>();

        self.iter_mut()
            .enumerate()
            .for_each(|(index, object)| {
                object.set_position(inner_anchors[index])
            });
    }

    fn refresh(&mut self) {
        self.refresh_inner();
        self.refresh_interactables();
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
                .any(|obj| obj.is_child_id(id))
        }
    }

    fn insert_into(&mut self, object: ObjectType, position: Point) -> Option<ObjectType> {
        if self.is_locked() {
            return Some(object);
        }

        if object.is_starter() {
            return Some(object);
        }

        let within_vertical = |obj: &ObjectType, y: f64| {
            use ObjectType::*;
            let height = match obj {
                Group(obj) => obj.to_style().outer_height(),
                Starter(obj) => obj.to_style().outer_height(),
                Punctuation(obj) => obj.to_style().height(),
                Literal(obj) => obj.to_style().height(),
            };

            let Point(_, y_1) = obj.anchor_position();
            let y_2 = y_1 + height;

            y_1 <= y && y < y_2
        };

        let failed_insert = if self.within_upper(position) {

            self.inner.insert(0, object);

            None

        } else if self.within_lower(position) {

            self.inner.push(object);

            None

        } else if self.within_side(position) {

            let Point(_, y) = position;
            let insert_index = self.iter()
                .enumerate()
                .find_map(|(index, obj)| {
                    within_vertical(obj, y).then(|| index + 1)
                })
                .unwrap_or(self.inner.len());
            self.inner.insert(insert_index, object);

            None

        } else /* is inner */ {
            
            let Point(_, y) = position;
            let found_index = self.iter()
                .enumerate()
                .find_map(|(index, obj)| {
                    within_vertical(obj, y).then(|| index)
                });

            match found_index {
                Some(index) => {
                    let parent = &mut self.inner[index];
                    if parent.is_singleton() {
                        self.inner.insert(index + 1, object);
                        
                        None

                    } else if parent.is_group() {
                        let group = match parent {
                            ObjectType::Group(group) => group,
                            _ => unimplemented!()
                        };

                        if group.within_lower(position) {
                            self.inner.insert(index + 1, object);

                            None

                        } else {
                            let failed_insert = parent.insert_into(object, position);

                            failed_insert

                        }
                    } else {
                        let failed_insert = parent.insert_into(object, position);
                        
                        failed_insert

                    }
                },
                None => {
                    self.inner.push(object);

                    None
                },
            }

        };

        self.refresh();

        failed_insert
    }

    fn retrieve(&mut self, id: Id) -> Option<ObjectType> {
        if self.is_locked() || self.is_empty() {
            return None;
        }

        let found_object_index = self.iter()
            .enumerate()
            .find_map(|(index, obj)| obj.is_parent_id(&id).then(|| index));

        let retrieved = if let Some(index) = found_object_index {

            Some(self.inner.remove(index))

        } else {
            let identifier = id.unwrap();
            // Safety:  The original identifier hasn't changed, and we are only accessing within
            //          the scope of this object, so it is okay to create copies of this identifier
            //          for retrieving.
            let retrieved = self.iter_mut()
                .find_map(|obj| {
                    if let Some(retrieved) = obj.retrieve(unsafe{ Id::new(identifier) }) {
                        Some(retrieved)
                    } else {
                        None
                    }
                });

            retrieved
        };

        self.refresh();

        retrieved
    }

    fn is_singleton(&self) -> bool {
        false
    }

    fn try_action(&mut self, position: Point) -> bool {

        if self.master_locked() {
            return false;
        }

        if self.state_lock.is_hit(position).is_some() {
            if self.parent_locked().is_some() {

                self.unlock_personal()

            } else {

                self.lock_personal()

            }

            return true;

        }
        
        if self.delimiter.is_hit(position).is_some() {
            if !self.is_locked() {
                self.delimiter.action(position);
            } else {
                self.delimiter.hide_options()
            }

            return true;
        }

        match self.iter_mut().find_map(|obj| obj.try_action(position).then(|| ())) {
            Some(_action_occured) => return true,
            _ => ()
        }

        // reaching down here needs to imply no action was taken
        false
    }
}