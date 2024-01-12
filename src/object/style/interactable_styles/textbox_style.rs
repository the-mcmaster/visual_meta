use crate::object::{style::{ToStyle, TextboxStyle}, interactables::Textbox};

impl<'s> ToStyle for &'s Textbox {
    type Style = TextboxStyle<'s>;

    fn to_style(self) -> Self::Style {
        TextboxStyle::from(self)
    }
}

impl<'s> From<&'s Textbox> for TextboxStyle<'s> {
    fn from(textbox: &'s Textbox) -> Self {
        TextboxStyle {
            textbox
        }
    }
}

impl<'s> TextboxStyle<'s> {
    pub fn font_color(&self) -> &str {
        "#cccccc"
    }

    pub fn fill_color(&self) -> &str {
        "#222222"
    }

    pub fn outline_color(&self) -> &str {
        "#444444"
    }

    pub fn font_size(&self) -> usize {
        const MINIMUM_SIZE: usize = 1;

        let font_size = format!("{:.0}", self.textbox.height().abs() * 0.8)
            .parse::<usize>()
            .unwrap();

        if MINIMUM_SIZE <= font_size {
            font_size
        } else {
            MINIMUM_SIZE
        }
    }

    pub fn font_style(&self) -> String {
        let font_size = self.font_size();

        format!("{}px Arial", font_size)
    }
}