// Permission guard — validates capability + generates confirmation tokens
// Phase 4: full guard logic with token lifecycle

use crate::domain::permission::Capability;

#[derive(Debug, Clone)]
pub struct ConfirmationToken {
    pub id: String,
    pub actor: String,
    pub action: String,
    pub capability: Capability,
    pub target: String,
    pub args_hash: String,
    pub nonce: String,
    pub issued_at: String,
    pub expires_at: String,
    pub consumed: bool,
}

/// Check if an actor has a capability. Returns:
/// - Ok(None) = auto-allowed
/// - Ok(Some(token)) = requires user confirmation
/// - Err(reason) = denied
pub fn check_capability(
    _actor: &str,
    _capability: &Capability,
    _action: &str,
    _target: &str,
) -> Result<Option<ConfirmationToken>, String> {
    // Phase 4: full implementation
    Ok(None) // MVP Phase 3: stub always allows
}
