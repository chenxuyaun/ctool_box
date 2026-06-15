// Mock Skill Engine — deterministic step execution for MVP testing
use crate::db::repository::{AuditRepo, RunRepo, SkillRepo};
use crate::db::DbPool;
use crate::domain::{
    audit_log::{AuditLog, AuditResult},
    common::RunStatus,
    skill::SkillStepKind,
    AppError, AppResult,
};
use uuid::Uuid;

pub struct SkillEngine;

impl SkillEngine {
    pub fn run_test(
        db: &DbPool,
        skill_id: Uuid,
        _test_case_id: Uuid,
    ) -> AppResult<serde_json::Value> {
        let conn = db
            .conn
            .lock()
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let skill_repo = SkillRepo;

        let skill = skill_repo
            .get(&conn, skill_id)?
            .ok_or_else(|| AppError::NotFound(format!("skill {skill_id}")))?;
        let steps = skill_repo.list_steps(&conn, skill_id)?;
        if steps.is_empty() {
            return Err(AppError::Validation("skill has no steps".into()));
        }

        let run_id = Uuid::new_v4();
        // Record as a workflow run for Run Logs display
        use crate::domain::workflow::WorkflowRun;
        let run = WorkflowRun {
            id: run_id,
            workflow_id: skill_id, // reuse workflow_id field to reference skill
            status: RunStatus::Running,
            input: serde_json::json!({"skill_id": skill_id.to_string()}),
            output: serde_json::json!({}),
            error: None,
            started_at: Some(chrono::Utc::now()),
            ended_at: None,
            duration_ms: None,
            token_in: None,
            token_out: None,
            cost: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        RunRepo.create_run(&conn, &run)?;

        let mut total_ms = 0i64;
        let mut step_results: Vec<serde_json::Value> = Vec::new();

        for (i, step_def) in steps.iter().enumerate() {
            let step_id = Uuid::new_v4();
            let step_status = RunStatus::Running;
            let step_ms = 50 + (i as i64 * 10); // mock timing

            use crate::domain::workflow::WorkflowRunStep;
            let ws = WorkflowRunStep {
                id: step_id,
                run_id,
                node_id: step_def.id,
                order_index: i as i32,
                status: step_status,
                input: serde_json::json!({"kind": format!("{:?}", step_def.kind)}),
                output: serde_json::json!({}),
                error: None,
                duration_ms: Some(step_ms),
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            };
            RunRepo.create_step(&conn, &ws)?;

            // Mock step logs
            let kind_str = format!("{:?}", step_def.kind);
            RunRepo.append_log(
                &conn,
                step_id,
                0,
                "info",
                "engine",
                &format!("Step {i}: {kind_str} started"),
                None,
            )?;
            RunRepo.append_log(
                &conn,
                step_id,
                1,
                "info",
                "engine",
                &format!("Step {i}: executing mock logic..."),
                None,
            )?;

            // Mock output per step type
            let mock_output = match step_def.kind {
                SkillStepKind::TextInput => serde_json::json!({"value": "mock input"}),
                SkillStepKind::ModelCall => {
                    serde_json::json!({"text": "[Mock model response]", "usage": {"input_tokens": 5, "output_tokens": 15}})
                }
                SkillStepKind::Output => {
                    serde_json::json!({"result": "Mock skill output completed"})
                }
                _ => serde_json::json!({"status": "mock_ok"}),
            };
            RunRepo.update_step_status(
                &conn,
                step_id,
                RunStatus::Completed,
                Some(mock_output.clone()),
                None,
                Some(step_ms),
            )?;
            RunRepo.append_log(
                &conn,
                step_id,
                2,
                "info",
                "engine",
                &format!("Step {i}: completed in {step_ms}ms"),
                None,
            )?;

            step_results.push(serde_json::json!({
                "step_id": step_id.to_string(),
                "kind": kind_str,
                "status": "completed",
                "duration_ms": step_ms,
                "output": mock_output,
            }));
            total_ms += step_ms;
        }

        // Mark run completed
        let output = serde_json::json!({
            "skill_name": skill.name,
            "skill_version": skill.version,
            "steps": step_results,
            "total_duration_ms": total_ms,
        });
        RunRepo.update_run_status(
            &conn,
            run_id,
            RunStatus::Completed,
            Some(output.clone()),
            None,
        )?;

        let _ = AuditRepo.insert(
            &conn,
            &AuditLog {
                id: Uuid::new_v4(),
                actor: "user".into(),
                action: "skill.run".into(),
                capability: "model.call".into(),
                target: format!("skill:{}", skill.name),
                result: AuditResult::Completed,
                detail: serde_json::json!({"run_id": run_id.to_string(), "skill_id": skill_id.to_string(), "steps": steps.len()}),
                created_at: chrono::Utc::now(),
            },
        );

        Ok(serde_json::json!({
            "run_id": run_id.to_string(),
            "skill_id": skill_id.to_string(),
            "skill_name": skill.name,
            "status": "completed",
            "steps": step_results,
            "total_duration_ms": total_ms,
        }))
    }
}
