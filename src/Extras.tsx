import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

export default function Extras({ say }: { say: (role: "user" | "model", text: string) => void }) {
  const [shot, setShot] = useState("");
  const [question, setQuestion] = useState("");
  const [tasks, setTasks] = useState<[string, string, string][] | null>(null);
  const [busy, setBusy] = useState(false);

  async function guard(work: () => Promise<void>) {
    setBusy(true);
    try { await work(); } catch (e) { say("model", String(e)); }
    setBusy(false);
  }

  const ask = () => guard(async () => {
    const q = question.trim() || "আমার screen-এ কী আছে?";
    say("user", q);
    say("model", await invoke<string>("analyze", { image: shot, question: q }));
    setShot(""); setQuestion("");
  });

  return (
    <div className="extras">
      <div>
        <button disabled={busy} onClick={() => guard(async () => setShot(await invoke<string>("capture")))}>Screen দেখো</button>
        <button disabled={busy} onClick={() => guard(async () => setTasks(tasks ? null : await invoke("list_tasks")))}>History</button>
      </div>
      {shot && (
        <div className="panel">
          <img src={`data:image/jpeg;base64,${shot}`} alt="Screenshot" />
          <p>এই ছবি Google Gemini-তে যাবে।</p>
          <input value={question} placeholder="প্রশ্ন লিখুন" onChange={e => setQuestion(e.target.value)} />
          <button disabled={busy} onClick={ask}>{busy ? "দেখছি…" : "পাঠাও"}</button>
          <button onClick={() => setShot("")}>বাতিল</button>
        </div>
      )}
      {tasks && (
        <div className="panel">
          {tasks.length === 0 && <p>এখনো কোনো task নেই।</p>}
          {tasks.map(([goal, status, at], i) => <p key={i}>{status === "done" ? "✅" : "❌"} {goal} <small>{at}</small></p>)}
          <button onClick={() => guard(async () => { await invoke("clear_tasks"); setTasks([]); })}>সব মুছুন</button>
        </div>
      )}
    </div>
  );
}
