use crate::{object::{object_type::{Starter, ObjectType}, NOTCH_WIDTH, NOTCH_PAD, Lockable, style::{StarterStyle, ToStyle}, Movement}, geometry::{Point, Displacement}};

const STATE_LOCK_SIZE: f64 = STARTER_HEIGHT * 0.8;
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

    pub fn height(&self) -> f64 {
        STARTER_HEIGHT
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

    pub fn state_lock_size(&self) -> f64 {
        STATE_LOCK_SIZE
    }

    pub fn state_lock_position(&self) -> Point {
        let anchor = self.starter.anchor_position();
        let padding = (self.height() - STATE_LOCK_SIZE) * 0.5;
        anchor + Displacement(self.width() - (STATE_LOCK_SIZE + padding), padding)
    }
}