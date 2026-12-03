// The Python console (0.6.2): a panel under the diagram. Code runs in the console's own Python
// process (py/console.py, through the shell); `model` there is the model in this window, so its
// changes show on the diagram and undo like any edit. Printed text and figures come back as they
// are made; Stop ends a long run. Its Scripts tab (0.6.3) edits the Python scripts kept with the
// model, one of which can be the setup script run before every Run.
import { For, Show, createSignal, createEffect, on, onMount, onCleanup } from "solid-js";
import uPlot from "uplot";
import { invoke, listen, Out, num, Script } from "./api";
import { setOut, refreshView, toast, out, act } from "./store";
import { helpCard } from "./help";
import { OKABE } from "./scope";

export const [consoleOpen, setConsoleOpen] = createSignal(false);
const [pane, setPane] = createSignal<"console" | "scripts">("console");
/** Model › Scripts: the panel, on its Scripts tab. */
export const openScripts = () => { setPane("scripts"); setConsoleOpen(true); };
/** A note in the console's log (the setup script's values before a run). */
export const consoleNote = (text: string) => push({ k: "note", text });
const [consoleH, setConsoleH] = createSignal(240);

type Fig = { title: string; xlabel: string; ylabel: string; logx: boolean; x: number[]; series: { name: string; y: (number | null)[] }[] };
type Entry = { k: "in" | "out" | "err" | "res" | "note"; text: string } | { k: "plot"; fig: Fig };
const [entries, setEntries] = createSignal<Entry[]>([]);
const [busy, setBusy] = createSignal(false);
const hist: string[] = [];

const WELCOME = "Python console. `model` is the model in this window: model.vars[\"Kp\"] = 3, r = model.run(), r.t, r[\"Speed\"]. Also np, tf, ss, feedback, lqr, step, bode, plot. help_console() lists them.";
const push = (e: Entry) => setEntries([...entries(), e]);

/** Run one command; output and figures arrive as events while it runs, the rest at the end. */
export const runCode = async (code: string) => {
  if (!code.trim() || busy()) return;
  hist.push(code);
  push({ k: "in", text: code });
  setBusy(true);
  let streamed = 0;
  const offs = await Promise.all([
    listen("console-out", (v: { out: string; err?: boolean }) => { const last = entries()[entries().length - 1]; const k = v.err ? "err" : "out"; if (last && last.k === k) setEntries([...entries().slice(0, -1), { k, text: last.text + v.out }]); else push({ k, text: v.out }); }),
    listen("console-plot", (f: Fig) => { streamed++; push({ k: "plot", fig: f }); }),
  ]);
  try {
    const r = await invoke<{ result: string | null; error: string | null; plots: Fig[]; changed: boolean }>("console_run", { code });
    if (!streamed) r.plots.forEach(f => push({ k: "plot", fig: f }));
    if (r.error) push({ k: "err", text: r.error });
    else if (r.result != null) push({ k: "res", text: r.result });
    if (r.changed) { setOut(await invoke<Out>("state")); refreshView(); }
  } catch (e) {
    push({ k: "note", text: String(e) });
  } finally {
    offs.forEach(f => typeof f === "function" && f());
    setBusy(false);
  }
};

const Figure = (p: { fig: Fig }) => {
  let host!: HTMLDivElement;
  let u: uPlot | undefined;
  onMount(() => {
    const css = (v: string) => getComputedStyle(document.documentElement).getPropertyValue(v).trim();
    const ink = css("--text2") || "#3B4859", grid = css("--line2") || "#E6E8E5";
    const axis = { stroke: ink, grid: { stroke: grid, width: 1 }, ticks: { stroke: grid, width: 1 }, font: "11px 'IBM Plex Sans', sans-serif" };
    const f = p.fig;
    u = new uPlot({
      width: Math.max(260, Math.min(720, host.clientWidth || 520)), height: 170, title: f.title || undefined,
      scales: { x: f.logx ? { time: false, distr: 3 } : { time: false } },
      axes: [{ ...axis, label: f.xlabel || undefined, labelSize: f.xlabel ? 16 : 0 }, { ...axis, size: 56, label: f.ylabel || undefined, labelSize: f.ylabel ? 14 : 0 }],
      series: [{ label: f.xlabel || "x", value: (_, v) => (v == null ? "" : num(v)) }, ...f.series.map((s, i) => ({ label: s.name, stroke: OKABE[i % OKABE.length], width: 1.6, spanGaps: true, value: (_: unknown, v: number | null) => (v == null ? "" : num(v)) }))],
      legend: { show: f.series.length > 1 },
      cursor: { points: { size: 5 } },
    }, [f.x, ...f.series.map(s => s.y)] as uPlot.AlignedData, host);
  });
  onCleanup(() => u?.destroy());
  return <div class="cfig" ref={host} />;
};

export const ConsolePanel = () => {
  const [code, setCode] = createSignal("");
  let at = hist.length;
  let log!: HTMLDivElement, input!: HTMLTextAreaElement;
  const scroll = () => queueMicrotask(() => log && (log.scrollTop = log.scrollHeight));
  const go = async () => { const c = code(); setCode(""); at = hist.length + 1; scroll(); await runCode(c); scroll(); input?.focus(); };
  const key = (e: KeyboardEvent) => {
    if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); go(); return; }
    const ta = e.currentTarget as HTMLTextAreaElement;
    if (e.key === "ArrowUp" && ta.selectionStart === 0 && at > 0) { e.preventDefault(); at--; setCode(hist[at] ?? ""); }
    else if (e.key === "ArrowDown" && ta.selectionEnd === ta.value.length && at < hist.length) { e.preventDefault(); at++; setCode(hist[at] ?? ""); }
  };
  const drag = (e: MouseEvent) => {
    e.preventDefault();
    const y0 = e.clientY, h0 = consoleH();
    const mv = (m: MouseEvent) => setConsoleH(Math.min(innerHeight - 260, Math.max(120, h0 - (m.clientY - y0))));
    const up = () => { removeEventListener("mousemove", mv); removeEventListener("mouseup", up); };
    addEventListener("mousemove", mv); addEventListener("mouseup", up);
  };
  const stop = async () => { try { await invoke("console_stop"); } catch (e) { toast(String(e)); } };
  onMount(() => { if (!entries().length) push({ k: "note", text: WELCOME }); });
  // Opening the console puts the cursor in it (0.6.2 bug found in the real app: focus stayed on
  // the ribbon button, so Enter closed the console again).
  createEffect(on(consoleOpen, o => { if (o && pane() === "console") setTimeout(() => { input?.focus(); scroll(); }, 0); }));
  return (
    <Show when={consoleOpen()}>
      <div class="dsplit" onMouseDown={drag} />
      <section class="console" style={{ height: `${consoleH()}px` }}>
        <header>
          <button class="ctab" classList={{ on: pane() === "console" }} onClick={() => setPane("console")}>Console</button>
          <button class="ctab" classList={{ on: pane() === "scripts" }} onClick={() => setPane("scripts")}>Scripts{(out()?.scripts?.length ?? 0) ? ` (${out()!.scripts!.length})` : ""}</button>
          <span class="grow" />
          <Show when={busy()}><span class="cbusy"><i class="spin" /> Running</span></Show>
          <button class="cstop" disabled={!busy()} onClick={stop} title="Stop the running command (the console then starts afresh)">Stop</button>
          <button onClick={() => setEntries([])} title="Clear the console's output (its variables stay)">Clear</button>
          <button class="help" onClick={() => helpCard("console")} title="About the console">?</button>
          <button class="x" onClick={() => setConsoleOpen(false)} title="Close the console">×</button>
        </header>
        <Show when={pane() === "console"} fallback={<Scripts run={async c => { setPane("console"); scroll(); await runCode(c); scroll(); }} />}>
          <div class="clog" ref={log}>
            <For each={entries()}>{e => e.k === "plot" ? <Figure fig={e.fig} /> : <pre class={`c${e.k}`}>{e.k === "in" ? e.text.split("\n").map((l, i) => `${i ? "... " : ">>> "}${l}`).join("\n") : e.text}</pre>}</For>
          </div>
          <div class="cinput">
            <span class="prompt">&gt;&gt;&gt;</span>
            <textarea ref={input} class="ccode mono" rows={Math.min(6, code().split("\n").length)} spellcheck={false} placeholder="Python: model.run(), tf([1], [1, 1]), plot(t, y) … (Enter runs, Shift+Enter for a new line)" value={code()} onInput={e => setCode(e.currentTarget.value)} onKeyDown={key} disabled={busy()} />
          </div>
        </Show>
      </section>
    </Show>
  );
};

const TEMPLATE = "# A script kept with the model. It runs in the console (▶ Run), where model, np,\n# tf, ss, lqr, step, bode and plot are ready.\n\n";
const SETUP = "# The setup script runs before every Run. The model's variables are here as numbers:\n# give one a new value and that run uses it (the model itself is not changed).\n# For example:\n#   K, S, E = lqr(A, B, Q, R)\n#   Kp = float(K[0, 0])\n\n";

/** The Scripts tab: the model's scripts, an editor, and which one is the setup script. */
const Scripts = (p: { run: (code: string) => void }) => {
  const list = (): Script[] => out()?.scripts ?? [];
  const [cur, setCur] = createSignal(0);
  const [draft, setDraft] = createSignal<string | null>(null);
  const [naming, setNaming] = createSignal<number | null>(null);
  let timer: number | undefined;
  const save = (l: Script[]) => act({ SetScripts: { scripts: l } });
  const sel = () => list()[Math.min(cur(), list().length - 1)];
  // Edits are saved to the model a moment after typing stops, and when the editor loses focus.
  const commit = async () => {
    clearTimeout(timer);
    const d = draft(), s = sel();
    if (d == null || !s || d === s.code) { setDraft(null); return; }
    setDraft(null);
    await save(list().map(x => (x === s ? { ...x, code: d } : x)));
  };
  const fresh = (base: string) => { let n = 1; while (list().some(s => s.name.toLowerCase() === `${base} ${n}`.toLowerCase())) n++; return `${base} ${n}`; };
  const add = async (setup: boolean) => {
    await commit();
    const l = setup ? list().map(s => ({ ...s, setup: false })) : list();
    if (await save([...l, { name: setup ? "Setup" + (list().some(s => s.name === "Setup") ? ` ${list().length + 1}` : "") : fresh("Script"), code: setup ? SETUP : TEMPLATE, setup }])) setCur(list().length - 1);
  };
  const del = async () => { const s = sel(); if (!s) return; setDraft(null); await save(list().filter(x => x !== s)); setCur(Math.max(0, cur() - 1)); };
  const setSetup = async (on: boolean) => { await commit(); const s = sel(); if (s) await save(list().map(x => ({ ...x, setup: x === s ? on : on ? false : x.setup }))); };
  const rename = async (i: number, name: string) => { setNaming(null); const n = name.trim(); if (!n || n === list()[i]?.name) return; await save(list().map((x, k) => (k === i ? { ...x, name: n } : x))); };
  const tab = (e: KeyboardEvent) => {
    if (e.key !== "Tab") return;
    e.preventDefault();
    const ta = e.currentTarget as HTMLTextAreaElement, a = ta.selectionStart, b = ta.selectionEnd;
    const v = ta.value.slice(0, a) + "    " + ta.value.slice(b);
    setDraft(v);
    queueMicrotask(() => { ta.value = v; ta.selectionStart = ta.selectionEnd = a + 4; });
  };
  onCleanup(() => { commit(); });
  return (
    <div class="scripts">
      <aside>
        <For each={list()}>{(s, i) => (
          <Show when={naming() === i()} fallback={
            <button class="sitem" classList={{ on: sel() === s }} onClick={async () => { await commit(); setCur(i()); }} onDblClick={() => setNaming(i())} title="Double-click to rename">
              <span>{s.name}</span><Show when={s.setup}><small class="pill">setup</small></Show>
            </button>}>
            <input class="sname" value={s.name} ref={el => setTimeout(() => { el.focus(); el.select(); })} onBlur={e => rename(i(), e.currentTarget.value)} onKeyDown={e => { if (e.key === "Enter") rename(i(), e.currentTarget.value); else if (e.key === "Escape") setNaming(null); }} />
          </Show>
        )}</For>
        <button class="snew" onClick={() => add(false)}>+ New script</button>
        <Show when={!list().some(s => s.setup)}><button class="snew" onClick={() => add(true)}>+ Setup script</button></Show>
      </aside>
      <Show when={sel()} fallback={<div class="sempty"><p><b>Scripts are kept with the model.</b> Write the steps you repeat (set gains, run, compare, plot) once and run them with one click.</p><p>A <b>setup script</b> runs before every Run: compute gains or parameters in Python and the run uses them.</p></div>}>
        <div class="sedit">
          <div class="sbar">
            <button class="srun" onClick={async () => { await commit(); const s = sel(); if (s) p.run(s.code); }} title="Run this script in the console">▶ Run</button>
            <label class="chk" title="Run this script before every Run; the model variables it sets are used for that run"><input type="checkbox" class="ssetup" checked={!!sel()?.setup} onChange={e => setSetup(e.currentTarget.checked)} />Setup script: run before every Run</label>
            <span class="grow" />
            <button onClick={() => setNaming(cur())}>Rename</button>
            <button onClick={del} title="Delete this script (Undo brings it back)">Delete</button>
          </div>
          <textarea class="scode mono" spellcheck={false} value={draft() ?? sel()!.code} onInput={e => { setDraft(e.currentTarget.value); clearTimeout(timer); timer = window.setTimeout(commit, 1000); }} onBlur={commit} onKeyDown={tab} />
        </div>
      </Show>
    </div>
  );
};
