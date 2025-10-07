use serde::Deserialize;


#[derive(Debug)]
pub enum RepoType {
    Zip,
    SingleHeader,
    ERROR,
}

impl<'de> Deserialize<'de> for RepoType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de> {
        let repo_type = String::deserialize(deserializer)?;
        // return Ok even if it's a bad error, because the deserializing still was a success
        return match repo_type.as_str() {
            "zip" => Ok(Self::Zip),
            "singleheader" => Ok(Self::SingleHeader),
            _ => Ok(Self::ERROR)
        }
    }
}