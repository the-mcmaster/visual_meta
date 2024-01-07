use crate::object::{object_type::{literal::Literal, ObjectType}, NOTCH_PAD, NOTCH_WIDTH, Lockable, style::{LiteralStyle, ToStyle}};

const LITERAL_WIDTH: f64 = 30.0;
const LITERAL_HEIGHT: f64 = 30.0;

impl<'s> ToStyle for &'s Literal {
    type Style = LiteralStyle<'s>;

    fn to_style(self) -> Self::Style {
        LiteralStyle::from(self)
    }
}

impl<'s> From<&'s Literal> for LiteralStyle<'s> {
    fn from(literal: &'s Literal) -> Self {
        LiteralStyle {
            literal : literal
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
    pub fn tag_width(&self) -> f64 {
        LITERAL_WIDTH
    }

    pub fn width(&self) -> f64 {
        NOTCH_PAD + NOTCH_WIDTH + self.tag_width()
    }

    pub fn height(&self) -> f64 {
        LITERAL_HEIGHT
    }

    pub fn fill_color(&self) -> &str {
        if !self.literal.parent_locked().is_some() {
            "#ffff00"
        } else {
            "#333333"
        }
    }

    pub fn outline_color(&self) -> &str {
        "000000"
    }
}