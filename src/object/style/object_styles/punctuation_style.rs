use crate::{object::{object_type::{Punctuation, ObjectType}, NOTCH_PAD, NOTCH_WIDTH, Lockable, style::{PunctuationStyle, ToStyle}, Movement}, geometry::{Displacement, Point}};

const PUNCTUATION_HEIGHT: f64 = 30.0;
const STATE_LOCK_SIZE: f64 = PUNCTUATION_HEIGHT * 0.8;

impl<'s> ToStyle for &'s Punctuation {
    type Style = PunctuationStyle<'s>;

    fn to_style(self) -> Self::Style {
        PunctuationStyle::from(self)
    }
}

impl<'s> From<&'s Punctuation> for PunctuationStyle<'s> {
    fn from(punctuation: &'s Punctuation) -> Self {
        PunctuationStyle {
            punctuation
        }
    }
}

impl<'s> TryFrom<&'s ObjectType> for PunctuationStyle<'s> {
    type Error = &'s ObjectType;

    fn try_from(object: &'s ObjectType) -> Result<Self, Self::Error> {
        match object {
            ObjectType::Punctuation(punctuation) => Ok(punctuation.to_style()),
            object => Err(object),
        }
    }
}

impl<'s> PunctuationStyle<'s> {
    pub fn width(&self) -> f64 {
        const MIN_ADDITIONAL: f64 = PUNCTUATION_HEIGHT;
        const DEFAULT_WIDTH: f64 = NOTCH_PAD + NOTCH_WIDTH + MIN_ADDITIONAL;

        DEFAULT_WIDTH
    }

    pub fn height(&self) -> f64 {
        PUNCTUATION_HEIGHT
    }

    pub fn fill_color(&self) -> &str {
        if self.punctuation.parent_locked().is_none() {
            "#0000ff"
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
        let anchor = self.punctuation.anchor_position();
        let padding = (self.height() - STATE_LOCK_SIZE) * 0.5;
        anchor + Displacement(self.width() - (STATE_LOCK_SIZE + padding), padding)
    }
}