import { useState } from "react";
import { X, Zap } from "lucide-react";

export default function CreateIssueDialog({ onClose, onCreate }) {
  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [priority, setPriority] = useState("P2");
  const [busy, setBusy] = useState(false);

  async function submit(event) {
    event.preventDefault();
    if (!title.trim()) return;
    setBusy(true);
    try { await onCreate({ title: title.trim(), description: description.trim(), priority }); onClose(); }
    finally { setBusy(false); }
  }

  return <div className="modal-backdrop" onMouseDown={e => e.target === e.currentTarget && onClose()}>
    <form className="issue-dialog" onSubmit={submit}>
      <div className="dialog-head"><div><span className="eyebrow">PIT / INCOMING CHAOS</span><h2>CREATE NEW CHAOS<span>+</span></h2></div><button type="button" className="icon-button" onClick={onClose} aria-label="Close"><X/></button></div>
      <label className="field-label">WHAT NEEDS TO HAPPEN?<input autoFocus value={title} onChange={e => setTitle(e.target.value)} placeholder="Give this chaos a name..." maxLength={140}/></label>
      <label className="field-label">FIELD NOTES<textarea value={description} onChange={e => setDescription(e.target.value)} placeholder="Context, acceptance criteria, links..." rows={4}/></label>
      <label className="field-label">PRIORITY<select value={priority} onChange={e => setPriority(e.target.value)}><option>P0</option><option>P1</option><option>P2</option><option>P3</option></select></label>
      <div className="dialog-foot"><span>LOCAL FIRST. NO CLOUD REQUIRED.</span><button className="riot-button" disabled={busy || !title.trim()}><Zap size={16}/>{busy ? "CREATING..." : "CREATE ISSUE"}</button></div>
    </form>
  </div>;
}
