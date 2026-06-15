// Mock Workflow Engine — sequential node execution for MVP testing
use crate::db::repository::{AuditRepo, RunRepo, WorkflowRepo};
use crate::db::DbPool;
use crate::domain::{
    audit_log::{AuditLog, AuditResult},
    common::RunStatus,
    workflow::WorkflowNodeType,
    AppError, AppResult,
};
use uuid::Uuid;

pub struct WorkflowEngine;

impl WorkflowEngine {
    pub fn run(
        db: &DbPool,
        workflow_id: Uuid,
        input: serde_json::Value,
    ) -> AppResult<serde_json::Value> {
        let conn = db
            .conn
            .lock()
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let wf_repo = WorkflowRepo;

        let wf = wf_repo
            .get(&conn, workflow_id)?
            .ok_or_else(|| AppError::NotFound(format!("workflow {workflow_id}")))?;
        let nodes = wf_repo.list_nodes(&conn, workflow_id)?;
        if nodes.is_empty() {
            return Err(AppError::Validation("workflow has no nodes".into()));
        }

        let run_id = Uuid::new_v4();
        use crate::domain::workflow::WorkflowRun;
        let run = WorkflowRun {
            id: run_id,
            workflow_id,
            status: RunStatus::Running,
            input: input.clone(),
            output: serde_json::json!({}),
            error: None,
            started_at: Some(chrono::Utc::now()),
            ended_at: None,
            duration_ms: None,
            token_in: Some(0),
            token_out: Some(0),
            cost: Some(0.0),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        RunRepo.create_run(&conn, &run)?;

        let mut total_ms = 0i64;
        let mut total_tokens_in = 0i64;
        let mut total_tokens_out = 0i64;
        let mut node_outputs: Vec<serde_json::Value> = Vec::new();

        for (i, node) in nodes.iter().enumerate() {
            let step_id = Uuid::new_v4();
            let step_ms = 40 + (i as i64 * 20);
            use crate::domain::workflow::WorkflowRunStep;
            let ws = WorkflowRunStep {
                id: step_id,
                run_id,
                node_id: node.id,
                order_index: node.order_index,
                status: RunStatus::Running,
                input: serde_json::json!({"node_type": format!("{:?}", node.node_type)}),
                output: serde_json::json!({}),
                error: None,
                duration_ms: Some(step_ms),
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            };
            RunRepo.create_step(&conn, &ws)?;

            let type_str = format!("{:?}", node.node_type);
            RunRepo.append_log(
                &conn,
                step_id,
                0,
                "info",
                "engine",
                &format!("Node {i} ({type_str}): started"),
                None,
            )?;

            let mock_output = match node.node_type {
                WorkflowNodeType::TextInput => {
                    serde_json::json!({"value": "mock text input value"})
                }
                WorkflowNodeType::PromptTemplate => {
                    serde_json::json!({"renderedPrompt": "[Mock] Rendered prompt with variables"})
                }
                WorkflowNodeType::ModelCall => {
                    total_tokens_in += 20;
                    total_tokens_out += 50;
                    serde_json::json!({"text": "[Mock model response] Generated content for workflow node", "usage": {"input_tokens": 20, "output_tokens": 50}})
                }
                WorkflowNodeType::SkillCall => {
                    serde_json::json!({"success": true, "result": {"mock_skill": "completed"}})
                }
                WorkflowNodeType::AgentCall => {
                    serde_json::json!({"success": true, "result": {"mock_agent": "completed"}})
                }
                WorkflowNodeType::Output => {
                    serde_json::json!({"formatted": "Mock final output from workflow"})
                }
                _ => serde_json::json!({"info": "mock placeholder for future node type"}),
            };
            RunRepo.append_log(
                &conn,
                step_id,
                1,
                "info",
                "engine",
                &format!("Node {i}: output generated"),
                None,
            )?;
            RunRepo.update_step_status(
                &conn,
                step_id,
                RunStatus::Completed,
                Some(mock_output.clone()),
                None,
                Some(step_ms),
            )?;

            node_outputs.push(serde_json::json!({
                "node_id": node.id.to_string(),
                "type": type_str,
                "status": "completed",
                "duration_ms": step_ms,
                "output": mock_output,
            }));
            total_ms += step_ms;
        }

        let output = serde_json::json!({
            "workflow_name": wf.name,
            "nodes": node_outputs,
            "total_duration_ms": total_ms,
            "token_in": total_tokens_in,
            "token_out": total_tokens_out,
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
                action: "workflow.run".into(),
                capability: "model.call".into(),
                target: format!("workflow:{}", wf.name),
                result: AuditResult::Completed,
                detail: serde_json::json!({"run_id": run_id.to_string(), "workflow_id": workflow_id.to_string(), "nodes": nodes.len()}),
                created_at: chrono::Utc::now(),
            },
        );

        Ok(serde_json::json!({
            "run_id": run_id.to_string(),
            "workflow_id": workflow_id.to_string(),
            "workflow_name": wf.name,
            "status": "completed",
            "nodes": node_outputs,
            "total_duration_ms": total_ms,
            "token_in": total_tokens_in,
            "token_out": total_tokens_out,
        }))
    }
}
