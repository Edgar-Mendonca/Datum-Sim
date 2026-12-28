// Simulate › Studies (0.8.5): a study file's cases, inputs with their sources, Run all, the
// pass/fail grid, and a case's run opened in the scopes at its first failure with the baseline's
// envelope. The engine runs and measures everything (datum_core::study); this page edits the
// study file and shows what came back.
import { For, Show, createSignal, createMemo } from "solid-js";
import { invoke, num, ResultsInfo } from "./api";
import { openDialog, out, toast, chans, setChans, setResults, setLiveTick, scopes, setScopes, setStudyEnv, setScopeFocus, closeDialog } from "./store";
import { Dialog, Tabs } from "./ui";
import { C } from "./cmds";

type Check = { signal?: string; kind: string; max?: number; min?: number; unit?: string; target?: number; band?: number; tol?: number; level?: number; dir?: string; interval?: [number, number]; events?: Check[] };
type Case = { name: string; notes?: string; stop?: number; sim?: Record<string, unknown>; set?: Record<string, number | string>; params?: Record<string, Record<string, unknown>>; files?: Record<string, unknown>; from?: string; checks?: Check[] };
type Input = { value?: number | string; unit?: string; source?: string; ref?: string };
type Study = { study?: string; notes?: string; model: string; inputs?: Record<string, Input>; signals?: string[]; cases: Case[]; baseline?: string; compare?: Record<string, unknown> };
type Result = { signal: string; kind: string; at: number | null; interval: [number, number]; limit: string; value: number | null; unit: string; pass: boolean; error?: string; text: string; run?: number; baseline?: number; allowed?: number };
type Prov = { name: string; value: string; unit: string; source: string; ref: string; set_by: string };
type CaseOut = { name: string; ok: boolean; start: number; stop?: number; notes: string[]; checks?: Result[]; provenance?: Prov[]; error?: string; points?: number };
type Summary = { study: string; verdict: { passed: number; failed: number; errors: number }; pass: boolean; cases: CaseOut[]; then?: { baseline?: string; bundle?: { path: string; files: number }; rerun?: { same: boolean; words: string } }; model_open?: boolean };

const KINDS: [string, string][] = [["peak", "Peak"], ["min", "Minimum"], ["final", "Final value"], ["mean", "Mean"], ["rms", "RMS"], ["settling", "Settling time"], ["overshoot", "Overshoot"], ["rise", "Rise time"], ["cross", "Crossing time"]];
const SOURCES = ["default", "measured", "specified", "fitted", "assumed"];

// The study stays while the window is open, so closing the page loses nothing.
const [doc, setDoc] = createSignal<Study | null>(null);
const [path, setPath] = createSignal<string | null>(null);
const [bundle, setBundle] = createSignal<{ study: string; engine: string; files: number } | null>(null);
const [last, setLast] = createSignal<Summary | null>(null);
const [dirty, setDirty] = createSignal(false);

const text = () => JSON.stringify(doc(), null, 2);
const edit = (f: (s: Study) => void) => { const s = structuredClone(doc()!); f(s); setDoc(s); setDirty(true); };
/** Values as people type them: "J = 0.03, Kp = 120" (numbers override for the case; anything else is an expression). */
const setText = (c: Case) => Object.entries(c.set ?? {}).map(([k, v]) => `${k} = ${v}`).join(", ");
const parseSet = (s: string): Record<string, number | string> => Object.fromEntries(s.split(/[,;]/).map(x => x.trim()).filter(Boolean).map(x => {
  const [k, ...v] = x.split("="); const val = v.join("=").trim();
  return [k.trim(), val !== "" && isFinite(+val) ? +val : val];
}).filter(([k]) => k));
const numOr = (v: string) => v.trim() === "" ? undefined : +v;

/** Open a case's run in the scopes: at its first failure (cursor A there), with the baseline's envelope. */
export const openCase = async (cs: string, r?: Result) => {
  try {
    await invoke("study_show", { case: cs });
    const info = await invoke<ResultsInfo>("results");
    setChans(info.chans); setResults(info); setLiveTick(t => t + 1);
    const sig = r?.signal || doc()?.signals?.[0] || info.chans.find(c => !c.probe)?.name;
    const ch = info.chans.find(c => c.name === sig && !c.probe);
    if (ch && !scopes().includes(ch.sink)) setScopes([...scopes(), ch.sink]);
    setStudyEnv(null);
    if (doc()?.baseline && sig) {
      const e = await invoke<{ t: number[]; lo: number[]; hi: number[] }>("study_envelope", { case: cs, signal: sig, buckets: 1500 }).catch(() => null);
      if (e) setStudyEnv({ signal: sig, ...e });
    }
    setScopeFocus(r && !r.pass && r.at != null ? { t: r.at, n: Date.now() } : null);
    closeDialog(); C.view("scopes");
    toast(r && !r.pass ? `Case '${cs}': ${r.text}` : `Case '${cs}' is in the scopes.`, r ? r.pass : true);
  } catch (e) { toast(String(e)); }
};

/** The last run's report (0.8.6): the engine's page, shown as it prints, with Print and Save. */
export const showReport = async () => {
  let html = "";
  try { html = await invoke<string>("study_report", {}); } catch (e) { return toast(String(e)); }
  let fr!: HTMLIFrameElement;
  const save = async () => { try { const p = await invoke<string | null>("study_report", { save: true }); if (p) toast(`Saved the report: ${p}`, true); } catch (e) { toast(String(e)); } };
  openDialog(() => <Dialog title="Study report" wide help="studies" cancel="Close" extra={<>
    <button class="btn sm printrep" onClick={() => fr.contentWindow?.print()}>Print…</button>
    <button class="btn sm saverep" onClick={save}>Save as Web Page…</button></>}>
    <iframe class="report" ref={fr} srcdoc={html} title="Study report" sandbox="allow-modals allow-same-origin" />
  </Dialog>);
};

export const studies = () => openDialog(() => {
  const [tb, setTb] = createSignal(doc() ? "cases" : "cases");
  const [selCase, setSelCase] = createSignal(0);
  const [busy, setBusy] = createSignal("");
  const [raw, setRaw] = createSignal(doc() ? text() : "");
  const ro = () => !!bundle();
  // Signals from the last run, else the open model's own (a new model has not run yet).
  const [modelSigs, setModelSigs] = createSignal<string[]>([]);
  invoke<string[]>("study_signals").then(setModelSigs).catch(() => {});
  const sigs = createMemo(() => [...new Set([...chans().filter(c => !c.probe).map(c => c.name), ...modelSigs()])]);

  const load = (t: string, p: string | null, b: typeof bundle extends () => infer R ? R : never) => {
    try { setDoc(JSON.parse(t)); setPath(p); setBundle(b); setLast(null); setDirty(false); setRaw(t); setSelCase(0); } catch (e) { toast(String(e)); }
  };
  const newStudy = async () => { try { const r = await invoke<{ text: string; path: null }>("study_new"); load(r.text, null, null); setDirty(true); } catch (e) { toast(String(e)); } };
  // The example studies (0.8.6), each on a built-in example model.
  const [exs, setExs] = createSignal<{ id: string; name: string; notes: string }[]>([]);
  invoke<{ id: string; name: string; notes: string }[]>("study_examples").then(setExs).catch(() => {});
  const openEx = async (id: string) => { try { const r = await invoke<{ text: string; path: string | null; bundle: any } | null>("study_open", { path: `example:${id}` }); if (r) load(r.text, r.path, null); } catch (e) { toast(String(e)); } };
  const open = async () => { try { const r = await invoke<{ text: string; path: string; bundle: any } | null>("study_open", {}); if (r) load(r.text, r.path, r.bundle); } catch (e) { toast(String(e)); } };
  const save = async (asNew = false) => {
    if (!doc()) return;
    try {
      const p = await invoke<string | null>("study_save", { text: text(), path: asNew ? null : path(), name: doc()!.study || "study" });
      if (p) { setPath(p); setBundle(null); setDirty(false); toast(`Saved ${p}`, true); }
    } catch (e) { toast(String(e)); }
  };
  const run = async (then?: string, cs?: string) => {
    if (!doc()) return;
    setBusy(then === "baseline" ? "Saving the baseline…" : then === "bundle" ? "Making the bundle…" : "Running…");
    try {
      const s = await invoke<Summary>("study_run", { text: text(), path: path(), case: cs ?? null, then: then ?? null });
      setLast(s); setTb("results");
      if (s.then?.baseline) { toast(`Saved the baseline in ${s.then.baseline}`, true); if (!doc()!.baseline) edit(d => { d.baseline = "baseline"; }); }
      if (s.then?.bundle) toast(`Wrote ${s.then.bundle.path} (${s.then.bundle.files} files)`, true);
    } catch (e) {
      // The study's model has Python that is not trusted (0.8.9): offer to trust it by its hash.
      const m = /\s*\[trust:([0-9a-f]{64})\]$/.exec(String(e));
      if (!m) { toast(String(e)); return; }
      openDialog(() => <Dialog title="Trust the study's model?" cancel="Cancel" okText="Trust and Run" ok={async () => {
        try { await invoke("trust_hash", { sha: m[1] }); } catch (x) { toast(String(x)); return false; }
        setTimeout(() => run(then, cs), 0);
      }}><p class="trustask">{String(e).slice(0, m.index)}</p></Dialog>);
    } finally { setBusy(""); }
  };
  const applyRaw = async () => {
    try { await invoke("study_check", { text: raw() }); setDoc(JSON.parse(raw())); setDirty(true); toast("The study file is valid.", true); }
    catch (e) { toast(String(e)); }
  };

  const cs = () => doc()?.cases[selCase()];
  const verdict = () => { const v = last()?.verdict; return v ? `${v.passed} passed, ${v.failed} failed${v.errors ? `, ${v.errors} could not be done` : ""}` : ""; };
  const caseOut = (n: string) => last()?.cases.find(c => c.name === n);
  const pill = (c?: CaseOut) => !c ? <span class="muted">—</span> : !c.ok ? <span class="pill err">Error</span> : (c.checks ?? []).some(k => k.error) ? <span class="pill err">Error</span> : (c.checks ?? []).some(k => !k.pass) ? <span class="pill err">Fail</span> : <span class="pill ok">Pass</span>;

  return <Dialog title="Studies" wide help="studies" extra={<>
    <button class="btn" onClick={newStudy} title="A new study of the open model (save the model first)">New</button>
    <button class="btn" onClick={open}>Open…</button>
    <button class="btn" disabled={!doc() || ro()} onClick={() => save()}>Save</button>
    <button class="btn" disabled={!doc()} onClick={() => save(true)}>Save As…</button>
  </>}>
    <div class="studyp">
      <Show when={doc()} fallback={<div class="empty">
        <p>A study is a list of cases to run on one model, each with its own values, stop time and start, and checks on the results: peak, RMS, settling time, overshoot… Run them all, see what passes, compare with a saved baseline, and make one file another engineer can rerun.</p>
        <p><button class="btn pri newstudy" onClick={newStudy}>New study of this model</button> <button class="btn" onClick={open}>Open a study or bundle…</button></p>
        <Show when={exs().length}><h4>Example studies</h4>
          <For each={exs()}>{e => <button class="exstudy" onClick={() => openEx(e.id)}><b>{e.name}</b><span class="muted small">{e.notes}</span></button>}</For></Show>
      </div>}>
        <div class="studybar">
          <b class="sname">{doc()!.study || "Study"}{dirty() ? " •" : ""}</b>
          <span class="muted small">{bundle() ? `Bundle made by Datum Sim ${bundle()!.engine}: every file matched its hash (read-only)` : path() ?? "not saved yet"} · model {doc()!.model}{doc()!.baseline ? ` · baseline ${doc()!.baseline}` : ""}</span>
          <span class="grow" />
          <button class="btn pri runall" disabled={!!busy()} onClick={() => run()}>{busy() || "▶ Run all"}</button>
          <button class="btn savebase" disabled={!!busy() || ro()} onClick={() => run("baseline")} title="Run every case and keep the runs as the baseline later runs are compared with">Save Baseline</button>
          <button class="btn mkbundle" disabled={!!busy() || ro()} onClick={() => run("bundle")} title="Run every case and write one file with the model, study, inputs, baseline and results">Make Bundle…</button>
        </div>
        <Tabs tabs={[["cases", "Cases"], ["inputs", "Inputs"], ["results", `Results${last() ? ` (${last()!.pass ? "pass" : "fail"})` : ""}`], ["text", "Study file"]]} on={tb()} set={k => { if (k === "text") setRaw(text()); setTb(k); }} />
        <Show when={tb() === "cases"}>
          <table class="tbl cases"><thead><tr><th>Case</th><th>Starts from</th><th>Stop (s)</th><th>Values for this case</th><th>Checks</th><th>Result</th></tr></thead>
            <tbody><For each={doc()!.cases}>{(c, i) => <tr classList={{ sel: i() === selCase() }} onClick={() => setSelCase(i())}>
              <td><input value={c.name} disabled={ro()} onChange={e => { const v = e.currentTarget.value.trim(); if (v) edit(d => { const old = d.cases[i()].name; d.cases[i()].name = v; d.cases.forEach(x => { if (x.from === old) x.from = v; }); }); }} /></td>
              <td><select value={c.from ?? ""} disabled={ro()} onChange={e => edit(d => { const v = e.currentTarget.value; if (v) d.cases[i()].from = v; else delete d.cases[i()].from; })}>
                <option value="">Its start time</option><For each={doc()!.cases.slice(0, i())}>{p => <option value={p.name}>Where '{p.name}' ends</option>}</For>
                <For each={out()?.ops ?? []}>{o => <option value={`op:${o.name}`}>Operating point {o.name}</option>}</For></select></td>
              <td><input class="mono" size={6} value={c.stop ?? ""} placeholder={String(out()?.sim.stop ?? "")} disabled={ro()} onChange={e => edit(d => { const v = numOr(e.currentTarget.value); if (v === undefined || !isFinite(v)) delete d.cases[i()].stop; else d.cases[i()].stop = v; })} /></td>
              <td><input class="mono cset" value={setText(c)} placeholder="J = 0.03, Kp = 120" disabled={ro()} onChange={e => edit(d => { const v = parseSet(e.currentTarget.value); if (Object.keys(v).length) d.cases[i()].set = v; else delete d.cases[i()].set; })} /></td>
              <td class="mono">{(c.checks ?? []).length}</td>
              <td>{pill(caseOut(c.name))}</td>
            </tr>}</For></tbody></table>
          <p class="srow"><button class="btn sm addcase" disabled={ro()} onClick={() => edit(d => { let n = d.cases.length + 1; while (d.cases.some(c => c.name === `case ${n}`)) n++; d.cases.push({ name: `case ${n}`, checks: [] }); setSelCase(d.cases.length - 1); })}>+ Case</button>
            <button class="btn sm" disabled={ro() || !cs()} onClick={() => edit(d => { const c = structuredClone(d.cases[selCase()]); c.name += " (copy)"; d.cases.splice(selCase() + 1, 0, c); setSelCase(selCase() + 1); })}>Duplicate</button>
            <button class="btn sm" disabled={ro() || (doc()!.cases.length < 2)} onClick={() => edit(d => { const gone = d.cases[selCase()].name; d.cases.splice(selCase(), 1); d.cases.forEach(c => { if (c.from === gone) delete c.from; }); setSelCase(Math.max(0, selCase() - 1)); })}>Remove</button>
            <button class="btn sm" disabled={!!busy() || !cs()} onClick={() => run(undefined, cs()!.name)} title="Run this case, with the cases it starts from">▶ Run This Case</button>
            <span class="muted small">Block parameters, run settings and input files per case: in the Study file tab.</span></p>
          <Show when={cs()}>
            <h4>Checks on '{cs()!.name}'</h4>
            <table class="tbl checks"><thead><tr><th>Signal</th><th>Check</th><th>Min</th><th>Max</th><th>Unit</th><th>From (s)</th><th>To (s)</th><th /></tr></thead>
              <tbody><For each={cs()!.checks ?? []}>{(k, j) => {
                const up = (f: (k: Check) => void) => edit(d => f(d.cases[selCase()].checks![j()]));
                return <tr>
                  <td><input class="ksig" list="study-sigs" value={k.signal ?? ""} disabled={ro()} onChange={e => up(k => { k.signal = e.currentTarget.value; })} /></td>
                  <td><select value={k.kind} disabled={ro() || k.kind === "order"} onChange={e => up(k => { k.kind = e.currentTarget.value; })}><For each={KINDS}>{([v, l]) => <option value={v}>{l}</option>}</For>{k.kind === "order" && <option value="order">Order of crossings</option>}</select></td>
                  <td><input class="mono" size={7} value={k.min ?? ""} disabled={ro()} onChange={e => up(k => { const v = numOr(e.currentTarget.value); if (v === undefined) delete k.min; else k.min = v; })} /></td>
                  <td><input class="mono kmax" size={7} value={k.max ?? ""} disabled={ro()} onChange={e => up(k => { const v = numOr(e.currentTarget.value); if (v === undefined) delete k.max; else k.max = v; })} /></td>
                  <td><input size={5} value={["settling", "rise", "cross"].includes(k.kind) ? "s" : k.kind === "overshoot" ? "%" : k.unit ?? ""} disabled={ro() || ["settling", "rise", "cross", "overshoot"].includes(k.kind)} onChange={e => up(k => { k.unit = e.currentTarget.value; })} /></td>
                  <td><input class="mono" size={5} value={k.interval?.[0] ?? ""} disabled={ro()} onChange={e => up(k => { const a = numOr(e.currentTarget.value); if (a === undefined) delete k.interval; else k.interval = [a, k.interval?.[1] ?? (cs()!.stop ?? out()?.sim.stop ?? a + 1)]; })} /></td>
                  <td><input class="mono" size={5} value={k.interval?.[1] ?? ""} disabled={ro()} onChange={e => up(k => { const b = numOr(e.currentTarget.value); if (b === undefined) delete k.interval; else k.interval = [k.interval?.[0] ?? 0, b]; })} /></td>
                  <td><button class="btn sm" disabled={ro()} onClick={() => edit(d => d.cases[selCase()].checks!.splice(j(), 1))}>×</button></td>
                </tr>;
              }}</For></tbody></table>
            <datalist id="study-sigs"><For each={sigs()}>{s => <option value={s} />}</For></datalist>
            <p class="srow"><button class="btn sm addcheck" disabled={ro()} onClick={() => edit(d => { const c = d.cases[selCase()]; (c.checks ??= []).push({ signal: sigs()[0] ?? "", kind: "peak", max: 1 }); })}>+ Check</button>
              <span class="muted small">Settling uses a 2 % band of the step, crossing time a level, order a list of crossings: set those in the Study file tab.</span></p>
          </Show>
        </Show>
        <Show when={tb() === "inputs"}>
          <p class="muted small">Where each value comes from. A value here replaces the model's for every case; empty keeps the model's. Values not marked count as default.</p>
          <table class="tbl sinputs"><thead><tr><th>Variable</th><th>Model's value</th><th>Unit</th><th>Study's value</th><th>Source</th><th>Reference</th></tr></thead>
            <tbody><For each={out()?.vars ?? []}>{v => {
              const i = () => doc()!.inputs?.[v.name] ?? {};
              const up = (f: (x: Input) => void) => edit(d => { const x = { ...(d.inputs?.[v.name] ?? {}) }; f(x); d.inputs ??= {}; if (x.value === undefined && (!x.source || x.source === "default") && !x.ref && !x.unit) delete d.inputs[v.name]; else d.inputs[v.name] = x; });
              return <tr>
                <td class="mono">{v.name}</td><td class="mono">{v.expr}</td><td>{v.unit}</td>
                <td><input class="mono" size={8} value={i().value ?? ""} disabled={ro()} onChange={e => up(x => { const s = e.currentTarget.value.trim(); if (!s) delete x.value; else x.value = isFinite(+s) ? +s : s; })} /></td>
                <td><select class="isrc" value={i().source || "default"} disabled={ro()} onChange={e => up(x => { x.source = e.currentTarget.value; })}><For each={SOURCES}>{s => <option>{s}</option>}</For></select></td>
                <td><input value={i().ref ?? ""} placeholder="datasheet, test, estimate…" disabled={ro()} onChange={e => up(x => { const s = e.currentTarget.value.trim(); if (s) x.ref = s; else delete x.ref; })} /></td>
              </tr>;
            }}</For></tbody></table>
        </Show>
        <Show when={tb() === "results"}>
          <Show when={last()} fallback={<p class="muted">Run the study to see each check pass or fail.</p>}>
            <p class="verdict"><span class="pill" classList={{ ok: last()!.pass, err: !last()!.pass }}>{last()!.pass ? "Pass" : "Fail"}</span> <b>{verdict()}</b>
              <Show when={last()!.model_open}> <span class="muted small">(on the open model, with its unsaved changes)</span></Show>
              <span class="grow" /><button class="btn sm report" onClick={showReport}>Report…</button></p>
            <Show when={last()!.then?.rerun}><p class="rerun" classList={{ bad: !last()!.then!.rerun!.same }}>{last()!.then!.rerun!.words}</p></Show>
            <table class="tbl sgrid"><thead><tr><th>Case</th><th>Check</th><th>Value</th><th>Limit</th><th>Result</th></tr></thead>
              <tbody><For each={last()!.cases}>{c => <>
                <Show when={!c.ok}><tr class="link" onClick={() => toast(c.error ?? "")}><td>{c.name}</td><td colSpan={3} class="err">Could not run: {c.error}</td><td><span class="pill err">Error</span></td></tr></Show>
                <Show when={c.ok && !(c.checks ?? []).length}><tr class="link" onClick={() => openCase(c.name)}><td>{c.name}</td><td colSpan={3} class="muted">No checks: {c.points} time points, {num(c.start)}–{num(c.stop ?? 0)} s</td><td><button class="btn sm">Open</button></td></tr></Show>
                <For each={c.checks ?? []}>{k => <tr class="link" title={k.text} onClick={() => openCase(c.name, k)}>
                  <td>{c.name}</td><td>{k.signal} · {k.kind}</td>
                  <td class="mono">{k.value == null ? "—" : `${num(k.value, 6)} ${k.unit}`}{k.at != null && !k.pass ? <span class="muted"> at {num(k.at)} s</span> : ""}</td>
                  <td>{k.limit}</td><td><span class="pill" classList={{ ok: k.pass, err: !k.pass }}>{k.error ? "Error" : k.pass ? "Pass" : "Fail"}</span></td>
                </tr>}</For>
              </>}</For></tbody></table>
            <p class="muted small">Click a row to open that case's run in the scopes, at its first failure{doc()!.baseline ? ", with the baseline's tolerance band" : ""}.</p>
            <For each={last()!.cases.filter(c => c.notes.length)}>{c => <p class="small"><b>{c.name}:</b> {c.notes.join(" ")}</p>}</For>
            <details class="prov"><summary>What each case used (provenance)</summary>
              <For each={last()!.cases.filter(c => c.ok)}>{c => <><h4>{c.name}</h4><table class="tbl"><thead><tr><th>Variable</th><th>Value</th><th>Unit</th><th>Source</th><th>Reference</th><th>Set by</th></tr></thead>
                <tbody><For each={c.provenance ?? []}>{p => <tr><td class="mono">{p.name}</td><td class="mono">{p.value}</td><td>{p.unit}</td><td>{p.source}</td><td>{p.ref}</td><td>{p.set_by === "run" ? "this case" : p.set_by}</td></tr>}</For></tbody></table></>}</For>
            </details>
          </Show>
        </Show>
        <Show when={tb() === "text"}>
          <p class="muted small">The study file as it is saved (JSON). Everything a case can hold is here: block parameters (<span class="mono">"params"</span>), run settings (<span class="mono">"sim"</span>), input files (<span class="mono">"files"</span>), the baseline and its tolerances (<span class="mono">"compare"</span>).</p>
          <textarea class="mono studytext" spellcheck={false} value={raw()} disabled={ro()} onInput={e => setRaw(e.currentTarget.value)} />
          <p class="srow"><button class="btn sm" disabled={ro()} onClick={applyRaw}>Check and Apply</button></p>
        </Show>
      </Show>
    </div>
  </Dialog>;
});
