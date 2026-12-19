use std::{fmt::Display, iter};

#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub input: &'static str,
}

impl Span {
    pub fn new() -> Self {
        Self {
            start: 0,
            end: 0,
            input: "",
        }
    }
}

impl Display for Span {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.input)?;
        let spaces = iter::repeat_n(' ', self.start);
        let arrows = iter::repeat_n('^', self.end - self.start);
        write!(
            f,
            "{}{}\n",
            String::from_iter(spaces),
            String::from_iter(arrows)
        )
    }
}
impl PartialEq for Span {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}

#[cfg(feature = "compile")]
impl From<pest::Span<'_>> for Span {
    fn from(value: pest::Span) -> Self {
        Self {
            start: value.start(),
            end: value.end(),
            // TODO this is cringe im p sure
            input: Box::leak(Box::new(value.as_str().to_owned())),
        }
    }
}
