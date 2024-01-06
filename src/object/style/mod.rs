pub mod group_style;
pub mod literal_style;
pub mod punctuation_style;
pub mod starter_style;

trait Style {}

#[allow(private_bounds)]
pub trait ToStyle {
    type Style: Style;

    fn to_style(self) -> Self::Style;
}