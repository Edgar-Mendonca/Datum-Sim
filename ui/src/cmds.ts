// Commands: what the ribbon, menus, keys and Tell Me run.
import { keepRecentThumb } from "./backstage";
import { batch } from "solid-js";
import { invoke, listen, Out, Started, Live, Done, ResultsInfo, Issue, Pt, num } from "./api";
import { consoleNote } from "./console";
import {
  out, setOut, act, call, sel, setSel, selBlocks, parent, refreshView, setBackstage, loadOut, toast, setView, View, setIssues, setRunning, running, setPaused, paused,
  setProgress, setResults, setChans, live, setLiveTick, scopes, setScopes, dview, setLastStatus, openDialog, enter, issues, openMenu, lib, setShowRates,
} from "./store";
import { fit, zoomBy, viewCenter, quickInsert, findDialog, nameWire } from "./canvas";
import * as D from "./dialogs";

const blockIds = () => selBlocks().map(b => b.id);

export const C = {
  // ---------- file ----------
  save: async (asNew = false) => { const o = await call<Out | null>("save", { asNew }); if (o) { setOut(o); toast("Saved.", true); } },
  open: () => loadOut("open", { path: null }),
  newModel: (example: string | null = null) => loadOut("new_model", { example }).then(o => { if (o) setTimeout(fit, 60); }),
  print: () => setBackstage("print"),
  undo: async () => { const o = await call<Out>("history", { redo: false }); if (o) { setOut(o); refreshView(); } },
  redo: async () => { const o = await call<Out>("history", { redo: true }); if (o) { setOut(o); refreshView(); } },

  // ---------- editing ----------
  addBlock: async (kind: string, at?: Pt) => {
    const p = at ?? viewCenter();
    // A saved block from My blocks: a copy is pasted in.
    if (kind.startsWith("my:")) {
      const o = await call<Out>("add_myblock", { file: kind.slice(3), parent: parent(), x: Math.round(p[0] / 10) * 10, y: Math.round(p[1] / 10) * 10 });
      if (o) { setOut(o); await refreshView(); setSel(o.created.filter(id => dview()?.blocks.some(b => b.id === id))); }
      return;
    }
    const o = await act({ Add: { parent: parent(), kind, x: p[0], y: p[1] } });
    if (o?.created.length) setSel(o.created);
  },
  quickAdd: () => quickInsert(),
  del: () => { if (sel().length) act({ Delete: { ids: sel() } }).then(() => setSel([])); },
  copy: async () => { const ids = blockIds(); if (!ids.length) return toast("Select blocks to copy."); if (await call<boolean>("copy", { ids })) { const o = await call<Out>("state"); if (o) setOut(o); toast(`Copied ${ids.length} block${ids.length > 1 ? "s" : ""}.`, true); } },
  cut: async () => { await C.copy(); C.del(); },
  paste: async () => { const o = await call<Out>("paste", { parent: parent(), dx: 30, dy: 30 }); if (o) { setOut(o); setSel(o.created); refreshView(); } },
  flip: () => { const ids = blockIds(); if (ids.length) act({ Flip: { ids } }); },
  rename: () => { const b = selBlocks()[0]; if (b) D.rename(b.id, b.name); else toast("Select a block to rename."); },
  group: async () => { const ids = blockIds(); if (!ids.length) return toast("Select the blocks to put in a subsystem."); const o = await act({ Group: { ids } }); if (o?.created.length) setSel(o.created); },
  ungroup: (id?: number) => { const b = id ?? selBlocks().find(x => x.sub)?.id; if (b) act({ Ungroup: { id: b } }).then(() => setSel([])); else toast("Select a subsystem to ungroup."); },
  align: (how: "left" | "top" | "middle") => {
    const bs = selBlocks(); if (bs.length < 2) return toast("Select two or more blocks to align.");
    const ops = how === "left" ? bs.map(b => ({ Move: { ids: [b.id], dx: bs[0].x - b.x, dy: 0 } }))
      : how === "top" ? bs.map(b => ({ Move: { ids: [b.id], dx: 0, dy: bs[0].y - b.y } }))
        : bs.map(b => ({ Move: { ids: [b.id], dx: 0, dy: Math.round(bs[0].y + bs[0].h / 2 - b.y - b.h / 2) } }));
    act({ Batch: ops });
  },
  /** Space three or more blocks evenly between the outermost ones (by their centres). */
  distribute: (axis: "x" | "y") => {
    const bs = [...selBlocks()]; if (bs.length < 3) return toast("Select three or more blocks to distribute.");
    const c = (b: typeof bs[0]) => (axis === "x" ? b.x + b.w / 2 : b.y + b.h / 2);
    bs.sort((a, b) => c(a) - c(b));
    const c0 = c(bs[0]), step = (c(bs[bs.length - 1]) - c0) / (bs.length - 1);
    act({ Batch: bs.map((b, i) => { const d = Math.round(c0 + i * step - c(b)); return { Move: { ids: [b.id], dx: axis === "x" ? d : 0, dy: axis === "y" ? d : 0 } }; }) });
  },
  colourMenu: (at: { x: number; y: number }) => {
    const ids = selBlocks().map(b => b.id); if (!ids.length) return toast("Select the blocks to colour.");
    openMenu(at, [{ label: "No colour", run: () => act({ SetColor: { ids, color: "" } }) }, ...(lib().colours ?? []).map(([k, tint]) => ({ label: `● ${k[0].toUpperCase()}${k.slice(1)}`, swatch: tint, run: () => act({ SetColor: { ids, color: k } }) }))]);
  },
  note: () => C.addBlock("Note"),
  mask: () => { const b = selBlocks()[0]; if (!b?.sub) return toast("Select a subsystem to mask (Create subsystem first)."); D.maskEditor(b); },
  saveMyBlock: () => { const b = selBlocks()[0]; if (!b?.sub) return toast("Select a subsystem to save to My blocks."); D.saveMyBlock(b); },
  find: () => findDialog(),
  nameSignal: () => { const w = dview()?.wires.find(x => sel().includes(x.id)); if (!w) return toast("Select a wire to name its signal."); nameWire(w); },
  setSim: (k: string, v: number | string | boolean) => { const s = out()?.sim; if (s) act({ SetSim: { sim: { ...s, [k]: v } } }); },

  // ---------- running ----------
  run: async () => {
    if (running()) return;
    // The setup script runs inside the engine (0.6.11), as for sweeps, analyses, the command line
    // and Python: the run's start says what it set.
    try {
      const st = await invoke<Started>("run", {});
      if (st.setup) {
        const set = Object.entries(st.setup.set).map(([k, v]) => `${k} = ${num(v)}`).join(", ");
        consoleNote(`${st.setup.output}Setup script '${st.setup.name}' for this run: ${set || "no model variable changed"}.`);
      }
      batch(() => {
        live.gen = st.gen; live.t = []; live.y = st.chans.map(() => []);
        setChans(st.chans); setResults(null); setRunning(true); setPaused(false); setProgress(0); setIssues(st.warnings);
        setLastStatus(st.warnings.length ? `Running · ${st.warnings.length} warning${st.warnings.length > 1 ? "s" : ""}` : "Running…");
        // Open the model's scopes in the dock on the first run.
        if (!scopes().length) setScopes([...new Set(st.chans.filter(c => !c.probe && ["Scope", "XY", "ArmView", "RobotView", "AircraftView"].includes(dview()?.blocks.find(b => b.id === c.sink)?.kind ?? "Scope")).map(c => c.sink))].slice(0, 4));
        setLiveTick(t => t + 1);
      });
      // A short run can finish before this call returns: handle its end now.
      const early = earlyDone.get(st.gen);
      if (early) { earlyDone.delete(st.gen); finish(early); }
    } catch (e) {
      const list = e as Issue[] | string;
      if (Array.isArray(list)) { setIssues(list); list.filter(i => i.msg.startsWith("The setup script")).forEach(i => consoleNote(i.msg)); const first = list.find(i => !i.warn) ?? list[0]; toast(first?.msg ?? "The model has errors."); setLastStatus(`${list.filter(i => !i.warn).length} error(s): see Issues`); if (first?.id) C.reveal(first.id); }
      else toast(String(e));
    }
  },
  stop: () => invoke("control", { what: "stop" }),
  pause: () => { invoke("control", { what: paused() ? "resume" : "pause" }); setPaused(!paused()); },
  step: () => { if (!paused()) { invoke("control", { what: "pause" }); setPaused(true); } else invoke("control", { what: "step" }); },
  /** Model Check (0.9.2): check, show rates and sizes on the diagram, and list what was found. */
  modelCheck: async () => {
    const list = await call<Issue[]>("check");
    if (!list) return;
    setIssues(list);
    setShowRates(true);
    setView("issues");
  },
  check: async () => {
    const list = await call<Issue[]>("check");
    if (!list) return;
    setIssues(list);
    if (!list.length) toast("The model is ready to run: no errors or warnings.", true);
    else { setView("issues"); toast(`${list.filter(i => !i.warn).length} error(s), ${list.filter(i => i.warn).length} warning(s).`); }
  },
  /** Select a block wherever it is (opens its subsystem). */
  reveal: async (id: number) => {
    const inView = dview()?.blocks.some(b => b.id === id);
    if (!inView) {
      // Search the subsystems for it.
      const find = async (p: number): Promise<number | null> => {
        const v = await invoke<any>("diagram", { parent: p }).catch(() => null); if (!v) return null;
        if (v.blocks.some((b: any) => b.id === id)) return p;
        for (const b of v.blocks.filter((b: any) => b.sub)) { const r = await find(b.id); if (r !== null) return r; }
        return null;
      };
      const p = await find(0); if (p !== null && p !== parent()) enter(p);
    }
    setView("model"); setSel([id]);
  },
  sweep: () => D.sweepDialog(),
  vars: () => setView("vars"),
  importParams: async (after?: () => void) => {
    if (running()) return toast("Stop the run first.");
    const r = await invoke<D.ImportReport | null>("import_params", { path: null, preview: true }).catch(e => { toast(String(e)); return null; });
    if (!r) return;
    D.importPreview(r, async () => {
      const a = await invoke<{ out: Out; added: number; changed: number } | null>("import_params", { path: r.path, preview: false }).catch(e => { toast(String(e)); return null; });
      if (!a) return false;
      setOut(a.out); refreshView(); after?.();
      toast(`Imported ${r.file}: ${a.added} added, ${a.changed} changed.`);
    });
  },
  plantLoop: async () => {
    if (running()) return toast("Stop the run first.");
    const r = await invoke<D.PlantPreview | null>("plant_open", { path: null, key: null }).catch(e => { D.plantRefused(String(e)); return null; });
    if (!r) return;
    D.plantPreview(r, async (key: string) => {
      const a = await invoke<{ out: Out; notes: string[] } | null>("plant_open", { path: r.path, key }).catch(e => { toast(String(e)); return null; });
      if (!a) return false;
      setOut(a.out); setView("model"); refreshView(); setTimeout(fit, 60);
      toast(`Draft of ${key}: check the assumed values in Model Check before trusting a result.`, true);
    }, async () => {
      const a = await invoke<{ out: Out; notes: string[] } | null>("plant_open", { path: r.path, key: null, update: true }).catch(e => { toast(String(e)); return null; });
      if (!a) return false;
      setOut(a.out); refreshView();
      toast(a.notes.join(" "), true);
    });
  },
  plantPropose: async () => {
    const r = await invoke<{ path: string; proposal: { items: { tag: string; kind: string; values: { name: string; value: number }[] }[] } } | null>("plant_propose").catch(e => { toast(String(e)); return null; });
    if (!r) return;
    toast(`Saved ${r.path}: ${r.proposal.items.map(i => `${i.tag} ${i.kind} (${i.values.map(v => `${v.name} = ${v.value}`).join(", ")})`).join("; ")}. Open it in Datum Schema to review.`, true);
  },
  view: (v: View) => setView(v),
  zoomIn: () => zoomBy(1.2), zoomOut: () => zoomBy(1 / 1.2), fit,

  // ---------- analysis and results ----------
  analyze: (what: string) => {
    const b = selBlocks()[0];
    if (!b) return toast("Select a transfer function, state-space, PID, gain, integrator or DC motor block first.");
    D.analysis(b.id, b.name, what);
  },
  stepInfo: () => D.stepInfoDialog(),
  exportCsv: async (sink: number | null = null) => { const p = await call<string | null>("export_csv", { sink }); if (p) toast(`Saved ${p}`, true); },
  toPlot: async () => {
    const p = await call<string | null>("export_csv", { sink: null });
    if (p) openDialog(() => D.plotHint(p));
  },
  engine: async (restart = false) => { const v = await call<Record<string, string>>("engine", { restart }); if (v) toast(`Python ${v.python} · numpy ${v.numpy} · SciPy ${v.scipy} · python-control ${v.control}`, true); },
};

/** Live samples from the run thread, and its end. */
export const wireRunEvents = () => {
  listen("sim-live", (l: Live) => {
    if (l.gen !== live.gen) return;
    live.t.push(...l.t);
    l.y.forEach((ys, i) => live.y[i]?.push(...ys));
    setProgress(l.progress);
    setLiveTick(t => t + 1);
  });
  listen("sim-done", (d: Done) => {
    if (d.gen > live.gen) { earlyDone.set(d.gen, d); return; }
    if (d.gen === live.gen) finish(d);
  });
};

/** Ends of runs that arrived before the run's own start call returned. */
const earlyDone = new Map<number, Done>();
const finish = async (d: Done) => {
  batch(() => { setRunning(false); setPaused(false); setProgress(d.ok ? 1 : 0); });
  if (!d.ok) { toast(d.error ?? "The run failed."); setLastStatus("Run failed"); setIssues([...issues(), { id: 0, msg: d.error ?? "The run failed.", warn: false }]); return; }
  const r = await invoke<ResultsInfo | null>("results");
  batch(() => {
    setResults(r); setLiveTick(t => t + 1);
    if (d.issues.length) setIssues([...issues(), ...d.issues]);
    const s = d.stats!;
    setLastStatus(`${s.stopped ? "Stopped" : "Done"} · ${s.steps.toLocaleString()} steps · ${s.events ? `${s.events} events · ` : ""}${s.ms < 1000 ? `${Math.round(s.ms)} ms` : `${(s.ms / 1000).toFixed(1)} s`}${d.truncated ? " · results cut at 2 million points" : ""}`);
  });
  if (d.files.length) toast(`Wrote ${d.files.join(", ")}`, true);
  refreshView();
  // A picture of this run for File › Recent (0.6.7): the first two logged signals.
  const path = out()?.path, ks = r ? r.chans.map((c, i) => [c, i] as const).filter(([c]) => !c.probe).slice(0, 2).map(([, i]) => i) : [];
  if (path && r && ks.length) invoke<{ t: number[]; y: number[][] }>("series", { chans: ks, t0: r.t0, t1: r.t1, buckets: 60 })
    .then(sr => keepRecentThumb(path, { t0: r.t0, t1: r.t1, y: sr.y.map(y => y.map(v => +v.toPrecision(4))) })).catch(() => {});
};

export const ALL_CMDS: [string, () => void, string?][] = [
  ["Run", C.run, "F5"], ["Stop", C.stop], ["Pause / Resume", C.pause], ["Step", C.step], ["Check model", C.check],
  ["Save", () => C.save(), "Ctrl+S"], ["Save As", () => C.save(true)], ["Open", C.open, "Ctrl+O"], ["New model", () => setBackstage("home"), "Ctrl+N"], ["Print / PDF", C.print, "Ctrl+P"],
  ["Undo", C.undo, "Ctrl+Z"], ["Redo", C.redo, "Ctrl+Y"], ["Add block", C.quickAdd, "Double-click"], ["Delete", C.del, "Del"], ["Copy", C.copy, "Ctrl+C"], ["Paste", C.paste, "Ctrl+V"], ["Cut", C.cut, "Ctrl+X"],
  ["Find a block or signal", C.find, "Ctrl+F"], ["Automation: command line and Python", () => D.automation()], ["Mask the subsystem", C.mask], ["Save to My blocks", C.saveMyBlock], ["Name the signal on a wire", C.nameSignal], ["Add a note", C.note], ["Distribute horizontally", () => C.distribute("x")], ["Distribute vertically", () => C.distribute("y")],
  ["Flip block", C.flip, "Ctrl+R"], ["Rename block", C.rename, "F2"], ["Create subsystem", C.group, "Ctrl+G"], ["Ungroup subsystem", () => C.ungroup()],
  ["Model variables", C.vars], ["Parameter sweep", C.sweep], ["Bode plot", () => C.analyze("bode")], ["Step response", () => C.analyze("step")], ["Poles and zeros", () => C.analyze("pz")],
  ["Step-response specifications", C.stepInfo], ["Export results as CSV", () => C.exportCsv()], ["Send results to Datum Plot", C.toPlot],
  ["Diagram", () => setView("model")], ["Scopes", () => setView("scopes")], ["Results table", () => setView("results")], ["Issues", () => setView("issues")],
  ["Zoom in", C.zoomIn], ["Zoom out", C.zoomOut], ["Fit diagram", fit], ["Options", () => setBackstage("options")], ["Check for updates", () => setBackstage("about")],
  ["Keyboard shortcuts", () => D.shortcuts(), "F1"], ["Getting started", () => D.gettingStarted()], ["Python engine version", () => C.engine()],
];
