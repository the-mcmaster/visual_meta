pub mod starter;
pub mod punctuation;
pub mod literal;
pub mod group;

use crate::{geometry::Point, canvas::Draw};

use super::{Object, Hitbox, id::Id, Movement, Lockable, interactables::{Lock, DropDown}};

/// README (i):
/// If you add an enum to ObjectType, you
/// must add the variant into the "auto-increment" macro.
/// 
/// This will automatically implement all
/// object methods.
pub enum ObjectType {
    Starter(Starter),
    Punctuation(Punctuation),
    Literal(Literal),
    Group(Group),
}
use ObjectType::*;
use proc_macro2::{Delimiter, Spacing};
impl ObjectType {
    fn is_starter(&self) -> bool {
        match self {
            Starter(_) => true,
            _ => false
        }
    }
    fn is_group(&self) -> bool {
        match self {
            Group(_) => true,
            _ => false
        }
    }
}


/// README (i):
/// If you add an enum to ObjectType, you
/// must add the variant into this macro.
/// 
/// This will automatically implement all
/// object methods.
macro_rules! auto_implement {
    ($self_:ident.$function_ident:ident$function_args:tt) => {
        match $self_ {
            Starter(obj) => obj.$function_ident$function_args,
            Punctuation(obj) => obj.$function_ident$function_args,
            Literal(obj) => obj.$function_ident$function_args,
            Group(obj) => obj.$function_ident$function_args,
        }
    };
}
impl Movement for ObjectType {
    fn anchor_position(&self) -> Point {
        auto_implement!{self.anchor_position()}
    }

    fn set_position(&mut self, new_position: Point) {
        auto_implement!{self.set_position(new_position)}
    }

    fn shift_position(&mut self, movement: crate::geometry::Displacement) {
        auto_implement!{self.shift_position(movement)}
    }

    fn shift_to_exit(&self, next: &mut ObjectType) {
        auto_implement!{self.shift_to_exit(next)}
    }
}
impl Draw for ObjectType {
    fn draw(&self, ctx: &web_sys::CanvasRenderingContext2d) {
        auto_implement!{self.draw(ctx)}
    }
}
impl Hitbox for ObjectType {
    type Response = Id;
    
    fn is_outer(&self, position: Point) -> Option<Id> {
        auto_implement!{self.is_outer(position)}
    }

    fn is_inner(&self, position: Point) -> Option<Id> {
        auto_implement!{self.is_inner(position)}
    }
}
impl Lockable for ObjectType {
    fn parent_locked(&self) -> Option<Id> {
        auto_implement!{self.parent_locked()}
    }

    fn child_locked(&self) -> Option<Id> {
        auto_implement!{self.child_locked()}
    }

    fn lock_personal(&mut self) {
        auto_implement!{self.lock_personal()}
    }

    fn unlock_personal(&mut self) {
        auto_implement!{self.unlock_personal()}
    }

    fn lock_master(&mut self) {
        auto_implement!{self.lock_master()}
    }

    fn unlock_master(&mut self) {
        auto_implement!{self.unlock_master()}
    }

    fn personal_locked(&self) -> bool {
        auto_implement!(self.personal_locked())
    }

    fn master_locked(&self) -> bool {
        auto_implement!(self.master_locked())
    }
}
impl Object for ObjectType {

    unsafe fn id(&self) -> Id {
        auto_implement!{self.id()}
    }

    fn is_child_id(&self, id: &Id) -> bool {
        auto_implement!{self.is_child_id(id)}
    }

    fn insert_into(&mut self, object: ObjectType, position: Point) -> Option<ObjectType> {
        auto_implement!{self.insert_into(object, position)}
    }

    fn retrieve(&mut self, id: Id) -> Option<ObjectType> {
        auto_implement!{self.retrieve(id)}
    }

    fn is_singleton(&self) -> bool {
        auto_implement!{self.is_singleton()}
    }

    fn try_action(&mut self, position: Point) -> bool {
        auto_implement!(self.try_action(position))
    }
}

impl From<Starter> for ObjectType {
    fn from(starter: Starter) -> Self {
        Starter(starter)
    }
}
impl From<Punctuation> for ObjectType {
    fn from(punctuation: Punctuation) -> Self {
        Punctuation(punctuation)
    }
}
impl From<Literal> for ObjectType {
    fn from(literal: Literal) -> Self {
        Literal(literal)
    }
}
impl From<Group> for ObjectType {
    fn from(group: Group) -> Self {
        Group(group)
    }
}

/// The block for starting a parse stream.
/// 
/// The `position` is the bottom-left corner of the parent-block.
pub struct Starter {
    id: usize,
    position: Point,
    inner: Vec<ObjectType>,
    state_lock: Lock,
}

pub struct Punctuation {
    id: usize,
    position: Point,
    state_lock: Lock,
    spacing: DropDown<Spacing>
}

pub struct Literal {
    id: usize,
    position: Point,
    state_lock: Lock
}

pub struct Group {
    id: usize,
    position: Point,
    inner: Vec<ObjectType>,
    state_lock: Lock,
    delimiter: DropDown<Delimiter>
}