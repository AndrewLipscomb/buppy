use crate::variables::VariableMap;

pub trait ParseResource: Sized {
    type Output: Sized;
    type Error: Sized;

    fn parse_resource(self, variables: &VariableMap) -> Result<Self::Output, Self::Error>;
}
