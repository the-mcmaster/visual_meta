pub mod group_style;
pub mod literal_style;
pub mod punctuation_style;
pub mod starter_style;

trait Style {}

#[allow(private_bounds)]
pub trait AsStyle {
    type Style: Style;

    fn as_style(self) -> Self::Style;
}