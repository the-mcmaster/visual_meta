use crate::object::{object_type::{starter::Starter, ObjectType}, NOTCH_WIDTH, NOTCH_PAD, Lockable, style::{StarterStyle, ToStyle}};

const STARTER_WIDTH: f64 = 30.0;


impl<'s> ToStyle for &'s Starter {
    type Style = StarterStyle<'s>;

    fn to_style(self) -> Self::Style {
        StarterStyle::from(self)
    }
}

impl<'s> From<&'s Starter> for StarterStyle<'s> {
    fn from(starter: &'s Starter) -> Self {
        StarterStyle {
            starter : starter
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

    pub fn tag_width(&self) -> f64 {
        STARTER_WIDTH
    }

    pub fn width(&self) -> f64 {
        NOTCH_PAD + NOTCH_WIDTH + self.tag_width()
    }

    pub fn height(&self) -> f64 {
        Starter::STARTER_HEIGHT
    }

    pub fn fill_color(&self) -> &str {
        if !self.starter.parent_locked().is_some() {
            "#00ffff"
        } else {
            "#333333"
        }
    }

    pub fn outline_color(&self) -> &str {
        "#000000"
    }
}