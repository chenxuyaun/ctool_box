// Audit log writer — immutable append-only log
// Phase 4: write to audit_logs table

use crate::domain::audit_log::AuditLog;

pub fn write_audit_log(_entry: &AuditLog) -> Result<(), String> {
    // Phase 4: INSERT INTO audit_logs ...
    Ok(())
}
