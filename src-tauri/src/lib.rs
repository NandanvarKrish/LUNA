pub mod config;
pub mod db;
pub mod monitor;
pub mod security;
pub mod sidecar;

use config::{expand_tilde, load_config, LunaConfig};
use db::{
    append_message, create_conversation, create_memory, delete_conversation, delete_memory,
    get_conversation_messages, init_database, list_conversations, list_memories,
    search_memories_fts, search_messages_fts, ConversationRecord, MemoryRecord, MessageRecord,
};
use monitor::{collect_telemetry, SystemTelemetry};
use rusqlite::Connection;
use security::audit::{list_recent_audit, record_audit, AuditEntry};
use security::offline_lock::OfflineLock;
use security::pep::{ActionProposal, PolicyDecision, PolicyEnforcementPoint};
use serde::Serialize;
use serde_json::{json, Value};
use sidecar::SidecarManager;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager, State, Window,
};

pub struct AppState {
    pub config: LunaConfig,
    pub offline_lock: OfflineLock,
    pub pep: PolicyEnforcementPoint,
    pub db: Mutex<Connection>,
    pub sidecar: SidecarManager,
    pub sidecar_status: Mutex<String>,
    pub active_model: Mutex<String>,
}

#[derive(Serialize)]
pub struct BootstrapStatus {
    pub app_name: String,
    pub version: String,
    pub offline_lock: bool,
    pub default_model: String,
    pub default_think: bool,
    pub sidecar_status: String,
    pub ollama: Value,
    pub telemetry: SystemTelemetry,
}

#[tauri::command]
fn get_bootstrap_status(state: State<AppState>) -> BootstrapStatus {
    let sidecar_status = state
        .sidecar_status
        .lock()
        .map(|s| s.clone())
        .unwrap_or_else(|_| "unknown".into());
    let health = state
        .sidecar
        .request("GET", "/health", None)
        .unwrap_or_else(|e| json!({ "status": "unavailable", "error": e }));

    BootstrapStatus {
        app_name: state.config.app.name.clone(),
        version: state.config.app.version.clone(),
        offline_lock: state.offline_lock.is_enabled(),
        default_model: state.config.models.default_interactive_model.clone(),
        default_think: state.config.models.default_think,
        sidecar_status,
        ollama: health.get("ollama").cloned().unwrap_or(json!({ "reachable": false })),
        telemetry: collect_telemetry(),
    }
}

#[tauri::command]
fn get_telemetry() -> SystemTelemetry {
    collect_telemetry()
}

#[tauri::command]
fn set_offline_lock(enabled: bool, state: State<AppState>) -> bool {
    state.offline_lock.set_enabled(enabled);
    if let Ok(conn) = state.db.lock() {
        let _ = record_audit(
            &conn,
            "ui-offline-lock",
            "user_ui",
            "security.set_offline_lock",
            &format!("enabled={enabled}"),
            "T2",
            "user_approved",
            "verified",
        );
    }
    state.offline_lock.is_enabled()
}

#[tauri::command]
fn get_recent_audit(state: State<AppState>) -> Result<Vec<AuditEntry>, String> {
    let conn = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    list_recent_audit(&conn, 30).map_err(|e| e.to_string())
}

#[tauri::command]
fn create_conversation_cmd(
    title: String,
    incognito: bool,
    state: State<AppState>,
) -> Result<ConversationRecord, String> {
    let conn = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    let id = format!("conv-{}", chrono_like_id());
    create_conversation(&conn, &id, &title, incognito).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_conversations_cmd(state: State<AppState>) -> Result<Vec<ConversationRecord>, String> {
    let conn = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    list_conversations(&conn, 50).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_conversation_messages_cmd(
    conversation_id: String,
    state: State<AppState>,
) -> Result<Vec<MessageRecord>, String> {
    let conn = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    get_conversation_messages(&conn, &conversation_id, 100).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_conversation_cmd(conversation_id: String, state: State<AppState>) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    delete_conversation(&conn, &conversation_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn search_messages_cmd(query: String, state: State<AppState>) -> Result<Vec<(String, String, String)>, String> {
    let conn = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    search_messages_fts(&conn, &query, 25).map_err(|e| e.to_string())
}

#[tauri::command]
fn create_memory_cmd(
    category: String,
    content: String,
    source_conversation_id: Option<String>,
    state: State<AppState>,
) -> Result<MemoryRecord, String> {
    let conn = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    let id = format!("mem-{}", chrono_like_id());
    create_memory(&conn, &id, &category, &content, source_conversation_id.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_memories_cmd(state: State<AppState>) -> Result<Vec<MemoryRecord>, String> {
    let conn = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    list_memories(&conn, 100).map_err(|e| e.to_string())
}

#[tauri::command]
fn search_memories_cmd(query: String, state: State<AppState>) -> Result<Vec<MemoryRecord>, String> {
    let conn = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    search_memories_fts(&conn, &query, 25).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_memory_cmd(memory_id: String, state: State<AppState>) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "DB lock error".to_string())?;
    delete_memory(&conn, &memory_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_resident_models_cmd(state: State<AppState>) -> Result<Value, String> {
    state.sidecar.request("GET", "/models/resident", None)
}

#[tauri::command]
fn unload_model_cmd(model: String, state: State<AppState>) -> Result<Value, String> {
    let payload = json!({ "model": model });
    state.sidecar.request("POST", "/models/unload", Some(&payload))
}

#[tauri::command]
fn set_active_model_cmd(model: String, state: State<AppState>) -> Result<String, String> {
    if model.contains(":cloud") || model.ends_with("-cloud") {
        return Err("Blocked :cloud model tag per local-first policy (DEC-011).".into());
    }
    let mut guard = state.active_model.lock().map_err(|_| "Lock error".to_string())?;
    *guard = model.clone();
    Ok(model)
}

fn chrono_like_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos}")
}

#[tauri::command]
fn send_local_chat(
    message: String,
    conversation_id: Option<String>,
    state: State<AppState>,
) -> Result<Value, String> {
    let active_model = state
        .active_model
        .lock()
        .map(|m| m.clone())
        .unwrap_or_else(|_| state.config.models.default_interactive_model.clone());

    // Memory pressure guard for heavy 9B solo model
    let telem = collect_telemetry();
    if active_model == state.config.models.heavy_solo_model {
        if let Some(free) = telem.macos_memory_free_pct {
            if free < 15 {
                return Err(format!(
                    "Insufficient free memory ({free}%) to safely load heavy solo model '{active_model}'."
                ));
            }
        }
    }

    let (history_json, memories_json) = {
        let conn = state.db.lock().map_err(|_| "DB lock error".to_string())?;
        let hist = if let Some(cid) = conversation_id.as_deref() {
            let _ = append_message(&conn, &format!("msg-u-{}", chrono_like_id()), cid, "user", &message, None);
            get_conversation_messages(&conn, cid, 12)
                .unwrap_or_default()
                .into_iter()
                .map(|m| json!({"role": m.role, "content": m.content}))
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let mems = search_memories_fts(&conn, &message, 5)
            .unwrap_or_default()
            .into_iter()
            .map(|m| json!({"category": m.category, "content": m.content}))
            .collect::<Vec<_>>();
        (hist, mems)
    };

    let payload = json!({
        "model": active_model,
        "message": message,
        "think": state.config.models.default_think,
        "history": history_json,
        "memories": memories_json,
        "max_concurrent": state.config.models.max_concurrent_models,
    });
    let resp = state.sidecar.request("POST", "/chat", Some(&payload))?;

    let mut final_content = resp
        .get("content")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut total_ms = resp.get("total_ms").and_then(|v| v.as_u64()).unwrap_or(0);
    let mut final_error = resp.get("error").cloned().unwrap_or(Value::Null);

    // Evaluate any untrusted LLM tool proposals through deterministic Rust PEP
    let mut evaluated_proposals = Vec::new();
    let mut executed_tool_results = Vec::new();
    if let Some(proposals) = resp.get("proposals").and_then(|v| v.as_array()) {
        for p in proposals {
            if let Ok(prop) = serde_json::from_value::<ActionProposal>(p.clone()) {
                let decision = state.pep.evaluate(&prop, &state.offline_lock);
                let mut outcome = "pending";
                if let PolicyDecision::Allowed { .. } = &decision {
                    if prop.tool_id == "sys.get_ram" {
                        let live_telem = collect_telemetry();
                        executed_tool_results.push(json!({
                            "tool_id": "sys.get_ram",
                            "result": live_telem,
                        }));
                        outcome = "executed_t0";
                    }
                }
                if let Ok(conn) = state.db.lock() {
                    let (tier, pol) = match &decision {
                        PolicyDecision::Allowed { risk_tier, .. } => (risk_tier.as_str(), "auto_allowed"),
                        PolicyDecision::RequiresUiApproval { risk_tier, .. } => (risk_tier.as_str(), "approval_required"),
                        PolicyDecision::Denied { risk_tier, .. } => (risk_tier.as_str(), "policy_blocked"),
                    };
                    let _ = record_audit(
                        &conn,
                        &prop.proposal_id,
                        "llm_proposal",
                        &prop.tool_id,
                        &prop.args.to_string(),
                        tier,
                        pol,
                        outcome,
                    );
                }
                evaluated_proposals.push(json!({
                    "proposal": prop,
                    "decision": decision
                }));
            }
        }
    }

    // If T0 read-only tools executed in Rust Core, synthesize a natural-language reply
    if !executed_tool_results.is_empty() && final_content.is_empty() {
        let followup_payload = json!({
            "model": active_model,
            "message": message,
            "think": state.config.models.default_think,
            "history": history_json,
            "memories": memories_json,
            "max_concurrent": state.config.models.max_concurrent_models,
            "tool_results": executed_tool_results,
        });
        if let Ok(follow_resp) = state.sidecar.request("POST", "/chat", Some(&followup_payload)) {
            if let Some(c) = follow_resp.get("content").and_then(|v| v.as_str()) {
                if !c.trim().is_empty() {
                    final_content = c.to_string();
                }
            }
            if let Some(ms) = follow_resp.get("total_ms").and_then(|v| v.as_u64()) {
                total_ms += ms;
            }
            if follow_resp.get("error").is_some() && !follow_resp["error"].is_null() {
                final_error = follow_resp["error"].clone();
            }
        }
        // Deterministic fallback if model returned empty text
        if final_content.is_empty() {
            if let Some(r) = executed_tool_results.first().and_then(|x| x.get("result")) {
                let cpu = r.get("cpu_usage_pct").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let used = r.get("used_ram_gb").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let total = r.get("total_ram_gb").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let free_pct = r
                    .get("macos_memory_free_pct")
                    .and_then(|v| v.as_u64())
                    .map(|v| format!("{v}%"))
                    .unwrap_or_else(|| "N/A".to_string());
                let pressure = r.get("pressure_level").and_then(|v| v.as_str()).unwrap_or("Unknown");
                final_content = format!(
                    "Live System Telemetry: CPU {cpu:.1}% • RAM {used:.2} / {total:.2} GB • macOS Free {free_pct} (Pressure: {pressure})"
                );
            }
        }
    }

    if let Some(cid) = conversation_id.as_deref() {
        if !final_content.is_empty() {
            if let Ok(conn) = state.db.lock() {
                let _ = append_message(
                    &conn,
                    &format!("msg-a-{}", chrono_like_id()),
                    cid,
                    "assistant",
                    &final_content,
                    Some(&active_model),
                );
            }
        }
    }

    Ok(json!({
        "model": resp.get("model"),
        "content": final_content,
        "total_ms": total_ms,
        "error": final_error,
        "evaluated_proposals": evaluated_proposals,
        "tool_results": executed_tool_results
    }))
}

#[tauri::command]
fn approve_pending_proposal(
    window: Window,
    approval_token: String,
    tool_id: String,
    args: Value,
    strong_confirm_phrase: Option<String>,
    state: State<AppState>,
) -> Result<Value, String> {
    let trusted_window = matches!(window.label(), "dashboard" | "floating");
    let tier = state.pep.consume_ui_approval(
        &approval_token,
        &tool_id,
        &args,
        trusted_window,
        strong_confirm_phrase.as_deref(),
    )?;

    if let Ok(conn) = state.db.lock() {
        let _ = record_audit(
            &conn,
            &approval_token,
            &format!("ui:{}", window.label()),
            &tool_id,
            &args.to_string(),
            tier.as_str(),
            "user_approved",
            "verified_phase1_mock",
        );
    }

    Ok(json!({
        "status": "approved_and_verified",
        "risk_tier": tier.as_str(),
        "tool_id": tool_id
    }))
}

#[tauri::command]
fn toggle_floating_window(app: AppHandle) -> Result<bool, String> {
    let win = app
        .get_webview_window("floating")
        .ok_or_else(|| "Floating window not found".to_string())?;
    let is_vis = win.is_visible().unwrap_or(false);
    if is_vis {
        win.hide().map_err(|e| e.to_string())?;
        Ok(false)
    } else {
        win.show().map_err(|e| e.to_string())?;
        let _ = win.set_focus();
        Ok(true)
    }
}

fn resolve_app_support_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(home).join("Library/Application Support/LUNA")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_dir = resolve_app_support_dir();
    let _ = std::fs::create_dir_all(&app_dir);

    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    let default_toml = repo_root.join("config/default.toml");
    let user_toml = app_dir.join("config.toml");

    let cfg = load_config(Some(&default_toml), Some(&user_toml));
    let db_path = app_dir.join("luna.db");
    let conn = init_database(&db_path).expect("Failed to initialize LUNA SQLite database");

    let roots: Vec<PathBuf> = cfg
        .security
        .authorized_workspaces
        .iter()
        .map(|r| expand_tilde(r))
        .collect();

    let sock_path = app_dir.join("luna-sidecar.sock");
    let sidecar = SidecarManager::new(sock_path);
    let sidecar_dir = repo_root.join("sidecar");
    let sidecar_status = match sidecar.spawn(&sidecar_dir, &cfg.models.ollama_host) {
        Ok(()) => "running".to_string(),
        Err(e) => format!("error: {e}"),
    };

    let default_model = cfg.models.default_interactive_model.clone();
    let state = AppState {
        offline_lock: OfflineLock::new(cfg.security.offline_lock_default),
        pep: PolicyEnforcementPoint::new(roots, cfg.security.t1_single_auto_allow),
        config: cfg,
        db: Mutex::new(conn),
        sidecar,
        sidecar_status: Mutex::new(sidecar_status),
        active_model: Mutex::new(default_model),
    };

    tauri::Builder::default()
        .manage(state)
        .setup(|app| {
            let show_dash = MenuItem::with_id(app, "show_dashboard", "Show Dashboard", true, None::<&str>)?;
            let toggle_float = MenuItem::with_id(app, "toggle_floating", "Toggle Floating Assistant", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit LUNA", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_dash, &toggle_float, &quit])?;

            let _tray = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("LUNA — Local-First AI")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show_dashboard" => {
                        if let Some(w) = app.get_webview_window("dashboard") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "toggle_floating" => {
                        if let Some(w) = app.get_webview_window("floating") {
                            if w.is_visible().unwrap_or(false) {
                                let _ = w.hide();
                            } else {
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                        }
                    }
                    "quit" => {
                        let state = app.state::<AppState>();
                        state.sidecar.shutdown();
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                // Keep background tray alive when floating or dashboard is closed
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_bootstrap_status,
            get_telemetry,
            set_offline_lock,
            get_recent_audit,
            send_local_chat,
            approve_pending_proposal,
            toggle_floating_window,
            create_conversation_cmd,
            list_conversations_cmd,
            get_conversation_messages_cmd,
            delete_conversation_cmd,
            search_messages_cmd,
            create_memory_cmd,
            list_memories_cmd,
            search_memories_cmd,
            delete_memory_cmd,
            get_resident_models_cmd,
            unload_model_cmd,
            set_active_model_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running LUNA");
}

#[cfg(test)]
mod tests {
    use super::db::{fts_insert_note, fts_search_notes, init_database};
    use super::security::offline_lock::OfflineLock;
    use super::security::path_guard::{validate_workspace_path, PathGuardError};
    use super::security::pep::{ActionProposal, PolicyDecision, PolicyEnforcementPoint, RiskTier};
    use serde_json::json;

    #[test]
    fn pep_blocks_offline_lock_web_calls() {
        let lock = OfflineLock::new(true);
        let pep = PolicyEnforcementPoint::new(vec![std::env::temp_dir()], true);
        let prop = ActionProposal {
            proposal_id: "p1".into(),
            tool_id: "web.search".into(),
            args: json!({"query": "test"}),
        };
        match pep.evaluate(&prop, &lock) {
            PolicyDecision::Denied { reason, .. } => assert!(reason.contains("Offline Lock")),
            other => panic!("Expected Denied, got {other:?}"),
        }
    }

    #[test]
    fn pep_ignores_llm_forged_user_confirmed_and_binds_args() {
        let lock = OfflineLock::new(true);
        let pep = PolicyEnforcementPoint::new(vec![std::env::temp_dir()], true);
        let tmp_file = std::env::temp_dir().join("temp_test.log");
        let prop = ActionProposal {
            proposal_id: "p2".into(),
            tool_id: "fs.delete_permanent".into(),
            args: json!({"path": tmp_file.to_string_lossy(), "user_confirmed": true}),
        };

        let token = match pep.evaluate(&prop, &lock) {
            PolicyDecision::RequiresUiApproval {
                risk_tier,
                approval_token,
                requires_strong_confirm,
                ..
            } => {
                assert_eq!(risk_tier, RiskTier::T3DestructiveOrPrivileged);
                assert!(requires_strong_confirm);
                approval_token
            }
            other => panic!("Expected RequiresUiApproval, got {other:?}"),
        };

        // Untrusted window rejected
        assert!(pep
            .consume_ui_approval(&token, "fs.delete_permanent", &prop.args, false, Some("CONFIRM"))
            .is_err());

        // Mutated arguments rejected
        let mutated = json!({"path": std::env::temp_dir().join("other.log").to_string_lossy()});
        assert!(pep
            .consume_ui_approval(&token, "fs.delete_permanent", &mutated, true, Some("CONFIRM"))
            .is_err());

        // Exact args + trusted UI + strong phrase succeeds once
        assert!(pep
            .consume_ui_approval(&token, "fs.delete_permanent", &prop.args, true, Some("CONFIRM"))
            .is_ok());
        // Replay rejected
        assert!(pep
            .consume_ui_approval(&token, "fs.delete_permanent", &prop.args, true, Some("CONFIRM"))
            .is_err());
    }

    #[test]
    fn path_guard_blocks_traversal_and_protected_dirs() {
        let root = std::env::temp_dir();
        assert_eq!(
            validate_workspace_path("../etc/passwd", &[root.clone()]),
            Err(PathGuardError::TraversalAttempt)
        );
        assert_eq!(
            validate_workspace_path("/System/Library", &[root]),
            Err(PathGuardError::ProtectedPath)
        );
    }

    #[test]
    fn sqlite_wal_and_fts5_roundtrip() {
        let dir = std::env::temp_dir().join(format!("luna_db_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let db_path = dir.join("luna.db");
        let conn = init_database(&db_path).expect("db init");
        fts_insert_note(&conn, "n1", "M5 Architecture", "Local SQLite FTS5 works offline").expect("insert");
        let hits = fts_search_notes(&conn, "FTS5").expect("search");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].0, "n1");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn phase2_conversations_incognito_and_memory_fts5() {
        use super::db::{
            append_message, create_conversation, create_memory, delete_conversation, delete_memory,
            get_conversation_messages, list_conversations, list_memories, search_memories_fts,
            search_messages_fts,
        };
        let dir = std::env::temp_dir().join(format!("luna_p2_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let conn = init_database(&dir.join("luna.db")).expect("db init");

        // Normal conversation persists & indexes in FTS5
        let conv = create_conversation(&conn, "c1", "M5 Planning", false).expect("create conv");
        assert_eq!(conv.title, "M5 Planning");
        assert_eq!(list_conversations(&conn, 10).unwrap().len(), 1);
        append_message(&conn, "m1", "c1", "user", "Use qwen3:8b for local chat", None).unwrap();
        assert_eq!(get_conversation_messages(&conn, "c1", 10).unwrap().len(), 1);
        assert_eq!(search_messages_fts(&conn, "qwen3", 10).unwrap().len(), 1);

        // Incognito conversation does NOT write messages to DB
        create_conversation(&conn, "c2", "Private", true).expect("create incog");
        append_message(&conn, "m2", "c2", "user", "Secret incognito text", None).unwrap();
        assert_eq!(get_conversation_messages(&conn, "c2", 10).unwrap().len(), 0);
        assert_eq!(search_messages_fts(&conn, "incognito", 10).unwrap().len(), 0);

        // Memory CRUD + FTS5 + Delete
        create_memory(&conn, "mem1", "preference", "Prefer concise offline answers", Some("c1")).unwrap();
        assert_eq!(list_memories(&conn, 10).unwrap().len(), 1);
        assert_eq!(search_memories_fts(&conn, "concise", 10).unwrap().len(), 1);
        delete_memory(&conn, "mem1").unwrap();
        assert_eq!(list_memories(&conn, 10).unwrap().len(), 0);
        assert_eq!(search_memories_fts(&conn, "concise", 10).unwrap().len(), 0);

        // Delete conversation removes FTS5 entries
        delete_conversation(&conn, "c1").unwrap();
        assert_eq!(search_messages_fts(&conn, "qwen3", 10).unwrap().len(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
