mod draw;
mod movement;
mod hitbox;
mod lockable;
mod object;

use proc_macro2::Spacing;

use crate::{
    geometry::Point,
    object::{
        id::Id,
        interactables::{Lock, DropDown}, style::ToStyle, Movement,
    }
};

use super::Punctuation;

impl Punctuation {
    pub fn new(id: Id) -> Self {
        let mut punctuation = Punctuation {
            id: id.unwrap(),
            position: Point(0.0, 0.0),
            state_lock: Lock::default(),
            spacing: DropDown::<Spacing>::default(),
        };

        // size and position the lock correctly
        {
            let style = punctuation.to_style();
            
            let state_lock_width = style.state_lock_width();
            let state_lock_height = style.state_lock_height();
            
            punctuation.state_lock.set_width(state_lock_width);
            punctuation.state_lock.set_height(state_lock_height);

            let state_lock_position = punctuation.to_style().state_lock_position();
            punctuation.state_lock.set_position(state_lock_position);
        }

        // size and position the lock correctly
        {
            let style = punctuation.to_style();
            
            let spacing_list_width = style.spacing_list_width();
            let spacing_list_height = style.spacing_list_height();
            
            punctuation.spacing.set_width(spacing_list_width);
            punctuation.spacing.set_height(spacing_list_height);

            let spacing_list_position = punctuation.to_style().spacing_list_position();
            punctuation.spacing.set_position(spacing_list_position);
        }

        punctuation
    }
}

