import { useEffect, useState } from "react";
import {
  Activity,
  Brain,
  Cpu,
  EyeOff,
  Lock,
  MessageSquare,
  Plus,
  Search,
  Send,
  Shield,
  Sparkles,
  Trash2,
  Unlock,
  WifiOff,
} from "lucide-react";
import {
  approvePendingProposal,
  AuditEntry,
  BootstrapStatus,
  ConversationRecord,
  createConversation,
  createMemory,
  deleteConversation,
  deleteMemory,
  getBootstrapStatus,
  getConversationMessages,
  getRecentAudit,
  getResidentModels,
  getTelemetry,
  listConversations,
  listMemories,
  MemoryRecord,
  ResidentModel,
  searchMemories,
  sendLocalChat,
  setActiveModel,
  setOfflineLock,
  SystemTelemetry,
  toggleFloatingWindow,
  unloadModel,
} from "./ipc/luna";

interface ChatMessage {
  role: "user" | "assistant" | "system";
  text: string;
  meta?: string;
}

interface PendingApprovalItem {
  tool_id: string;
  args: unknown;
  approval_token: string;
  risk_tier: string;
  requires_strong_confirm: boolean;
  reason: string;
}

export default function App() {
  const isFloating = new URLSearchParams(window.location.search).get("surface") === "floating";
  const [status, setStatus] = useState<BootstrapStatus | null>(null);
  const [telemetry, setTelemetry] = useState<SystemTelemetry | null>(null);
  const [audit, setAudit] = useState<AuditEntry[]>([]);
  const [conversations, setConversations] = useState<ConversationRecord[]>([]);
  const [activeConvId, setActiveConvId] = useState<string | null>(null);
  const [memories, setMemories] = useState<MemoryRecord[]>([]);
  const [memSearch, setMemSearch] = useState("");
  const [newMemoryText, setNewMemoryText] = useState("");
  const [residentModels, setResidentModels] = useState<ResidentModel[]>([]);
  const [activeModel, setActiveModelState] = useState("qwen3:8b");
  const [input, setInput] = useState("");
  const [busy, setBusy] = useState(false);
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [pending, setPending] = useState<PendingApprovalItem[]>([]);
  const [confirmPhrase, setConfirmPhrase] = useState("");

  async function refreshAll() {
    try {
      const bs = await getBootstrapStatus();
      setStatus(bs);
      setTelemetry(bs.telemetry);
      setActiveModelState(bs.default_model);

      const [logs, convs, mems, resMods] = await Promise.all([
        getRecentAudit(),
        listConversations(),
        listMemories(),
        getResidentModels().catch(() => ({ resident: [] })),
      ]);
      setAudit(logs);
      setConversations(convs);
      setMemories(mems);
      setResidentModels(resMods.resident || []);

      if (convs.length > 0 && !activeConvId) {
        await selectConversation(convs[0].id);
      }
    } catch (err) {
      setMessages((m) => [...m, { role: "system", text: `Bootstrap error: ${String(err)}` }]);
    }
  }

  async function selectConversation(id: string) {
    setActiveConvId(id);
    try {
      const msgs = await getConversationMessages(id);
      setMessages(
        msgs.map((m) => ({
          role: m.role === "user" ? "user" : "assistant",
          text: m.content,
          meta: m.model_id ?? undefined,
        })),
      );
    } catch (err) {
      setMessages([{ role: "system", text: `Failed to load conversation: ${String(err)}` }]);
    }
  }

  async function handleNewConversation(incognito: boolean) {
    const label = incognito
      ? `Incognito ${new Date().toLocaleTimeString()}`
      : `Session ${new Date().toLocaleTimeString()}`;
    const conv = await createConversation(label, incognito);
    setConversations((prev) => [conv, ...prev]);
    setActiveConvId(conv.id);
    setMessages([]);
  }

  async function handleDeleteConversation(id: string) {
    await deleteConversation(id);
    const remaining = conversations.filter((c) => c.id !== id);
    setConversations(remaining);
    if (activeConvId === id) {
      setActiveConvId(remaining[0]?.id ?? null);
      if (remaining[0]) {
        await selectConversation(remaining[0].id);
      } else {
        setMessages([]);
      }
    }
  }

  async function handleAddMemory() {
    const txt = newMemoryText.trim();
    if (!txt) return;
    await createMemory("user_fact", txt, activeConvId ?? undefined);
    setNewMemoryText("");
    setMemories(await listMemories());
  }

  async function handleSearchMemory(q: string) {
    setMemSearch(q);
    if (!q.trim()) {
      setMemories(await listMemories());
    } else {
      setMemories(await searchMemories(q));
    }
  }

  async function handleDeleteMemory(id: string) {
    await deleteMemory(id);
    setMemories((prev) => prev.filter((m) => m.id !== id));
  }

  async function handleModelChange(model: string) {
    try {
      const updated = await setActiveModel(model);
      setActiveModelState(updated);
    } catch (err) {
      setMessages((m) => [...m, { role: "system", text: `Model rejected: ${String(err)}` }]);
    }
  }

  async function handleUnloadModel(model: string) {
    await unloadModel(model);
    const res = await getResidentModels().catch(() => ({ resident: [] }));
    setResidentModels(res.resident || []);
  }

  useEffect(() => {
    void refreshAll();
    const timer = setInterval(async () => {
      try {
        setTelemetry(await getTelemetry());
      } catch {
        // Ignore transient poll errors
      }
    }, 3000);
    return () => clearInterval(timer);
  }, []);

  async function handleToggleOffline() {
    if (!status) return;
    const next = await setOfflineLock(!status.offline_lock);
    setStatus({ ...status, offline_lock: next });
    setAudit(await getRecentAudit());
  }

  async function handleSend() {
    const trimmed = input.trim();
    if (!trimmed || busy) return;
    setInput("");
    setBusy(true);

    let convId = activeConvId;
    if (!convId) {
      const created = await createConversation(trimmed.slice(0, 36), false);
      setConversations((prev) => [created, ...prev]);
      setActiveConvId(created.id);
      convId = created.id;
    }

    setMessages((m) => [...m, { role: "user", text: trimmed }]);
    try {
      const res = await sendLocalChat(trimmed, convId);
      const err = res.error as string | undefined;
      const content = (res.content as string) || "";
      const ms = res.total_ms as number | undefined;
      const modelUsed = (res.model as string) || activeModel;
      if (err) {
        setMessages((m) => [...m, { role: "system", text: `Runtime note: ${err}` }]);
      } else if (content) {
        setMessages((m) => [
          ...m,
          { role: "assistant", text: content, meta: ms ? `${ms} ms • ${modelUsed}` : modelUsed },
        ]);
      }

      const evals = (res.evaluated_proposals as Array<Record<string, unknown>>) || [];
      const newPending: PendingApprovalItem[] = [];
      for (const item of evals) {
        const prop = item.proposal as Record<string, unknown>;
        const dec = item.decision as Record<string, Record<string, unknown>>;
        if (dec.RequiresUiApproval) {
          const req = dec.RequiresUiApproval;
          newPending.push({
            tool_id: String(prop.tool_id),
            args: prop.args,
            approval_token: String(req.approval_token),
            risk_tier: String(req.risk_tier),
            requires_strong_confirm: Boolean(req.requires_strong_confirm),
            reason: String(req.reason),
          });
        } else if (dec.Denied) {
          setMessages((m) => [
            ...m,
            { role: "system", text: `PEP Blocked (${String(prop.tool_id)}): ${String(dec.Denied.reason)}` },
          ]);
        }
      }
      if (newPending.length > 0) {
        setPending((p) => [...p, ...newPending]);
      }
      const [logs, resMods] = await Promise.all([
        getRecentAudit(),
        getResidentModels().catch(() => ({ resident: [] })),
      ]);
      setAudit(logs);
      setResidentModels(resMods.resident || []);
    } catch (err) {
      setMessages((m) => [...m, { role: "system", text: `IPC error: ${String(err)}` }]);
    } finally {
      setBusy(false);
    }
  }

  async function handleApprove(item: PendingApprovalItem) {
    try {
      const res = await approvePendingProposal({
        approvalToken: item.approval_token,
        toolId: item.tool_id,
        args: item.args,
        strongConfirmPhrase: item.requires_strong_confirm ? confirmPhrase : undefined,
      });
      setPending((p) => p.filter((x) => x.approval_token !== item.approval_token));
      setConfirmPhrase("");
      setMessages((m) => [
        ...m,
        { role: "system", text: `Approved ${item.tool_id} (${String(res.risk_tier)}): ${String(res.status)}` },
      ]);
      setAudit(await getRecentAudit());
    } catch (err) {
      setMessages((m) => [...m, { role: "system", text: `Approval rejected: ${String(err)}` }]);
    }
  }

  return (
    <div className="min-h-screen bg-luna-bg text-slate-100 flex flex-col">
      <header className="border-b border-luna-border bg-luna-surface px-4 py-3 flex items-center justify-between">
        <div className="flex items-center gap-2.5">
          <Sparkles className="w-5 h-5 text-luna-accent" />
          <span className="font-semibold tracking-wide">
            LUNA {isFloating ? "• Floating Assistant" : "• Phase 2 Local AI & Memory"}
          </span>
        </div>
        <div className="flex items-center gap-2 text-xs">
          <button
            onClick={handleToggleOffline}
            className={`px-2.5 py-1 rounded-md border flex items-center gap-1.5 ${
              status?.offline_lock
                ? "border-emerald-500/40 bg-emerald-500/10 text-emerald-300"
                : "border-amber-500/40 bg-amber-500/10 text-amber-300"
            }`}
          >
            {status?.offline_lock ? <WifiOff className="w-3.5 h-3.5" /> : <Unlock className="w-3.5 h-3.5" />}
            Offline Lock: {status?.offline_lock ? "ON" : "OFF"}
          </button>
          {!isFloating && (
            <button
              onClick={() => void toggleFloatingWindow()}
              className="px-2.5 py-1 rounded-md border border-luna-border bg-slate-800 hover:bg-slate-700"
            >
              Toggle Floating
            </button>
          )}
        </div>
      </header>

      <main className={`flex-1 p-4 grid gap-4 ${isFloating ? "grid-cols-1" : "grid-cols-1 lg:grid-cols-4"}`}>
        {/* Sessions Column (Dashboard) */}
        {!isFloating && (
          <aside className="bg-luna-surface border border-luna-border rounded-xl p-3 flex flex-col gap-3">
            <div className="flex items-center justify-between text-xs font-semibold">
              <span>Conversations</span>
              <div className="flex gap-1">
                <button
                  onClick={() => void handleNewConversation(false)}
                  title="New Session"
                  className="p-1 rounded bg-slate-800 hover:bg-slate-700"
                >
                  <Plus className="w-3.5 h-3.5" />
                </button>
                <button
                  onClick={() => void handleNewConversation(true)}
                  title="New Incognito Session"
                  className="p-1 rounded bg-slate-800 hover:bg-slate-700 text-amber-300"
                >
                  <EyeOff className="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
            <div className="space-y-1.5 overflow-y-auto max-h-[460px] text-xs">
              {conversations.length === 0 && (
                <p className="text-slate-500">No saved sessions yet.</p>
              )}
              {conversations.map((c) => (
                <div
                  key={c.id}
                  onClick={() => void selectConversation(c.id)}
                  className={`p-2 rounded-lg border cursor-pointer flex items-center justify-between ${
                    activeConvId === c.id
                      ? "border-luna-accent/60 bg-sky-500/10"
                      : "border-luna-border bg-slate-900/50 hover:bg-slate-800/60"
                  }`}
                >
                  <span className="truncate flex items-center gap-1.5">
                    {c.incognito && <EyeOff className="w-3 h-3 text-amber-300 shrink-0" />}
                    {c.title}
                  </span>
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      void handleDeleteConversation(c.id);
                    }}
                    className="text-slate-500 hover:text-red-400"
                  >
                    <Trash2 className="w-3 h-3" />
                  </button>
                </div>
              ))}
            </div>
          </aside>
        )}

        {/* Chat & Approvals */}
        <section className={`${isFloating ? "" : "lg:col-span-2"} flex flex-col bg-luna-surface border border-luna-border rounded-xl overflow-hidden`}>
          <div className="px-4 py-2.5 border-b border-luna-border flex items-center justify-between text-xs text-slate-400">
            <span className="flex items-center gap-1.5">
              <MessageSquare className="w-3.5 h-3.5 text-luna-accent" />
              <select
                value={activeModel}
                onChange={(e) => void handleModelChange(e.target.value)}
                className="bg-slate-900 border border-luna-border rounded px-1.5 py-0.5 text-slate-200"
              >
                {(status?.ollama?.local_models?.length
                  ? status.ollama.local_models
                  : [activeModel]
                ).map((m) => (
                  <option key={m} value={m}>
                    {m}
                  </option>
                ))}
              </select>
              <span>think=false</span>
            </span>
            <span>Sidecar: {status?.sidecar_status ?? "checking"}</span>
          </div>

          <div className="flex-1 p-4 space-y-3 overflow-y-auto max-h-[420px]">
            {!status?.ollama?.reachable && (
              <div className="p-2.5 rounded-lg border border-amber-500/40 bg-amber-500/10 text-xs text-amber-200">
                Local Ollama is not reachable on 127.0.0.1:11434. Start `ollama serve` to chat locally.
              </div>
            )}
            {messages.length === 0 && (
              <p className="text-sm text-slate-400">
                Local text AI & SQLite FTS5 memory ready. Offline Lock = ON.
              </p>
            )}
            {messages.map((m, idx) => (
              <div
                key={idx}
                className={`p-3 rounded-lg text-sm ${
                  m.role === "user"
                    ? "bg-sky-500/15 border border-sky-500/30 ml-8"
                    : m.role === "system"
                    ? "bg-amber-500/10 border border-amber-500/30 text-amber-200"
                    : "bg-slate-800/80 border border-luna-border mr-8"
                }`}
              >
                <div className="whitespace-pre-wrap">{m.text}</div>
                {m.meta && <div className="text-[11px] text-slate-400 mt-1">{m.meta}</div>}
              </div>
            ))}

            {pending.map((item) => (
              <div key={item.approval_token} className="p-3 rounded-lg border border-amber-500/50 bg-amber-950/30 space-y-2">
                <div className="flex items-center gap-2 text-xs font-semibold text-amber-300">
                  <Lock className="w-3.5 h-3.5" />
                  Approval Required ({item.risk_tier}): {item.tool_id}
                </div>
                <pre className="text-xs bg-black/40 p-2 rounded overflow-x-auto">
                  {JSON.stringify(item.args, null, 2)}
                </pre>
                <p className="text-xs text-slate-300">{item.reason}</p>
                {item.requires_strong_confirm && (
                  <input
                    value={confirmPhrase}
                    onChange={(e) => setConfirmPhrase(e.target.value)}
                    placeholder="Type CONFIRM for T3 action"
                    className="w-full px-2.5 py-1.5 text-xs rounded bg-black/50 border border-red-500/40"
                  />
                )}
                <div className="flex gap-2">
                  <button
                    onClick={() => void handleApprove(item)}
                    className="px-3 py-1 text-xs rounded bg-emerald-600 hover:bg-emerald-500 text-white"
                  >
                    Approve
                  </button>
                  <button
                    onClick={() => setPending((p) => p.filter((x) => x.approval_token !== item.approval_token))}
                    className="px-3 py-1 text-xs rounded bg-slate-700 hover:bg-slate-600 text-slate-200"
                  >
                    Deny
                  </button>
                </div>
              </div>
            ))}
          </div>

          <div className="p-3 border-t border-luna-border flex gap-2">
            <input
              value={input}
              onChange={(e) => setInput(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && void handleSend()}
              placeholder="Ask LUNA locally..."
              className="flex-1 px-3 py-2 text-sm rounded-lg bg-slate-900 border border-luna-border focus:outline-none focus:border-luna-accent"
            />
            <button
              onClick={() => void handleSend()}
              disabled={busy}
              className="px-4 py-2 rounded-lg bg-luna-accent text-slate-950 font-medium text-sm flex items-center gap-1.5 disabled:opacity-50"
            >
              <Send className="w-4 h-4" />
              {busy ? "..." : "Send"}
            </button>
          </div>
        </section>

        {/* Right Telemetry, Memory FTS5, Residency & Audit Column */}
        {!isFloating && (
          <aside className="space-y-4">
            <div className="bg-luna-surface border border-luna-border rounded-xl p-3 space-y-2">
              <div className="flex items-center gap-2 text-xs font-semibold">
                <Brain className="w-4 h-4 text-luna-accent" />
                Local Memory (SQLite FTS5)
              </div>
              <div className="flex gap-1">
                <input
                  value={newMemoryText}
                  onChange={(e) => setNewMemoryText(e.target.value)}
                  placeholder="Add persistent fact..."
                  className="flex-1 px-2 py-1 text-xs rounded bg-slate-900 border border-luna-border"
                />
                <button
                  onClick={() => void handleAddMemory()}
                  className="px-2 py-1 text-xs rounded bg-luna-accent text-slate-950 font-medium"
                >
                  Save
                </button>
              </div>
              <div className="relative">
                <Search className="w-3 h-3 text-slate-500 absolute left-2 top-2" />
                <input
                  value={memSearch}
                  onChange={(e) => void handleSearchMemory(e.target.value)}
                  placeholder="Search memories..."
                  className="w-full pl-6 pr-2 py-1 text-xs rounded bg-slate-900 border border-luna-border"
                />
              </div>
              <div className="max-h-28 overflow-y-auto space-y-1 text-[11px]">
                {memories.length === 0 && <div className="text-slate-500">No memories stored.</div>}
                {memories.map((m) => (
                  <div key={m.id} className="p-1.5 rounded bg-slate-900/70 border border-luna-border flex justify-between gap-2">
                    <span className="truncate">{m.content}</span>
                    <button onClick={() => void handleDeleteMemory(m.id)} className="text-slate-500 hover:text-red-400">
                      <Trash2 className="w-3 h-3" />
                    </button>
                  </div>
                ))}
              </div>
            </div>

            <div className="bg-luna-surface border border-luna-border rounded-xl p-3 space-y-2">
              <div className="flex items-center gap-2 text-xs font-semibold">
                <Cpu className="w-4 h-4 text-luna-accent" />
                Residency Governor (Max 2)
              </div>
              <div className="text-[11px] space-y-1 text-slate-300">
                <div>Excluded :cloud Tags: {status?.ollama?.excluded_cloud_models?.length ?? 0}</div>
                {residentModels.length === 0 && <div className="text-slate-500">No models resident in RAM.</div>}
                {residentModels.map((rm) => (
                  <div key={rm.name} className="flex items-center justify-between bg-slate-900/70 px-2 py-1 rounded">
                    <span>{rm.name} ({rm.vram_gb} GB)</span>
                    <button
                      onClick={() => void handleUnloadModel(rm.name)}
                      className="text-amber-300 hover:underline"
                    >
                      Unload
                    </button>
                  </div>
                ))}
              </div>
            </div>

            <div className="bg-luna-surface border border-luna-border rounded-xl p-3 space-y-1.5">
              <div className="flex items-center gap-2 text-xs font-semibold">
                <Activity className="w-4 h-4 text-luna-accent" />
                System Telemetry
              </div>
              {telemetry && (
                <div className="text-[11px] space-y-0.5 text-slate-300">
                  <div>CPU: {telemetry.cpu_usage_pct}% • RAM: {telemetry.used_ram_gb}/{telemetry.total_ram_gb} GB</div>
                  <div>macOS Free: {telemetry.macos_memory_free_pct ?? "N/A"}% ({telemetry.pressure_level})</div>
                </div>
              )}
            </div>

            <div className="bg-luna-surface border border-luna-border rounded-xl p-3 space-y-1.5">
              <div className="flex items-center gap-2 text-xs font-semibold">
                <Shield className="w-4 h-4 text-emerald-400" />
                PEP Audit Log
              </div>
              <div className="max-h-24 overflow-y-auto space-y-1 text-[11px] text-slate-300">
                {audit.length === 0 && <div className="text-slate-500">No audit events yet.</div>}
                {audit.map((a) => (
                  <div key={a.id} className="p-1 rounded bg-slate-900/70 border border-luna-border truncate">
                    <span className="font-mono text-luna-accent">{a.tool_id}</span> • {a.risk_tier} • {a.policy_decision}
                  </div>
                ))}
              </div>
            </div>
          </aside>
        )}
      </main>
    </div>
  );
}
