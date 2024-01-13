use crate::{object::{object_type::{Punctuation, ObjectType}, NOTCH_PAD, NOTCH_WIDTH, Lockable, style::{PunctuationStyle, ToStyle}, Movement}, geometry::{Displacement, Point}};

const PUNCTUATION_HEIGHT: f64 = 30.0;
const INTERACTABLE_SCALE: f64 = 0.8;

const STATE_LOCK_WIDTH_SCALE: f64 = 1.0;
const STATE_LOCK_HEIGHT: f64 = PUNCTUATION_HEIGHT * INTERACTABLE_SCALE;
const STATE_LOCK_WIDTH: f64 = STATE_LOCK_HEIGHT * STATE_LOCK_WIDTH_SCALE;
const STATE_LOCK_PAD_Y: f64 = (PUNCTUATION_HEIGHT - STATE_LOCK_HEIGHT) / 2.0;
const STATE_LOCK_PAD_X: f64 = STATE_LOCK_PAD_Y;

/// How many times greater the width is compared to the height
const SPACING_WIDTH_SCALE: f64 = 2.0;
const SPACING_HEIGHT: f64 = PUNCTUATION_HEIGHT * INTERACTABLE_SCALE;
const SPACING_WIDTH: f64 = SPACING_HEIGHT * SPACING_WIDTH_SCALE;
const SPACING_PAD_Y: f64 = (PUNCTUATION_HEIGHT - SPACING_HEIGHT) / 2.0;
const SPACING_PAD_X: f64 = SPACING_PAD_Y;

const STATE_LOCK_SECTOR_WIDTH: f64 = STATE_LOCK_WIDTH + 2.0 * STATE_LOCK_PAD_X;
const SPACING_SECTOR_WIDTH: f64 = SPACING_WIDTH + 2.0 * SPACING_PAD_X;

const STATE_LOCK_OFFSET: f64 = STATE_LOCK_SECTOR_WIDTH;
const SPACING_OFFSET: f64 = SPACING_SECTOR_WIDTH + STATE_LOCK_OFFSET;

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
        const MIN_ADDITIONAL: f64 = SPACING_SECTOR_WIDTH + STATE_LOCK_SECTOR_WIDTH;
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

    pub fn state_lock_width(&self) -> f64 {
        STATE_LOCK_WIDTH
    }

    pub fn state_lock_height(&self) -> f64 {
        STATE_LOCK_HEIGHT
    }

    pub fn state_lock_position(&self) -> Point {
        let anchor = self.punctuation.anchor_position();

        let to_sector = Displacement(self.width() - STATE_LOCK_OFFSET, 0.0);

        let padding = Displacement(STATE_LOCK_PAD_X, STATE_LOCK_PAD_Y);

        let to_state_lock_position = to_sector + padding;

        anchor + to_state_lock_position
    }

    pub fn spacing_list_width(&self) -> f64 {
        SPACING_WIDTH
    }

    pub fn spacing_list_height(&self) -> f64 {
        SPACING_HEIGHT
    }

    pub fn spacing_list_position(&self) -> Point {
        let anchor = self.punctuation.anchor_position();

        let to_sector = Displacement(self.width() - SPACING_OFFSET, 0.0);

        let padding = Displacement(SPACING_PAD_X, SPACING_PAD_Y);

        let to_state_lock_position = to_sector + padding;

        anchor + to_state_lock_position
    }
}