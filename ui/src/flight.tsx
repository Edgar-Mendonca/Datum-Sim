// Modules › Flight › Aircraft Trim (0.7.4): steady flight at an airspeed, height, climb angle and
// turn rate, found by the engine (datum_core::flight::trim), with the table of flight modes. The
// window only asks and shows; the engine trims, linearises and names the modes.

import { For, Show, createSignal } from "solid-js";
import { num, invoke } from "./api";
import { openDialog, closeDialog, act, toast, out } from "./store";
import { Dialog } from "./ui";

interface Mode { name: string; re: number; im: number; wn: number; zeta: number; period: number; t2: number; grows: boolean }
interface Trimmed {
  op: { name: string; t: number; x: number[]; vars: [string, number][]; note: string };
  met: boolean; resid: number; iters: number; unmet: string[];
  alpha: number; beta: number; phi: number; theta: number;
  vars: [string, number][]; apply: [number, string, string][]; modes: Mode[];
}

const deg = (r: number) => Math.abs(r) < 1e-9 ? "0" : num(r * 180 / Math.PI, 4);
const SURFACES = ["thr", "de", "da", "dr"];

/** The table of flight modes. */
export const ModesTable = (p: { modes: Mode[] }) =>
  <table class="tbl modes"><thead><tr><th>Mode</th><th>Eigenvalue</th><th>ωn (rad/s)</th><th>Damping ζ</th><th>Period (s)</th><th>Time to half (s)</th></tr></thead>
    <tbody><For each={p.modes}>{m => <tr>
      <td>{m.name}</td>
      <td class="mono">{num(m.re, 4)}{m.im > 0 ? ` ± ${num(m.im, 4)}i` : ""}</td>
      <td class="r mono">{num(m.wn, 4)}</td>
      <td class="r mono">{m.im > 0 ? num(m.zeta, 3) : "—"}</td>
      <td class="r mono">{m.period > 0 ? num(m.period, 4) : "—"}</td>
      <td class="r mono">{isFinite(m.t2) ? (m.grows ? `doubles in ${num(m.t2, 3)}` : num(m.t2, 3)) : "—"}</td>
    </tr>}</For></tbody></table>;

export const flightTrimDialog = () => openDialog(() => {
  const names = () => (out()?.vars ?? []).map(v => v.name);
  const [v, setV] = createSignal("55"), [h, setH] = createSignal("1500"), [gam, setGam] = createSignal("0"), [turn, setTurn] = createSignal("0");
  const [free, setFree] = createSignal<string[]>(SURFACES.filter(n => names().includes(n)));
  const [res, setRes] = createSignal<Trimmed | { error: string } | null>(null), [busy, setBusy] = createSignal(false), [name, setName] = createSignal("");
  const ok = () => { const r = res(); return r && !("error" in r) ? r : null; };
  const go = async () => {
    setBusy(true); setRes(null);
    const spec = { v: +v(), h: +h(), gamma: +gam() * Math.PI / 180, turn: +turn() * Math.PI / 180, free: free() };
    try { setRes(await invoke<Trimmed>("flight_trim", { spec })); } catch (e) { setRes({ error: String(e) }); } finally { setBusy(false); }
  };
  // Start runs here: the free variables and the starting states of the body, engine and actuators,
  // as one undoable edit.
  const apply = () => {
    const r = ok(); if (!r) return;
    const vars = (out()?.vars ?? []).map(x => { const f = r.vars.find(y => y[0] === x.name); return f ? { ...x, expr: String(+f[1].toPrecision(9) + 0) } : x; });
    const ops: object[] = [{ SetVars: { vars } }, ...r.apply.map(([id, key, value]) => ({ SetParam: { id, key, value } }))];
    act({ Batch: ops }).then(() => { toast("The model now starts at this trim: one undoable edit.", true); closeDialog(); });
  };
  const save = () => {
    const r = ok(); if (!r) return;
    const n = name().trim() || `Flight ${(out()?.ops?.length ?? 0) + 1}`;
    act({ SetOps: { ops: [...(out()?.ops ?? []), { ...r.op, name: n }] } }).then(() => toast(`Operating point “${n}” saved.`, true));
  };
  return <Dialog title="Aircraft trim and flight modes" wide help="flight">
    <p class="muted small">Finds steady flight in still air: the angle of attack, roll and pitch, the engine and surfaces, with no sideslip (a coordinated turn). The model needs one Rigid body block. Then the motion is linearised there and split into its flight modes.</p>
    <div class="ftrim">
      <label>Airspeed <input class="mono ftv" value={v()} onInput={e => setV(e.currentTarget.value)} /> m/s</label>
      <label>Height <input class="mono fth" value={h()} onInput={e => setH(e.currentTarget.value)} /> m</label>
      <label>Climb angle <input class="mono ftg" value={gam()} onInput={e => setGam(e.currentTarget.value)} /> °</label>
      <label>Turn rate <input class="mono ftt" value={turn()} onInput={e => setTurn(e.currentTarget.value)} /> °/s</label>
    </div>
    <h4>Variables trim may change</h4>
    <Show when={names().length} fallback={<p class="muted">The model has no variables: give the throttle and the surfaces variables (thr, de, da, dr) so trim can set them.</p>}>
      <div class="trimvars"><For each={out()!.vars}>{x => <label class="chk"><input type="checkbox" checked={free().includes(x.name)} onChange={e => setFree(e.currentTarget.checked ? [...free(), x.name] : free().filter(y => y !== x.name))} />{x.name} <span class="muted">= {x.expr}</span></label>}</For></div>
    </Show>
    <p><button class="btn pri ftgo" disabled={busy()} onClick={go}>{busy() ? "Trimming…" : "Trim"}</button></p>
    <Show when={res()}><Show when={ok()} fallback={<p class="issue">{(res() as { error: string }).error}</p>}>{r => <>
      <p class={r().met ? "ok" : "issue"}>{r().met ? `Trimmed in ${r().iters} iterations (largest residual ${num(r().resid, 2)}).` : "Not trimmed:"}</p>
      <For each={r().unmet}>{u => <p class="issue small">{u}</p>}</For>
      <table class="tbl facts ftres"><tbody>
        <tr><td>Angle of attack α</td><td class="r mono">{deg(r().alpha)}°</td></tr>
        <tr><td>Pitch θ</td><td class="r mono">{deg(r().theta)}°</td></tr>
        <tr><td>Bank φ</td><td class="r mono">{deg(r().phi)}°</td></tr>
        <tr><td>Sideslip β</td><td class="r mono">{deg(r().beta)}°</td></tr>
        <For each={r().vars}>{x => <tr><td>{x[0]}</td><td class="r mono">{num(x[1], 6)}</td></tr>}</For>
      </tbody></table>
      <Show when={r().modes.length}><h4>Flight modes</h4><ModesTable modes={r().modes} />
        <p class="muted small">Longitudinal (speed, climb, pitch) and lateral (sideslip, roll, yaw) motion about the trim, with the engine and actuators held. Short period and phugoid; roll, spiral and Dutch roll.</p></Show>
      <Show when={r().met}><div class="larow">
        <button class="btn pri ftapply" onClick={apply}>Start runs here</button>
        <input class="trimname" placeholder="Name, e.g. cruise" value={name()} onInput={e => setName(e.currentTarget.value)} /><button class="btn ftsave" onClick={save}>Save operating point</button>
      </div></Show>
    </>}</Show></Show>
  </Dialog>;
});
