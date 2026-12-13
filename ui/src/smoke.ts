// The smoke test (0.7.0): started as `datum-sim --smoke report.json`, the window drives the real
// bridge to the engine, the bundled Python and its resources, the way a person would, and hands a
// report to the shell, which writes it and quits (src-tauri/src/smoke.rs). The UI tests mock the
// bridge; this checks the real one in the packaged app.
import { invoke, listen } from "./api";
import type { Done, Out, ResultsInfo, Started, Issue, DView } from "./api";

interface Step { name: string; ok: boolean; ms: number; detail?: string; error?: string }

const must = (c: unknown, what: string) => { if (!c) throw new Error(what); };

/** Wait for the end of run `gen` (the event may come before `run` returns). */
const doneOf = (seen: Map<number, Done>, gen: number, ms = 300000) => new Promise<Done>((res, rej) => {
  const t0 = Date.now();
  const tick = () => { const d = seen.get(gen); if (d) res(d); else if (Date.now() - t0 > ms) rej(new Error(`the run did not finish in ${ms / 1000} s`)); else setTimeout(tick, 100); };
  tick();
});

export const runSmoke = async () => {
  const steps: Step[] = [];
  const step = async (name: string, f: () => Promise<string>) => {
    const t0 = performance.now();
    try { steps.push({ name, ok: true, ms: Math.round(performance.now() - t0), detail: await f() }); }
    catch (e) { steps.push({ name, ok: false, ms: Math.round(performance.now() - t0), error: e instanceof Error ? e.message : JSON.stringify(e) }); }
    steps[steps.length - 1].ms = Math.round(performance.now() - t0);
  };
  const seen = new Map<number, Done>();
  await listen("sim-done", (d: Done) => seen.set(d.gen, d));
  const printed: string[] = [];
  await listen("console-out", (v: { out: string }) => printed.push(v.out));
  let version = "";

  await step("version", async () => { version = await invoke<string>("version"); must(/^\d+\.\d+\.\d+/.test(version), `odd version ${version}`); return version; });
  await step("examples are listed", async () => {
    const l = await invoke<{ id: string }[]>("examples_list");
    must(l.some(e => e.id === "scripting") && l.length > 20, `${l.length} examples`);
    return `${l.length} examples`;
  });
  await step("open the scripting example", async () => {
    const o = await invoke<Out>("new_model", { example: "scripting" });
    must(o.vars.some(v => v.name === "zeta") && (o.scripts ?? []).some(s => s.setup), "no setup script");
    return o.name;
  });
  await step("check", async () => {
    const issues = await invoke<Issue[]>("check");
    const errs = issues.filter(i => !i.warn);
    must(errs.length === 0, errs.map(i => i.msg).join("; "));
    return `${issues.length} warnings`;
  });
  await step("run with the setup script (bundled Python)", async () => {
    const s = await invoke<Started>("run", {});
    must(s.setup?.name, "the setup script did not run");
    const d = await doneOf(seen, s.gen);
    must(d.ok, d.error ?? "the run failed");
    const r = await invoke<ResultsInfo>("results");
    const z = r.inputs?.vars.find(v => v.name === "zeta");
    must(z?.from === "setup", `zeta came from ${z?.from}`);
    must(r.n > 100 && r.last.every(Number.isFinite), "no results");
    return `${r.n} points, zeta = ${z!.value} from the setup script`;
  });
  await step("sweep", async () => {
    // Values as the sweep dialog suggests them (a plain list; 0.7.0 bug).
    const n = await invoke<number>("run_sweep", { var: "m", values: "1 2" });
    must(n === 2, `${n} runs`);
    const r = await invoke<ResultsInfo>("results");
    const m = r.inputs?.vars.find(v => v.name === "m");
    must(m?.from === "run" && m.value === "1", `m = ${m?.value} from ${m?.from}`);
    return "2 runs; the swept value wins";
  });
  await step("Python console", async () => {
    const r = await invoke<{ error: string | null }>("console_run", { code: "import numpy as np\nprint(np.sqrt(16.0), len(model.vars))" });
    must(!r.error, r.error ?? "");
    const text = printed.join("");
    must(text.includes("4.0 4"), `printed ${JSON.stringify(text)}`);
    return text.trim();
  });
  // The flight milestone (0.8.0): the showcase flies on the installed app, with its route from
  // the setup script (bundled Python) and its 3D view.
  await step("fly the Mission example", async () => {
    const o = await invoke<Out>("new_model", { example: "mission" });
    must((o.scripts ?? []).some(s => s.setup), "the Mission has no setup script");
    const s = await invoke<Started>("run", {});
    must(s.setup?.name, "the setup script did not run");
    const d = await doneOf(seen, s.gen);
    must(d.ok, d.error ?? "the run failed");
    const r = await invoke<ResultsInfo>("results");
    must(r.n > 100 && r.last.every(Number.isFinite) && Math.abs(r.t1 - o.sim.stop) < 1e-6, `${r.n} points to ${r.t1} s`);
    const v = await invoke<DView>("diagram", { parent: 0 });
    const view = v.blocks.find(b => b.kind === "AircraftView");
    must(view, "no Aircraft 3D view in the Mission");
    const f = await invoke<{ t: number[]; pos: number[][]; rot: number[][] }>("aircraft_frames", { id: view!.id });
    must(f.t.length > 100 && f.pos.every(p => p.every(Number.isFinite)), `${f.t.length} frames`);
    const h = -f.pos[f.pos.length - 1][2];
    must(h > 100, `ends at ${h} m`);
    return `${r.n} points, ${f.t.length} frames, ends at ${Math.round(h)} m`;
  });
  // Studies (0.8.7): an example study runs, is bundled, and the bundle reruns to the same verdict,
  // with its report.
  await step("an example study, bundled and rerun", async () => {
    type Sum = { pass: boolean; verdict: { passed: number; failed: number; errors: number }; then?: { bundle?: { path: string; files: number }; rerun?: { same: boolean; words: string } } };
    const ex = await invoke<{ text: string }>("study_open", { path: "example:pmsm-shaft" });
    const rep = await invoke<string | null>("smoke_target");
    must(rep, "no report path");
    const out = rep!.replace(/[^\\/]+$/, "smoke-study.dbundle");
    const a = await invoke<Sum>("study_run", { text: ex.text, path: null, then: "bundle", out });
    must(a.pass && a.verdict.failed === 0 && a.verdict.passed >= 14, JSON.stringify(a.verdict));
    must(a.then?.bundle?.path, "no bundle written");
    const b = await invoke<{ text: string; path: string; bundle: unknown }>("study_open", { path: a.then!.bundle!.path });
    must(b.bundle, "the bundle did not open as a bundle");
    const r = await invoke<Sum>("study_run", { text: b.text, path: b.path });
    must(r.pass && r.then?.rerun?.same, r.then?.rerun?.words ?? JSON.stringify(r.verdict));
    const html = await invoke<string>("study_report", {});
    must(html.includes(">PASS</span>") && html.includes("<svg class=\"plot\""), "the report has no verdict or plots");
    return `${a.verdict.passed} checks pass; bundle of ${a.then!.bundle!.files} files reruns: ${r.then!.rerun!.words}`;
  });
  await step("Python engine (analysis)", async () => {
    const r = await invoke<Record<string, string>>("engine", { restart: false });
    must(r.numpy && r.control && r.scipy, JSON.stringify(r));
    return `Python ${r.python}, numpy ${r.numpy}, scipy ${r.scipy}, control ${r.control}`;
  });

  const ok = steps.every(s => s.ok);
  await invoke("smoke_done", { report: { ok, version, steps, agent: navigator.userAgent } });
};
