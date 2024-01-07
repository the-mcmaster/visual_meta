mod id;
mod object_type;
mod style;
mod interactables;

use web_sys::CanvasRenderingContext2d;

use crate::{geometry::{Point, Displacement}, canvas::{CanvasMsg, Draw}};

use self::{
    id::{
        Id,
        IdProducer
    },
    object_type::{
        ObjectType,
        starter::Starter,
        punctuation::Punctuation,
        literal::Literal,
        group::Group
    },
    style::ToStyle
};

const NOTCH_PAD: f64 = 10.0;
const NOTCH_WIDTH: f64 = 10.0;
const NOTCH_HEIGHT: f64 = 10.0;

#[derive(Default)]
pub struct ObjectHandler {
    id_producer: IdProducer,
    roots: Vec<ObjectType>,
    selected: Option<ObjectType>
}
impl ObjectHandler {
    fn flush_selected(&mut self) {
        if let Some(object) = self.selected.take() {
            self.roots.push(object);
        }
    }
}
impl ObjectHandler {
    pub fn create_starter(&mut self) {
        let id = self.id_producer.next();
        let mut object: ObjectType = Starter::new(id).into();
        object.set_position(Point(400.0, 100.0));
        self.roots.push(object);
    }
    pub fn create_punctuation(&mut self) {
        let id = self.id_producer.next();
        let mut object: ObjectType = Punctuation::new(id).into();
        object.set_position(Point(300.0, 100.0));
        self.roots.push(object);
    }
    pub fn create_literal(&mut self) {
        let id = self.id_producer.next();
        let mut object: ObjectType = Literal::new(id).into();
        object.set_position(Point(200.0, 100.0));
        self.roots.push(object);
    }
    pub fn create_group(&mut self) {
        let id = self.id_producer.next();
        let mut object: ObjectType = Group::new(id).into();
        object.set_position(Point(100.0, 100.0));
        self.roots.push(object);
    }
}
impl ObjectHandler {
    fn mouse_down(&mut self, position: Point) {
        self.flush_selected();

        let found_object_data = self.roots
            .iter()
            .enumerate()
            .rev()
            .find_map(|(index, obj)| {
                let found_obj_id = obj.is_hit(position);

                if let Some(id) = found_obj_id {
                    Some((index, id))
                } else {
                    None
                }
            });
        
        let mut selected = match found_object_data {
            Some((index, id)) => {
                if self.roots[index].is_parent_id(&id) {
                
                    self.roots.remove(index)
                
                } else if let Some(object) = self.roots[index].retrieve(id) {
                
                    object
                
                } else {
                    
                    gloo_console::warn!("object was found, but not selected?");

                    return

                }
            },
            None => return
        };

        let default_move = |object: &mut ObjectType, position: Point| {
            object.set_position(position)
        };

        match &mut selected {
            ObjectType::Starter(starter) => {
                let virtual_position = position + Displacement(0.0, starter.to_style().height());
                default_move(&mut selected, virtual_position);
            },
            _ => default_move(&mut selected, position)
        }

        self.selected = Some(selected);
    }

    fn mouse_move(&mut self, new_position: Point) {
        let default_move = |object: &mut ObjectType, position: Point| {
            object.set_position(position)
        };

        if let Some(mut object) = self.selected.take() {
            
            #[allow(unreachable_patterns)]
            match &mut object {
                ObjectType::Starter(starter) => {
                    let virtual_position = new_position + Displacement(0.0, starter.to_style().height());
                    default_move(&mut object, virtual_position);
                },
                _ => default_move(&mut object, new_position)
            }

            self.selected = Some(object);
        }
    }

    fn mouse_up(&mut self, new_position: Point) {

        if let Some(mut child_object) = self.selected.take() {

            let hit_objects = self.roots
                .iter_mut()
                .rev()
                .filter(|obj| {
                    obj.is_hit(new_position).is_some()
                })
                .collect::<Vec<&mut ObjectType>>();
            
            for parent_object in hit_objects {

                match parent_object.insert_into(child_object, new_position) {
                    Some(object) => child_object = object,
                    None => return,
                }

            }

            // reaching here implies that no object was selected
            self.roots.push(child_object)

        }
    }

    pub fn canvas_update(&mut self, event: CanvasMsg) {
        match event {
            CanvasMsg::MouseDown(x, y) => self.mouse_down(Point(x, y)),
            CanvasMsg::MouseMove(x, y) => self.mouse_move(Point(x, y)),
            CanvasMsg::MouseUp(x, y) => self.mouse_up(Point(x, y)),
        }
    }
}

impl Draw for ObjectHandler {
    fn draw(&self, ctx: &CanvasRenderingContext2d) {
        self.roots
            .iter()
            .for_each(|obj| obj.draw(ctx));

        match &self.selected {
            Some(object) => object.draw(ctx),
            None => (),
        }
    }
}

/// Movement methods for an object.
/// 
/// This trait is not effected by the lockable trait. If the object
/// is not supposed to move, then this needs to be determined prior
/// to using these methods.
trait Movement {
    /// The position that all parts of the object are derived from.
    /// 
    /// This is usually the top-left of the outer block, but ultimately depends
    /// on the specific implementation.
    fn anchor_position(&self) -> Point;

    /// Sets the parent object's position and shifts any internal
    /// objects accordingly.
    fn set_position(&mut self, new_position: Point);

    /// Shifts the parent and internal objects by a common displacement.
    fn shift_position(&mut self, movement: Displacement);

    fn shift_to_exit(&self, next: &mut ObjectType);
}

trait Hitbox {
    type Response;

    /// Hitbox for only the object.
    /// - In other words, not the inside of it (if it even had an inside!).
    /// 
    /// Returns the id of the object if something was hit
    fn is_outer(&self, position: Point) -> Option<Self::Response>;

    /// Hitbox for anything that is inside of it.
    /// 
    /// Returns the id of the hit position, if anything was hit.
    fn is_inner(&self, position: Point) -> Option<Self::Response>;

    /// When you only car if it hit anything...
    fn is_hit(&self, position: Point) -> Option<Self::Response> {
        
        let outer_hit = self.is_outer(position);
        
        match outer_hit {
            Some(hit_id) => Some(hit_id),
            None => self.is_inner(position),
        }
    }
}

/// ## `Lockable` Guideline
/// Manages the `locked` state of the object.
/// 
/// It is recommended to use the `Lock` type (from this library)
/// internally for the object in question as it already implements 
/// the guidelines for a lock (as listed below).
/// 
/// ## Implementation Guidelines
/// ### See "Lock Guidelines" below
/// If the object contains internal objects (such as `Group` or `Starter`)
/// then state changes need to propogate correctly.
/// 
/// ### State Table
/// <table>
/// <tr>
///   <th>Master</th>
///   <th>Personal</th>
///   <th>Children Master</th>
/// </tr>
/// <tr>
///   <td>OFF</td>
///   <td>OFF</td>
///   <td>OFF</td>
/// </tr>
/// <tr>
///   <td>OFF</td>
///   <td>ON</td>
///   <td>ON</td>
/// </tr>
/// <tr>
///   <td>ON</td>
///   <td>OFF</td>
///   <td>ON</td>
/// </tr>
/// <tr>
///   <td>ON</td>
///   <td>ON</td>
///   <td>ON</td>
/// </tr>
/// </table>
/// 
/// ## Lock Guidelines
/// The lock should contain a "master" and "personal"
/// lock.
/// - The "master": Controlled by a parent, if any.
/// - The "personal": Controlled by the object itself.
trait Lockable {
    /// Returns the id of the first found 
    /// locked object.
    /// 
    /// This method is auto-implemented,
    /// such that the parent object is 
    /// preferred before the children are checked.
    fn has_locked(&self) -> Option<Id> {
        match self.parent_locked() {
            None => self.child_locked(),
            result => result
        }
    }

    /// If the object itself is locked.
    fn parent_locked(&self) -> Option<Id>;

    /// If any child within the object is locked.
    fn child_locked(&self) -> Option<Id>;

    /// Locks the personal lock, setting the 
    /// master lock on its children, if any.
    fn lock_personal(&mut self);

    /// Unlocks the personal lock, unlocking 
    /// as many children's master lock as possible.
    fn unlock_personal(&mut self);

    /// Locks the master lock, propogating 
    /// it to as many children as possible.
    fn lock_master(&mut self);

    /// Unlocks the master lock, propogating
    /// it to as many children as possible.
    fn unlock_master(&mut self);
}

trait Object: Hitbox<Response = Id> + Movement + Draw + Lockable {
    /// Returns the internal id of the parent object.
    /// 
    /// ## Safety
    /// Ensure that the use of the id ensures that
    /// - the id stays unique to the original object
    /// - the id is used at the end of the scope
    /// 
    /// Misuse of the Id may lead to bad behavior from the ObjectHandler as 
    /// it assumes that every object contains a unique identifier.
    unsafe fn id(&self) -> Id;
    
    fn is_parent_id(&self, id: &Id) -> bool {
        let parent_id = &unsafe{self.id()};
        parent_id == id
    }

    /// This will usually be `false`, especially for singleton objects.
    /// 
    /// However, objects that contains other objects will most likely
    /// need an implementation.
    fn is_child_id(&self, id: &Id) -> bool;

    /// Attempts to insert the object, automatically adjusting the interior if neccessary.
    /// 
    /// ## Positioning
    /// The position is provided.
    /// It is the responsibility of the implementer to use this position to
    /// adjust the positions of internal components on the event of an insert.
    /// 
    /// ## Returns
    /// Returns `None` on a successful insert.
    /// 
    /// Returns `Some(Id)` if the insert was a failure.
    fn insert_into(&mut self, object: ObjectType, position: Point) -> Option<ObjectType>;

    /// Retrieves the object with the id.
    /// 
    /// This method is NOT "outer-safe". The caller is responsible for checking
    /// the parent before calling this method.
    fn retrieve(&mut self, id: Id) -> Option<ObjectType>;
}