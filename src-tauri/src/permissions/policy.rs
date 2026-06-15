// Permission policy — maps capabilities to risk levels and confirmation requirements
// Phase 4: configurable policy from app_settings

use crate::domain::permission::{Capability, RiskLevel};

pub fn requires_confirmation(_capability: &Capability) -> bool {
    // Phase 4: check policy from app_settings
    matches!(_capability.risk_level(), RiskLevel::High)
}
