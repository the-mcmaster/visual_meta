use crate::object::{object_type::{group::Group, ObjectType}, NOTCH_WIDTH, NOTCH_PAD};

use super::{Style, ToStyle};

const UPPER_LIP_HEIGHT: f64 = 30.0;
const LOWER_LIP_HEIGHT: f64 = 20.0;

pub struct GroupStyle<'s> {
    group: &'s Group
}
impl<'s> Style for GroupStyle<'s> {}

impl<'s> ToStyle for &'s Group {
    type Style = GroupStyle<'s>;

    fn to_style(self) -> Self::Style {
        GroupStyle::from(self)
    }
}

impl<'s> From<&'s Group> for GroupStyle<'s> {
    fn from(group: &'s Group) -> Self {
        GroupStyle {
            group
        }
    }
}

impl<'s> TryFrom<&'s ObjectType> for GroupStyle<'s> {
    type Error = &'s ObjectType;

    fn try_from(object: &'s ObjectType) -> Result<Self, Self::Error> {
        match object {
            ObjectType::Group(group) => Ok(group.to_style()),
            object => Err(object),
        }
    }
}

impl<'s> GroupStyle<'s> {
    pub fn upper_tag_height(&self) -> f64 {
        UPPER_LIP_HEIGHT
    }
    pub fn lower_tag_height(&self) -> f64 {
        LOWER_LIP_HEIGHT
    }

    pub fn upper_width(&self) -> f64 {
        let default_width = 30.0;

        if self.group.is_empty() {
            return NOTCH_PAD + NOTCH_WIDTH + default_width;
        }

        let first = self.group.first().unwrap();

        use ObjectType::*;
        return NOTCH_PAD + NOTCH_WIDTH + match first {
            Starter(starter) => starter.to_style().width(),
            Punctuation(punctuation) => punctuation.to_style().width(),
            Literal(literal) => literal.to_style().width(),
            Group(group) => group.to_style().upper_width(),
        };
    }

    pub fn side_width(&self) -> f64 {
        (NOTCH_PAD + NOTCH_WIDTH) * 0.75
    }

    pub fn lower_width(&self) -> f64 {
        let default_width = 30.0;

        if self.group.is_empty() {
            return NOTCH_PAD + NOTCH_WIDTH + default_width;
        }

        let last = self.group.last().unwrap();

        use ObjectType::*;
        return NOTCH_PAD + NOTCH_WIDTH + match last {
            Starter(starter) => starter.to_style().width(),
            Punctuation(punctuation) => punctuation.to_style().width(),
            Literal(literal) => literal.to_style().width(),
            Group(group) => group.to_style().lower_width(),
        };
    }

    pub fn inner_height(&self) -> f64 {
        {
            const DEFAULT_HEIGHT: f64 = 30.0;

            if self.group.is_empty() {
                return DEFAULT_HEIGHT;
            }
        }

        let mut height = 0.0;

        self.group
            .iter()
            .for_each(|obj| {
                height += match obj {
                    ObjectType::Starter(obj) => obj.to_style().height(),
                    ObjectType::Punctuation(obj) => obj.to_style().height(),
                    ObjectType::Literal(obj) => obj.to_style().height(),
                    ObjectType::Group(obj) => obj.to_style().outer_height(),
                };
            });
        
        height
    }

    pub fn outer_height(&self) -> f64 {
        self.upper_tag_height() + 
        self.inner_height() + 
        self.lower_tag_height()
    }
}