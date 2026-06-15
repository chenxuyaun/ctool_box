// Secure secret storage — keyring integration
// Phase 4: real keyring calls. Phase 3: trait definitions only.

use crate::domain::secret_ref::SecretRef;

/// Store a secret value (e.g. API key) in OS keychain
pub fn put_secret(_secret_ref: &SecretRef, _value: &str) -> Result<(), String> {
    // Phase 4: keyring::Entry::new(...).set_password(value)
    Err("not implemented — Phase 4".into())
}

/// Retrieve a secret value from OS keychain
pub fn get_secret(_secret_ref: &SecretRef) -> Result<String, String> {
    // Phase 4: keyring::Entry::new(...).get_password()
    Err("not implemented — Phase 4".into())
}

/// Delete a secret from OS keychain
pub fn delete_secret(_secret_ref: &SecretRef) -> Result<(), String> {
    // Phase 4: keyring::Entry::new(...).delete_password()
    Err("not implemented — Phase 4".into())
}
