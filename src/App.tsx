import { useEffect, useRef, useState } from "react";
import {
  Activity,
  Brain,
  Cpu,
  EyeOff,
  Lock,
  MessageSquare,
  PanelLeftClose,
  PanelLeftOpen,
  Plus,
  Search,
  Send,
  Shield,
  Sparkles,
  Trash2,
  Unlock,
  WifiOff,
  Zap,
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
  telemetry?: SystemTelemetry;
}

interface PendingApprovalItem {
  tool_id: string;
  args: unknown;
  approval_token: string;
  risk_tier: string;
  requires_strong_confirm: boolean;
  reason: string;
}

type NavTab = "chat" | "system" | "memory" | "security";

const STARTER_PROMPTS = [
  "What are my current system stats?",
  "How much free RAM do I have right now?",
  "Summarize what you remember about me",
];

export default function App() {
  const isFloating = new URLSearchParams(window.location.search).get("surface") === "floating";
  const [activeTab, setActiveTab] = useState<NavTab>("chat");
  const [showSessions, setShowSessions] = useState(true);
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
  const chatEndRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    chatEndRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages, pending, busy]);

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
      ? `Incognito ${new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}`
      : `Chat ${new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}`;
    const conv = await createConversation(label, incognito);
    setConversations((prev) => [conv, ...prev]);
    setActiveConvId(conv.id);
    setMessages([]);
    setActiveTab("chat");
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

  async function handleSend(overrideText?: string) {
    const trimmed = (overrideText ?? input).trim();
    if (!trimmed || busy) return;
    if (!overrideText) setInput("");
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
      const err = res.error as string | undefined | null;
      const content = (res.content as string) || "";
      const ms = res.total_ms as number | undefined;
      const modelUsed = (res.model as string) || activeModel;
      const toolResults = (res.tool_results as Array<{ tool_id: string; result: SystemTelemetry }>) || [];
      const sysResult = toolResults.find((t) => t.tool_id === "sys.get_ram")?.result;

      if (sysResult) {
        setTelemetry(sysResult);
      }

      if (err) {
        setMessages((m) => [...m, { role: "system", text: `Runtime note: ${err}` }]);
      } else if (content || sysResult) {
        setMessages((m) => [
          ...m,
          {
            role: "assistant",
            text: content || "Here are your live local system stats:",
            meta: ms ? `${ms} ms • ${modelUsed}` : modelUsed,
            telemetry: sysResult,
          },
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

  const ramPct =
    telemetry && telemetry.total_ram_gb > 0
      ? Math.min(100, Math.round((telemetry.used_ram_gb / telemetry.total_ram_gb) * 100))
      : 0;
  const cpuPct = telemetry ? Math.min(100, Math.round(telemetry.cpu_usage_pct)) : 0;

  return (
    <div className="h-screen overflow-hidden bg-[#0d0d10] text-zinc-100 flex flex-col select-none">
      {/* Top macOS Dark Glass Navigation Bar */}
      <header className="h-14 shrink-0 px-4 border-b border-white/[0.08] bg-[#141418]/80 backdrop-blur-xl flex items-center justify-between gap-4">
        <div className="flex items-center gap-3">
          {!isFloating && activeTab === "chat" && (
            <button
              onClick={() => setShowSessions((v) => !v)}
              title="Toggle Sessions"
              className="p-1.5 rounded-lg text-zinc-400 hover:text-white hover:bg-white/[0.07] transition"
            >
              {showSessions ? <PanelLeftClose className="w-4 h-4" /> : <PanelLeftOpen className="w-4 h-4" />}
            </button>
          )}
          <div className="flex items-center gap-2.5">
            <div className="w-7 h-7 rounded-lg bg-gradient-to-br from-sky-400 to-indigo-500 flex items-center justify-center shadow-md shadow-sky-500/20">
              <Sparkles className="w-3.5 h-3.5 text-zinc-950" />
            </div>
            <span className="text-sm font-semibold tracking-tight text-white">LUNA</span>
            <span
              title={status?.ollama?.reachable ? "Ollama Online" : "Ollama Offline"}
              className={`w-2 h-2 rounded-full ${
                status?.ollama?.reachable ? "bg-emerald-400" : "bg-amber-400"
              }`}
            />
          </div>
        </div>

        {/* Top Navigation Tabs (Dashboard only) */}
        {!isFloating && (
          <nav className="flex items-center gap-1 bg-white/[0.04] p-1 rounded-xl border border-white/[0.07]">
            {(
              [
                { id: "chat", label: "Chat", icon: MessageSquare },
                { id: "system", label: "System", icon: Activity },
                { id: "memory", label: "Memory", icon: Brain },
                { id: "security", label: "Security", icon: Shield },
              ] as const
            ).map((tab) => {
              const Icon = tab.icon;
              const active = activeTab === tab.id;
              return (
                <button
                  key={tab.id}
                  onClick={() => setActiveTab(tab.id)}
                  className={`px-3.5 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 transition ${
                    active
                      ? "bg-white/[0.12] text-white shadow-sm"
                      : "text-zinc-400 hover:text-zinc-200 hover:bg-white/[0.04]"
                  }`}
                >
                  <Icon className="w-3.5 h-3.5" />
                  {tab.label}
                </button>
              );
            })}
          </nav>
        )}

        {/* Right Controls */}
        <div className="flex items-center gap-2 text-xs">
          <select
            value={activeModel}
            onChange={(e) => void handleModelChange(e.target.value)}
            className="bg-white/[0.05] border border-white/[0.1] rounded-lg px-2.5 py-1.5 text-xs text-zinc-200 focus:outline-none focus:border-sky-400/60"
          >
            {(status?.ollama?.local_models?.length
              ? status.ollama.local_models
              : [activeModel]
            ).map((m) => (
              <option key={m} value={m} className="bg-[#141418]">
                {m}
              </option>
            ))}
          </select>

          <button
            onClick={handleToggleOffline}
            className={`px-2.5 py-1.5 rounded-lg border flex items-center gap-1.5 font-medium transition ${
              status?.offline_lock
                ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-300"
                : "border-amber-500/30 bg-amber-500/10 text-amber-300"
            }`}
          >
            {status?.offline_lock ? <WifiOff className="w-3.5 h-3.5" /> : <Unlock className="w-3.5 h-3.5" />}
            <span className="hidden md:inline">Offline</span> {status?.offline_lock ? "ON" : "OFF"}
          </button>

          {!isFloating && (
            <button
              onClick={() => void toggleFloatingWindow()}
              className="px-2.5 py-1.5 rounded-lg border border-white/[0.1] bg-white/[0.05] hover:bg-white/[0.1] text-zinc-200 transition"
            >
              Floating
            </button>
          )}
        </div>
      </header>

      {/* Main Content Area */}
      <div className="flex-1 flex min-h-0">
        {/* VIEW 1: CHAT */}
        {(isFloating || activeTab === "chat") && (
          <>
            {!isFloating && showSessions && (
              <aside className="w-60 shrink-0 border-r border-white/[0.07] bg-[#111115]/90 flex flex-col">
                <div className="p-3 flex gap-2">
                  <button
                    onClick={() => void handleNewConversation(false)}
                    className="flex-1 py-2 px-3 rounded-xl bg-white text-zinc-950 hover:bg-zinc-200 font-medium text-xs flex items-center justify-center gap-1.5 transition"
                  >
                    <Plus className="w-3.5 h-3.5" />
                    New Chat
                  </button>
                  <button
                    onClick={() => void handleNewConversation(true)}
                    title="New Incognito Session"
                    className="py-2 px-2.5 rounded-xl bg-white/[0.05] hover:bg-white/[0.1] text-amber-300 border border-white/[0.08] text-xs transition"
                  >
                    <EyeOff className="w-3.5 h-3.5" />
                  </button>
                </div>

                <div className="flex-1 overflow-y-auto px-2 pb-3 space-y-0.5">
                  {conversations.length === 0 && (
                    <p className="px-3 py-6 text-xs text-zinc-500 text-center">No saved chats yet.</p>
                  )}
                  {conversations.map((c) => (
                    <div
                      key={c.id}
                      onClick={() => void selectConversation(c.id)}
                      className={`group px-3 py-2 rounded-xl cursor-pointer flex items-center justify-between text-xs transition ${
                        activeConvId === c.id
                          ? "bg-white/[0.1] text-white"
                          : "text-zinc-400 hover:bg-white/[0.05] hover:text-zinc-200"
                      }`}
                    >
                      <span className="truncate flex items-center gap-2">
                        {c.incognito && <EyeOff className="w-3 h-3 text-amber-300 shrink-0" />}
                        <span className="truncate">{c.title}</span>
                      </span>
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          void handleDeleteConversation(c.id);
                        }}
                        className="opacity-0 group-hover:opacity-100 text-zinc-500 hover:text-red-400 transition"
                      >
                        <Trash2 className="w-3.5 h-3.5" />
                      </button>
                    </div>
                  ))}
                </div>
              </aside>
            )}

            <main className="flex-1 flex flex-col min-w-0">
              <div className="flex-1 overflow-y-auto px-6 py-6 select-text">
                <div className="max-w-3xl mx-auto space-y-5">
                  {!status?.ollama?.reachable && (
                    <div className="p-3.5 rounded-2xl border border-amber-500/30 bg-amber-500/10 text-xs text-amber-200">
                      Local Ollama is not reachable on <code className="font-mono">127.0.0.1:11434</code>. Start{" "}
                      <code className="font-mono">ollama serve</code> to chat locally.
                    </div>
                  )}

                  {messages.length === 0 && (
                    <div className="py-16 text-center space-y-6">
                      <div className="w-12 h-12 rounded-2xl bg-white/[0.05] border border-white/[0.1] flex items-center justify-center mx-auto">
                        <Sparkles className="w-5 h-5 text-sky-400" />
                      </div>
                      <div className="space-y-1.5">
                        <h1 className="text-xl font-semibold tracking-tight text-white">
                          How can LUNA help locally?
                        </h1>
                        <p className="text-xs text-zinc-400">
                          Private on-device inference • SQLite FTS5 memory • Rust PEP security
                        </p>
                      </div>
                      <div className="flex flex-wrap justify-center gap-2">
                        {STARTER_PROMPTS.map((prompt) => (
                          <button
                            key={prompt}
                            onClick={() => void handleSend(prompt)}
                            className="px-3.5 py-2 rounded-full text-xs bg-white/[0.05] hover:bg-white/[0.1] border border-white/[0.08] text-zinc-300 flex items-center gap-1.5 transition"
                          >
                            <Zap className="w-3 h-3 text-sky-400" />
                            {prompt}
                          </button>
                        ))}
                      </div>
                    </div>
                  )}

                  {messages.map((m, idx) => (
                    <div key={idx} className={`flex ${m.role === "user" ? "justify-end" : "justify-start"}`}>
                      <div
                        className={`max-w-[82%] rounded-2xl px-4 py-3 text-[13.5px] leading-relaxed ${
                          m.role === "user"
                            ? "bg-sky-500/20 border border-sky-400/25 text-white rounded-br-sm"
                            : m.role === "system"
                            ? "bg-amber-500/10 border border-amber-500/25 text-amber-200 text-xs w-full"
                            : "bg-white/[0.05] border border-white/[0.08] text-zinc-100 rounded-bl-sm"
                        }`}
                      >
                        <div className="whitespace-pre-wrap">{m.text}</div>

                        {m.telemetry && (
                          <div className="mt-3 p-3 rounded-xl bg-black/30 border border-white/[0.08] grid grid-cols-2 sm:grid-cols-4 gap-3 text-xs">
                            <div>
                              <div className="text-[10px] text-zinc-400">CPU Load</div>
                              <div className="font-semibold text-sky-300">{m.telemetry.cpu_usage_pct}%</div>
                            </div>
                            <div>
                              <div className="text-[10px] text-zinc-400">RAM Used</div>
                              <div className="font-semibold text-zinc-100">
                                {m.telemetry.used_ram_gb} / {m.telemetry.total_ram_gb} GB
                              </div>
                            </div>
                            <div>
                              <div className="text-[10px] text-zinc-400">macOS Free</div>
                              <div className="font-semibold text-emerald-300">
                                {m.telemetry.macos_memory_free_pct ?? "N/A"}%
                              </div>
                            </div>
                            <div>
                              <div className="text-[10px] text-zinc-400">Pressure</div>
                              <div className="font-semibold text-zinc-200">{m.telemetry.pressure_level}</div>
                            </div>
                          </div>
                        )}

                        {m.meta && <div className="text-[10px] text-zinc-500 mt-1.5">{m.meta}</div>}
                      </div>
                    </div>
                  ))}

                  {busy && (
                    <div className="flex justify-start">
                      <div className="px-4 py-2.5 rounded-2xl rounded-bl-sm bg-white/[0.04] border border-white/[0.07] text-xs text-zinc-400 flex items-center gap-2">
                        <span className="w-2 h-2 rounded-full bg-sky-400 animate-pulse" />
                        Thinking locally...
                      </div>
                    </div>
                  )}

                  {pending.map((item) => (
                    <div
                      key={item.approval_token}
                      className="p-4 rounded-2xl border border-amber-500/40 bg-amber-950/25 space-y-2.5"
                    >
                      <div className="flex items-center gap-2 text-xs font-semibold text-amber-300">
                        <Lock className="w-3.5 h-3.5" />
                        Approval Required ({item.risk_tier}): {item.tool_id}
                      </div>
                      <pre className="text-xs bg-black/40 p-2.5 rounded-xl overflow-x-auto text-zinc-200">
                        {JSON.stringify(item.args, null, 2)}
                      </pre>
                      <p className="text-xs text-zinc-300">{item.reason}</p>
                      {item.requires_strong_confirm && (
                        <input
                          value={confirmPhrase}
                          onChange={(e) => setConfirmPhrase(e.target.value)}
                          placeholder="Type CONFIRM for T3 action"
                          className="w-full px-3 py-1.5 text-xs rounded-xl bg-black/50 border border-red-500/40 focus:outline-none"
                        />
                      )}
                      <div className="flex gap-2">
                        <button
                          onClick={() => void handleApprove(item)}
                          className="px-3.5 py-1.5 text-xs rounded-xl bg-emerald-600 hover:bg-emerald-500 text-white font-medium"
                        >
                          Approve
                        </button>
                        <button
                          onClick={() =>
                            setPending((p) => p.filter((x) => x.approval_token !== item.approval_token))
                          }
                          className="px-3.5 py-1.5 text-xs rounded-xl bg-white/[0.08] hover:bg-white/[0.14] text-zinc-200"
                        >
                          Deny
                        </button>
                      </div>
                    </div>
                  ))}
                  <div ref={chatEndRef} />
                </div>
              </div>

              {/* Composer */}
              <div className="shrink-0 px-6 pb-5 pt-2">
                <div className="max-w-3xl mx-auto flex gap-2 bg-[#16161b] border border-white/[0.1] rounded-2xl p-1.5 shadow-xl shadow-black/40 focus-within:border-white/[0.22] transition">
                  <input
                    value={input}
                    onChange={(e) => setInput(e.target.value)}
                    onKeyDown={(e) => e.key === "Enter" && void handleSend()}
                    placeholder="Message LUNA locally..."
                    className="flex-1 px-3.5 py-2 text-sm bg-transparent text-zinc-100 placeholder:text-zinc-500 focus:outline-none"
                  />
                  <button
                    onClick={() => void handleSend()}
                    disabled={busy || !input.trim()}
                    className="px-4 py-2 rounded-xl bg-white text-zinc-950 hover:bg-zinc-200 font-medium text-xs flex items-center gap-1.5 disabled:opacity-35 transition"
                  >
                    <Send className="w-3.5 h-3.5" />
                    Send
                  </button>
                </div>
              </div>
            </main>
          </>
        )}

        {/* VIEW 2: SYSTEM */}
        {!isFloating && activeTab === "system" && (
          <main className="flex-1 overflow-y-auto p-8 select-text">
            <div className="max-w-4xl mx-auto space-y-6">
              <div>
                <h2 className="text-lg font-semibold text-white">System & Local Models</h2>
                <p className="text-xs text-zinc-400">Live Apple Silicon telemetry and Ollama residency governor</p>
              </div>

              <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
                <div className="p-5 rounded-2xl bg-white/[0.04] border border-white/[0.08] space-y-3">
                  <div className="text-xs text-zinc-400">CPU Usage</div>
                  <div className="text-2xl font-semibold text-white">{cpuPct}%</div>
                  <div className="h-1.5 rounded-full bg-white/[0.08] overflow-hidden">
                    <div className="h-full bg-sky-400 rounded-full transition-all" style={{ width: `${cpuPct}%` }} />
                  </div>
                </div>

                <div className="p-5 rounded-2xl bg-white/[0.04] border border-white/[0.08] space-y-3">
                  <div className="text-xs text-zinc-400">Unified RAM</div>
                  <div className="text-2xl font-semibold text-white">
                    {telemetry ? `${telemetry.used_ram_gb} / ${telemetry.total_ram_gb} GB` : "—"}
                  </div>
                  <div className="h-1.5 rounded-full bg-white/[0.08] overflow-hidden">
                    <div className="h-full bg-indigo-400 rounded-full transition-all" style={{ width: `${ramPct}%` }} />
                  </div>
                </div>

                <div className="p-5 rounded-2xl bg-white/[0.04] border border-white/[0.08] space-y-3">
                  <div className="text-xs text-zinc-400">macOS Memory Pressure</div>
                  <div className="text-2xl font-semibold text-emerald-300">
                    {telemetry?.pressure_level ?? "Unknown"}
                  </div>
                  <div className="text-xs text-zinc-400">
                    Free Memory: {telemetry?.macos_memory_free_pct ?? "N/A"}%
                  </div>
                </div>
              </div>

              <div className="p-5 rounded-2xl bg-white/[0.04] border border-white/[0.08] space-y-4">
                <div className="flex items-center justify-between">
                  <div className="flex items-center gap-2 text-sm font-medium text-white">
                    <Cpu className="w-4 h-4 text-sky-400" />
                    Resident Models (Max 2 Concurrent)
                  </div>
                  <span className="text-xs text-zinc-400">
                    {status?.ollama?.excluded_cloud_models?.length ?? 0} :cloud tags blocked • Sidecar:{" "}
                    {status?.sidecar_status ?? "checking"}
                  </span>
                </div>
                {residentModels.length === 0 ? (
                  <p className="text-xs text-zinc-500">No models currently loaded in RAM.</p>
                ) : (
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    {residentModels.map((rm) => (
                      <div
                        key={rm.name}
                        className="flex items-center justify-between bg-black/30 border border-white/[0.07] px-4 py-3 rounded-xl text-xs"
                      >
                        <span>
                          <span className="font-medium text-white">{rm.name}</span>{" "}
                          <span className="text-zinc-400">({rm.vram_gb} GB)</span>
                        </span>
                        <button
                          onClick={() => void handleUnloadModel(rm.name)}
                          className="px-2.5 py-1 rounded-lg bg-amber-500/15 text-amber-300 hover:bg-amber-500/25 font-medium transition"
                        >
                          Unload
                        </button>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            </div>
          </main>
        )}

        {/* VIEW 3: MEMORY */}
        {!isFloating && activeTab === "memory" && (
          <main className="flex-1 overflow-y-auto p-8 select-text">
            <div className="max-w-3xl mx-auto space-y-5">
              <div>
                <h2 className="text-lg font-semibold text-white">Local Memory (SQLite FTS5)</h2>
                <p className="text-xs text-zinc-400">Persistent facts injected safely into local context</p>
              </div>

              <div className="flex flex-col sm:flex-row gap-2.5">
                <div className="flex-1 flex gap-2">
                  <input
                    value={newMemoryText}
                    onChange={(e) => setNewMemoryText(e.target.value)}
                    onKeyDown={(e) => e.key === "Enter" && void handleAddMemory()}
                    placeholder="Add a persistent fact or preference..."
                    className="flex-1 px-3.5 py-2 text-xs rounded-xl bg-white/[0.05] border border-white/[0.1] focus:outline-none focus:border-white/[0.25]"
                  />
                  <button
                    onClick={() => void handleAddMemory()}
                    className="px-4 py-2 text-xs rounded-xl bg-white text-zinc-950 hover:bg-zinc-200 font-medium"
                  >
                    Save
                  </button>
                </div>

                <div className="relative sm:w-64">
                  <Search className="w-3.5 h-3.5 text-zinc-500 absolute left-3 top-2.5" />
                  <input
                    value={memSearch}
                    onChange={(e) => void handleSearchMemory(e.target.value)}
                    placeholder="Search memories..."
                    className="w-full pl-9 pr-3 py-2 text-xs rounded-xl bg-white/[0.05] border border-white/[0.1] focus:outline-none focus:border-white/[0.25]"
                  />
                </div>
              </div>

              <div className="space-y-2">
                {memories.length === 0 && (
                  <p className="text-xs text-zinc-500 text-center py-10">No memories stored yet.</p>
                )}
                {memories.map((m) => (
                  <div
                    key={m.id}
                    className="p-3.5 rounded-2xl bg-white/[0.04] border border-white/[0.08] flex items-start justify-between gap-3 text-xs"
                  >
                    <span className="text-zinc-200 leading-relaxed">{m.content}</span>
                    <button
                      onClick={() => void handleDeleteMemory(m.id)}
                      className="text-zinc-500 hover:text-red-400 shrink-0 mt-0.5 transition"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
                  </div>
                ))}
              </div>
            </div>
          </main>
        )}

        {/* VIEW 4: SECURITY */}
        {!isFloating && activeTab === "security" && (
          <main className="flex-1 overflow-y-auto p-8 select-text">
            <div className="max-w-4xl mx-auto space-y-5">
              <div className="p-4 rounded-2xl bg-emerald-500/10 border border-emerald-500/25 flex items-center justify-between">
                <div className="space-y-0.5">
                  <div className="text-sm font-medium text-emerald-300 flex items-center gap-2">
                    <Shield className="w-4 h-4" />
                    Zero-Trust Rust Policy Enforcement Point (PEP)
                  </div>
                  <p className="text-xs text-zinc-400">
                    All LLM tool proposals are untrusted and independently gated by T0–T3 policy.
                  </p>
                </div>
                <span className="text-xs font-medium px-2.5 py-1 rounded-lg bg-black/30 text-emerald-300">
                  Offline Lock: {status?.offline_lock ? "ON" : "OFF"}
                </span>
              </div>

              <div className="space-y-2">
                {audit.length === 0 && (
                  <p className="text-xs text-zinc-500 text-center py-10">No audit events recorded yet.</p>
                )}
                {audit.map((a) => (
                  <div
                    key={a.id}
                    className="px-4 py-3 rounded-xl bg-white/[0.04] border border-white/[0.08] flex items-center justify-between text-xs"
                  >
                    <div className="flex items-center gap-3">
                      <span className="font-mono text-sky-300">{a.tool_id}</span>
                      <span className="px-2 py-0.5 rounded bg-white/[0.06] text-zinc-300 text-[10px]">
                        {a.risk_tier}
                      </span>
                    </div>
                    <span className="text-zinc-400">{a.policy_decision}</span>
                  </div>
                ))}
              </div>
            </div>
          </main>
        )}
      </div>
    </div>
  );
}
