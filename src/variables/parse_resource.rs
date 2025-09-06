use crate::variables::VariableMap;

pub trait ParseResource: Sized {
    type Input: Sized;
    type Error: Sized;

    fn parse_resource(
        name: String,
        input: Self::Input,
        variables: &VariableMap,
    ) -> Result<Self, Self::Error>;
}
