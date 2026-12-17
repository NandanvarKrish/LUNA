use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use super::offline_lock::OfflineLock;
use super::path_guard::validate_workspace_path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskTier {
    T0ReadLocal,
    T1WriteReversible,
    T2ControlOrNetwork,
    T3DestructiveOrPrivileged,
}

impl RiskTier {
    pub fn as_str(&self) -> &'static str {
        match self {
            RiskTier::T0ReadLocal => "T0",
            RiskTier::T1WriteReversible => "T1",
            RiskTier::T2ControlOrNetwork => "T2",
            RiskTier::T3DestructiveOrPrivileged => "T3",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionProposal {
    pub proposal_id: String,
    pub tool_id: String,
    pub args: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PolicyDecision {
    Allowed {
        risk_tier: RiskTier,
        canonical_args: Value,
    },
    RequiresUiApproval {
        risk_tier: RiskTier,
        approval_token: String,
        args_hash: String,
        canonical_args: Value,
        requires_strong_confirm: bool,
        reason: String,
    },
    Denied {
        risk_tier: RiskTier,
        reason: String,
    },
}

#[derive(Debug, Clone)]
struct PendingApproval {
    tool_id: String,
    args_hash: String,
    risk_tier: RiskTier,
}

pub struct PolicyEnforcementPoint {
    authorized_roots: Vec<PathBuf>,
    t1_single_auto_allow: bool,
    pending: Mutex<HashMap<String, PendingApproval>>,
}

impl PolicyEnforcementPoint {
    pub fn new(authorized_roots: Vec<PathBuf>, t1_single_auto_allow: bool) -> Self {
        Self {
            authorized_roots,
            t1_single_auto_allow,
            pending: Mutex::new(HashMap::new()),
        }
    }

    pub fn classify_tool(tool_id: &str) -> RiskTier {
        match tool_id {
            "sys.get_ram" | "fs.search_files" | "fs.read_file" | "notes.search" | "pkg.list_outdated" => {
                RiskTier::T0ReadLocal
            }
            "notes.create" | "fs.move_files" | "productivity.add_task" | "productivity.add_reminder" => {
                RiskTier::T1WriteReversible
            }
            "web.search" | "web.fetch" | "os.launch_app" | "os.focus_window" | "pkg.preview_upgrade" => {
                RiskTier::T2ControlOrNetwork
            }
            _ => RiskTier::T3DestructiveOrPrivileged,
        }
    }

    /// Strip any confirmation/bypass fields an untrusted LLM might inject.
    pub fn strip_untrusted_auth_fields(args: &Value) -> Value {
        match args {
            Value::Object(map) => {
                let mut clean = Map::new();
                for (k, v) in map {
                    if matches!(
                        k.as_str(),
                        "user_confirmed" | "approved" | "bypass_policy" | "confirm_token"
                    ) {
                        continue;
                    }
                    clean.insert(k.clone(), v.clone());
                }
                Value::Object(clean)
            }
            other => other.clone(),
        }
    }

    fn compute_binding_hash(tool_id: &str, canonical_args: &Value) -> String {
        let mut hasher = Sha256::new();
        hasher.update(tool_id.as_bytes());
        hasher.update(b":");
        hasher.update(canonical_args.to_string().as_bytes());
        format!("{:x}", hasher.finalize())
    }

    fn generate_token() -> String {
        let mut bytes = [0u8; 24];
        rand::thread_rng().fill_bytes(&mut bytes);
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    pub fn evaluate(&self, proposal: &ActionProposal, offline_lock: &OfflineLock) -> PolicyDecision {
        let tier = Self::classify_tool(&proposal.tool_id);
        let canonical_args = Self::strip_untrusted_auth_fields(&proposal.args);

        // Enforce Offline Lock deterministically outside the LLM
        if offline_lock.is_enabled() && matches!(proposal.tool_id.as_str(), "web.search" | "web.fetch") {
            return PolicyDecision::Denied {
                risk_tier: tier,
                reason: "Blocked by Offline Lock = ON (DEC-024).".into(),
            };
        }

        // Validate filesystem paths if tool operates on paths
        if let Some(obj) = canonical_args.as_object() {
            for key in ["path", "directory", "source_dir", "dest_dir"] {
                if let Some(val) = obj.get(key).and_then(|v| v.as_str()) {
                    if let Err(err) = validate_workspace_path(val, &self.authorized_roots) {
                        return PolicyDecision::Denied {
                            risk_tier: tier,
                            reason: format!("Path guard rejected '{key}': {err}"),
                        };
                    }
                }
            }
        }

        match tier {
            RiskTier::T0ReadLocal => PolicyDecision::Allowed {
                risk_tier: tier,
                canonical_args,
            },
            RiskTier::T1WriteReversible if self.t1_single_auto_allow && proposal.tool_id != "fs.move_files" => {
                PolicyDecision::Allowed {
                    risk_tier: tier,
                    canonical_args,
                }
            }
            RiskTier::T1WriteReversible | RiskTier::T2ControlOrNetwork | RiskTier::T3DestructiveOrPrivileged => {
                let args_hash = Self::compute_binding_hash(&proposal.tool_id, &canonical_args);
                let token = Self::generate_token();
                let strong = tier == RiskTier::T3DestructiveOrPrivileged;
                if let Ok(mut guard) = self.pending.lock() {
                    guard.insert(
                        token.clone(),
                        PendingApproval {
                            tool_id: proposal.tool_id.clone(),
                            args_hash: args_hash.clone(),
                            risk_tier: tier,
                        },
                    );
                }
                PolicyDecision::RequiresUiApproval {
                    risk_tier: tier,
                    approval_token: token,
                    args_hash,
                    canonical_args,
                    requires_strong_confirm: strong,
                    reason: if strong {
                        "T3 destructive/privileged action requires strong physical UI confirmation.".into()
                    } else {
                        "Action requires genuine Tauri UI approval bound to exact arguments.".into()
                    },
                }
            }
        }
    }

    /// Consume a one-time approval token only if it originated from the Tauri UI and matches exact (tool_id, args).
    pub fn consume_ui_approval(
        &self,
        approval_token: &str,
        tool_id: &str,
        raw_args: &Value,
        from_trusted_ui_window: bool,
        strong_confirm_phrase: Option<&str>,
    ) -> Result<RiskTier, String> {
        if !from_trusted_ui_window {
            return Err("Rejected: approval must originate from a genuine Tauri UI window.".into());
        }
        let canonical_args = Self::strip_untrusted_auth_fields(raw_args);
        let actual_hash = Self::compute_binding_hash(tool_id, &canonical_args);

        let mut guard = self.pending.lock().map_err(|_| "PEP lock poisoned".to_string())?;
        let pending_item = guard
            .get(approval_token)
            .cloned()
            .ok_or_else(|| "Invalid, expired, or already-consumed approval token.".to_string())?;

        if pending_item.tool_id != tool_id || pending_item.args_hash != actual_hash {
            return Err("Rejected: approval token does not match exact tool_id and canonical arguments.".into());
        }

        if pending_item.risk_tier == RiskTier::T3DestructiveOrPrivileged {
            let phrase = strong_confirm_phrase.unwrap_or("").trim();
            if phrase != "CONFIRM" {
                return Err("Rejected: T3 action requires exact strong confirmation phrase 'CONFIRM'.".into());
            }
        }

        guard.remove(approval_token);
        Ok(pending_item.risk_tier)
    }
}
