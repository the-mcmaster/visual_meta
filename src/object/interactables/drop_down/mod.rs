use std::mem;

pub mod delimiter;
pub mod spacing;

use crate::{object::{Hitbox, Movement, object_type::ObjectType, style::ToStyle}, geometry::{Point, Displacement}};

use super::{DropDown, FromIndex, AsIndex};

impl<T: Clone + FromIndex + AsIndex> DropDown<T> {
    pub fn height(&self) -> f64 {
        self.height
    }

    pub fn set_height(&mut self, height: f64) {
        self.height = height
    }

    pub fn width(&self) -> f64 {
        self.width
    }

    pub fn set_width(&mut self, width: f64) {
        self.width = width
    }

    pub fn is_expanded(&self) -> bool {
        self.expand
    }

    pub fn vairants(&self) -> usize {
        mem::variant_count::<T>()
    }

    pub fn selected(&self) -> T {
        self.selected.clone()
    }

    fn inner_anchor(&self) -> Point {
        let outer_height = self.to_style().outer_height();
        self.anchor_position() + Displacement(0.0, outer_height)
    }

    /// Gives "best-fit" index for an internal option at the position 
    /// and returns `None` if nothing was selected. Also, this ignores
    /// left and right
    pub fn inner_index(&self, position: Point) -> Option<usize> {
        let style = self.to_style();

        let Point(_, inner_anchor_y) = self.inner_anchor();
        let Point(_x, y) = position;

        let option_height = style.option_height();
        let within_vertical = |index: usize| {
            let to_sector_anchor_y = option_height * (index as f64);
            let y_1 = inner_anchor_y + to_sector_anchor_y;
            let y_2 = y_1 + option_height;

            y_1 <= y && y < y_2

        };

        let inner_bottom_y = inner_anchor_y + style.inner_height();

        if y < inner_anchor_y || inner_bottom_y <= y {

            gloo_console::log!("Oh nooo... :(");

            None

        } else /* within the inside */ {

            (0..self.vairants()).into_iter().find(|index| within_vertical(*index))
                .map(|var| {
                    gloo_console::log!(format!("selected index {var}?"));

                    var
                })

        }
    }

    /// Switches the option list on/off
    fn toggle_options(&mut self) {
        self.expand = !self.expand
    }

    /// Hides the options list.
    pub fn hide_options(&mut self) {
        self.expand = false;
    }

    /// By default, if the position is a "miss", then default behavior is 
    /// hiding the options.
    pub fn action(&mut self, position: Point) {
        if self.is_outer(position).is_some() {
            
            self.toggle_options()

        } else if self.is_inner(position).is_some() {
            if let Some(option_index) = self.inner_index(position) {

                self.selected = T::from_index(option_index);

                gloo_console::log!("erm yes?");

            } else {
                gloo_console::warn!("Somehow hit inner without selecting an option?");
                
                self.hide_options()

            }
        } else {

            self.hide_options()

        }
    }
}

impl<T: Clone + FromIndex + AsIndex> Movement for DropDown<T> {
    fn anchor_position(&self) -> Point {
        self.position
    }

    fn set_position(&mut self, new_position: Point) {
        self.position = new_position;
    }

    fn shift_position(&mut self, movement: Displacement) {
        self.position = self.position + movement;
    }

    fn shift_to_exit(&self, _next: &mut ObjectType) {}
}

impl<T: Clone + FromIndex + AsIndex> Hitbox for DropDown<T> {
    type Response = ();

    fn is_outer(&self, position: Point) -> Option<Self::Response> {
        let style = self.to_style();
        let Point(x, y) = position;
        let Point(x_1, y_1) = self.anchor_position();
        let Point(x_2, y_2) = self.anchor_position() + Displacement(style.width(), style.outer_height());

        let within_x = x_1 <= x && x < x_2;
        let within_y = y_1 <= y && y < y_2;

        (within_x && within_y).then_some(())
    }

    /// ## Panic!
    /// This function will panic if the generic type is not an enum.
    fn is_inner(&self, position: Point) -> Option<Self::Response> {
        let style = self.to_style();
        let anchor = self.anchor_position();

        let Point(x, y) = position;
        let Point(x_1, y_1) = anchor + Displacement(0.0, style.outer_height());
        let Point(x_2, y_2) = anchor + Displacement(style.width(), style.total_height());

        let within_x = x_1 <= x && x < x_2;
        let within_y = y_1 <= y && y < y_2;

        (within_x && within_y).then_some(())
    }
}