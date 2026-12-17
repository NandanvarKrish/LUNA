import { invoke } from "@tauri-apps/api/core";

export interface SystemTelemetry {
  cpu_usage_pct: number;
  total_ram_gb: number;
  used_ram_gb: number;
  available_ram_gb: number;
  disk_available_gb: number;
  macos_memory_free_pct: number | null;
  pressure_level: string;
}

export interface BootstrapStatus {
  app_name: string;
  version: string;
  offline_lock: boolean;
  default_model: string;
  default_think: boolean;
  sidecar_status: string;
  ollama: {
    reachable: boolean;
    host?: string;
    local_models?: string[];
    excluded_cloud_models?: string[];
    error?: string;
  };
  telemetry: SystemTelemetry;
}

export interface AuditEntry {
  id: number;
  timestamp_utc: string;
  trace_id: string;
  initiator: string;
  tool_id: string;
  args_summary: string;
  risk_tier: string;
  policy_decision: string;
  execution_status: string;
}

export interface ConversationRecord {
  id: string;
  title: string;
  incognito: boolean;
  created_at: string;
}

export interface MessageRecord {
  id: string;
  conversation_id: string;
  role: string;
  content: string;
  model_id: string | null;
  created_at: string;
}

export interface MemoryRecord {
  id: string;
  category: string;
  content: string;
  source_conversation_id: string | null;
  active: boolean;
  created_at: string;
  updated_at: string;
}

export interface ResidentModel {
  name: string;
  size_gb: number;
  vram_gb: number;
}

export const getBootstrapStatus = () => invoke<BootstrapStatus>("get_bootstrap_status");
export const getTelemetry = () => invoke<SystemTelemetry>("get_telemetry");
export const setOfflineLock = (enabled: boolean) => invoke<boolean>("set_offline_lock", { enabled });
export const getRecentAudit = () => invoke<AuditEntry[]>("get_recent_audit");
export const sendLocalChat = (message: string, conversationId?: string) =>
  invoke<Record<string, unknown>>("send_local_chat", { message, conversationId });
export const toggleFloatingWindow = () => invoke<boolean>("toggle_floating_window");
export const approvePendingProposal = (params: {
  approvalToken: string;
  toolId: string;
  args: unknown;
  strongConfirmPhrase?: string;
}) => invoke<Record<string, unknown>>("approve_pending_proposal", params);

export const createConversation = (title: string, incognito = false) =>
  invoke<ConversationRecord>("create_conversation_cmd", { title, incognito });
export const listConversations = () => invoke<ConversationRecord[]>("list_conversations_cmd");
export const getConversationMessages = (conversationId: string) =>
  invoke<MessageRecord[]>("get_conversation_messages_cmd", { conversationId });
export const deleteConversation = (conversationId: string) =>
  invoke<void>("delete_conversation_cmd", { conversationId });

export const createMemory = (category: string, content: string, sourceConversationId?: string) =>
  invoke<MemoryRecord>("create_memory_cmd", { category, content, sourceConversationId });
export const listMemories = () => invoke<MemoryRecord[]>("list_memories_cmd");
export const searchMemories = (query: string) => invoke<MemoryRecord[]>("search_memories_cmd", { query });
export const deleteMemory = (memoryId: string) => invoke<void>("delete_memory_cmd", { memoryId });

export const getResidentModels = () => invoke<{ resident: ResidentModel[] }>("get_resident_models_cmd");
export const unloadModel = (model: string) => invoke<Record<string, unknown>>("unload_model_cmd", { model });
export const setActiveModel = (model: string) => invoke<string>("set_active_model_cmd", { model });
