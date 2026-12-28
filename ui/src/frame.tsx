// The window's frame around the diagram (0.6.6): the browser on the left (the model's contents,
// the block library, the last run's signals), the bar above the diagram (where you are, the
// model's state, view tools) and the panel under it (scopes, console, scripts, messages, results).
import { For, Show, JSX, createSignal, createMemo } from "solid-js";
import { num, BlockView, Out } from "./api";
import {
  out, dview, sel, setSel, enter, parent, issues, results, running, progress, opts, setOpts, showRates, setShowRates, scopes, setScopes,
  bottom, setBottom, Bottom, browserTab, setBrowserTab, setInspModel, inspModel, setView, defOf, chans, dockH, setDockH,
  call, openDialog, setOut,
} from "./store";
import { C } from "./cmds";
import { fit, zoom, zoomBy } from "./canvas";
import { LibraryPanel } from "./panels";
import { Dock, ResultsPage } from "./scope";
import { ConsolePane, ConsoleTools, consoleOpen } from "./console";
import { IssuesPage } from "./dialogs";
import { Help, helpCard } from "./help";
import { Icon, Dialog } from "./ui";
import { runReport } from "./runreport";

const SCOPE_KINDS = ["Scope", "XY", "ArmView", "RobotView", "AircraftView"];
const KIND_ICON: Record<string, string> = {
  Scope: "scope", XY: "scope", ArmView: "robot", RobotView: "robot", AircraftView: "robot", Subsystem: "sub", PID: "pidtune", PIDDiscrete: "pidtune", Inport: "wire", Outport: "wire",
  ToFile: "csv", FromFile: "csv", ToPlot: "plot", PyBlock: "py", Step: "specs", TransferFcn: "bode", Gain: "fx", Sum: "fx", Product: "fx",
};
const CAT_ICON: Record<string, string> = {
  Sources: "specs", Math: "fx", Continuous: "bode", Discontinuities: "clear", Discrete: "step", Routing: "wire", "Lookup tables": "table", Sinks: "scope",
  Subsystems: "sub", Annotations: "note", Motors: "motor", Drives: "drive", "Robot arm": "robot", Flight: "motor", Rotational: "rot", Translational: "trans",
  Electrical: "elec", Thermal: "therm", Hydraulic: "hyd",
};
/** A block kind's picture, the same in the library, the browser and the Inspector. */
export const kindIcon = (kind: string, cat?: string) => KIND_ICON[kind] ?? CAT_ICON[cat ?? defOf(kind)?.cat ?? ""] ?? "block";

// ---------------------------------------------------------------- the browser
type Row = { icon: string; label: string; right?: string; lvl: number; on?: boolean; bold?: boolean; fold?: string; title?: string; click?: () => void; dbl?: () => void };

export const Browser = () => {
  const [q, setQ] = createSignal("");
  const [shut, setShut] = createSignal<string[]>(["scopes", "points", "ops", "scripts", "runs"]);
  const toggle = (k: string) => setShut(shut().includes(k) ? shut().filter(x => x !== k) : [...shut(), k]);
  const pick = (id: number) => setSel([id]);
  const rows = createMemo((): Row[] => {
    const o = out(), v = dview(); if (!o || !v) return [];
    const s = q().trim().toLowerCase(), hit = (t: string) => !s || t.toLowerCase().includes(s);
    const on = new Set(sel());
    const r: Row[] = [{ icon: "diagram", label: o.name || "Model", lvl: 0, bold: true, on: inspModel(), title: "The model's run settings and notes", click: () => { setSel([]); setInspModel(true); } }];
    const section = (key: string, icon: string, label: string, items: Row[], count = items.length, click?: () => void) => {
      const shown = items.filter(x => hit(x.label));
      if (s && !shown.length) return;
      r.push({ icon, label, right: String(count), lvl: 0, fold: key, click });
      if (!shut().includes(key) || s) r.push(...shown);
    };
    const blk = (b: BlockView): Row => ({
      icon: kindIcon(b.kind), label: b.name, right: b.sub ? `${b.mask ? "masked" : "subsystem"}` : defOf(b.kind)?.name ?? b.kind, lvl: 1, on: on.has(b.id),
      title: b.sub ? "Double-click to open" : undefined, click: () => pick(b.id), dbl: b.sub ? () => enter(b.id) : undefined,
    });
    const plain = v.blocks.filter(b => !b.sub), subs = v.blocks.filter(b => b.sub);
    section("blocks", "block", parent() ? "Blocks in this subsystem" : "Blocks", plain.map(blk));
    section("subs", "sub", "Subsystems", subs.map(blk));
    section("vars", "var", "Variables", o.vars.map(x => ({ icon: "var", label: x.name, right: `${x.expr}${x.unit ? ` ${x.unit}` : ""}`, lvl: 1, title: "Variables: edit", click: () => setView("vars") })));
    section("scopes", "scope", "Scopes", v.blocks.filter(b => SCOPE_KINDS.includes(b.kind)).map(b => ({ icon: "scope", label: b.name, right: scopes().includes(b.id) ? "open" : "", lvl: 1, on: on.has(b.id), click: () => { pick(b.id); setScopes([...new Set([...scopes(), b.id])]); setBottom("scopes"); } })));
    section("points", "points", "Analysis points", v.wires.filter(w => w.point).map(w => ({ icon: "points", label: w.name || `Wire ${w.id}`, right: w.point === "open" ? "loop opening" : w.point, lvl: 1, on: on.has(w.id), click: () => pick(w.id) })));
    section("ops", "trim", "Operating points", (o.ops ?? []).map(p => ({ icon: "trim", label: p.name, right: `t = ${num(p.t)} s`, lvl: 1, title: p.note })));
    section("scripts", "script", "Scripts", (o.scripts ?? []).map(x => ({ icon: x.setup ? "setup" : "script", label: x.name, right: x.setup ? "setup" : "", lvl: 1, click: () => setBottom("scripts") })));
    const rr = results();
    section("runs", "results", "Runs", rr ? [{ icon: "results", label: "Last run", right: `${rr.stats.steps.toLocaleString()} steps`, lvl: 1, click: () => setBottom("results") }] : []);
    return r;
  });
  const sigs = createMemo(() => {
    const r = results(); if (!r) return [];
    const s = q().trim().toLowerCase();
    return chans().map((c, i) => ({ c, v: r.last[i] })).filter(x => !x.c.probe && (!s || x.c.name.toLowerCase().includes(s)));
  });
  const T = (k: "model" | "library" | "results", l: string, extra?: JSX.Element) => <button classList={{ on: browserTab() === k }} data-tab={k} onClick={() => setBrowserTab(k)}>{l}{extra}</button>;
  return (
    <aside class="browser">
      <div class="btabs">{T("model", "Model")}{T("library", "Library")}{T("results", "Results", <Show when={results()}><i class="dotg" /></Show>)}
        <span class="grow" /><Help k={browserTab() === "library" ? "library" : "browser"} /></div>
      <Show when={browserTab() === "library"} fallback={<>
        <label class="bfilter"><Icon n="search" /><input placeholder={browserTab() === "model" ? "Filter blocks, variables, scripts" : "Filter signals"} value={q()} onInput={e => setQ(e.currentTarget.value)} /></label>
        <div class="tree">
          <Show when={browserTab() === "model"} fallback={
            <Show when={sigs().length} fallback={<p class="muted bempty">{running() ? "Running…" : "Run the model to see its signals here. Every signal going into a Scope, Display, To file or To Datum Plot block is logged."}</p>}>
              <For each={sigs()}>{x => <div class="tr sig" title={x.c.name} onClick={() => setBottom("results")}><i class="car" /><Icon n="plot" /><span class="tl">{x.c.name}</span><span class="tv">{num(x.v)}</span></div>}</For>
            </Show>}>
            <For each={rows()}>{x => (
              <div class="tr" classList={{ on: x.on, b: x.bold, sec: !!x.fold }} style={{ "padding-left": `${6 + x.lvl * 16}px` }} title={x.title ?? x.label}
                onClick={() => (x.fold ? toggle(x.fold) : x.click?.())} onDblClick={() => x.dbl?.()}>
                <i class="car">{x.fold ? (shut().includes(x.fold) && !q() ? "▸" : "▾") : ""}</i><Icon n={x.icon} /><span class="tl">{x.label}</span><span class="tv">{x.right}</span>
              </div>
            )}</For>
          </Show>
        </div>
      </>}>
        <LibraryPanel />
      </Show>
    </aside>
  );
};

// ---------------------------------------------------------------- the bar above the diagram
export const CtxBar = () => {
  const errs = () => issues().filter(i => !i.warn).length, warns = () => issues().filter(i => i.warn).length;
  const model = () => errs() ? ["err", `${errs()} error${errs() > 1 ? "s" : ""}`] : warns() ? ["warn", `${warns()} warning${warns() > 1 ? "s" : ""}`] : results() ? ["ok", "No issues"] : ["", "Not checked"];
  const run = () => running() ? ["busy", `Running · ${Math.round(progress() * 100)} %`] : results() ? ["ok", `Done · ${results()!.stats.steps.toLocaleString()} steps · ${Math.round(results()!.stats.ms)} ms`] : ["", "Not run yet"];
  const s = () => out()?.sim;
  const path = () => dview()?.path ?? [];
  return (
    <div class="ctx">
      <div class="crumbs"><Icon n="diagram" />
        <For each={path()}>{([id, name], i) => <>{i() > 0 && <span class="sep">›</span>}<button classList={{ on: id === parent() }} onClick={() => enter(id)}>{i() === 0 ? "Top level" : name}</button></>}</For>
        <Show when={path().length > 1}><button class="up" title="Up one level" onClick={() => enter(path()[path().length - 2][0])}>↑ Up</button></Show>
      </div>
      <div class="chips">
        <button class={`chip ${model()[0]}`} title="Check the model (Simulate › Check)" onClick={() => (errs() || warns() ? setBottom("messages") : C.check())}><b>MODEL</b>{model()[1]}</button>
        <button class={`chip ${run()[0]}`} title="The last run: its report (steps, events, rates)" onClick={() => results() && runReport()}><b>RUN</b>{run()[1]}</button>
        <Show when={s()}><button class="chip" title="Run settings" onClick={() => { setSel([]); setInspModel(true); }}><b>SOLVER</b>{s()!.solver} · {num(s()!.start)}–{num(s()!.stop)} s</button></Show>
      </div>
      <span class="grow" />
      <div class="ctools">
        <button classList={{ on: opts().grid }} title="Grid: show the dots" onClick={() => setOpts({ ...opts(), grid: !opts().grid })}><Icon n="grid" /></button>
        <button classList={{ on: opts().snap }} title="Snap: blocks move in grid steps" onClick={() => setOpts({ ...opts(), snap: !opts().snap })}><Icon n="al" /></button>
        <button classList={{ on: showRates() }} title="Sample times: colour blocks by rate" onClick={() => setShowRates(!showRates())}><Icon n="pace" /></button>
        <i class="vsep" />
        <button title="Find a block or signal (Ctrl+F)" onClick={C.find}><Icon n="find" /></button>
        <button title="Zoom out" onClick={() => zoomBy(1 / 1.2)}><Icon n="zout" /></button>
        <span class="zv">{Math.round(zoom() * 100)}%</span>
        <button title="Zoom in" onClick={() => zoomBy(1.2)}><Icon n="zin" /></button>
        <button title="Fit the diagram to the window" onClick={fit}><Icon n="fit" />Fit</button>
      </div>
    </div>
  );
};

// ---------------------------------------------------------------- trust (0.8.9)
/** A model from elsewhere with Python runs none of it until the person trusts it. */
export const TrustBar = () => {
  const code = () => out()?.code ?? [];
  const show = async () => {
    const all = await call<{ what: string; code: string }[]>("trust_code") ?? [];
    openDialog(() => <Dialog title="The model's Python" wide cancel="Close">
      <p class="muted">This is the code that runs when you trust the model and run it. It runs with your rights on this computer: it can read and write files and use the network.</p>
      <For each={all}>{c => <><h4>{c.what}</h4><pre class="mono trustcode">{c.code}</pre></>}</For>
    </Dialog>);
  };
  const trust = async () => { const o = await call<Out>("trust_model"); if (o) setOut(o); };
  return <Show when={code().length && !out()?.trusted}>
    <div class="trustbar" role="alert"><Icon n="py" />
      <span><b>This model's Python has not run.</b> It has {code().join(", ")}. Trust the model only if you know where it came from; until then it is checked without its Python and does not run.</span>
      <span class="grow" />
      <button class="btn sm showcode" onClick={show}>Show Code</button>
      <button class="btn sm pri trustbtn" onClick={trust}>Trust This Model</button>
    </div>
  </Show>;
};

// ---------------------------------------------------------------- the panel under the diagram
const TABS: [Bottom, string, string][] = [["scopes", "scope", "Scopes"], ["console", "py", "Console"], ["scripts", "script", "Scripts"], ["messages", "messages", "Messages"], ["results", "table", "Results"]];

export const BottomPanel = () => {
  const count = (k: Bottom) => k === "scopes" ? scopes().length : k === "scripts" ? out()?.scripts?.length ?? 0 : k === "messages" ? issues().length : 0;
  const drag = (e: MouseEvent) => {
    e.preventDefault();
    const y0 = e.clientY, h0 = dockH();
    const mv = (m: MouseEvent) => setDockH(Math.min(innerHeight - 260, Math.max(140, h0 - (m.clientY - y0))));
    const up = () => { removeEventListener("mousemove", mv); removeEventListener("mouseup", up); };
    addEventListener("mousemove", mv); addEventListener("mouseup", up);
  };
  const HELP: Record<Bottom, string> = { scopes: "scopes", console: "console", scripts: "scripts", messages: "issues", results: "exportres" };
  return (
    <>
      <Show when={bottom()}><div class="dsplit" onMouseDown={drag} /></Show>
      <section class="bpanel" classList={{ console: consoleOpen(), shut: !bottom() }} style={{ height: bottom() ? `${dockH()}px` : undefined }}>
        <header>
          <For each={TABS}>{([k, i, l]) => (
            <button class="ctab" classList={{ on: bottom() === k }} data-tab={k} onClick={() => setBottom(bottom() === k ? null : k)} title={bottom() === k ? "Click again to hide the panel" : undefined}>
              <Icon n={i} />{l}<Show when={count(k)}><i class={k === "messages" && issues().some(x => !x.warn) ? "n err" : "n"}>{count(k)}</i></Show>
            </button>
          )}</For>
          <span class="grow" />
          <Show when={consoleOpen()}><ConsoleTools /></Show>
          <Show when={bottom() === "results" && results()}><span class="pinfo mono">{num(results()!.t0)} … {num(results()!.t1)} s · {results()!.chans.filter(c => !c.probe).length} signals</span></Show>
          <Show when={bottom()}>{b => <button class="help" onClick={() => helpCard(HELP[b()])} title="About this tab">?</button>}</Show>
          <button class="x" onClick={() => setBottom(bottom() ? null : "scopes")} title={bottom() ? "Hide the panel" : "Show the panel"}>{bottom() ? "▾" : "▴"}</button>
        </header>
        <Show when={bottom()}>
          <div class="pbody" data-tab={bottom()!}>
            <Show when={bottom() === "scopes"}><Dock /></Show>
            <Show when={consoleOpen()}><ConsolePane /></Show>
            <Show when={bottom() === "messages"}><div class="pscroll"><IssuesPage /></div></Show>
            <Show when={bottom() === "results"}><div class="pscroll"><ResultsPage /></div></Show>
          </div>
        </Show>
      </section>
    </>
  );
};
