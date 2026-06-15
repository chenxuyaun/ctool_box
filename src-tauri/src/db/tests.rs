#[cfg(test)]
mod db_tests {
    use crate::db::repository::*;
    use crate::db::DbPool;
    use crate::domain::{
        agent::{Agent, AgentMemoryConfig, AgentStrategy, AgentToolPermission},
        audit_log::{AuditLog, AuditResult},
        common::RunStatus,
        model_provider::{ModelConfig, ModelProvider, ProviderKind},
        permission::Capability,
        plugin::{PluginManifest, PluginPermissionDecl},
        prompt_template::PromptTemplate,
        secret_ref::{SecretRef, SecretStore},
        skill::{Skill, SkillStep, SkillStepKind, SkillTestCase},
        workflow::{
            LogLevel, Workflow, WorkflowLayout, WorkflowNode, WorkflowNodeType, WorkflowRun,
            WorkflowRunStep,
        },
    };
    use uuid::Uuid;

    fn test_db() -> DbPool {
        DbPool::open_memory().expect("failed to open test db")
    }

    fn now() -> chrono::DateTime<chrono::Utc> {
        chrono::Utc::now()
    }

    // ─── Migration Tests ───

    #[test]
    fn migration_creates_all_18_tables() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let tables = vec![
            "_migrations",
            "secret_refs",
            "model_providers",
            "model_configs",
            "prompt_templates",
            "skills",
            "skill_steps",
            "skill_test_cases",
            "agents",
            "agent_tool_permissions",
            "workflows",
            "workflow_nodes",
            "workflow_runs",
            "workflow_run_steps",
            "run_step_logs",
            "plugin_manifests",
            "plugin_permissions",
            "app_settings",
            "audit_logs",
        ];
        for table in tables {
            let count: i64 = conn
                .query_row(&format!("SELECT COUNT(*) FROM {}", table), [], |r| r.get(0))
                .unwrap();
            std::hint::black_box(count);
        }
    }

    #[test]
    fn migration_is_idempotent() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        // Run migration twice — should not fail
        crate::db::migrations::run(&conn).expect("second migration should succeed");
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM _migrations", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1, "only one migration record");
    }

    #[test]
    fn foreign_keys_enabled() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let fk: i64 = conn
            .pragma_query_value(None, "foreign_keys", |r| r.get(0))
            .unwrap();
        assert_eq!(fk, 1, "foreign_keys must be ON");
    }

    #[test]
    fn foreign_key_enforced() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        // Try inserting a model_config with non-existent provider_id
        let bad_config_id = Uuid::new_v4();
        let result = conn.execute(
            "INSERT INTO model_configs (id, provider_id, name, model_id, context_length, default_temperature, price_note, enabled, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            rusqlite::params![
                bad_config_id.to_string(),
                Uuid::new_v4().to_string(), // non-existent provider
                "test",
                "gpt-4o",
                8192,
                0.7,
                "",
                1,
                now().to_rfc3339(),
                now().to_rfc3339(),
            ],
        );
        assert!(
            result.is_err(),
            "should reject config with missing FK provider"
        );
    }

    // ─── Model Provider CRUD ───

    #[test]
    fn model_provider_crud() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let repo = ModelRepo;

        // Create
        let p = ModelProvider {
            id: Uuid::new_v4(),
            name: "Test OpenAI".into(),
            kind: ProviderKind::OpenAI,
            base_url: "https://api.openai.com".into(),
            enabled: true,
            created_at: now(),
            updated_at: now(),
        };
        let created = repo.insert_provider(&conn, &p).unwrap();
        assert_eq!(created.name, "Test OpenAI");

        // Get
        let found = repo.get_provider(&conn, p.id).unwrap().unwrap();
        assert_eq!(found.name, "Test OpenAI");

        // List
        let list = repo.list_providers(&conn).unwrap();
        assert_eq!(list.len(), 1);

        // Update
        let mut updated = found;
        updated.name = "Updated OpenAI".into();
        let result = repo.update_provider(&conn, &updated).unwrap();
        assert_eq!(result.name, "Updated OpenAI");

        // Delete
        repo.delete_provider(&conn, p.id).unwrap();
        assert!(repo.get_provider(&conn, p.id).unwrap().is_none());
    }

    // ─── Model Config CRUD ───

    #[test]
    fn model_config_crud() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let repo = ModelRepo;

        let provider = ModelProvider {
            id: Uuid::new_v4(),
            name: "Test".into(),
            kind: ProviderKind::Custom,
            base_url: "".into(),
            enabled: true,
            created_at: now(),
            updated_at: now(),
        };
        repo.insert_provider(&conn, &provider).unwrap();

        let c = ModelConfig {
            id: Uuid::new_v4(),
            provider_id: provider.id,
            name: "GPT-4o".into(),
            model_id: "gpt-4o".into(),
            api_key_ref_id: None,
            context_length: 128000,
            default_temperature: 0.7,
            price_note: "$2.50/1M".into(),
            enabled: true,
            created_at: now(),
            updated_at: now(),
        };
        let created = repo.insert_config(&conn, &c).unwrap();
        assert_eq!(created.context_length, 128000);

        let found = repo.get_config(&conn, c.id).unwrap().unwrap();
        assert_eq!(found.name, "GPT-4o");

        repo.delete_config(&conn, c.id).unwrap();
        assert!(repo.get_config(&conn, c.id).unwrap().is_none());
    }

    // ─── Secret Ref CRUD ───

    #[test]
    fn secret_ref_crud() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let repo = ModelRepo;

        let s = SecretRef {
            id: Uuid::new_v4(),
            alias: "openai-main".into(),
            store: SecretStore::OsKeychain,
            key_name: "ai-toolbox/openai-api-key".into(),
            created_at: now(),
            updated_at: now(),
        };
        repo.insert_secret_ref(&conn, &s).unwrap();

        let found = repo
            .get_secret_ref_by_alias(&conn, "openai-main")
            .unwrap()
            .unwrap();
        assert_eq!(found.store, SecretStore::OsKeychain);

        repo.delete_secret_ref(&conn, s.id).unwrap();
        assert!(repo
            .get_secret_ref_by_alias(&conn, "openai-main")
            .unwrap()
            .is_none());
    }

    // ─── Prompt Template CRUD ───

    #[test]
    fn prompt_template_crud() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let repo = PromptRepo;

        let p = PromptTemplate {
            id: Uuid::new_v4(),
            name: "Translate".into(),
            category: "translation".into(),
            body: "Translate {{source}} to {{target}}".into(),
            variables: vec!["source".into(), "target".into()],
            favorite: true,
            version: "1.0.0".into(),
            bound_skill_id: None,
            bound_agent_id: None,
            created_at: now(),
            updated_at: now(),
        };
        repo.insert(&conn, &p).unwrap();

        let found = repo.get(&conn, p.id).unwrap().unwrap();
        assert_eq!(found.variables.len(), 2);
        assert!(found.favorite);

        // Update
        let mut u = found;
        u.favorite = false;
        repo.update(&conn, &u).unwrap();
        assert!(!repo.get(&conn, p.id).unwrap().unwrap().favorite);

        repo.delete(&conn, p.id).unwrap();
        assert!(repo.get(&conn, p.id).unwrap().is_none());
    }

    // ─── Skill + Steps + Test Cases CRUD ───

    #[test]
    fn skill_with_steps_and_test_cases() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let repo = SkillRepo;

        let skill = Skill {
            id: Uuid::new_v4(),
            name: "Summarize PDF".into(),
            description: "Read PDF and summarize".into(),
            trigger_scenario: "User uploads PDF".into(),
            input_schema: serde_json::json!({"type": "object"}),
            depends_tools: vec!["file_read".into(), "model_call".into()],
            version: "1.0.0".into(),
            enabled: true,
            created_at: now(),
            updated_at: now(),
            steps: None,
            test_cases: None,
        };
        repo.insert(&conn, &skill).unwrap();

        // Steps
        let step = SkillStep {
            id: Uuid::new_v4(),
            skill_id: skill.id,
            order_index: 0,
            kind: SkillStepKind::TextInput,
            config: serde_json::json!({"prompt": "Enter text"}),
            created_at: now(),
            updated_at: now(),
        };
        repo.insert_step(&conn, &step).unwrap();
        let steps = repo.list_steps(&conn, skill.id).unwrap();
        assert_eq!(steps.len(), 1);

        // Test case
        let tc = SkillTestCase {
            id: Uuid::new_v4(),
            skill_id: skill.id,
            name: "Basic".into(),
            input: serde_json::json!({"text": "hello"}),
            expected: serde_json::json!({"status": "completed"}),
            created_at: now(),
            updated_at: now(),
        };
        repo.insert_test_case(&conn, &tc).unwrap();
        let cases = repo.list_test_cases(&conn, skill.id).unwrap();
        assert_eq!(cases.len(), 1);

        // Cleanup
        repo.delete_test_case(&conn, tc.id).unwrap();
        repo.delete_step(&conn, step.id).unwrap();
        repo.delete(&conn, skill.id).unwrap();
    }

    // ─── Agent + Permissions CRUD ───

    #[test]
    fn agent_with_permissions() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let repo = AgentRepo;

        let agent = Agent {
            id: Uuid::new_v4(),
            name: "File Assistant".into(),
            role: "File organizer".into(),
            system_prompt: "You organize files.".into(),
            allowed_tools: vec!["file_read".into(), "model_call".into()],
            permission_scope: serde_json::json!({}),
            memory_config: AgentMemoryConfig {
                memory_type: crate::domain::agent::MemoryType::None,
                max_turns: 10,
                persist: false,
            },
            strategy: AgentStrategy {
                max_retries: 2,
                timeout_ms: 30000,
                stop_condition: "".into(),
            },
            enabled: true,
            created_at: now(),
            updated_at: now(),
        };
        repo.insert(&conn, &agent).unwrap();

        let perm = AgentToolPermission {
            id: Uuid::new_v4(),
            agent_id: agent.id,
            capability: Capability::ModelCall,
            allowed: true,
            require_confirm: false,
            created_at: now(),
            updated_at: now(),
        };
        repo.insert_permission(&conn, &perm).unwrap();

        let perms = repo.list_permissions(&conn, agent.id).unwrap();
        assert_eq!(perms.len(), 1);
        assert_eq!(perms[0].capability, Capability::ModelCall);

        repo.delete(&conn, agent.id).unwrap();
    }

    // ─── Workflow + Nodes CRUD ───

    #[test]
    fn workflow_with_nodes() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let repo = WorkflowRepo;

        let wf = Workflow {
            id: Uuid::new_v4(),
            name: "Translate Pipeline".into(),
            description: "Text input → prompt → model → output".into(),
            layout: WorkflowLayout::List,
            version: "1.0.0".into(),
            created_at: now(),
            updated_at: now(),
            nodes: None,
        };
        repo.insert(&conn, &wf).unwrap();

        let node = WorkflowNode {
            id: Uuid::new_v4(),
            workflow_id: wf.id,
            order_index: 0,
            node_type: WorkflowNodeType::TextInput,
            config: serde_json::json!({"label": "Type your text"}),
            next_on_success: None,
            next_on_failure: None,
            created_at: now(),
            updated_at: now(),
        };
        repo.insert_node(&conn, &node).unwrap();
        let nodes = repo.list_nodes(&conn, wf.id).unwrap();
        assert_eq!(nodes.len(), 1);

        repo.delete_node(&conn, node.id).unwrap();
        repo.delete(&conn, wf.id).unwrap();
    }

    // ─── Run Log Repository Tests ───

    #[test]
    fn run_log_full_lifecycle() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let run_repo = RunRepo;

        // Create a workflow first (FK constraint)
        let wf = Workflow {
            id: Uuid::new_v4(),
            name: "Test WF".into(),
            description: "".into(),
            layout: WorkflowLayout::List,
            version: "1".into(),
            created_at: now(),
            updated_at: now(),
            nodes: None,
        };
        WorkflowRepo.insert(&conn, &wf).unwrap();

        // Create run
        let run = WorkflowRun {
            id: Uuid::new_v4(),
            workflow_id: wf.id,
            status: RunStatus::Pending,
            input: serde_json::json!({"text": "hello"}),
            output: serde_json::json!({}),
            error: None,
            started_at: None,
            ended_at: None,
            duration_ms: None,
            token_in: None,
            token_out: None,
            cost: None,
            created_at: now(),
            updated_at: now(),
        };
        let created = run_repo.create_run(&conn, &run).unwrap();
        assert_eq!(created.status, RunStatus::Pending);

        // Create step
        let step = WorkflowRunStep {
            id: Uuid::new_v4(),
            run_id: run.id,
            node_id: Uuid::new_v4(),
            order_index: 0,
            status: RunStatus::Running,
            input: serde_json::json!({"text": "hello"}),
            output: serde_json::json!({}),
            error: None,
            duration_ms: None,
            created_at: now(),
            updated_at: now(),
        };
        run_repo.create_step(&conn, &step).unwrap();

        // Append logs
        run_repo
            .append_log(&conn, step.id, 0, "info", "engine", "Step started", None)
            .unwrap();
        run_repo
            .append_log(&conn, step.id, 1, "info", "engine", "Processing...", None)
            .unwrap();
        run_repo
            .append_log(
                &conn,
                step.id,
                2,
                "debug",
                "model",
                "Mock response generated",
                Some(&serde_json::json!({"mock": true})),
            )
            .unwrap();

        let logs = run_repo.get_logs(&conn, step.id).unwrap();
        assert_eq!(logs.len(), 3);
        assert_eq!(logs[0].level, LogLevel::Info);
        assert_eq!(logs[2].source, "model");

        // Update step status
        run_repo
            .update_step_status(
                &conn,
                step.id,
                RunStatus::Completed,
                Some(serde_json::json!({"result": "ok"})),
                None,
                Some(1500),
            )
            .unwrap();

        let steps = run_repo.list_steps_by_run(&conn, run.id).unwrap();
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].status, RunStatus::Completed);
        assert_eq!(steps[0].duration_ms, Some(1500));

        // Update run status to completed
        run_repo
            .update_run_status(
                &conn,
                run.id,
                RunStatus::Completed,
                Some(serde_json::json!({"final": "ok"})),
                None,
            )
            .unwrap();

        let found_run = run_repo.get_run(&conn, run.id).unwrap().unwrap();
        assert_eq!(found_run.status, RunStatus::Completed);
        assert!(found_run.ended_at.is_some());

        // List runs
        let runs = run_repo.list_runs(&conn, Some(wf.id), None).unwrap();
        assert_eq!(runs.len(), 1);
    }

    // ─── Audit Log Tests ───

    #[test]
    fn audit_log_all_statuses() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let repo = AuditRepo;

        let entries = vec![
            (AuditResult::Allowed, "allow"),
            (AuditResult::Denied, "deny"),
            (AuditResult::Confirmed, "confirm"),
            (AuditResult::Started, "start"),
            (AuditResult::Completed, "complete"),
            (AuditResult::Cancelled, "cancel"),
            (AuditResult::Error, "error"),
        ];

        for (result, detail_val) in &entries {
            let entry = AuditLog {
                id: Uuid::new_v4(),
                actor: "test-user".into(),
                action: "model.call".into(),
                capability: "model.call".into(),
                target: "workflow-1".into(),
                result: result.clone(),
                detail: serde_json::json!({"detail": detail_val}),
                created_at: now(),
            };
            repo.insert(&conn, &entry).unwrap();
        }

        // List all
        let all = repo.list(&conn, 20).unwrap();
        assert_eq!(all.len(), 7);

        // Each status value is stored and retrievable
        assert!(all.iter().any(|e| matches!(e.result, AuditResult::Allowed)));
        assert!(all.iter().any(|e| matches!(e.result, AuditResult::Denied)));
        assert!(all
            .iter()
            .any(|e| matches!(e.result, AuditResult::Confirmed)));
        assert!(all.iter().any(|e| matches!(e.result, AuditResult::Started)));
        assert!(all
            .iter()
            .any(|e| matches!(e.result, AuditResult::Completed)));
        assert!(all
            .iter()
            .any(|e| matches!(e.result, AuditResult::Cancelled)));
        assert!(all.iter().any(|e| matches!(e.result, AuditResult::Error)));

        // List by actor
        let by_actor = repo.list_by_actor(&conn, "test-user", 10).unwrap();
        assert_eq!(by_actor.len(), 7);
    }

    // ─── JSON Round-Trip Tests ───

    #[test]
    fn json_roundtrip_skill_input_schema() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let repo = SkillRepo;

        let schema = serde_json::json!({
            "type": "object",
            "properties": {
                "text": {"type": "string", "description": "Input text"},
                "language": {"type": "string", "enum": ["en", "zh", "ja"]}
            },
            "required": ["text"]
        });

        let skill = Skill {
            id: Uuid::new_v4(),
            name: "JSON Test".into(),
            description: "".into(),
            trigger_scenario: "".into(),
            input_schema: schema.clone(),
            depends_tools: vec![],
            version: "1".into(),
            enabled: true,
            created_at: now(),
            updated_at: now(),
            steps: None,
            test_cases: None,
        };
        repo.insert(&conn, &skill).unwrap();

        let found = repo.get(&conn, skill.id).unwrap().unwrap();
        assert_eq!(found.input_schema, schema);
        repo.delete(&conn, skill.id).unwrap();
    }

    #[test]
    fn json_roundtrip_agent_config() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let repo = AgentRepo;

        let agent = Agent {
            id: Uuid::new_v4(),
            name: "JSON Agent".into(),
            role: "".into(),
            system_prompt: "".into(),
            allowed_tools: vec!["model_call".into()],
            permission_scope: serde_json::json!({"fs.read": "workspace", "model.call": "full"}),
            memory_config: AgentMemoryConfig {
                memory_type: crate::domain::agent::MemoryType::SlidingWindow,
                max_turns: 20,
                persist: true,
            },
            strategy: AgentStrategy {
                max_retries: 3,
                timeout_ms: 60000,
                stop_condition: "task_done".into(),
            },
            enabled: true,
            created_at: now(),
            updated_at: now(),
        };
        repo.insert(&conn, &agent).unwrap();

        let found = repo.get(&conn, agent.id).unwrap().unwrap();
        assert_eq!(found.allowed_tools, vec!["model_call"]);
        assert_eq!(
            found.permission_scope,
            serde_json::json!({"fs.read": "workspace", "model.call": "full"})
        );
        assert_eq!(found.memory_config.max_turns, 20);
        assert_eq!(found.strategy.max_retries, 3);
        repo.delete(&conn, agent.id).unwrap();
    }

    #[test]
    fn json_roundtrip_workflow_node_config() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();

        let wf = Workflow {
            id: Uuid::new_v4(),
            name: "Config Test".into(),
            description: "".into(),
            layout: WorkflowLayout::List,
            version: "1".into(),
            created_at: now(),
            updated_at: now(),
            nodes: None,
        };
        WorkflowRepo.insert(&conn, &wf).unwrap();

        let config = serde_json::json!({
            "promptTemplateId": Uuid::new_v4().to_string(),
            "variableOverrides": {"grade": "5th", "topic": "science"}
        });
        let node = WorkflowNode {
            id: Uuid::new_v4(),
            workflow_id: wf.id,
            order_index: 0,
            node_type: WorkflowNodeType::PromptTemplate,
            config: config.clone(),
            next_on_success: None,
            next_on_failure: None,
            created_at: now(),
            updated_at: now(),
        };
        WorkflowRepo.insert_node(&conn, &node).unwrap();

        let nodes = WorkflowRepo.list_nodes(&conn, wf.id).unwrap();
        assert_eq!(nodes[0].config, config);
    }

    // ─── App Settings Test ───

    #[test]
    fn app_settings_crud() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let repo = SettingRepo;

        let setting = crate::domain::app_setting::AppSetting {
            key: "theme".into(),
            value: serde_json::json!({"mode": "dark"}),
            updated_at: now(),
        };
        repo.set(&conn, &setting).unwrap();

        let found = repo.get(&conn, "theme").unwrap().unwrap();
        assert_eq!(found.value, serde_json::json!({"mode": "dark"}));

        // Upsert
        let updated = crate::domain::app_setting::AppSetting {
            key: "theme".into(),
            value: serde_json::json!({"mode": "light"}),
            updated_at: now(),
        };
        repo.set(&conn, &updated).unwrap();
        assert_eq!(
            repo.get(&conn, "theme").unwrap().unwrap().value,
            serde_json::json!({"mode": "light"})
        );

        let list = repo.list(&conn).unwrap();
        assert_eq!(list.len(), 1);
    }

    // ─── Plugin Manifest Test ───

    #[test]
    fn plugin_manifest_insert_and_list() {
        let db = test_db();
        let conn = db.conn.lock().unwrap();
        let repo = PluginRepo;

        let m = PluginManifest {
            id: Uuid::new_v4(),
            name: "File Converter".into(),
            version: "1.0.0".into(),
            description: "Converts files".into(),
            permissions: vec![
                PluginPermissionDecl::FileRead,
                PluginPermissionDecl::FileWrite,
            ],
            entry: "".into(),
            settings_schema: serde_json::json!({}),
            builtin: true,
            enabled: true,
            created_at: now(),
            updated_at: now(),
        };
        repo.insert_manifest(&conn, &m).unwrap();

        let list = repo.list_manifests(&conn).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].permissions.len(), 2);

        let found = repo.get_manifest(&conn, m.id).unwrap().unwrap();
        assert!(found.builtin);

        repo.delete_manifest(&conn, m.id).unwrap();
        assert_eq!(repo.list_manifests(&conn).unwrap().len(), 0);
    }
}
