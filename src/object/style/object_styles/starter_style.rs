use crate::{object::{object_type::{Starter, ObjectType}, NOTCH_WIDTH, NOTCH_PAD, Lockable, style::{StarterStyle, ToStyle}, Movement}, geometry::{Point, Displacement}};

const STATE_LOCK_HEIGHT: f64 = STARTER_HEIGHT * 0.8;
const STATE_LOCK_WIDTH: f64 = STARTER_HEIGHT * 0.8;

const _PLAY_BUTTON_SIZE: f64 = STARTER_HEIGHT * 0.8;

pub const STARTER_HEIGHT: f64 = 30.0;

impl<'s> ToStyle for &'s Starter {
    type Style = StarterStyle<'s>;

    fn to_style(self) -> Self::Style {
        StarterStyle::from(self)
    }
}

impl<'s> From<&'s Starter> for StarterStyle<'s> {
    fn from(starter: &'s Starter) -> Self {
        StarterStyle {
            starter
        }
    }
}

impl<'s> TryFrom<&'s ObjectType> for StarterStyle<'s> {
    type Error = &'s ObjectType;

    fn try_from(object: &'s ObjectType) -> Result<Self, Self::Error> {
        match object {
            ObjectType::Starter(starter) => Ok(starter.to_style()),
            object => Err(object),
        }
    }
}

impl<'s> StarterStyle<'s> {

    pub fn width(&self) -> f64 {
        const MIN_ADDITIONAL: f64 = STARTER_HEIGHT * 2.0;
        const DEFAULT_WIDTH: f64 = NOTCH_PAD + NOTCH_WIDTH + MIN_ADDITIONAL;

        DEFAULT_WIDTH
    }

    pub fn upper_height(&self) -> f64 {
        STARTER_HEIGHT
    }

    pub fn inner_height(&self) -> f64 {
        let mut inner_height = 0.0;

        use ObjectType::*;
        self.starter
            .iter()
            .map(|obj| match obj {
                Starter(obj) => obj.to_style().outer_height(),
                Punctuation(obj) => obj.to_style().height(),
                Literal(obj) => obj.to_style().height(),
                Group(obj) => obj.to_style().outer_height(),
            })
            .for_each(|height| inner_height += height);
        
        inner_height
    }

    pub fn outer_height(&self) -> f64 {
        self.upper_height() + self.inner_height()
    }

    pub fn fill_color(&self) -> &str {
        if self.starter.parent_locked().is_none() {
            "#00ffff"
        } else {
            "#333333"
        }
    }

    pub fn outline_color(&self) -> &str {
        "#000000"
    }

    pub fn state_lock_width(&self) -> f64 {
        STATE_LOCK_WIDTH
    }

    pub fn state_lock_height(&self) -> f64 {
        STATE_LOCK_HEIGHT
    }

    pub fn state_lock_position(&self) -> Point {
        let anchor = self.starter.anchor_position();
        let padding = (self.upper_height() - STATE_LOCK_HEIGHT) * 0.5;
        anchor + Displacement(self.width() - (STATE_LOCK_WIDTH + padding), padding)
    }
}