// The Python console (0.6.2): a panel under the diagram. Code runs in the console's own Python
// process (py/console.py, through the shell); `model` there is the model in this window, so its
// changes show on the diagram and undo like any edit. Printed text and figures come back as they
// are made; Stop ends a long run.
import { For, Show, createSignal, createEffect, on, onMount, onCleanup } from "solid-js";
import uPlot from "uplot";
import { invoke, listen, Out, num } from "./api";
import { setOut, refreshView, toast } from "./store";
import { helpCard } from "./help";
import { OKABE } from "./scope";

export const [consoleOpen, setConsoleOpen] = createSignal(false);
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
  createEffect(on(consoleOpen, o => { if (o) setTimeout(() => { input?.focus(); scroll(); }, 0); }));
  return (
    <Show when={consoleOpen()}>
      <div class="dsplit" onMouseDown={drag} />
      <section class="console" style={{ height: `${consoleH()}px` }}>
        <header>
          <b>Python Console</b>
          <span class="grow" />
          <Show when={busy()}><span class="cbusy"><i class="spin" /> Running</span></Show>
          <button class="cstop" disabled={!busy()} onClick={stop} title="Stop the running command (the console then starts afresh)">Stop</button>
          <button onClick={() => setEntries([])} title="Clear the console's output (its variables stay)">Clear</button>
          <button class="help" onClick={() => helpCard("console")} title="About the console">?</button>
          <button class="x" onClick={() => setConsoleOpen(false)} title="Close the console">×</button>
        </header>
        <div class="clog" ref={log}>
          <For each={entries()}>{e => e.k === "plot" ? <Figure fig={e.fig} /> : <pre class={`c${e.k}`}>{e.k === "in" ? e.text.split("\n").map((l, i) => `${i ? "... " : ">>> "}${l}`).join("\n") : e.text}</pre>}</For>
        </div>
        <div class="cinput">
          <span class="prompt">&gt;&gt;&gt;</span>
          <textarea ref={input} class="ccode mono" rows={Math.min(6, code().split("\n").length)} spellcheck={false} placeholder="Python: model.run(), tf([1], [1, 1]), plot(t, y) … (Enter runs, Shift+Enter for a new line)" value={code()} onInput={e => setCode(e.currentTarget.value)} onKeyDown={key} disabled={busy()} />
        </div>
      </section>
    </Show>
  );
};
