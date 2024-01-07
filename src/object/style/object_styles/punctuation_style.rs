use crate::object::{object_type::{punctuation::Punctuation, ObjectType}, NOTCH_PAD, NOTCH_WIDTH, Lockable, style::{PunctuationStyle, ToStyle}};

const PUNCTUATION_WIDTH: f64 = 30.0;
const PUNCTUATION_HEIGHT: f64 = 30.0;

impl<'s> ToStyle for &'s Punctuation {
    type Style = PunctuationStyle<'s>;

    fn to_style(self) -> Self::Style {
        PunctuationStyle::from(self)
    }
}

impl<'s> From<&'s Punctuation> for PunctuationStyle<'s> {
    fn from(punctuation: &'s Punctuation) -> Self {
        PunctuationStyle {
            punctuation : punctuation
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
    pub fn tag_width(&self) -> f64 {
        PUNCTUATION_WIDTH
    }

    pub fn width(&self) -> f64 {
        NOTCH_PAD + NOTCH_WIDTH + self.tag_width()
    }

    pub fn height(&self) -> f64 {
        PUNCTUATION_HEIGHT
    }

    pub fn fill_color(&self) -> &str {
        if !self.punctuation.parent_locked().is_some() {
            "#0000ff"
        } else {
            "#333333"
        }
    }

    pub fn outline_color(&self) -> &str {
        "#000000"
    }
}