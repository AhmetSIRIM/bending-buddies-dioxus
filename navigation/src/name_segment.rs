use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;

/// A character's name as one segment of a route.
///
/// The router escapes a segment when it writes a route and unescapes it when it reads
/// one, except for `/` and `%`, which it writes as they are. This type escapes those two.
#[derive(Clone, Debug, PartialEq)]
pub struct NameSegment(String);

impl From<String> for NameSegment {
    fn from(name: String) -> Self {
        Self(name)
    }
}

impl From<NameSegment> for String {
    fn from(NameSegment(name): NameSegment) -> Self {
        name
    }
}

impl fmt::Display for NameSegment {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0.replace('%', "%25").replace('/', "%2F"))
    }
}

/// Reads a segment that the router has already unescaped.
impl FromStr for NameSegment {
    type Err = Infallible;

    fn from_str(segment: &str) -> Result<Self, Self::Err> {
        Ok(Self(segment.to_string()))
    }
}
