use crate::{
    resources::files::parse_input::FileParseInput,
    variables::{VariableMap, parse_resource::ParseResource},
};

#[derive(Debug, Clone)]
pub enum ResourceInput {
    File(FileParseInput),
}

impl ResourceInput {
    pub fn enact(self, variables: &VariableMap) -> Result<bool, Box<dyn std::error::Error>> {
        match self {
            Self::File(file_input) => {
                let desired_state = file_input
                    .parse_resource(variables)
                    .map_err(|e| Box::new(e))?;
                let result = desired_state.enact().map_err(|e| Box::new(e))?;
                Ok(result)
            }
        }
    }
}
