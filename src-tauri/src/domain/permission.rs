use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    #[serde(rename = "fs.read")]
    FsRead,
    #[serde(rename = "fs.write")]
    FsWrite,
    Network,
    #[serde(rename = "model.call")]
    ModelCall,
    Clipboard,
    Shell,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}

impl Capability {
    pub fn risk_level(&self) -> RiskLevel {
        match self {
            Capability::FsRead => RiskLevel::Low,
            Capability::FsWrite
            | Capability::Network
            | Capability::ModelCall
            | Capability::Clipboard => RiskLevel::Medium,
            Capability::Shell => RiskLevel::High,
        }
    }
}
