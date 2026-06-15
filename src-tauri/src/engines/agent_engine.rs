// Mock Agent Engine — generates simulated conversation turns for MVP testing
use crate::db::repository::{AgentRepo, AuditRepo, RunRepo};
use crate::db::DbPool;
use crate::domain::{
    audit_log::{AuditLog, AuditResult},
    common::RunStatus,
    AppError, AppResult,
};
use uuid::Uuid;

pub struct AgentEngine;

impl AgentEngine {
    pub fn run_test(
        db: &DbPool,
        agent_id: Uuid,
        user_message: &str,
    ) -> AppResult<serde_json::Value> {
        let conn = db
            .conn
            .lock()
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let agent_repo = AgentRepo;

        let agent = agent_repo
            .get(&conn, agent_id)?
            .ok_or_else(|| AppError::NotFound(format!("agent {agent_id}")))?;

        let run_id = Uuid::new_v4();
        use crate::domain::workflow::WorkflowRun;
        let run = WorkflowRun {
            id: run_id,
            workflow_id: agent_id,
            status: RunStatus::Running,
            input: serde_json::json!({"user_message": user_message, "agent_id": agent_id.to_string()}),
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

        let turns: Vec<(i32, &str, String)> = vec![
            (0, "user", user_message.to_string()),
            (1, "assistant", format!("[Mock {}] I have analyzed your request: '{}'. Let me process this step by step.", agent.name, user_message)),
            (2, "tool", "[mock_tool_read] Found 3 relevant items".to_string()),
            (3, "assistant", "[Mock response] Based on analysis, here is my recommendation...".to_string()),
        ];

        let mut total_ms = 0i64;
        for (_i, (turn_idx, role, content)) in turns.iter().enumerate() {
            let step_id = Uuid::new_v4();
            let step_ms = 30 + (*turn_idx as i64 * 15);
            use crate::domain::workflow::WorkflowRunStep;
            let ws = WorkflowRunStep {
                id: step_id,
                run_id,
                node_id: Uuid::new_v4(),
                order_index: *turn_idx,
                status: RunStatus::Running,
                input: serde_json::json!({"role": role}),
                output: serde_json::json!({}),
                error: None,
                duration_ms: Some(step_ms),
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            };
            RunRepo.create_step(&conn, &ws)?;
            RunRepo.append_log(
                &conn,
                step_id,
                0,
                "info",
                "engine",
                &format!("Turn {turn_idx}: {role} message"),
                None,
            )?;
            RunRepo.append_log(
                &conn,
                step_id,
                1,
                "info",
                if *role == "assistant" {
                    "model"
                } else {
                    "user"
                },
                content,
                None,
            )?;

            RunRepo.update_step_status(
                &conn,
                step_id,
                RunStatus::Completed,
                Some(serde_json::json!({"role": role, "content": content})),
                None,
                Some(step_ms),
            )?;
            total_ms += step_ms;
        }

        let output = serde_json::json!({
            "agent_name": agent.name,
            "agent_role": agent.role,
            "conversation": turns.iter().map(|(ti, r, c)| serde_json::json!({"turn": ti, "role": r, "content": c})).collect::<Vec<_>>(),
            "summary": {"total_turns": turns.len(), "total_tool_calls": 1, "tokens_used": {"input": 50, "output": 120}, "cost": 0.0},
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
                action: "agent.run".into(),
                capability: "model.call".into(),
                target: format!("agent:{}", agent.name),
                result: AuditResult::Completed,
                detail: serde_json::json!({"run_id": run_id.to_string(), "agent_id": agent_id.to_string(), "turns": turns.len()}),
                created_at: chrono::Utc::now(),
            },
        );

        Ok(serde_json::json!({
            "run_id": run_id.to_string(),
            "agent_id": agent_id.to_string(),
            "agent_name": agent.name,
            "status": "completed",
            "conversation": turns.iter().map(|(ti, r, c)| serde_json::json!({"turn": ti, "role": r, "content": c})).collect::<Vec<_>>(),
            "summary": {"total_turns": turns.len(), "total_tool_calls": 1, "tokens_used": {"input": 50, "output": 120}, "cost": 0.0},
            "total_duration_ms": total_ms,
        }))
    }
}
