use crate::{
    object::{
        object_type::{
            Group, 
            ObjectType
        }, 
        NOTCH_WIDTH, 
        NOTCH_PAD, 
        Lockable, 
        style::{
            ToStyle, 
            GroupStyle, 
            interactable_styles::drop_down
        }, 
        Movement,
    }, 
    geometry::{
        Displacement, 
        Point
    }
};

const LOWER_HEIGHT: f64 = 20.0;
const DELIMETER_SIZE: f64 = LOWER_HEIGHT;

const STATE_LOCK_SIZE: f64 = LOWER_HEIGHT;

const UPPER_SCALE: f64 = 1.25;
const UPPER_HEIGHT: f64 = LOWER_HEIGHT * UPPER_SCALE;

/// Note: This is upper-height 
const STATE_LOCK_OFFSET: f64 = UPPER_HEIGHT;
const DELIMETER_OFFSET: f64 = STATE_LOCK_OFFSET + (UPPER_HEIGHT * drop_down::WIDTH_SCALE);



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
    pub fn upper_height(&self) -> f64 {
        UPPER_HEIGHT
    }
    pub fn lower_height(&self) -> f64 {
        LOWER_HEIGHT
    }

    /// The full width of the group's upper lip.
    /// 
    /// The upper width will attempt to match 
    /// the width of the first object, if one 
    /// exists or returning a default value.
    /// 
    /// The width will overhang the internal object if
    /// the first object is smaller than its default width.
    /// 
    /// Currently, this calculation is `NOTCH_PAD + NOTCH_WIDTH + MIN_ADDITIONAL`,
    /// where `MIN_ADDITIONAL` is baked-in space for its own interactive buttons.
    pub fn upper_width(&self) -> f64 {
        const MIN_ADDITIONAL: f64 = DELIMETER_OFFSET + STATE_LOCK_OFFSET;
        const DEFAULT_WIDTH: f64 = NOTCH_PAD + NOTCH_WIDTH + MIN_ADDITIONAL;

        if self.group.is_empty() {
            return DEFAULT_WIDTH;
        }

        let first = self.group.first().unwrap();

        use ObjectType::*;
        let width = NOTCH_PAD + NOTCH_WIDTH + match first {
            Starter(starter) => starter.to_style().width(),
            Punctuation(punctuation) => punctuation.to_style().width(),
            Literal(literal) => literal.to_style().width(),
            Group(group) => group.to_style().upper_width(),
        };

        if width <= DEFAULT_WIDTH {
            DEFAULT_WIDTH
        } else {
            width
        }
    }

    pub fn side_width(&self) -> f64 {
        (NOTCH_PAD + NOTCH_WIDTH) * 0.75
    }
    
    /// The full width of the group's lower lip.
    /// 
    /// The lower width will attempt to match 
    /// the width of the last object, if one 
    /// exists or returning the default value.
    /// 
    /// The width will overhang the internal object if
    /// the last object is smaller than the default width.
    /// 
    /// Currently, this default value is `NOTCH_PAD + NOTCH_WIDTH + MIN_ADDITIONAL`,
    /// where `MIN_ADDITIONAL` is baked-in space for the group's own interactive buttons.
    pub fn lower_width(&self) -> f64 {
        
        /// If there is no interactives to account for, then this value is arbitrary.
        /// If not, then it needs to be correct assigned based on the buttons in question.
        const MIN_ADDITIONAL: f64 = 30.0;
        const DEFAULT_WIDTH: f64 = NOTCH_PAD + NOTCH_WIDTH + MIN_ADDITIONAL;

        if self.group.is_empty() {
            return NOTCH_PAD + NOTCH_WIDTH + MIN_ADDITIONAL;
        }

        let last = self.group.last().unwrap();

        use ObjectType::*;
        let width = NOTCH_PAD + NOTCH_WIDTH + match last {
            Starter(starter) => starter.to_style().width(),
            Punctuation(punctuation) => punctuation.to_style().width(),
            Literal(literal) => literal.to_style().width(),
            Group(group) => group.to_style().lower_width(),
        };

        if width <= DEFAULT_WIDTH {
            DEFAULT_WIDTH
        } else {
            width
        }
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
                    ObjectType::Starter(obj) => obj.to_style().outer_height(),
                    ObjectType::Punctuation(obj) => obj.to_style().height(),
                    ObjectType::Literal(obj) => obj.to_style().height(),
                    ObjectType::Group(obj) => obj.to_style().outer_height(),
                };
            });
        
        height
    }

    pub fn outer_height(&self) -> f64 {
        self.upper_height() + 
        self.inner_height() + 
        self.lower_height()
    }

    pub fn fill_color(&self) -> &str {
        if self.group.parent_locked().is_none() {
            "#00ff00"
        } else {
            "#333333"
        }
    }

    pub fn outline_color(&self) -> &str {
        "000000"
    }

    pub fn state_lock_position(&self) -> Point {
        let padding = STATE_LOCK_SIZE * (UPPER_SCALE - 1.0) / 2.0;
        let anchor = self.group.anchor_position();

        let padding = Displacement(padding, padding);

        let to_lock_position = Displacement(self.upper_width() - STATE_LOCK_OFFSET, 0.0) + padding;

        anchor + to_lock_position
    }

    pub const fn state_lock_size(&self) -> f64 {
        STATE_LOCK_SIZE
    }

    pub fn delimiter_size(&self) -> f64 {
        DELIMETER_SIZE
    }

    pub fn delimiter_list_position(&self) -> Point {
        let padding = DELIMETER_SIZE * (UPPER_SCALE - 1.0) / 2.0;
        let anchor = self.group.anchor_position();

        let padding = Displacement(padding * drop_down::WIDTH_SCALE, padding);

        let to_lock_position = Displacement(self.upper_width() - DELIMETER_OFFSET, 0.0) + padding;

        anchor + to_lock_position
    }


}