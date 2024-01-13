use crate::{object::{object_type::{Literal, ObjectType}, NOTCH_PAD, NOTCH_WIDTH, Lockable, style::{LiteralStyle, ToStyle}, Movement}, geometry::{Displacement, Point}};

pub const LITERAL_HEIGHT: f64 = 30.0;
const STATE_LOCK_WIDTH: f64 = LITERAL_HEIGHT * 0.8;
const STATE_LOCK_HEIGHT: f64 = LITERAL_HEIGHT * 0.8;


impl<'s> ToStyle for &'s Literal {
    type Style = LiteralStyle<'s>;

    fn to_style(self) -> Self::Style {
        LiteralStyle::from(self)
    }
}

impl<'s> From<&'s Literal> for LiteralStyle<'s> {
    fn from(literal: &'s Literal) -> Self {
        LiteralStyle {
            literal
        }
    }
}

impl<'s> TryFrom<&'s ObjectType> for LiteralStyle<'s> {
    type Error = &'s ObjectType;

    fn try_from(object: &'s ObjectType) -> Result<Self, Self::Error> {
        match object {
            ObjectType::Literal(literal) => Ok(literal.to_style()),
            object => Err(object),
        }
    }
}

impl<'s> LiteralStyle<'s> {
    pub fn width(&self) -> f64 {
        const MIN_ADDITIONAL: f64 = LITERAL_HEIGHT;
        const DEFAULT_WIDTH: f64 = NOTCH_PAD + NOTCH_WIDTH + MIN_ADDITIONAL;

        DEFAULT_WIDTH
    }

    pub fn height(&self) -> f64 {
        LITERAL_HEIGHT
    }

    pub fn fill_color(&self) -> &str {
        if self.literal.parent_locked().is_none() {
            "#ffff00"
        } else {
            "#333333"
        }
    }

    pub fn outline_color(&self) -> &str {
        "000000"
    }

    pub fn state_lock_height(&self) -> f64 {
        STATE_LOCK_HEIGHT
    }

    pub fn state_lock_width(&self) -> f64 {
        STATE_LOCK_WIDTH
    }

    pub fn state_lock_position(&self) -> Point {
        let anchor = self.literal.anchor_position();
        let padding = (self.height() - STATE_LOCK_HEIGHT) * 0.5;
        anchor + Displacement(self.width() - (STATE_LOCK_WIDTH + padding), padding)
    }
}