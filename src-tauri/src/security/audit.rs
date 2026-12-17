use rusqlite::{params, Connection};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct AuditEntry {
    pub id: i64,
    pub timestamp_utc: String,
    pub trace_id: String,
    pub initiator: String,
    pub tool_id: String,
    pub args_summary: String,
    pub risk_tier: String,
    pub policy_decision: String,
    pub execution_status: String,
}

pub fn record_audit(
    conn: &Connection,
    trace_id: &str,
    initiator: &str,
    tool_id: &str,
    args_summary: &str,
    risk_tier: &str,
    policy_decision: &str,
    execution_status: &str,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO audit_log (timestamp_utc, trace_id, initiator, tool_id, args_summary, risk_tier, policy_decision, execution_status)
         VALUES (datetime('now'), ?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            trace_id,
            initiator,
            tool_id,
            args_summary,
            risk_tier,
            policy_decision,
            execution_status
        ],
    )?;
    Ok(())
}

pub fn list_recent_audit(conn: &Connection, limit: i64) -> Result<Vec<AuditEntry>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, timestamp_utc, trace_id, initiator, tool_id, args_summary, risk_tier, policy_decision, execution_status
         FROM audit_log ORDER BY id DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], |r| {
        Ok(AuditEntry {
            id: r.get(0)?,
            timestamp_utc: r.get(1)?,
            trace_id: r.get(2)?,
            initiator: r.get(3)?,
            tool_id: r.get(4)?,
            args_summary: r.get(5)?,
            risk_tier: r.get(6)?,
            policy_decision: r.get(7)?,
            execution_status: r.get(8)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}
