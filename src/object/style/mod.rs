use super::{object_type::{group::Group, literal::Literal, punctuation::Punctuation, starter::Starter}, interactables::Lock};

pub mod object_styles;
pub mod interactable_styles;

trait Style {}

#[allow(private_bounds)]
pub trait ToStyle {
    type Style: Style;

    fn to_style(self) -> Self::Style;
}

pub struct GroupStyle<'s> {
    group: &'s Group
}
impl<'s> Style for GroupStyle<'s> {}

pub struct LiteralStyle<'s> {
    literal: &'s Literal
}
impl<'s> Style for LiteralStyle<'s> {}

pub struct PunctuationStyle<'s> {
    punctuation: &'s Punctuation
}
impl<'s> Style for PunctuationStyle<'s> {}

pub struct StarterStyle<'s> {
    starter: &'s Starter
}
impl<'s> Style for StarterStyle<'s> {}


pub struct LockStyle<'s> {
    lock: &'s Lock
}
impl<'s> Style for LockStyle<'s> {}