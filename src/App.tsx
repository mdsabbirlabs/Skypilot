import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import Extras from "./Extras";
import "./extras.css";

type Msg = { role: "user" | "model"; text: string };
type Action = { kind: string; target: string; folder: string; adult: boolean };
type Step = { kind: string; x: number; y: number; text: string; risky: boolean };
type Reply = { text: string; action: Action | null; approval: boolean };

const QUICK: [RegExp, string, string][] = [
  [/^(open youtube|youtube (kholo|on koro|খোলো))$/, "open_website", "https://www.youtube.com"],
  [/^(open calculator|calculator (kholo|on koro|খোলো))$/, "open_app", "calculator"],
  [/^(open notepad|notepad (kholo|on koro|খোলো))$/, "open_app", "notepad"],
  [/^(call (receive|dhoro)( koro)?|receive call|কল (রিসিভ করো|ধরো))$/, "click_button", "Accept|Answer|Accept call"],
  [/^(call (kete dao|keete dao|end koro)|end call|কল (কেটে দাও|কাটো))$/, "click_button", "End call|Leave call|Hang up|Decline"],
  [/^(send( koro)?|পাঠাও|সেন্ড করো)$/, "click_button", "Send|Press Enter to send"],
];

function quick(text: string): Action | null {
  const t = text.toLowerCase().replace(/[।.!?]/g, "").trim();
  const sum = t.replace(/[০-৯]/g, d => String("০১২৩৪৫৬৭৮৯".indexOf(d)))
    .replace(/plus|যোগ/g, "+").replace(/minus|বিয়োগ/g, "-")
    .replace(/into|times|গুণ|×/g, "*").replace(/divided by|ভাগ|÷/g, "/")
    .replace(/calculate|hisab|হিসাব|koro|করো|koto|কত|[=,\s]/g, "");
  if (/^\d+([-+*/]\d+)+$/.test(sum)) return { kind: "calc", target: sum, folder: "", adult: false };
  const hit = QUICK.find(([re]) => re.test(t));
  return hit ? { kind: hit[1], target: hit[2], folder: "", adult: false } : null;
}

const Mic = () => (
  <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
    <rect x="9" y="3" width="6" height="12" rx="3" /><path d="M5 11a7 7 0 0 0 14 0M12 18v3" />
  </svg>
);

export default function App() {
  const [msgs, setMsgs] = useState<Msg[]>([]);
  const [input, setInput] = useState("");
  const [key, setKey] = useState("");
  const [settings, setSettings] = useState(false);
  const [status, setStatus] = useState("Ready");
  const [pending, setPending] = useState<Action | null>(null);
  const [recording, setRecording] = useState(false);
  const [live, setLive] = useState("");
  const job = useRef(0);
  const recorder = useRef<MediaRecorder | null>(null);
  const end = useRef<HTMLDivElement>(null);
  const busy = status === "Thinking" || status === "Running";
  const say = (role: Msg["role"], text: string) => setMsgs(m => [...m, { role, text }]);
  const fail = (e: unknown) => { say("model", String(e)); setStatus("Failed"); };

  useEffect(() => { end.current?.scrollIntoView({ behavior: "smooth" }); }, [msgs, pending, live]);

  const paused = useRef<{ step: Step; goal: string; done: string[] } | null>(null);
  async function agent(goal: string, done: string[] = [], allowed = false) {
    const id = ++job.current;
    setStatus("Running");
    if (!allowed) say("model", `কাজ: ${goal}`);
    try {
      while (done.length < 20) {
        const step = await invoke<Step>("agent_step", { goal, done });
        if (id !== job.current) return;
        if (step.kind === "finish") { say("model", step.text); break; }
        if (step.risky && !allowed) {
          paused.current = { step, goal, done };
          setPending({ kind: "agent_step", target: `${goal} (${step.text})`, folder: "", adult: false });
          setStatus("Waiting for approval");
          await invoke("show");
          return;
        }
        await invoke("agent_act", { step });
        done.push(`${done.length + 1}. ${step.kind} ${step.text} (${step.x},${step.y})`);
        await new Promise(r => setTimeout(r, 600));
        if (id !== job.current) return;
      }
      if (done.length >= 20) say("model", "২০ ধাপ হয়ে গেছে, থামলাম।");
      setStatus("Ready");
    } catch (e) { fail(e); }
    await invoke("show");
  }
  async function run(action: Action, approved: boolean) {
    setPending(null);
    if (action.kind === "agent") return agent(action.target);
    const p = paused.current;
    if (action.kind === "agent_step" && p)return agent(p.goal, p.done, true);
    setStatus("Running");
    // লেখা message history-তে রাখা হয় না
    const goal = action.kind === "type_text" ? "type_text" : `${action.kind}: ${action.target}`;
    let result = "done";
    try { say("model", await invoke<string>("run_action", { action, approved })); setStatus("Ready"); }
    catch (e) { result = "failed"; fail(e); }
    invoke("log_task", { goal, status: result }).catch(() => {});
  }

  async function ask(text: string) {
    const id = ++job.current;
    const history = msgs.slice(-10);
    say("user", text); setPending(null);
    const local = quick(text);
    if (local) return run(local, false);
    setStatus("Thinking");
    try {
      const r = await invoke<Reply>("ask_gemini", { history, text });
      if (id !== job.current) return;
      if (r.text) say("model", r.text);
      if (!r.action) setStatus("Ready");
      else if (r.approval) { setPending(r.action); setStatus("Waiting for approval"); }
            else if (r.action.kind === "agent") await agent(text);
      else await run(r.action, false);
    } catch (e) { if (id === job.current) fail(e); }
  }

  async function mic() {
    if (recording) { recorder.current?.stop(); return; }
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      const rec = new MediaRecorder(stream);
      const chunks: Blob[] = [];
      const id = ++job.current;
      let inFlight = false;
      const transcribe = async () => {
        const url = await new Promise<string>(done => {
          const f = new FileReader();
          f.onload = () => done(String(f.result));
          f.readAsDataURL(new Blob(chunks, { type: "audio/webm" }));
        });
        return invoke<string>("transcribe", { audio: url.split(",")[1] });
      };
      rec.ondataavailable = async e => {
        chunks.push(e.data);
        if (inFlight || rec.state !== "recording") return;
        inFlight = true;
        try { const t = await transcribe(); if (id === job.current && rec.state === "recording") setLive(t); }
        catch { /* শেষে আবার চেষ্টা হবে */ }
        inFlight = false;
      };
      rec.onstop = async () => {
        setRecording(false);
        stream.getTracks().forEach(t => t.stop());
        if (id !== job.current) { setLive(""); return; }
        setStatus("Thinking");
        try {
          const t = await transcribe();
          setLive("");
          if (id !== job.current) return;
          if (t) await ask(t); else setStatus("Ready");
        } catch (e) { setLive(""); fail(e); }
      };
      recorder.current = rec; rec.start(3000);
      setRecording(true); setLive(""); setStatus("Listening");
    } catch { fail("Microphone চালু করা যায়নি।"); }
  }

  function stop() {
    job.current++;
    if (recorder.current?.state === "recording") recorder.current.stop();
    setPending(null); setLive(""); setStatus("Ready");
  }

  function send() {
    if (!input.trim() || busy || recording) return;
    ask(input.trim()); setInput("");
  }

  async function saveKey() {
    try { await invoke("save_key", { key }); setKey(""); setSettings(false); setStatus("Key saved"); }
    catch (e) { fail(e); }
  }

  return (
    <main>
      <header>
        <h1>SkyPilot</h1>
        <span className="status">{status}</span>
        <button onClick={() => setSettings(!settings)}>Settings</button>
      </header>
      {settings && (
        <div className="settings">
          <input type="password" placeholder="Gemini API key" value={key} onChange={e => setKey(e.target.value)} />
          <button onClick={saveKey} disabled={!key}>Save key</button>
        </div>
      )}
      <Extras say={say} />
      <section>
        {msgs.length === 0 && !live && <div className="empty"><h2>কী করতে হবে বলুন</h2><p>“likho ami ashtesi” অথবা “call receive koro”</p></div>}
        {msgs.map((m, i) => <div key={i} className={m.role}>{m.text}</div>)}
        {recording && <div className="user live">{live || "শুনছি…"}</div>}
        {pending && (
          <div className="approval">
            <span>অনুমতি দেবে? {pending.kind}: {pending.target}</span>
            <button onClick={() => run(pending, true)}>Approve</button>
            <button onClick={stop}>Reject</button>
          </div>
        )}
        <div ref={end} />
      </section>
      <footer>
        <input value={input} placeholder="Command লিখুন বা mic চাপুন" onChange={e => setInput(e.target.value)} onKeyDown={e => e.key === "Enter" && send()} />
        {(busy || pending) && <button onClick={stop}>Stop</button>}
        <button className={recording ? "mic on" : "mic"} onClick={mic} disabled={busy} aria-label="Mic"><Mic /></button>
      </footer>
    </main>
  );
}
