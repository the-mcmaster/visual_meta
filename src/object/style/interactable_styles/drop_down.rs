use std::fmt::{Display, Formatter};

use proc_macro2::{Delimiter, Spacing};

use crate::{
    object::{
        style::{
            ToStyle, 
            DropDownStyle
        }, 
        interactables::{
            DropDown,
            FromIndex, AsIndex
        }
    },
    geometry::Displacement
};

impl<'s, T: Clone + FromIndex + AsIndex> ToStyle for &'s DropDown<T> {
    type Style = DropDownStyle<'s, T>;

    fn to_style(self) -> Self::Style {
        DropDownStyle::from(self)
    }
}

impl<'s, T: Clone + FromIndex + AsIndex> From<&'s DropDown<T>> for DropDownStyle<'s, T> {
    fn from(drop_down: &'s DropDown<T>) -> Self {
        DropDownStyle {
            drop_down,
        }
    }
}

impl<'s, T: Clone + FromIndex + AsIndex> DropDownStyle<'s, T> {
    pub fn inner_height(&self) -> f64 {
        if self.drop_down.is_expanded() {
            (self.drop_down.vairants() as f64) * self.drop_down.height()
        } else {
            0.0
        }
    }

    pub fn outer_height(&self) -> f64 {
        self.drop_down.height()
    }

    pub fn total_height(&self) -> f64 {
        self.outer_height() + self.inner_height()
    }

    pub fn width(&self) -> f64 {
        self.drop_down.width()
    }

    pub fn option_height(&self) -> f64 {
        self.outer_height()
    }

    pub fn outline_color(&self) -> &str {
        "#444444"
    }

    pub fn outer_font_color(&self) -> &str {
        if self.drop_down.is_expanded() {
            "#cccccc"
        } else {
            "#333333"
        }
    }
    pub fn outer_fill_color(&self) -> &str {
        if self.drop_down.is_expanded() {
            "#333333"
        } else {
            "#cccccc"
        }
    }

    pub fn inner_fill_colors(&self) -> Vec<&str> {
        let selected_index = self.drop_down.selected().as_index();
        
        let indexes = 0..self.drop_down.vairants();

        const DEFAULT_INNER_FILL: &'static str = "#cccccc";
        const SELECTED_INNER_FILL: &'static str = "#0000cc";
        indexes.into_iter()
            .map(|index| {
                if index != selected_index {
                    DEFAULT_INNER_FILL
                } else {
                    SELECTED_INNER_FILL
                }
            })
            .collect::<Vec<&str>>()
    }

    pub fn inner_text_colors(&self) -> Vec<&str> {
        let selected_index = self.drop_down.selected().as_index();
        
        let indexes = 0..self.drop_down.vairants();

        const DEFAULT_INNER_FONT_COLOR: &'static str = "#333333";
        const SELECTED_INNER_FONT_COLOR: &'static str = "#cccccc";
        indexes.into_iter()
            .map(|index| {
                if index != selected_index {
                    DEFAULT_INNER_FONT_COLOR
                } else {
                    SELECTED_INNER_FONT_COLOR
                }
            })
            .collect::<Vec<&str>>()
    }

    pub fn font_size(&self) -> usize {
        const MINIMUM_SIZE: usize = 1;

        let font_size = format!("{:.0}", self.drop_down.height().abs() * 0.75)
            .parse::<usize>()
            .unwrap();

        if MINIMUM_SIZE <= font_size {
            font_size
        } else {
            MINIMUM_SIZE
        }
    }

    pub fn font_style(&self) -> String {
        let font_size = self.font_size();

        format!("{}px Lucida Console", font_size)
    }

    pub fn to_outer_text(&self) -> Displacement {
        let height = self.outer_height();
        let width = self.width();

        Displacement(width * 0.5, height * 0.5)
    }
}

impl<'s> Display for DropDownStyle<'s, Delimiter> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        use Delimiter::*;
        match self.drop_down.selected() {
            Parenthesis => write!(f, "( ... )"),
            Brace => write!(f, "{{ ... }}"),
            Bracket => write!(f, "[ ... ]"),
            None => write!(f, "  ...  "),
        }
    }
}

impl<'s> Display for DropDownStyle<'s, Spacing> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        use Spacing::*;
        match self.drop_down.selected() {
            Alone => write!(f, "Alone"),
            Joint => write!(f, "Joint"),
        }
    }
}