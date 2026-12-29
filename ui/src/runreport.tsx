// The run report (0.9.1): what the solver did and why. The engine builds it
// (compile::RunReport); this page only shows it. Click an event to see it on the scopes.
import { For, Show, createSignal, createMemo } from "solid-js";
import { invoke, num } from "./api";
import { openDialog, toast, results, setScopeFocus, closeDialog } from "./store";
import { Dialog } from "./ui";
import { C } from "./cmds";

type Ev = { t: number; id: number; block: string; kind: string; dir: string };
export type RunReport = {
  solver: string; what: string; start: number; stop: number; t_end: number; rtol: number; atol: number; step: number; max_step: number; event_res: number;
  stats: { steps: number; rejected: number; fevals: number; zc_checks: number; events: number; stopped: boolean; ms: number };
  manifest?: { engine: string; created: string; model_sha256: string; model_file: string | null; file_sha256: string | null; unsaved: boolean; files: { block: string; file: string; sha256: string }[];
    setup: [string, string] | null; python: string | null; live: { t: number; name: string; value: number }[]; vars: [string, string, string][] };
  points: number; truncated: boolean; rates: [string, string][]; by_block: [string, string, number][]; events: Ev[]; events_dropped: number; event_search: string; notes: string[];
};

const SHOWN = 500;

export const runReport = async () => {
  if (!results()) return toast("Run the model first: the report describes the last run.");
  let r: RunReport | null = null;
  try { r = await invoke<RunReport | null>("run_report"); } catch (e) { return toast(String(e)); }
  if (!r) return toast("Run the model first: the report describes the last run.");
  const rep = r;
  openDialog(() => {
    const [only, setOnly] = createSignal("");
    const evs = createMemo(() => rep.events.filter(e => !only() || e.block === only()));
    const fixed = ["rk4", "heun", "euler"].includes(rep.solver);
    const at = (e: Ev) => { setScopeFocus({ t: e.t, n: Date.now() }); closeDialog(); C.view("scopes"); };
    return <Dialog title="Run report" wide help="runreport" cancel="Close">
      <div class="runrep">
        <Show when={rep.notes.length}><div class="rnotes"><For each={rep.notes}>{n => <p>{n}</p>}</For></div></Show>
        <table class="tbl rsum"><tbody>
          <tr><td>Solver</td><td>{rep.solver} · {rep.what}</td></tr>
          <tr><td>Time</td><td>{num(rep.start)} to {num(rep.t_end)} s{rep.t_end < rep.stop ? ` (stop time ${num(rep.stop)} s)` : ""}</td></tr>
          <tr><td>{fixed ? "Step" : "Tolerances"}</td><td>{fixed ? `${num(rep.step)} s` : `relative ${num(rep.rtol)}, absolute ${num(rep.atol)}${rep.max_step > 0 ? `, largest step ${num(rep.max_step)} s` : ""}`}{rep.event_res > 0 ? ` · event resolution ${num(rep.event_res)} s` : ""}</td></tr>
          <tr><td>Steps</td><td>{rep.stats.steps.toLocaleString()} accepted, {rep.stats.rejected.toLocaleString()} rejected · {rep.stats.fevals.toLocaleString()} evaluations · {Math.round(rep.stats.ms)} ms</td></tr>
          <tr><td>Events</td><td>{rep.stats.events.toLocaleString()} located{rep.stats.zc_checks ? ` · ${rep.stats.zc_checks.toLocaleString()} checks inside steps` : ""}</td></tr>
          <tr><td>Event search</td><td class="small">{rep.event_search}</td></tr>
          <tr><td>Logged</td><td>{rep.points.toLocaleString()} time points{rep.truncated ? " (the log stopped early)" : ""}</td></tr>
        </tbody></table>
        <Show when={rep.by_block.length} fallback={<p class="muted">No events: no block switched during the run.</p>}>
          <h4>Events by block</h4>
          <table class="tbl rby"><thead><tr><th>Block</th><th>Kind</th><th class="r">Events</th><th /></tr></thead>
            <tbody><For each={rep.by_block}>{b => <tr classList={{ sel: only() === b[0] }}><td>{b[0]}</td><td>{b[1]}</td><td class="r mono">{b[2].toLocaleString()}</td>
              <td><button class="btn sm" onClick={() => setOnly(only() === b[0] ? "" : b[0])}>{only() === b[0] ? "All" : "Only these"}</button></td></tr>}</For></tbody></table>
          <h4>Timeline</h4>
          <p class="muted small">{evs().length > SHOWN ? `The first ${SHOWN} of ${evs().length.toLocaleString()} events. ` : ""}{rep.events_dropped ? `${rep.events_dropped.toLocaleString()} more were counted but not kept. ` : ""}Click an event to see it on the scopes.</p>
          <table class="tbl rtl"><thead><tr><th class="r">Time (s)</th><th>Block</th><th>Kind</th><th>Switching function</th></tr></thead>
            <tbody><For each={evs().slice(0, SHOWN)}>{e => <tr class="link" onClick={() => at(e)}><td class="r mono">{num(e.t, 9)}</td><td>{e.block}</td><td>{e.kind}</td><td>{e.dir === "rising" ? "↑ rose through zero" : "↓ fell through zero"}</td></tr>}</For></tbody></table>
        </Show>
        <details class="rrates"><summary>Each block's rate ({rep.rates.length})</summary>
          <table class="tbl"><tbody><For each={rep.rates}>{x => <tr><td>{x[0]}</td><td>{x[1]}</td></tr>}</For></tbody></table></details>
        <Show when={rep.manifest}>{m => <details class="rman"><summary>What the run used (manifest)</summary>
          <table class="tbl"><tbody>
            <tr><td>Engine</td><td>Datum Sim {m().engine}</td></tr>
            <tr><td>Model</td><td class="mono small">{m().model_sha256.slice(0, 16)}…{m().unsaved ? " (with changes not saved in the file)" : ""}{m().model_file ? ` · ${m().model_file}` : " · not saved"}</td></tr>
            <For each={m().files}>{f => <tr><td>{f.block}</td><td class="mono small">{f.file} · {f.sha256 ? `${f.sha256.slice(0, 16)}…` : "could not be read"}</td></tr>}</For>
            <Show when={m().setup}><tr><td>Setup script</td><td class="mono small">{m().setup![0]} · {m().setup![1].slice(0, 16)}…</td></tr></Show>
            <Show when={m().python}><tr><td>Python</td><td>{m().python}</td></tr></Show>
            <tr><td>Live changes</td><td>{m().live.length ? m().live.map(l => `${l.name} = ${num(l.value)} at ${num(l.t)} s`).join("; ") : "none"}</td></tr>
          </tbody></table>
          <button class="btn sm saveman" onClick={async () => { try { const p = await invoke<string | null>("save_file", { name: "run manifest.json", data: JSON.stringify(m(), null, 1) }); if (p) toast(`Saved the manifest: ${p}`, true); } catch (e) { toast(String(e)); } }}>Save Manifest…</button>
        </details>}</Show>
      </div>
    </Dialog>;
  });
};
