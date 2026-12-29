// UI tests: the built window (ui/dist) in Chromium with the engine's real output for the DC motor
// example (cargo run -p datum-core --example dump > tests_ui/fixture.json) behind a mocked Tauri
// bridge. Run: npm run test:ui (or npm run build:ui && node tests_ui/run.cjs).
const { chromium } = require("playwright");
const fs = require("fs"), http = require("http"), path = require("path");
const root = path.join(__dirname, "../ui/dist"), fix = JSON.parse(fs.readFileSync(path.join(__dirname, "fixture.json")));
const types = { ".js": "text/javascript", ".css": "text/css", ".svg": "image/svg+xml", ".woff2": "font/woff2", ".woff": "font/woff", ".html": "text/html" };
const srv = http.createServer((q, r) => {
  const f = path.join(root, q.url === "/" ? "index.html" : decodeURIComponent(q.url.split("?")[0]));
  fs.readFile(f, (e, b) => { if (e) { r.writeHead(404); return r.end(); } r.writeHead(200, { "content-type": types[path.extname(f)] ?? "application/octet-stream" }); r.end(b); });
});
let failed = 0;
const check = (name, ok, info = "") => { console.log(`${ok ? "ok  " : "FAIL"} ${name}${ok ? "" : "  " + info}`); if (!ok) failed++; };

(async () => {
  await new Promise(ok => srv.listen(0, ok));
  const url = `http://localhost:${srv.address().port}/`;
  const b = await chromium.launch(process.env.CHROMIUM ? { executablePath: process.env.CHROMIUM } : {});
  const p = await b.newPage({ viewport: { width: 1440, height: 900 } });
  const errors = [];
  p.on("pageerror", e => { errors.push(e.message); if (process.env.DEBUG) console.log(e.stack); });
  await p.addInitScript(f => {
    const opts = { autosave: 0, beta: false, theme: "light", openLast: false, solver: "rk45", stop: 10, snap: true, grid: true, paper: "A4", landscape: true, company: "" };
    const handlers = {};
    const m = { state: f.state, library: f.library, examples_list: f.examples_list, options: opts, startup_file: null, recovery: null, check_update: null, recent: [], version: "test", check: [], results: f.results, series: f.series, sweep_series: [], rates: f.rates };
    window.__calls = [];
    window.__emit = (e, x) => (handlers[e] ?? []).forEach(h => h({ payload: x }));
    window.__TAURI__ = {
      core: {
        invoke: async (c, a) => {
          window.__calls.push([c, a]);
          if (c === "check_update" && window.__upd) return window.__upd;
          if (c === "results" && window.__inSetup) return { ...f.results, inputs: { ...f.results.inputs, setup: { name: "Setup", set: { L: 0.25 }, output: "" }, vars: f.results.inputs.vars.map(v => v.name === "L" ? { ...v, value: "0.25", from: "setup" } : v) } };
          if (c === "diagram") {
            if (window.__motor) return f.motor;
            if (window.__physv2) return window.__physv2;
            if (window.__physv) return f.physview;
            if (window.__xy) return { ...f.diagram, blocks: f.diagram.blocks.map(b => b.kind === "Scope" ? { ...b, kind: window.__xy } : b) };
            if (window.__dcblock) return { ...f.diagram, blocks: f.diagram.blocks.map(b => b.id === f.sub ? { ...b, kind: "DCMotor", sub: false } : b) };
            if (window.__pyb) return { ...f.diagram, blocks: f.diagram.blocks.map(b => b.id === f.sub ? { ...b, kind: "PyBlock", sub: false, label: "f(t, u)", params: { code: "def f(t, u):\n    return 2 * u[0]\n", width: "1", ts: "0" } } : b) };
            if (a.parent === f.sub) return f.subdiagram;
            // A masked DC motor subsystem (0.2.0 checks).
            if (window.__masked) return { ...f.diagram, blocks: f.diagram.blocks.map(b => b.id === f.sub ? { ...b, label: "DC motor", params: { R: "1", L: "0.5" }, mask: { params: [{ key: "R", label: "Resistance R", def: "1", unit: "Ω", hint: "", choices: [] }, { key: "L", label: "Inductance L", def: "0.5", unit: "H", hint: "", choices: [] }], icon: "DC motor", help: "A DC motor.", presets: [{ name: "Small", values: [["R", "2"], ["L", "0.1"]] }] } } : b) };
            return f.diagram;
          }
          // Studies (0.8.5): the engine's own summary of a study on this model (dump.rs).
          if (c === "study_new") return { text: JSON.stringify({ study: "DC motor", model: "motor.dsim", inputs: {}, signals: [], baseline: "baseline", cases: [{ name: "base", stop: 5, checks: [] }] }), path: null };
          // Trust (0.8.9): an opened model with Python, a study whose model is not trusted.
          if (c === "open" && window.__repaired) return { ...f.state, repaired: ["the run times (5 to 1 s) were not valid and are now 0 to 10 s"] };
          if (c === "open" && window.__untrusted) return { ...f.state, code: ["setup script 'Setup'", "Python block 'P'"], trusted: false };
          if (c === "trust_model") return { ...f.state, code: ["setup script 'Setup'", "Python block 'P'"], trusted: true };
          if (c === "trust_code") return [{ what: "setup script 'Setup'", code: "import os\nL = 0.25" }, { what: "Python block 'P'", code: "def f(t, u):\n    return u[0]" }];
          if (c === "trust_hash") { window.__studyTrust = false; return null; }
          if (c === "study_run" && window.__studyTrust) throw "This study's model ('motor.dsim') has Python code that has not run: setup script 'Setup'. [trust:" + "ab".repeat(32) + "]";
          if (c === "study_run") { window.__studyText = a.text; return { ...f.study, model_open: true, then: {} }; }
          if (c === "study_show") return null;
          if (c === "study_envelope") return f.envelope;
          if (c === "study_check") return null;
          if (c === "study_examples") return [{ id: "pmsm-shaft", name: "PMSM drive: start, load step and stop", notes: "A 15 kW drive…" }, { id: "induction-start", name: "Induction motor: direct-on-line start", notes: "An 11 kW motor…" }];
          if (c === "study_open" && a.path === "example:induction-start") return { text: JSON.stringify({ study: "Induction motor: direct-on-line start", model: "example:imdol", inputs: {}, signals: [], cases: [{ name: "rated fan", stop: 0.6, checks: [] }, { name: "heavier fan", stop: 0.6, set: { Tn: 90 }, checks: [] }] }), path: null, bundle: null };
          if (c === "study_report") return a.save ? "C:/x/DC motor speed report.html" : f.report;
          if (c === "run_report") return f.runreport;
          // Model Check (0.9.2): block 1 runs every 1 ms with three outputs' worth on its wire; block 2 is fed by several rates.
          if (c === "rates" && window.__rates92) return f.rates.map(r => r.id === 1 ? { ...r, rate: "discrete", ts: 0.001, words: "1 ms", outs: [3] } : r.id === 2 ? { ...r, rate: "mixed", words: "mixed" } : r);
          if (c === "study_signals") return ["DC motor/ω", "DC motor/i"];
          if (c === "automation") return { cli: "C:\\Users\\me\\AppData\\Local\\Datum Sim\\datum-sim-cli.exe", py: null, model: "C:\\models\\motor.dsim" };
          if (c === "myblocks") return [{ file: "/blocks/Motor.dsimblock", name: "Motor (saved)", what: "A saved motor." }];
          if (c === "save_myblock" || c === "add_myblock") return c === "save_myblock" ? "/blocks/x.dsimblock" : { ...f.state, created: [998] };
          if (c === "new_model") return f.state;
          if (c === "plant_open" && window.__plantBad) throw "The snapshot's hash does not match its contents (written a, contents give b): it was changed after it was written, or cut short.\nLoop FIC-101: the id of FV-101 is empty or used twice.";
          if (c === "plant_open" && window.__plantDiff && !a.key && !a.update) return { path: "C:\\plant\\area730-r4.dplant", file: "area730-r4.dplant", source: { app: "Datum Schema", app_version: "0.12.4", project_uid: "prj-7c1e2a90", project_name: "Test plant", revision: 4 },
            loops: [{ key: "730-L-0101", measured: "level", tags: ["730-LT-0101", "730-LIC-0101A"], action: "reverse", unknown: [] }], draft: "730-L-0101",
            diff: { from: 3, to: 4, same: false, older: false, gone: false, changes: ["The controller's action is now reverse (was direct).", "730-LIC-0101 is now tagged 730-LIC-0101A."] } };
          if (c === "plant_propose") return { path: "C:\\plant\\LIC-201.dproposal", proposal: { items: [{ tag: "LIC-201", kind: "tuning", values: [{ name: "Kp", value: 3 }, { name: "Ti", value: 300 }] }, { tag: "LIC-201", kind: "action", values: [{ name: "Act", value: 1 }] }] } };
          if (c === "plant_open" && a.update) return { out: f.state, notes: ["Act = 1 (the controller's action from the P&ID)."] };
          if (c === "plant_open" && !a.key) return { path: "C:\\plant\\area730.dplant", file: "area730.dplant", source: { app: "Datum Schema", app_version: "0.12.4", project_uid: "prj-7c1e2a90", project_name: "Test plant", revision: 3 },
            loops: [{ key: "730-L-0101", measured: "level", tags: ["730-LT-0101", "730-LIC-0101", "730-LV-0101"], action: "direct", unknown: [] },
                    { key: "LIC-201", measured: "level", tags: ["LT-201", "LIC-201"], action: null, unknown: ["the final element (valve) is not on the drawing", "the controller's action (direct or reverse)"] }] };
          if (c === "plant_open") return { out: f.state, notes: ["A draft of loop " + a.key] };
          if (c === "import_params") return a.preview
            ? { path: "C:\\models\\motor_params.m", file: "motor_params.m", added: 1, changed: 1, read: ["Kp", "wn", "J"],
                vars: [{ line: 3, name: "Kp", value: "4", formula: "4", unit: "", note: "", old: { value: "2", unit: "", note: "" }, change: "changed" },
                       { line: 4, name: "wn", value: "314.1592653589793", formula: "2*pi*50", unit: "rad/s", note: "", old: null, change: "added" },
                       { line: 5, name: "J", value: "0.01", formula: "0.01", unit: "kg*m^2", note: "", old: { value: "0.01", unit: "kg*m^2", note: "" }, change: "same" }],
                skipped: [{ line: 7, text: "if x > 1", why: "a if block is not read" }, { line: 9, text: "load('data.mat')", why: "text or a transpose, not a number" }] }
            : { out: f.state, added: 1, changed: 1 };
          if (c === "lin_analysis") return window.__noDisc && !a.ts ? { ...f.lin, discrete: undefined } : f.lin;
          if (c === "trim_info") return [["Level"], 4];
          if (c === "flight_trim") { window.__ftspec = a.spec; return f.flighttrim; }
          if (c === "robot_frames") return f.frames6;
          if (c === "aircraft_frames") { window.__afid = a.id; return f.aircraftframes; }
          if (c === "nameplate") return { rs: 0.35, rr: 0.3, lls: 0.004, llr: 0.004, lm: 0.12843, pp: 2, i: 20.7, slip: 0.0267 };
          if (c === "spectrum") return { f0: 50, cycles: 4, t0: 0.12, t1: 0.2, dc: 0.3, harmonics: [2, 0, 0, 0, 0.2, 0, 0.1, 0, 0, 0], thd: 0.1118, f: [0, 12.5], mag: [0.3, 0] };
          if (c === "drive_tune") return { name: "Motor", data: { r: 1, ld: 0.5, lq: 0.5, kt: 0.01, j: 0.01, b: 0.1 }, tune: { iq: { p: a.wcI * 0.5, i: a.wcI, d: 0, n: 100 }, id: { p: a.wcI * 0.5, i: a.wcI, d: 0, n: 100 }, speed: { p: 200, i: 10000, d: 0, n: 100 }, current_margins: { wgc: a.wcI, pm: 90 }, speed_margins: { wgc: a.wcS, pm: 72 } } };
          if (c === "pid_plant") return { plant: { a: [[-2]], b: [[1]], c: [[2]], d: [[0]] }, cur: { p: 100, i: 200, d: 10, n: 100 }, name: "PID", wgc: 5 };
          if (c === "pid_design") return { pid: { p: 2 + a.pm / 100, i: 4, d: 0, n: 100 }, rule: "PI by loop shaping", note: "", report: { w: [1, 10], mag0: [0, -20], mag1: [3, -17], ph0: [-90, -120], ph1: [-80, -110], before: { pm: 40, gm_db: null, wgc: 5 }, after: { pm: a.pm, gm_db: null, wgc: a.wc }, step0: { t: [0, 1], y: [0, 1], unstable: false }, step1: { t: [0, 1], y: [0, 1], unstable: false } } };
          if (c === "trim") return { op: { name: "", t: 0, x: [3.53, 0, 1.41, 2], vars: [["H", 2]], note: "Level = 2" }, met: true, dmax: 1e-14, ymax: 1e-14, iters: 5, unmet: [], outputs: [["Level", 2]] };
          // The run ends before its start call returns (a model with no states takes 0.1 ms).
          if (c === "run") {
            const gen = window.__gen = (window.__gen ?? 0) + 1;
            // A run that goes on until the test ends it (0.9.11: live tuning while running).
            if (window.__longRun) return { ...f.started, gen };
            window.__emit("sim-done", { gen, ok: true, error: null, issues: [], stats: f.results.stats, truncated: false, files: [] });
            // With Log all signals the run also logs block outputs for the probe.
            if (window.__probeRun) { const pid = f.diagram.blocks.find(b => b.kind === "PID").id; return { ...f.started, gen, chans: [...f.started.chans, { sink: pid, port: 0, elem: 0, name: "PID", probe: true }] }; }
            // A setup script (0.6.11) runs inside the engine: its outcome comes with the start, its error instead of it.
            if (window.__scr?.some(s => s.setup)) {
              if (window.__setupFail) throw [{ id: 0, msg: "The setup script 'Setup' stopped the run:\nValueError: bad gain", warn: false }];
              return { ...f.started, gen, setup: { name: "Setup", set: { Kp: 2 }, output: "gains chosen\n" } };
            }
            return { ...f.started, gen };
          }
          // Scripts (0.6.3): the model's scripts live in the mock's state.
          if (c === "apply" && a.op?.SetScripts) { window.__scr = a.op.SetScripts.scripts; return { ...f.state, scripts: window.__scr, created: [] }; }
          if (c === "state" && window.__scr) return { ...f.state, scripts: window.__scr };
          if (c === "apply" && window.__tuneKp) return { ...f.state, vars: f.state.vars.map(v => v.name === "Kp" ? { ...v, tune: true, lo: 0, hi: 200 } : v), created: [] };
          if (c === "apply") return { ...f.state, created: [999] };
          if (c === "value_at") return a.chans.map((_, k) => 0.5 + k);
          if (c === "step_marks") return { y0: 0, yf: 1, t10: 0.2, t90: 0.8, rise: 0.6, peak: 1.1, tpeak: 1.2, overshoot: 10, settle: 2.5 };
          if (c === "runs") return [{ id: 1, label: "Run 1 · 10:00:00" }, { id: 2, label: "Run 2 · 10:01:00" }];
          if (c === "run_series") return { t: f.series.t, y: a.names.map((_, k) => f.series.y[k] ?? f.series.y[0]) };
          if (c === "save_file") { window.__saved = a; return "/tmp/x"; }
          // The Python console (0.6.2): output streams as events; the answer comes at the end.
          if (c === "console_run") {
            if (a.code === "slow") await new Promise(r => setTimeout(r, 800));
            if (a.code.includes("print")) window.__emit("console-out", { out: "hello\n" });
            if (a.code === "1/0") return { result: null, error: "ZeroDivisionError: division by zero", plots: [], changed: false };
            if (a.code.startsWith("plot")) return { result: null, error: null, plots: [{ title: "T", xlabel: "x", ylabel: "", logx: false, x: [0, 1, 2], series: [{ name: "y1", y: [1, 4, 9] }] }], changed: false };
            if (a.code.includes("model.vars")) return { result: null, error: null, plots: [], changed: true };
            if (a.code === "slow") return { result: null, error: null, plots: [], changed: false };
            return { result: a.code.includes("print") ? null : "2", error: null, plots: [], changed: false };
          }
          if (c === "find") { const s = (a.q || "").toLowerCase(); return f.diagram.blocks.filter(b => s && (b.name.toLowerCase().includes(s) || b.kind.toLowerCase().includes(s))).map(b => ({ id: b.id, name: b.name, kind: b.kind, parent: 0, path: "" })); }
          if (c in m) return m[c];
          return null;
        },
      },
      event: { listen: async (e, h) => { (handlers[e] ??= []).push(h); return () => { handlers[e] = handlers[e].filter(x => x !== h); }; } },
    };
  }, fix);
  await p.goto(url);
  await p.waitForTimeout(800);

  // 1. File page: example tiles, orange sidebar.
  const tiles = await p.$$eval(".home .tile b", els => els.map(e => e.textContent));
  check("File page shows every worked example", fix.examples_list.every(e => tiles.includes(e.name)), JSON.stringify(tiles));
  // 0.6.8 bug (the user): the sidebar's icons were the coloured set forced to white, so filled
  // shapes became blobs. They are the family's line icons, in the sidebar's text colour.
  check("File sidebar uses the family's line icons", await p.$$eval(".bs aside button svg use", us => us.length >= 10 && us.every(u => {
    const id = u.getAttribute("href").slice(1), sym = document.getElementById(id);
    return id.startsWith("i-bs-") && sym && !/#[0-9A-F]{6}/i.test(sym.innerHTML);
  })) && (await p.$eval(".bs aside button svg", s => getComputedStyle(s).filter)) === "none");
  check("File sidebar is the orange accent", (await p.$eval(".bs aside", el => getComputedStyle(el).backgroundColor)) === "rgb(194, 65, 12)");
  await p.click(".tile");
  await p.waitForTimeout(600);

  // 2. The diagram draws the engine's blocks, ports and routed wires.
  check("diagram draws every block", (await p.$$(".blk")).length === fix.diagram.blocks.length);
  check("diagram draws every wire", (await p.$$(".wire")).length === fix.diagram.wires.length);
  const nports = fix.diagram.blocks.reduce((a, b) => a + b.ins.length + b.outs.length, 0);
  check("every port is drawn", (await p.$$(".port")).length === nports);
  check("ribbon tabs", JSON.stringify(await p.$$eval(".tabs > button:not(.file)", els => els.map(e => e.textContent))) === JSON.stringify(["Model", "Simulate", "Analyze", "Results", "Modules", "View", "Help"]));
  // 0.6.6: the frame — coloured icons, a plain rail, the browser on the Model tab, the bar above the
  // diagram with the model's state, one panel under it, and the Inspector only on selection.
  check("icons are coloured (the sprite uses the family palette)", await p.$$eval("svg symbol", ss => ss.length >= 90 && ss.filter(s => /#[0-9A-F]{6}/i.test(s.innerHTML)).length >= 80));
  check("the rail lists the pages and Options", JSON.stringify(await p.$$eval(".side button", bs => bs.map(b => b.title))) === JSON.stringify(["Diagram", "Library", "Variables", "Scripts", "Scopes", "Results", "Issues", "Python", "Options"]));
  check("the browser opens on the Model tab with the model's blocks", (await p.$eval(".btabs button.on", b => b.dataset.tab)) === "model" && (await p.$$(".tree .tr")).length >= fix.diagram.blocks.length && (await p.textContent(".tree .tr.b")).includes(fix.state.name));
  check("the Inspector is hidden until something is selected", !(await p.$(".insp")));
  check("the bar above the diagram shows the model, run and solver", JSON.stringify(await p.$$eval(".ctx .chip b", bs => bs.map(b => b.textContent))) === JSON.stringify(["MODEL", "RUN", "SOLVER"]) && (await p.textContent(".ctx .crumbs")).includes("Top level"));
  check("the panel under the diagram has five tabs and starts shut", JSON.stringify(await p.$$eval(".bpanel .ctab", bs => bs.map(b => b.dataset.tab))) === JSON.stringify(["scopes", "console", "scripts", "messages", "results"]) && !!(await p.$(".bpanel.shut")));
  await p.click('.tree .tr:has-text("PID")');
  await p.waitForTimeout(150);
  check("clicking a block in the browser selects it and opens the Inspector", (await p.textContent(".insp header")).includes("PID controller") && !!(await p.$('.tree .tr.on:has-text("PID")')));
  await p.click(".insp header .ix");
  await p.waitForTimeout(100);
  check("× closes the Inspector", !(await p.$(".insp")));
  await p.click(".tree .tr.b");
  await p.waitForTimeout(100);
  check("the model's name shows its run settings in the Inspector", (await p.textContent(".insp")).includes("Stop time"));
  await p.click(".insp header .ix");
  await p.click('.btabs button[data-tab="library"]');
  await p.waitForTimeout(100);
  check("library lists categories with planned blocks dimmed", (await p.$$(".libc")).length >= 8 && (await p.$$(".libi.off")).length >= 1);
  // The library's parts, found by the search box (it searches folded groups too).
  const libHas = async (...names) => {
    let ok = true;
    for (const n of names) { await p.fill(".libq", n); await p.waitForTimeout(40); if (!(await p.$(`.libi:has-text("${n}")`))) ok = false; }
    await p.fill(".libq", ""); await p.waitForTimeout(40);
    return ok;
  };
  const libCat = async c => !!(await p.$(`.libc[data-cat="${c}"]`));
  // 0.5.2: the translational parts are in the library, ready to use (not dimmed).
  check("the library has the translational parts", await libCat("Translational") && await libHas("Rack and pinion", "Hard stop") && fix.library.blocks.filter(b => b.cat === "Translational" && !b.planned).length === 12);
  // 0.5.3: the electrical parts.
  check("the library has the electrical parts", await libCat("Electrical") && await libHas("Diode", "Op-amp", "Ideal transformer") && fix.library.blocks.filter(b => b.cat === "Electrical" && !b.planned).length === 14);
  // 0.5.4: the thermal parts.
  check("the library has the thermal parts", await libCat("Thermal") && await libHas("Heat capacity", "Radiation") && fix.library.blocks.filter(b => b.cat === "Thermal" && !b.planned).length === 9);
  // 0.5.6: the hydraulic parts; no "coming" group is left.
  check("the library has the hydraulic parts", await libCat("Hydraulic") && await libHas("Cylinder", "Relief valve") && !(await libCat("Physical (coming)")) && fix.library.blocks.filter(b => b.cat === "Hydraulic" && !b.planned).length === 11);
  // 0.7.1: vector maths and band-limited noise (for the flight module), and both backlash blocks (0.6.12).
  check("the library has the cross and matrix products, band-limited noise and both backlash blocks", await libHas("Cross product", "Matrix product", "Band-limited white noise", "Rotational backlash") && fix.library.blocks.filter(b => b.kind === "Backlash" || b.kind === "RotBacklash").length === 2);
  // 0.5.5: motors with physical ports, and the robot joint flange.
  check("the library has the motors on ports", await libHas("DC motor (physical)", "PMSM d–q (physical)", "Joint flange"));
  // 0.7.2: the flight blocks, in their own family, with a Flight group on the Modules tab.
  check("the library has the flight blocks", await libHas("Rigid body, six degrees of freedom", "Standard atmosphere", "Aerodynamics", "Propeller and engine", "Air data", "Actuator") && fix.library.blocks.filter(b => b.cat === "Flight" && !b.planned).length === 13 && !fix.library.blocks.some(b => b.kind === "Gravity" && b.cat !== "Flight"));
  // 0.6.1: the library in families (four, flight the fifth in 0.7.2); at first the signal blocks are open and the other
  // families list their groups only; a family folds and stays folded.
  const fams = await p.$$eval(".libf", bs => bs.map(b => b.dataset.fam));
  check("the library is grouped in five families", JSON.stringify(fams) === JSON.stringify(["Signal blocks", "Motors and drives", "Robotics", "Flight", "Physical parts"]), JSON.stringify(fams));
  check("at first only the signal blocks are open", !!(await p.$('.libi:has-text("Gain")')) && !(await p.$('.libi:has-text("Rack and pinion")')) && await libCat("Hydraulic"));
  await p.click('.libf[data-fam="Signal blocks"]');
  const folded = !(await p.$('.libc[data-cat="Math"]'));
  const stored = await p.evaluate(() => localStorage.getItem("datumsim.lib.shut.v1") || "");
  await p.click('.libf[data-fam="Signal blocks"]');
  check("a library family folds, and the fold is remembered", folded && stored.includes("fam:Signal blocks") && !!(await p.$('.libc[data-cat="Math"]')), stored);

  // 2b. Dragging a block from the library onto the diagram adds it there (0.1.0 bug on Windows: HTML drag and drop never reached the diagram).
  const libItem = await p.$('.libi:has-text("Gain")');
  const lb = await libItem.boundingBox();
  await p.mouse.move(lb.x + 30, lb.y + lb.height / 2); await p.mouse.down();
  await p.mouse.move(lb.x + 120, lb.y + 40, { steps: 4 });
  check("a ghost follows the pointer while dragging from the library", (await p.$$(".libghost")).length === 1);
  await p.mouse.move(800, 300, { steps: 8 }); await p.mouse.up();
  await p.waitForTimeout(200);
  const dropped = (await p.evaluate(() => window.__calls.filter(c => c[0] === "apply").map(c => c[1].op))).find(o => o.Add && o.Add.kind === "Gain");
  check("dragging from the library onto the diagram adds the block", !!dropped && dropped.Add.x % 10 === 0 && dropped.Add.y % 10 === 0, JSON.stringify(dropped));
  check("the ghost goes away after the drop", (await p.$$(".libghost")).length === 0);
  check("wires that split show a branch dot", (await p.$$(".wdot")).length >= 1);

  // 3. Selecting a block shows its parameters; the contextual tab appears without moving the ribbon (0.1 bug).
  const ribbonTop = await p.$eval(".ribbon", el => el.getBoundingClientRect().top);
  const pid = fix.diagram.blocks.find(b => b.kind === "PID");
  const box = async id => p.evaluate(i => { const g = [...document.querySelectorAll(".blk")].find(x => x.querySelector("title")?.textContent.startsWith(i)); const r = g.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; }, id);
  const pc = await box(pid.name + " (");
  await p.mouse.click(pc.x, pc.y);
  await p.waitForTimeout(200);
  check("inspector shows the block's parameters", (await p.textContent(".insp header")).includes("PID controller") && (await p.$$(".insp .iprow")).length >= 7);
  check("Block Tools tab shows for a selection", await p.$eval(".ctxgrp", el => getComputedStyle(el).visibility === "visible"));
  check("the ribbon does not move when the contextual tab appears", Math.abs((await p.$eval(".ribbon", el => el.getBoundingClientRect().top)) - ribbonTop) < 0.5);

  // 3b. Changing a parameter checks the model at once (errors show before Run).
  const nChecks = await p.evaluate(() => window.__calls.filter(c => c[0] === "check").length);
  await p.fill(".insp .iprow:nth-of-type(3) input", "Kp*2");
  await p.keyboard.press("Enter");
  await p.waitForTimeout(250);
  check("a parameter change runs a quiet check", (await p.evaluate(() => window.__calls.filter(c => c[0] === "check").length)) > nChecks);

  // 4. Dragging a block sends one Move with grid-snapped offsets.
  await p.mouse.move(pc.x, pc.y); await p.mouse.down(); await p.mouse.move(pc.x + 37, pc.y + 23, { steps: 5 }); await p.mouse.up();
  await p.waitForTimeout(200);
  const mv = (await p.evaluate(() => window.__calls.filter(c => c[0] === "apply").map(c => c[1].op))).find(o => o.Move);
  check("dragging a block lands it on the grid", mv && mv.Move.ids[0] === pid.id && (pid.x + mv.Move.dx) % 10 === 0 && (pid.y + mv.Move.dy) % 10 === 0 && mv.Move.dx > 0, JSON.stringify(mv));

  // 5. Dragging from an output port to an input port connects them.
  const ports = await p.evaluate(() => ({ outs: [...document.querySelectorAll(".port.out")].map(e => { const r = e.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; }), ins: [...document.querySelectorAll(".port.in")].map(e => { const r = e.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; }) }));
  const [ox, oy] = ports.outs[0], [ix, iy] = ports.ins[ports.ins.length - 1];
  await p.mouse.move(ox, oy); await p.mouse.down(); await p.mouse.move((ox + ix) / 2, (oy + iy) / 2, { steps: 4 }); await p.mouse.move(ix, iy, { steps: 4 }); await p.mouse.up();
  await p.waitForTimeout(200);
  check("dragging from an output to an input sends Connect", (await p.evaluate(() => window.__calls.filter(c => c[0] === "apply").some(c => c[1].op.Connect))));

  // 6. Double-click on empty space: quick insert adds the block typed.
  await p.mouse.dblclick(330, 760);
  await p.waitForTimeout(200);
  await p.keyboard.type("integr"); await p.keyboard.press("Enter");
  await p.waitForTimeout(200);
  const add = (await p.evaluate(() => window.__calls.filter(c => c[0] === "apply").map(c => c[1].op))).find(o => o.Add && o.Add.kind !== "Gain");
  check("quick insert adds the block typed", add && add.Add.kind === "Integrator", JSON.stringify(add));

  // 7. Delete removes the selection.
  await p.mouse.click(pc.x + 37, pc.y + 23);
  await p.keyboard.press("Delete");
  await p.waitForTimeout(150);
  check("Delete sends the selection", (await p.evaluate(() => window.__calls.filter(c => c[0] === "apply").some(c => c[1].op.Delete))));

  // 8. A run that finishes before its start call returns still ends (0.1 bug: it stayed "Running").
  await p.keyboard.press("F5");
  await p.waitForTimeout(700);
  check("a very short run ends with Done", (await p.textContent(".status")).includes("Done"), await p.textContent(".status"));
  check("the scopes open with plots after a run", (await p.$$(".dock .scope")).length >= 1 && (await p.$$(".dock .scope canvas")).length >= 1);

  // 8b. Scope tools (0.1.5): cursors, marks, compare, axes, pictures; the probe hint on a wire.
  const sc0 = ".dock .scope";
  const calls = async c => p.evaluate(n => window.__calls.filter(x => x[0] === n), c);
  await p.click(`${sc0} .cursbtn`);
  await p.waitForTimeout(300);
  check("cursors show a readout with A, B and B − A", (await p.$$(`${sc0} .cursread tr`)).length >= 3 && (await p.textContent(`${sc0} .cursread`)).includes("B − A"));
  check("cursor values come from the engine", (await calls("value_at")).length >= 2);
  await p.click(`${sc0} .marksbtn`);
  await p.waitForTimeout(200);
  check("step marks are asked of the engine", (await calls("step_marks")).length === 1 && await p.$eval(`${sc0} .marksbtn`, e => e.classList.contains("on")));
  await p.click(`${sc0} .cmpbtn`);
  await p.waitForTimeout(200);
  check("compare lists the earlier runs", (await p.textContent(".menu")).includes("Run 1"));
  await p.click('.menu button:has-text("Run 1")');
  await p.waitForTimeout(300);
  check("an earlier run is overlaid", (await calls("run_series")).some(c => c[1].run === 1) && await p.$eval(`${sc0} .cmpbtn`, e => e.classList.contains("on")));
  await p.click(`${sc0} .morebtn`);
  await p.waitForTimeout(150);
  await p.click('.menu button:has-text("stacked")');
  await p.waitForTimeout(150);
  const lay = (await p.evaluate(() => window.__calls.filter(c => c[0] === "apply").map(c => c[1].op))).reverse().find(o => o.SetParam && o.SetParam.key === "layout");
  check("the scope header fits on one line", await p.$eval(`${sc0} header`, e => e.scrollWidth <= e.clientWidth + 1 && e.clientHeight < 40));
  check("the stacked layout is saved in the Scope block", !!lay && lay.SetParam.value === "stacked", JSON.stringify(lay));
  await p.click(`${sc0} .morebtn`);
  await p.waitForTimeout(150);
  await p.click('.menu button:has-text("SVG")');
  await p.waitForTimeout(300);
  const svgOk = await p.evaluate(() => !!window.__saved && window.__saved.name.endsWith(".svg") && window.__saved.data.startsWith("<svg"));
  await p.click(`${sc0} .morebtn`);
  await p.waitForTimeout(150);
  await p.click('.menu button:has-text("high resolution")');
  await p.waitForTimeout(600);
  check("a high-resolution PNG is three times the size and not blank", await p.evaluate(async () => {
    const d = window.__saved; if (!d || !d.name.endsWith("3x.png")) return false;
    const img = new Image(); img.src = d.data; await img.decode();
    const c = document.createElement("canvas"); c.width = img.width; c.height = img.height; const g = c.getContext("2d"); g.drawImage(img, 0, 0);
    const px = g.getImageData(0, 0, c.width, c.height).data; let ink = 0; for (let i = 0; i < px.length; i += 4) if (px[i] < 200 || px[i + 1] < 200 || px[i + 2] < 200) ink++;
    const host = document.querySelector(".dock .scope .plot");
    return img.width >= 2.5 * host.clientWidth && ink > 1000;
  }));
  check("a scope saves as SVG", svgOk);
  await p.click(`${sc0} .cursbtn`);
  const wbox = await p.evaluate(() => { const g = document.querySelector(".wire .whit"); const r = g.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; });
  await p.mouse.move(wbox.x, wbox.y);
  await p.waitForTimeout(300);
  check("hovering a wire offers the signal probe", (await p.$$(".probetip")).length === 1 && (await p.textContent(".probetip")).includes("Log all signals"));
  await p.mouse.move(5, 5);
  await p.click('.tabs > button:text-is("Results")');
  await p.waitForTimeout(100);
  await p.click(".logall");
  await p.waitForTimeout(150);
  const ss = (await p.evaluate(() => window.__calls.filter(c => c[0] === "apply").map(c => c[1].op))).reverse().find(o => o.SetSim);
  check("Log all signals is a run setting", !!ss && ss.SetSim.sim.log_all === true, JSON.stringify(ss));
  // A run that logs every signal opens only the real scopes (0.1.5 bug: a probe signal opened an empty one).
  const nScopes = fix.diagram.blocks.filter(b => b.kind === "Scope").length;
  await p.evaluate(() => { window.__probeRun = true; document.querySelectorAll(".dock .scope .x").forEach(b => b.click()); });
  await p.waitForTimeout(200);
  await p.keyboard.press("F5");
  await p.waitForTimeout(700);
  check("probe signals do not open scopes of their own", (await p.$$(".dock .scope")).length === nScopes, String((await p.$$(".dock .scope")).length));
  await p.evaluate(() => { window.__probeRun = false; });
  await p.click('.tabs > button:text-is("Model")');

  // 8d. Masks and My blocks (0.2.0).
  await p.evaluate(() => { window.__masked = true; });
  const subB = fix.diagram.blocks.find(b => b.id === fix.sub);
  const sbx = await box(subB.name + " (");
  await p.mouse.click(sbx.x, sbx.y);
  // Any edit makes the window fetch the diagram again (now with the mask).
  await p.keyboard.press("ArrowRight");
  await p.waitForTimeout(400);
  await p.mouse.click(sbx.x, sbx.y);
  await p.waitForTimeout(250);
  check("a masked subsystem shows its own parameters in the Inspector", (await p.textContent(".insp header")).includes("(masked)") && (await p.textContent(".insp")).includes("Resistance R"));
  check("a masked subsystem offers its typical ratings", (await p.$$eval(".insp select.presets option", els => els.map(e => e.textContent))).includes("Small"));
  await p.fill('.insp .iprow:has-text("Resistance R") input', "3.3");
  await p.keyboard.press("Enter");
  await p.waitForTimeout(200);
  const mp = (await p.evaluate(() => window.__calls.filter(c => c[0] === "apply").map(c => c[1].op))).reverse().find(o => o.SetParam);
  check("a mask parameter is set like a block parameter", !!mp && mp.SetParam.id === fix.sub && mp.SetParam.key === "R" && mp.SetParam.value === "3.3", JSON.stringify(mp));
  await p.click(".insp .maskbtn");
  await p.waitForTimeout(200);
  await p.click(".dlg .mk-add");
  await p.waitForTimeout(100);
  const keys = await p.$$(".dlg .mk-key");
  await keys[keys.length - 1].fill("Ke");
  await p.click('.dlg .btn.pri');
  await p.waitForTimeout(250);
  const sm = (await p.evaluate(() => window.__calls.filter(c => c[0] === "apply").map(c => c[1].op))).reverse().find(o => o.SetMask);
  check("the mask editor saves the parameters", !!sm && sm.SetMask.id === fix.sub && sm.SetMask.mask.params.map(x => x.key).join(",") === "R,L,Ke" && sm.SetMask.mask.presets.length === 1, JSON.stringify(sm)?.slice(0, 300));
  await p.click(".insp .mybtn");
  await p.waitForTimeout(150);
  await p.click('.dlg .btn.pri');
  await p.waitForTimeout(250);
  check("Save to My blocks saves the subsystem", (await p.evaluate(() => window.__calls.filter(c => c[0] === "save_myblock"))).some(c => c[1].id === fix.sub));
  await p.evaluate(() => { window.__masked = false; });
  check("the Library lists My blocks", (await p.textContent(".lib")).includes("My blocks") && (await p.textContent(".lib")).includes("Motor (saved)"));
  await p.dblclick('.libi.mine');
  await p.waitForTimeout(250);
  check("adding a saved block pastes a copy of it", (await p.evaluate(() => window.__calls.filter(c => c[0] === "add_myblock"))).some(c => c[1].file === "/blocks/Motor.dsimblock"));

  // 8c. Wires and diagram tools (0.1.6).
  const lastOp = async pred => (await p.evaluate(() => window.__calls.filter(c => c[0] === "apply").map(c => c[1].op))).reverse().find(pred);
  const scr = async (x, y) => p.evaluate(([x, y]) => { const g = document.querySelector(".dsvg > g"); const q = new DOMPoint(x, y).matrixTransform(g.getScreenCTM()); return { x: q.x, y: q.y }; }, [x, y]);
  const fb = fix.diagram.wires.find(w => w.path.length >= 6);
  // An inner segment no other wire shares (they may run together where a signal branches).
  const [sa, sb] = [fb.path[3], fb.path[4]];
  const mid = await scr((sa[0] + sb[0]) / 2, (sa[1] + sb[1]) / 2);
  const horiz = Math.abs(sa[1] - sb[1]) < 1e-9;
  await p.mouse.move(mid.x, mid.y); await p.mouse.down();
  await p.mouse.move(mid.x + (horiz ? 0 : 40), mid.y + (horiz ? 40 : 0), { steps: 5 }); await p.mouse.up();
  await p.waitForTimeout(200);
  const seg = await lastOp(o => o.SetPts && o.SetPts.id === fb.id);
  const ortho = seg && seg.SetPts.pts.every((q, i, a) => i === 0 || q[0] === a[i - 1][0] || q[1] === a[i - 1][1]);
  check("dragging a wire segment moves it sideways (bend points stay square)", !!seg && seg.SetPts.pts.length === fb.path.length - 2 && ortho, JSON.stringify(seg));
  // Alt-drag from a wire branches its signal to an input.
  // Away from the ports: the middle of the wire's longest segment.
  const w0 = fix.diagram.wires[0], src0 = w0.path[0], dst = fix.diagram.blocks.find(b => b.kind === "Scope" && b.ins.length);
  const li = w0.path.slice(1).map((q, i) => Math.hypot(q[0] - w0.path[i][0], q[1] - w0.path[i][1])).reduce((b, l, i, a) => (l > a[b] ? i : b), 0);
  const wmid = [(w0.path[li][0] + w0.path[li + 1][0]) / 2, (w0.path[li][1] + w0.path[li + 1][1]) / 2];
  const ws = await scr(wmid[0], wmid[1]), wt = await scr(dst.ins[0][0], dst.ins[0][1]);
  await p.keyboard.down("Alt"); await p.mouse.move(ws.x, ws.y); await p.mouse.down();
  await p.mouse.move(wt.x, wt.y, { steps: 6 }); await p.mouse.up(); await p.keyboard.up("Alt");
  await p.waitForTimeout(200);
  const br = await lastOp(o => o.Connect);
  check("Alt-dragging from a wire branches the same signal", !!br && br.Connect.from[0] === w0.from[0] && br.Connect.from[1] === w0.from[1] && br.Connect.to[0] === dst.id, JSON.stringify(br) + " " + JSON.stringify(src0));
  // Double-click a wire to name its signal.
  const wm = await scr(wmid[0], wmid[1]);
  await p.mouse.dblclick(wm.x, wm.y);
  await p.waitForTimeout(200);
  await p.fill(".wnamein", "speed demand");
  await p.keyboard.press("Enter");
  await p.waitForTimeout(200);
  const nm = await lastOp(o => o.NameWire);
  check("double-clicking a wire names its signal", !!nm && nm.NameWire.id === w0.id && nm.NameWire.name === "speed demand", JSON.stringify(nm));
  // Find, colour, note, distribute.
  await p.keyboard.press("Control+f");
  await p.waitForTimeout(150);
  await p.fill(".findpal input", "pid");
  await p.waitForTimeout(250);
  check("Find lists the blocks it matches", (await p.textContent(".findpal .pl")).includes("PID"));
  await p.keyboard.press("Enter");
  await p.waitForTimeout(400);
  check("choosing a hit selects the block", (await p.textContent(".insp header")).includes("PID controller"));
  await p.click('.ctxgrp button');
  await p.waitForTimeout(100);
  await p.click('.ribbon button:has-text("Block Colour")');
  await p.waitForTimeout(150);
  await p.click('.menu button:has-text("Blue")');
  await p.waitForTimeout(150);
  const col = await lastOp(o => o.SetColor);
  check("blocks can be coloured", !!col && col.SetColor.color === "blue" && col.SetColor.ids.length === 1, JSON.stringify(col));
  await p.click('.ribbon button:has-text("Note")');
  await p.waitForTimeout(150);
  check("Note adds a note block", !!(await lastOp(o => o.Add && o.Add.kind === "Note")));
  await p.keyboard.press("Escape");
  await p.evaluate(() => document.querySelector(".canvas").focus());
  await p.keyboard.press("Control+a");
  await p.waitForTimeout(100);
  await p.click('.ribbon button:has-text("Distribute ↔")');
  await p.waitForTimeout(150);
  const dist = await lastOp(o => o.Batch && o.Batch.every(x => x.Move));
  check("Distribute spaces the selected blocks evenly", !!dist && dist.Batch.length === fix.diagram.blocks.length, JSON.stringify(dist)?.slice(0, 200));
  await p.click('.tabs > button:text-is("Model")');

  // 9. Subsystems open with a path back.
  const sub = fix.diagram.blocks.find(b => b.kind === "Subsystem");
  const sc = await box(sub.name + " (");
  await p.mouse.dblclick(sc.x, sc.y);
  await p.waitForTimeout(400);
  check("double-click opens a subsystem", (await p.$$(".blk")).length === fix.subdiagram.blocks.length && (await p.textContent(".crumbs")).includes(sub.name));
  await p.click(".crumbs .up");
  await p.waitForTimeout(300);

  // 10. Help, Tell Me, shortcuts.
  const pc2 = await box(pid.name + " (");
  await p.mouse.click(pc2.x, pc2.y);
  await p.click(".insp header .help");
  await p.waitForTimeout(150);
  check("? card for a block shows its equations", (await p.textContent(".dlg")).includes("Parallel PID"));
  await p.keyboard.press("Escape");
  await p.keyboard.press("Control+k");
  await p.keyboard.type("bode");
  await p.waitForTimeout(150);
  check("Tell Me finds commands", (await p.textContent(".pal")).includes("Bode plot"));
  await p.keyboard.press("Escape");

  // 11. The ribbon never scrolls sideways.
  for (const w of [1280, 1600, 1000]) {
    await p.setViewportSize({ width: w, height: 900 });
    for (const t of ["Model", "Simulate", "Analyze", "Results", "Modules", "View", "Help"]) {
      await p.click(`.tabs > button:text-is("${t}")`);
      await p.waitForTimeout(80);
      const over = await p.$eval(".ribbon", el => el.scrollWidth - el.clientWidth);
      if (over > 1) check(`ribbon ${t} fits at ${w}px`, false, `overflow ${over}`);
    }
  }
  await p.setViewportSize({ width: 1440, height: 900 });

  // 11b. Easier to find your way (0.6.1). Each kind of tool has one home: these buttons appear on
  // exactly one tab, the one named.
  const homes = {};
  for (const t of ["Model", "Simulate", "Analyze", "Results", "Modules", "View", "Help"]) {
    await p.click(`.tabs > button:text-is("${t}")`);
    await p.waitForTimeout(60);
    for (const l of await p.$$eval(".ribbon .grp:not(.planned) .rb span, .ribbon .grp:not(.planned) label.chk", els => els.map(e => e.textContent.replace("▾", "").trim()))) (homes[l] ??= []).push(t);
  }
  const want = { "Loop Analysis": "Analyze", "Bode": "Analyze", "PID Tuner": "Analyze", "Trim": "Analyze", "Spectrum": "Analyze", "Scopes": "Results", "Results": "Results", "Save as CSV": "Results", "Log all signals": "Results", "Live Tuning": "Simulate", "Parameter Sweep": "Simulate", "Engine Version": "Help", "Where Is…?": "Help", "Python Console": "Model", "Scripts": "Model", "Electrical": "Modules", "Robot Arm Example": "Modules" };
  const wrong = Object.entries(want).filter(([l, t]) => JSON.stringify(homes[l]) !== JSON.stringify([t])).map(([l]) => `${l}: ${homes[l]}`);
  check("each tool has one home tab", !wrong.length, wrong.join("; "));
  // Help › Where Is…?: a task opens its tab and lights up its button.
  await p.click('.tabs > button:text-is("Help")');
  await p.click('.ribbon button:has-text("Where Is")');
  await p.fill(".whereq", "pid");
  check("Where Is…? finds a task by everyday words", (await p.$$(".wrow")).length >= 1 && (await p.textContent(".wrow")).includes("Tune a PID"));
  await p.click(".wrow");
  await p.waitForTimeout(150);
  check("choosing a task opens its tab and highlights its button", (await p.textContent(".tabs button.on")) === "Analyze" && !!(await p.$('.ribbon .flash:has-text("PID Tuner")')));
  // Tell Me finds the same tasks, and says where each lives.
  await p.keyboard.press("Control+k");
  await p.keyboard.type("export");
  await p.waitForTimeout(100);
  const first = await p.textContent(".pal .pl button");
  check("Tell Me finds a task and shows where it lives", first.includes("Save results as CSV") && first.includes("Results › Export"), first);
  await p.keyboard.press("Enter");
  await p.waitForTimeout(150);
  check("Tell Me takes you to it", (await p.textContent(".tabs button.on")) === "Results" && !!(await p.$('.ribbon .flash:has-text("Save as CSV")')));
  // Modules › Physical Parts › Electrical opens that library group and marks it.
  await p.click('.tabs > button:text-is("Modules")');
  await p.click('.ribbon button:has-text("Electrical")');
  await p.waitForTimeout(150);
  check("a Modules button opens its library group", !!(await p.$('.libc.flash[data-cat="Electrical"]')) && !!(await p.$('.libi:has-text("Resistor")')));
  // The examples are grouped by topic in the menu.
  await p.click('.tabs > button:text-is("Model")');
  await p.click('.ribbon button:has-text("Examples")');
  await p.waitForTimeout(150);
  const topics = await p.$$eval(".menu > button, .menu > .mi", els => els.map(e => e.textContent.replace("▸", "").trim()));
  check("the Examples menu is grouped by topic", ["Getting started", "Motors and drives", "Robotics", "Flight", "Physical parts"].every(t => topics.some(x => x.startsWith(t))), JSON.stringify(topics));
  await p.keyboard.press("Escape");
  await p.mouse.click(5, 5);
  // The File page: topic headings, and chips that filter.
  await p.evaluate(() => document.querySelector(".tabs .file").click());
  await p.waitForTimeout(150);
  const heads = await p.$$eval("h3.topic", h => h.map(x => x.textContent));
  await p.click('.exchip:has-text("Physical parts")');
  await p.waitForTimeout(100);
  const nphys = fix.examples_list.filter(x => x.topic === "Physical parts").length;
  const shown = (await p.$$(".home .tile.ex")).length;
  check("the File page groups examples by topic, and a chip filters them", heads.length === 5 && nphys === 6 && shown === nphys, `${JSON.stringify(heads)} ${shown}/${nphys}`);
  await p.click('.exchip:has-text("All")');
  await p.click(".bs aside .back");

  // 11c. The Python console (0.6.2): Model › Python Console opens it under the diagram; Enter
  // runs; results, printed text, errors and figures appear; a change to the model refreshes the
  // window; ↑ recalls; Stop ends a running command.
  await p.click('.tabs > button:text-is("Model")');
  await p.click('.ribbon button:has-text("Python Console")');
  await p.waitForTimeout(150);
  check("the Python console opens under the diagram", !!(await p.$(".center .console")) && (await p.textContent(".console .cnote")).includes("model"));
  check("opening the console puts the cursor in it", await p.evaluate(() => document.activeElement?.classList.contains("ccode")));
  const say = async code => { await p.fill(".ccode", code); await p.press(".ccode", "Enter"); await p.waitForTimeout(150); };
  await say("1+1");
  check("Enter runs a command and shows its result", (await p.textContent(".clog pre.cin")).includes(">>> 1+1") && (await p.textContent(".clog pre.cres")) === "2");
  await say("print('hello')");
  check("printed text appears", (await p.textContent(".clog pre.cout")) === "hello\n");
  await say("1/0");
  check("an error appears in plain words", (await p.textContent(".clog pre.cerr")).includes("ZeroDivisionError"));
  await say("plot([0, 1, 2], [1, 4, 9])");
  check("a figure is drawn in the console", (await p.$$(".clog .cfig .uplot")).length === 1);
  const nstate = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "state").length;
  await say('model.vars["Kp"] = 3');
  check("a change to the model from the console refreshes the window", (await p.evaluate(() => window.__calls)).filter(c => c[0] === "state").length === nstate + 1);
  await p.press(".ccode", "ArrowUp");
  check("↑ recalls the last command", (await p.inputValue(".ccode")) === 'model.vars["Kp"] = 3');
  await p.fill(".ccode", "slow");
  await p.press(".ccode", "Enter");
  await p.waitForTimeout(150);
  const stopOn = await p.isEnabled(".cstop");
  await p.click(".cstop");
  await p.waitForTimeout(900);
  check("Stop is offered while a command runs, and stops it", stopOn && (await p.evaluate(() => window.__calls)).some(c => c[0] === "console_stop") && !(await p.isEnabled(".cstop")));
  await p.click(".console header button.x");
  check("the console closes", !(await p.$(".console")));

  // 11d. Scripts (0.6.3): Model › Scripts opens the Scripts tab; a new script is an edit of the
  // model; typing saves it; ▶ Run runs it in the console; a setup script runs before Run and its
  // values go to that run; its error stops the run.
  await p.click('.ribbon button:has-text("Scripts")');
  await p.waitForTimeout(150);
  check("Model › Scripts opens the scripts, explained when there are none", !!(await p.$(".console .scripts")) && (await p.textContent(".sempty")).includes("setup script"));
  await p.click('.snew:has-text("New script")');
  await p.waitForTimeout(150);
  const scr1 = await p.evaluate(() => window.__scr);
  check("a new script is an edit of the model", scr1?.length === 1 && scr1[0].name === "Script 1" && !scr1[0].setup && (await p.inputValue(".scode")).includes("kept with the model"));
  await p.fill(".scode", "print('hello')");
  await p.click(".sbar .srun");
  await p.waitForTimeout(200);
  const ran = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "console_run").pop();
  check("▶ Run saves the script and runs it in the console", (await p.evaluate(() => window.__scr[0].code)) === "print('hello')" && ran?.[1].code === "print('hello')" && !!(await p.$(".console .clog")));
  await p.click('.console .ctab:has-text("Scripts")');
  await p.click('.snew:has-text("Setup script")');
  await p.waitForTimeout(150);
  const scr2 = await p.evaluate(() => window.__scr);
  check("a setup script is made, and only one", scr2.length === 2 && scr2.filter(s => s.setup).length === 1 && await p.isChecked(".ssetup") && !(await p.$('.snew:has-text("Setup script")')));
  // Run: the engine runs the setup script (0.6.11); no separate step from the window.
  await p.click('.tabs > button:text-is("Simulate")');
  await p.evaluate(() => { window.__calls = []; });
  await p.click('.ribbon button:has-text("Run")');
  await p.waitForTimeout(300);
  const scalls = await p.evaluate(() => window.__calls.map(c => c[0]));
  const runCall = (await p.evaluate(() => window.__calls)).find(c => c[0] === "run");
  check("Run leaves the setup script to the engine", !scalls.includes("run_setup") && scalls.includes("run") && !runCall?.[1].over);
  await p.click('.console .ctab:has-text("Console")');
  check("the console notes what the setup script set and printed", (await p.textContent(".clog")).includes("Kp = 2") && (await p.textContent(".clog")).includes("gains chosen"));
  await p.evaluate(() => { window.__setupFail = true; window.__calls = []; });
  await p.click('.ribbon button:has-text("Run")');
  await p.waitForTimeout(300);
  check("a setup script's error stops the run and says why", (await p.textContent(".clog")).includes("bad gain") && (await p.evaluate(() => document.body.textContent.includes("stopped the run"))));
  await p.evaluate(() => { window.__setupFail = false; window.__scr = null; });
  // 0.6.5: the Python block is in the library (Math), ready; its code is edited in a code box
  // in the Inspector, where Tab indents and leaving the box saves the code as one edit.
  check("the library has the Python block, ready to use", (await libHas("Python block")) && !fix.library.blocks.find(b => b.kind === "PyBlock").planned && fix.library.blocks.find(b => b.kind === "PyBlock").params[0].kind === "code");
  await p.evaluate(() => { window.__pyb = true; });
  await p.click('.tabs > button:text-is("Model")');
  await p.click(".canvas", { position: { x: 5, y: 5 } }).catch(() => {});
  await p.keyboard.press("Control+a");
  await p.click('.ribbon button:has-text("Flip")');
  await p.waitForTimeout(300);
  const pyb = fix.diagram.blocks.find(b => b.id === fix.sub);
  if (await p.$(".console")) await p.click(".console header button.x");
  await p.click('.ribbon button:has-text("Fit Diagram")');
  await p.waitForTimeout(200);
  const pbx = await box(pyb.name + " (");
  await p.click(".canvas", { position: { x: 5, y: 5 } });
  await p.mouse.click(pbx.x, pbx.y);
  await p.waitForTimeout(200);
  check("the Inspector edits the Python block's code in a code box", (await p.inputValue(".pcode")).includes("def f(t, u):"));
  await p.click(".pcode");
  await p.keyboard.press("Control+End");
  await p.keyboard.press("Tab");
  await p.keyboard.type("# scaled");
  await p.click(".canvas", { position: { x: 5, y: 5 } }).catch(() => {});
  await p.waitForTimeout(1000);
  const pcs = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "apply" && c[1].op.SetParam?.key === "code").pop();
  check("Tab indents in the code box, and leaving it saves the code", !!pcs && pcs[1].op.SetParam.value.endsWith("    # scaled"), JSON.stringify(pcs?.[1]));
  // Deselect before the block changes back (it is the same block id with another kind).
  await p.keyboard.press("Escape");
  await p.click(".canvas", { position: { x: 5, y: 5 } }).catch(() => {});
  await p.evaluate(() => { window.__pyb = false; });
  // 0.6.4: building from code is in the console (no planned button left), and Where Is finds it.
  await p.click('.tabs > button:text-is("Model")');
  check("Build from Code is no longer a planned button", !(await p.$('.ribbon [data-planned="buildcode"]')));
  await p.keyboard.press("Control+k");
  await p.keyboard.type("build model code");
  await p.waitForTimeout(100);
  const bfirst = await p.textContent(".pal .pl button");
  check("Tell Me finds building from code, in the console", bfirst.includes("Build a model from code") && bfirst.includes("Model › Scripting"), bfirst);
  await p.keyboard.press("Escape");
  if (await p.$(".console")) await p.click(".console header button.x");

  // 12. Motors: glyphs, port names, and typical ratings that set every parameter in one edit (0.1.2).
  await p.evaluate(() => { window.__motor = true; document.querySelector(".tabs .file").click(); });
  await p.waitForTimeout(200);
  await p.click(".tile");
  await p.waitForTimeout(600);
  const mot = fix.motor.blocks.find(b => b.kind === "InductionSC");
  check("a motor block shows its port names", (await p.$$eval(".blk text", els => els.map(e => e.textContent))).includes("v_abc"));
  const mc = await box(mot.name + " (");
  await p.mouse.click(mc.x, mc.y);
  await p.waitForTimeout(200);
  const nopt = await p.$$eval(".insp select.presets option", els => els.length);
  check("a motor offers typical ratings", nopt === fix.library.blocks.find(d => d.kind === "InductionSC").presets.length + 1, String(nopt));
  const pr = fix.library.blocks.find(d => d.kind === "InductionSC").presets[3];
  await p.selectOption(".insp select.presets", pr.name);
  await p.waitForTimeout(200);
  const batch = (await p.evaluate(() => window.__calls.filter(c => c[0] === "apply").map(c => c[1].op))).reverse().find(o => o.Batch);
  check("choosing a rating sets every value in one undoable edit", !!batch && batch.Batch.length === pr.values.length && batch.Batch.every(o => o.SetParam && o.SetParam.id === mot.id), JSON.stringify(batch));
  // From nameplate (0.3.5): the circuit from the plate, applied as one edit of six parameters.
  await p.click(".insp .fromplate");
  await p.waitForTimeout(300);
  check("From nameplate shows the estimated circuit", (await p.textContent(".dlg")).includes("Magnetising Lm") && (await p.textContent(".dlg")).includes("128.4 mH"), (await p.textContent(".dlg")).slice(0, 300));
  await p.click(".dlg .btn.pri");
  await p.waitForTimeout(200);
  const npb = (await p.evaluate(() => window.__calls.filter(c => c[0] === "apply").map(c => c[1].op))).reverse().find(o => o.Batch);
  check("Apply sets Rs, Rr, Lls, Llr, Lm and p in one edit", npb?.Batch.length === 6 && npb.Batch.some(o => o.SetParam.key === "Lm" && o.SetParam.value === "0.12843"), JSON.stringify(npb));
  await p.evaluate(() => { window.__motor = false; });

  // 13. Sample-time colours (0.1.4): the View tab colours blocks by rate and shows a legend.
  await p.click('.tabs > button:text-is("View")');
  await p.waitForTimeout(100);
  await p.click(".ratechk");
  await p.waitForTimeout(300);
  check("sample-time colours mark the blocks", (await p.$$(".blk.rated")).length >= 1 && (await p.$$(".ratelegend span")).length >= 1, String((await p.$$(".blk.rated")).length));
  check("the legend names the continuous rate", (await p.textContent(".ratelegend")).includes("Continuous"));
  await p.click(".ratechk");
  await p.waitForTimeout(200);
  check("turning them off removes the colours", (await p.$$(".blk.rated")).length === 0 && (await p.$$(".ratelegend")).length === 0);

  // 13b. Help › Automation (0.2.1): commands for the open model, ready to copy.
  await p.click('.tabs > button:text-is("Help")');
  await p.waitForTimeout(100);
  await p.click('.ribbon button:has-text("Automation")');
  await p.waitForTimeout(300);
  const au = await p.textContent(".dlg");
  check("Help › Automation gives the command line for the open model", au.includes('"C:\\Users\\me\\AppData\\Local\\Datum Sim\\datum-sim-cli.exe" run C:\\models\\motor.dsim --out results.csv') && au.includes("sweep") && au.includes("import datum_sim"), au.slice(0, 300));
  check("Help › Automation shows a study file run from the command line and Python (0.8.1)", au.includes("study study.dstudy --out results") && au.includes("ds.Study(") && au.includes("--case") && au.includes("1 when one fails") && au.includes("--save-baseline") && au.includes(".dbundle"), au.slice(0, 300));
  await p.keyboard.press("Escape");
  await p.click('.tabs > button:text-is("Model")');

  // 13b2. Analysis points and Loop analysis (0.2.3).
  await p.click('.tabs > button:text-is("Analyze")');
  await p.waitForTimeout(100);
  await p.click('.ribbon button:has-text("Loop Analysis")');
  await p.waitForTimeout(500);
  const la = await p.textContent(".dlg");
  check("Loop analysis shows the loop's margins and closed-loop step", la.includes("Gain margin") && la.includes("Phase margin") && la.includes("Closed loop") && (await p.$$(".dlg .uplot")).length === 2, la.slice(0, 300));
  check("Loop analysis says what the linear model assumes (0.7.9)", la.includes("Basis: continuous time"), la.slice(0, 200));
  check("Loop analysis names the loop opening", (await p.$$eval(".dlg .lain option", o => o.map(x => x.textContent))).some(t => t.startsWith("Loop at")));
  await p.click('.dlg .dtabs button:has-text("Poles")');
  await p.waitForTimeout(200);
  check("the Poles tab draws the poles", (await p.$$(".dlg .xyplot path")).length >= 1);
  await p.click('.dlg .dtabs button:has-text("Nyquist")');
  await p.waitForTimeout(200);
  check("the Nyquist tab draws L(jω) and the −1 point", (await p.$$(".dlg .xyplot path")).length >= 3 && (await p.textContent(".dlg")).includes("encirclement"));
  await p.click('.dlg .dtabs button:has-text("Root locus")');
  await p.waitForTimeout(200);
  check("the root locus draws the poles as the gain varies", (await p.$$(".dlg .xyplot circle")).length > 20);
  await p.click('.dlg .dtabs button:has-text("Sensitivity")');
  await p.waitForTimeout(200);
  check("the Sensitivity tab plots S and T with Ms", (await p.$$(".dlg .uplot")).length === 1 && (await p.textContent(".dlg")).includes("Peak sensitivity Ms"));
  // 0.9.5: the discrete view at one sample time.
  await p.click('.dlg .dtabs button:has-text("Discrete")');
  await p.waitForTimeout(250);
  const dz = await p.textContent(".dlg");
  check("the Discrete tab draws the sampled loop: Bode to Nyquist, poles and the unit circle, discrete margins", (await p.$$(".dlg .uplot")).length === 2 && (await p.$$(".dlg .xyplot path")).length >= 2 && dz.includes("Discrete (zero-order hold)") && dz.includes("Discrete margins"), dz.slice(0, 300));
  await p.evaluate(() => { window.__noDisc = true; });
  await p.fill(".dlg .lats", "none");
  await p.press(".dlg .lats", "Tab");
  await p.waitForTimeout(250);
  check("with no sample time the Discrete tab says to set one", (await p.textContent(".dlg .anplot")).includes("Set a sample time"));
  await p.evaluate(() => { window.__calls.length = 0; });
  await p.fill(".dlg .lats", "0.002");
  await p.press(".dlg .lats", "Tab");
  await p.waitForTimeout(250);
  check("a sample time typed in Discrete Ts is asked for", await p.evaluate(() => window.__calls.some(c => c[0] === "lin_analysis" && c[1].ts === 0.002)));
  check("the Discrete tab is redrawn when the new result arrives", (await p.$$(".dlg .uplot")).length === 2 && !(await p.textContent(".dlg .anplot")).includes("Set a sample time"));
  await p.evaluate(() => { window.__noDisc = false; });
  await p.keyboard.press("Escape");
  await p.click('.tabs > button:text-is("Model")');

  // 13b3. Trim (0.2.5): hold an output, find, save as an operating point (one SetOps edit).
  await p.click('.tabs > button:text-is("Analyze")');
  await p.click('.ribbon button:has-text("Trim")');
  await p.waitForTimeout(300);
  await p.fill(".trimhold", "2");
  await p.click(".trimgo");
  await p.waitForTimeout(300);
  check("Trim reports the operating point it found", (await p.textContent(".dlg")).includes("the model is at rest") && (await p.textContent(".dlg")).includes("Variable H"));
  await p.fill(".trimname", "2 m");
  await p.click(".trimsave");
  await p.waitForTimeout(300);
  const so = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "apply").pop();
  check("saving sends one SetOps edit with the named point", JSON.stringify(so?.[1] ?? {}).includes('"SetOps"') && JSON.stringify(so[1]).includes('"2 m"'), JSON.stringify(so));
  await p.click('.tabs > button:text-is("Model")');

  // 13b4. PID tuner (0.2.6): the sliders redesign; Apply is one Batch edit of the PID's gains.
  // The diagram has one PID: the tuner takes it without a selection.
  await p.click('.tabs > button:text-is("Analyze")');
  await p.click('.ribbon button:has-text("PID Tuner")');
  await p.waitForTimeout(400);
  check("the PID tuner shows the present and tuned gains", (await p.textContent(".dlg")).includes("Tuned") && (await p.textContent(".dlg")).includes("phase margin"), (await p.textContent(".dlg")).slice(0, 200));
  await p.$eval(".pidrob", el => { el.value = "70"; el.dispatchEvent(new Event("input", { bubbles: true })); });
  await p.waitForTimeout(300);
  check("moving Robustness redesigns", (await p.textContent(".dlg")).includes("After: phase margin 70°"));
  await p.click(".dlg .btn.pri");
  await p.waitForTimeout(300);
  const pa = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "apply").pop();
  check("Apply sends one Batch edit with the gains", JSON.stringify(pa?.[1] ?? {}).includes('"Batch"') && JSON.stringify(pa[1]).includes("2.7"), JSON.stringify(pa));
  await p.click('.tabs > button:text-is("Model")');

  // 13b5. Drive tuning (0.2.7): no motor → a hint; with a DC motor block → gains, Apply sets the PID.
  await p.click('.tabs > button:text-is("Analyze")');
  await p.click('.ribbon button:has-text("Drive Tuning")');
  await p.waitForTimeout(200);
  check("drive tuning without a motor block says what it needs", ((await p.textContent("#toast").catch(() => "")) ?? "").includes("no DC, BLDC or PMSM motor"));
  await p.evaluate(() => { window.__dcblock = true; });
  // Any edit makes the window fetch the diagram again (now with a DC motor block).
  await p.click('.tabs > button:text-is("Model")');
  await p.click(".canvas", { position: { x: 5, y: 5 } }).catch(() => {});
  await p.keyboard.press("Control+a");
  await p.click('.ribbon button:has-text("Flip")');
  await p.waitForTimeout(300);
  await p.click('.tabs > button:text-is("Analyze")');
  await p.click('.ribbon button:has-text("Drive Tuning")');
  await p.waitForTimeout(300);
  const dt = await p.textContent(".dlg").catch(() => "");
  check("drive tuning shows the current and speed PIs", dt.includes("Current PIs") && dt.includes("Speed PI") && dt.includes("phase margin 90"), dt.slice(0, 200));
  if (dt) {
    await p.selectOption(".dtsp", { label: "PID" });
    await p.click(".dlg .btn.pri");
    await p.waitForTimeout(300);
    const dta = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "apply").pop();
    check("Apply sets the chosen PID's gains in one edit", JSON.stringify(dta?.[1] ?? {}).includes('"Batch"') && JSON.stringify(dta[1]).includes("10000"), JSON.stringify(dta));
  }
  await p.evaluate(() => { window.__dcblock = false; });
  await p.click('.tabs > button:text-is("Model")');

  // 13b6. Live tuning (0.2.8): add a variable, move its slider while running → live_set; Keep → SetVars.
  await p.click('.tabs > button:text-is("Simulate")');
  await p.click('.ribbon button:has-text("Live Tuning")');
  await p.waitForTimeout(150);
  check("the Live panel opens", (await p.$$(".livepanel")).length === 1);
  await p.evaluate(() => { window.__tuneKp = true; });
  await p.selectOption(".laddvar", "Kp");
  await p.waitForTimeout(200);
  const lt = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "apply").pop();
  check("adding a variable marks it tunable with a range", JSON.stringify(lt?.[1] ?? {}).includes('"tune":true') && JSON.stringify(lt[1]).includes('"hi":200'), JSON.stringify(lt));
  await p.evaluate(() => { window.__tuneKp = false; });
  await p.click('.ribbon button:has-text("Live Tuning")');
  await p.click('.tabs > button:text-is("Simulate")');
  await p.selectOption(".pacesel", "1");
  await p.waitForTimeout(150);
  const pce = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "apply").pop();
  check("Pacing sets the run's pace", JSON.stringify(pce?.[1] ?? {}).includes('"pace":1'), JSON.stringify(pce));

  // 13b7. Spectrum and THD (0.3.1), after a run.
  await p.click('.tabs > button:text-is("Model")');
  await p.click('.canvas', { position: { x: 700, y: 500 } });
  await p.click('.tabs > button:text-is("Model")');
  await p.keyboard.press("F5");
  await p.waitForTimeout(700);
  await p.waitForTimeout(400);
  await p.click('.tabs > button:text-is("Analyze")');
  if (process.env.DEBUG) console.log("status:", await p.textContent(".status"));
  await p.click('.ribbon button:has-text("Spectrum")');
  await p.waitForTimeout(300);
  const sp = await p.textContent(".dlg");
  check("Spectrum shows the THD, the fundamental and the largest harmonics", sp.includes("11.18 %") && sp.includes("50 Hz") && sp.includes("h5 10 %") && (await p.$$(".dlg .specplot rect")).length === 10, sp.slice(0, 300));
  await p.keyboard.press("Escape");
  await p.click('.tabs > button:text-is("Model")');

  // 13b7b. An XY graph (and the Arm view, drawn the same way) opens in the dock without errors
  // (0.4.0 bug: the plot's resize observer had no plot area to watch).
  await p.evaluate(() => { window.__xy = "XY"; });
  await p.click('.side button[title="Diagram"]');
  await p.click('.tabs > button:text-is("Model")');
  const xb = await box(pid.name + " (");
  await p.mouse.click(xb.x, xb.y);
  await p.click('.ribbon button:has-text("Flip")');
  await p.waitForTimeout(300);
  const e0 = errors.length;
  await p.evaluate(() => document.querySelectorAll(".dock .scope .x").forEach(b => b.click()));
  await p.waitForTimeout(200);
  await p.keyboard.press("F5");
  await p.waitForTimeout(700);
  const xt = await p.textContent("#toast").catch(() => "") ?? "";
  check("an XY graph opens in the scopes dock without errors", errors.length === e0 && !xt.includes("Error") && (await p.$$(".dock .plot.xy")).length >= 1, errors.slice(e0).join(" | "));
  // The 3D view (0.4.3) opens the same way, draws with WebGL and shows its play bar.
  await p.evaluate(() => { window.__xy = "RobotView"; document.querySelectorAll(".dock .scope .x").forEach(b => b.click()); });
  await p.click('.ribbon button:has-text("Flip")');
  await p.waitForTimeout(300);
  await p.keyboard.press("F5");
  await p.waitForTimeout(1500);
  if (process.env.DEBUG) { await p.screenshot({ path: process.env.DEBUG }); console.log("DOCK", await p.evaluate(() => document.querySelector(".dock")?.innerHTML.slice(0, 600))); }
  const r3 = await p.$$(".dock .robot3d canvas");
  const xt3 = await p.textContent("#toast").catch(() => "") ?? "";
  const r3d = await p.evaluate(() => { const h = document.querySelector(".dock .robot3d"); return h ? [h.dataset.parts, h.dataset.failed, h.dataset.why] : null; });
  // The real app's content security policy must let the window fetch its own files (the meshes);
  // the browser here has no such policy, so check the setting itself (0.4.3 bug).
  const csp = JSON.parse(fs.readFileSync(path.join(__dirname, "../src-tauri/tauri.conf.json"))).app.security.csp;
  check("the app's security policy lets the window load its own robot meshes", /connect-src[^;]*'self'/.test(csp), csp);
  check("the 3D view draws the 6-joint arm's own parts", !!r3d && +r3d[0] >= 6 && r3d[1] === "0", JSON.stringify(r3d));
  check("the 3D view opens in the dock with a WebGL canvas and its play bar", r3.length >= 1 && (await p.$$(".dock .robot3d .armplay")).length >= 1 && !xt3.includes("Error"), xt3 + " " + String(r3.length));
  // 0.7.7: the aircraft 3D view opens the same way, draws every frame the engine sent over a
  // grid, and Play moves the aircraft along its path.
  await p.evaluate(() => { window.__xy = "AircraftView"; document.querySelectorAll(".dock .scope .x").forEach(b => b.click()); });
  await p.click('.ribbon button:has-text("Flip")');
  await p.waitForTimeout(300);
  await p.keyboard.press("F5");
  await p.waitForTimeout(1500);
  const a3 = await p.evaluate(() => { const h = document.querySelector(".dock .air3d"); return h ? [h.dataset.frames, h.dataset.grid, h.dataset.frame, !!h.querySelector("canvas"), !!h.querySelector(".armplay")] : null; });
  check("the aircraft 3D view draws the engine's frames over a ground grid, with its play bar", !!a3 && +a3[0] === fix.aircraftframes.t.length && +a3[1] > 0 && a3[3] && a3[4] && +a3[2] === fix.aircraftframes.t.length - 1, JSON.stringify(a3));
  await p.click(".dock .air3d .armplay");
  await p.waitForTimeout(600);
  const a3f = await p.evaluate(() => +document.querySelector(".dock .air3d").dataset.frame);
  await p.click(".dock .air3d .armplay");
  check("Play flies the aircraft from the start of its path", a3f > 0 && a3f < fix.aircraftframes.t.length - 1, String(a3f));
  await p.evaluate(() => { window.__xy = false; });

  // 13b8. Modules (0.3.6): the robot arm group opens its worked example.
  await p.click('.tabs > button:text-is("Modules")');
  await p.click('.ribbon button:has-text("Robot Arm Example")');
  await p.waitForTimeout(300);
  const nmr = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "new_model").pop();
  check("Modules › Robot Arm Example opens the robot arm model", JSON.stringify(nmr?.[1] ?? {}).includes("robotarm"), JSON.stringify(nmr));
  check("the library has the robot arm blocks", fix.library.blocks.filter(b => b.cat === "Robot arm").length === 16);
  // 0.7.2: Modules › Flight adds the flight blocks.
  await p.click('.ribbon button:has-text("Body and Air")');
  await p.waitForTimeout(150);
  await p.click('.menu button:has-text("Standard atmosphere")');
  await p.waitForTimeout(200);
  const fa = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "apply").map(c => c[1].op).filter(o => o.Add).pop();
  check("Modules › Flight › Body and Air adds a flight block", fa?.Add?.kind === "Atmosphere", JSON.stringify(fa));
  // 0.7.5: Wind and Sensors adds the wind and the sensors; the Flight examples list the Autopilot.
  await p.click('.ribbon button:has-text("Wind and Sensors")');
  await p.waitForTimeout(150);
  const wsItems = await p.$$eval(".menu button", b => b.map(x => x.textContent));
  await p.click('.menu button:has-text("Wind and turbulence")');
  await p.waitForTimeout(200);
  const fw = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "apply").map(c => c[1].op).filter(o => o.Add).pop();
  check("Modules › Flight › Wind and Sensors adds the wind and lists the sensors", fw?.Add?.kind === "Wind" && ["IMU", "GPS", "Air data sensor", "Waypoint guidance"].every(n => wsItems.some(t => t.includes(n))), JSON.stringify([fw, wsItems]));
  await p.click('.ribbon button:has-text("Flight Examples")');
  await p.waitForTimeout(150);
  const fex = await p.$$eval(".menu button", b => b.map(x => x.textContent));
  await p.click('.menu button:has-text("Autopilot")');
  await p.waitForTimeout(300);
  const nma = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "new_model").pop();
  check("Flight Examples lists the Autopilot and opens it", fex.length === 4 && JSON.stringify(nma?.[1] ?? {}).includes("autopilot"), JSON.stringify([fex, nma]));
  // 0.7.4: Modules › Flight › Aircraft Trim sends the flight asked for, shows the trim and the five
  // flight modes, and Start runs here sets the variables and the starting states in one edit.
  await p.click('.ribbon button:has-text("Aircraft Trim")');
  await p.waitForTimeout(150);
  await p.fill(".ftg", "2");
  await p.click(".ftgo");
  await p.waitForTimeout(200);
  const fts = await p.evaluate(() => window.__ftspec);
  const modeNames = await p.$$eval(".modes tbody tr td:first-child", t => t.map(x => x.textContent));
  check("Aircraft Trim sends the flight asked for and lists the five flight modes", fts?.v === 55 && fts?.h === 1500 && Math.abs(fts?.gamma - 2 * Math.PI / 180) < 1e-12 && JSON.stringify(modeNames) === JSON.stringify(["Short period", "Phugoid", "Dutch roll", "Roll", "Spiral"]) && (await p.textContent(".ftres")).includes("Angle of attack"), JSON.stringify([fts, modeNames]));
  await p.click(".ftapply");
  await p.waitForTimeout(200);
  const ftb = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "apply").map(c => c[1].op).filter(o => o.Batch).pop();
  check("Start runs here sets the trim as one edit", !!ftb && ftb.Batch.some(o => o.SetVars) && ftb.Batch.filter(o => o.SetParam).length === fix.flighttrim.apply.length && fix.flighttrim.apply.some(a => a[1] === "e0"), JSON.stringify(ftb).slice(0, 300));
  // 0.7.6: Modules › Flight › Mission Example opens the showcase (0.7.3–0.7.5: the glide).
  await p.click('.ribbon button:has-text("Mission Example")');
  await p.waitForTimeout(300);
  const nmg = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "new_model").pop();
  check("Modules › Flight › Mission Example opens the Mission", JSON.stringify(nmg?.[1] ?? {}).includes("mission"), JSON.stringify(nmg));
  // 0.8.0: the Flight help states the model's limits (the flight verification record).
  await p.click('.ribbon .grp .cap:has-text("Flight") .help');
  await p.waitForTimeout(200);
  const fh = (await p.textContent(".dlg").catch(() => "")) ?? "";
  check("Flight help says the Trainer is invented and where the model holds (0.8.0)", fh.includes("Limits: the Trainer is invented") && fh.includes("32 km") && fh.includes("verification record"), fh.slice(0, 120));
  await p.keyboard.press("Escape");
  await p.waitForTimeout(100);
  // 0.7.6: the File page's Showcase tile opens the Mission example. First, release notes with
  // items under an item show them as sub-items (0.7.5's showed "- " as text).
  await p.evaluate(() => { window.__upd = { current: "0.7.5", latest: "0.7.6", beta: false, available: false, notes: "Intro.\n\n- **One** item\n  - first sub-item\n  - second sub-item\n- Two", published: "", url: null, sums: null, size: 0, page: "" }; });
  await p.evaluate(() => document.querySelector(".tabs .file").click());
  await p.waitForTimeout(150);
  const chk = await p.$('.card button:has-text("Check")');
  if (chk) { await chk.click(); await p.waitForTimeout(200); }
  const subs = await p.$$eval(".notes li.sub", l => l.map(x => x.textContent));
  const dashes = await p.$$eval(".notes p", ps => ps.filter(x => x.textContent.trim().startsWith("-")).length);
  check("release notes show items under an item as sub-items", JSON.stringify(subs) === JSON.stringify(["first sub-item", "second sub-item"]) && dashes === 0, JSON.stringify([subs, dashes]));
  await p.evaluate(() => { window.__upd = null; });
  await p.evaluate(() => { window.__calls = []; });
  await p.click('.home .tile.showcase');
  await p.waitForTimeout(300);
  const nms = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "new_model").pop();
  check("the File page's Showcase tile opens the Mission", JSON.stringify(nms?.[1] ?? {}).includes("mission") && !(await p.$(".home .tile.showcase")), JSON.stringify(nms));
  if (await p.$(".bs aside .back")) await p.click(".bs aside .back");
  await p.click('.tabs > button:text-is("Model")');

  // 13b9. Physical ports (0.5.1): drawn as squares in their domain's colour; connections have no
  // arrow; dragging from one physical port to another sends a physical Connect.
  {
  await p.evaluate(() => { window.__physv = true; window.__motor = false; });
  await p.click('.tabs > button:text-is("Model")');
  await p.evaluate(() => document.querySelector(".tabs .file").click());
  await p.click(".bs aside .back");
  const pv0 = fix.physview;
  const g0 = pv0.blocks.find(b => b.kind === "Gear");
  await p.mouse.click(5, 5);
  // Any edit refetches the diagram (now the physical one).
  const xb2 = await box(pid.name + " (");
  await p.mouse.click(xb2.x, xb2.y);
  await p.click('.ribbon button:has-text("Flip")');
  await p.waitForTimeout(400);
  check("physical ports are drawn as squares in their domain's colour", (await p.$$(".pport.dom-rotational")).length === pv0.blocks.reduce((a, b) => a + (b.phys?.length ?? 0), 0), String((await p.$$(".pport")).length));
  check("physical connections have no arrow", (await p.$$(".wline.pline")).length === pv0.wires.filter(w => w.phys).length && (await p.$$eval(".wline.pline", ls => ls.filter(l => l.getAttribute("marker-end")).length)) === 0);
  const pport = async (bid, k) => p.evaluate(([b, k]) => { const r = document.querySelectorAll(`.pport[data-pb="${b}"]`)[k].getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; }, [bid, k]);
  const jl = pv0.blocks.find(b => b.name === "Load inertia");
  const ppa = await pport(g0.id, 0), ppb = await pport(jl.id, 0);
  await p.mouse.move(ppa.x, ppa.y); await p.mouse.down(); await p.mouse.move(ppb.x, ppb.y, { steps: 5 }); await p.mouse.up();
  await p.waitForTimeout(200);
  const pc = (await p.evaluate(() => window.__calls)).filter(c => c[0] === "apply").pop();
  check("dragging between physical ports sends a physical connection", JSON.stringify(pc?.[1] ?? {}).includes('"phys":true'), JSON.stringify(pc));
  // 0.5.5 bug: a physical connection ending on a part's physical port 1 made its signal
  // input 1 look connected. Here the load's torque source loses its signal and gains a
  // physical connection to its port 1: its input arrow must show as open.
  const ld = pv0.blocks.find(b => b.name === "Load");
  await p.evaluate(([v, id]) => {
    const w = v.wires.filter(x => !(x.to[0] === id && !x.phys)).map(x => x.phys && x.from[0] === id ? { ...x, from: x.to, to: x.from } : x);
    window.__physv2 = { ...v, wires: w };
  }, [pv0, ld.id]);
  const gb = await box(g0.name + " (");
  await p.mouse.click(gb.x, gb.y);
  await p.click('.ribbon button:has-text("Flip")');
  await p.waitForTimeout(400);
  const openIn = await p.evaluate(id => { const r = document.querySelector(`.pport[data-pb="${id}"]`).parentElement; return r.querySelectorAll(".port.in.open").length; }, ld.id);
  check("a physical connection does not mark a signal input as connected", openIn === 1, String(openIn));
  await p.evaluate(() => { window.__physv2 = null; window.__physv = false; });
  }

  // 13c. Planned features (0.2.2): dimmed on their tab with the release; a greyed dialog; a switch hides them.
  await p.click('.tabs > button:text-is("Model")');
  await p.waitForTimeout(150);
  const pl = await p.$$('.ribbon .rb.planned');
  check("the planned features show their release", pl.length >= 1 && /\d+\.\d+/.test(await p.textContent('.ribbon .rb.planned .pv')), String(pl.length));
  await p.evaluate(() => document.querySelector(".ribbon .rb.planned").click());
  await p.waitForTimeout(200);
  check("a planned feature opens the dialog it will have, disabled", (await p.textContent(".dlg .pband")).includes("Available in") && (await p.$$(".dlg fieldset:not([disabled])")).length === 0);
  await p.click(".dlg .x");
  await p.click('.tabs > button:text-is("View")');
  await p.click(".plannedchk");
  await p.click('.tabs > button:text-is("Model")');
  await p.waitForTimeout(150);
  check("View › Planned features hides them", (await p.$$('.ribbon .rb.planned')).length === 0);
  await p.click('.tabs > button:text-is("View")');
  await p.click(".plannedchk");
  await p.click('.tabs > button:text-is("Model")');

  // 13d. Import Parameters (0.6.10): a preview first (nothing changes), applied only on Import.
  await p.evaluate(() => { window.__calls.length = 0; });
  await p.click('.ribbon button:has-text("Import Parameters")');
  await p.waitForTimeout(250);
  const rep = await p.textContent(".dlg .imprep").catch(() => "");
  const ipCalls = () => p.evaluate(() => JSON.stringify(window.__calls.filter(c => c[0] === "import_params").map(c => c[1])));
  check("Import Parameters previews first", rep.includes("motor_params.m") && rep.includes("1 to add, 1 to change, 1 already the same") && (await ipCalls()) === JSON.stringify([{ path: null, preview: true }]), rep);
  check("the preview shows each value, the formula and the value before", (await p.$$(".dlg table.impvars tbody tr")).length === 3 && rep.includes("= 2*pi*50") && rep.includes("314.159") && (await p.textContent(".dlg tr.changed")).includes("2"), rep);
  check("the preview lists the skipped lines with their numbers", (await p.$$(".dlg table.skipped tr")).length === 2 && rep.includes("if x > 1") && rep.includes("9"), rep);
  await p.click(".dlg footer .btn.pri");
  await p.waitForTimeout(200);
  const ipDone = await ipCalls();
  check("Import applies the same file", ipDone === JSON.stringify([{ path: null, preview: true }, { path: "C:\\models\\motor_params.m", preview: false }]) && (await p.$$(".dlg .imprep")).length === 0, ipDone);

  // 13d2. Model › Plant Loop (0.9.14): a snapshot's loops with what is unknown, then a draft of the
  // chosen loop with the same file; a refused snapshot lists every reason and opens nothing.
  await p.evaluate(() => { window.__calls.length = 0; });
  await p.click('.ribbon button:has-text("Plant Loop")');
  await p.waitForTimeout(250);
  const plp = await p.textContent(".dlg .plantprev").catch(() => "");
  check("Plant Loop previews the snapshot's loops and what the P&ID does not say", plp.includes("area730.dplant") && plp.includes("revision 3") && (await p.$$(".dlg table.plantloops tbody tr")).length === 2 && plp.includes("nothing a draft needs") && plp.includes("controller's action"), plp);
  await p.click(".dlg table.plantloops tbody tr:nth-child(2)");
  await p.click(".dlg footer .btn.pri");
  await p.waitForTimeout(200);
  const plc = await p.evaluate(() => JSON.stringify(window.__calls.filter(c => c[0] === "plant_open").map(c => c[1])));
  check("Create Draft builds the chosen loop from the same file", plc === JSON.stringify([{ path: null, key: null }, { path: "C:\\plant\\area730.dplant", key: "LIC-201" }]) && (await p.$$(".dlg .plantprev")).length === 0, plc);
  await p.evaluate(() => { window.__plantBad = true; });
  await p.click('.tabs > button:text-is("Model")');
  await p.click('.ribbon button:has-text("Plant Loop")');
  await p.waitForTimeout(250);
  check("a refused snapshot lists every reason", (await p.$$(".dlg ul.refused li")).length === 2 && (await p.textContent(".dlg ul.refused")).includes("hash does not match"));
  await p.click(".dlg header .x");
  await p.evaluate(() => { window.__plantBad = false; });
  // 0.9.15: a later snapshot of the open draft's plant lists its changes and updates the draft.
  await p.evaluate(() => { window.__plantDiff = true; window.__calls.length = 0; });
  await p.click('.ribbon button:has-text("Plant Loop")');
  await p.waitForTimeout(250);
  const pdf = await p.textContent(".dlg .plantdiff").catch(() => "");
  check("a later snapshot of the draft's plant lists what changed", pdf.includes("revision 3 → 4") && (await p.$$(".dlg ul.changes li")).length === 2 && pdf.includes("now reverse") && (await p.textContent(".dlg footer .btn.pri")).includes("Update Draft"), pdf);
  await p.click(".dlg footer .btn.pri");
  await p.waitForTimeout(200);
  const pup = await p.evaluate(() => JSON.stringify(window.__calls.filter(c => c[0] === "plant_open").map(c => c[1])));
  check("Update Draft applies the same snapshot to the open model", pup === JSON.stringify([{ path: null, key: null }, { path: "C:\\plant\\area730-r4.dplant", key: null, update: true }]), pup);
  await p.evaluate(() => { window.__plantDiff = false; });
  // 0.9.16: Propose to Schema saves the proposal and says what it holds.
  await p.click('.ribbon button:has-text("Propose to Schema")');
  await p.waitForTimeout(250);
  const ptoast = await p.textContent("#toast").catch(() => "");
  check("Propose to Schema saves the proposal and names what it proposes", ptoast.includes("LIC-201.dproposal") && ptoast.includes("Kp = 3") && ptoast.includes("action (Act = 1)"), ptoast);

  // 13e. The Results page lists the inputs of the run (0.6.11): every model variable, its value and where it came from.
  await p.evaluate(() => { window.__inSetup = true; });
  await p.keyboard.press("F5");
  await p.waitForTimeout(700);
  await p.click('.side button[title="Results"]');
  await p.waitForTimeout(200);
  const inRows = await p.$$eval(".tbl.inputs tbody tr", rs => rs.map(r => r.textContent));
  check("the Results page lists the inputs of the run", inRows.length === fix.state.vars.length && inRows.filter(t => t.endsWith("model")).length === inRows.length - 1 && inRows.some(t => t === "L0.25setup script") && (await p.textContent(".page")).includes("Inputs of this run"), JSON.stringify(inRows));
  // 0.6.11 bug: the row class "setup" picked up the setup panel's style and broke the table.
  const inDisp = await p.$$eval(".tbl.inputs tbody tr", rs => rs.map(r => getComputedStyle(r).display));
  check("every inputs row lays out as a table row, setup-script rows too", inDisp.every(d => d === "table-row"), JSON.stringify(inDisp));
  await p.evaluate(() => { window.__inSetup = false; });
  await p.click('.side button[title="Diagram"]');

  // 13f. Simulate › Studies (0.8.5): build a study, run it, open a failing case at its failure.
  await p.click('.tabs > button:text-is("Simulate")');
  await p.waitForTimeout(100);
  check("Studies is a working button, no longer a planned one", (await p.$$('.ribbon .rb.planned:has-text("Studies")')).length === 0 && (await p.$$('.ribbon button.rb.big:has-text("Studies")')).length === 1);
  await p.click('.ribbon button.rb.big:has-text("Studies")');
  await p.waitForTimeout(200);
  check("the Studies page lists the example studies", (await p.$$(".dlg .exstudy")).length === 2);
  await p.click('.dlg .exstudy:has-text("Induction")');
  await p.waitForTimeout(200);
  check("an example study opens with its cases, not saved yet", (await p.$$(".dlg .tbl.cases tbody tr")).length === 2 && (await p.textContent(".dlg .studybar")).includes("not saved yet") && (await p.textContent(".dlg .studybar")).includes("example:imdol"));
  await p.click('.dlg footer .btn:text-is("New")');
  await p.waitForTimeout(200);
  check("New makes a study of the open model with one case", (await p.$$(".dlg .tbl.cases tbody tr")).length === 1 && (await p.textContent(".dlg .studybar")).includes("model motor.dsim"));
  const inside = await p.evaluate(() => { const d = document.querySelector(".dlg").getBoundingClientRect(); return [".addcase", ".addcheck"].every(q => { const b = document.querySelector(".dlg " + q).getBoundingClientRect(); return b.left >= d.left && b.right <= d.right && b.top >= d.top && b.bottom <= d.bottom; }); });
  check("the case and check buttons sit inside the Studies page", inside);
  await p.click(".dlg .addcase");
  await p.waitForTimeout(100);
  await p.fill(".dlg .tbl.cases tbody tr:nth-child(2) input.cset", "J = 0.03, Kp = Ki/2");
  await p.press(".dlg .tbl.cases tbody tr:nth-child(2) input.cset", "Tab");
  await p.selectOption(".dlg .tbl.cases tbody tr:nth-child(2) select", "base");
  await p.click(".dlg .tbl.cases tbody tr:nth-child(1)");
  await p.click(".dlg .addcheck");
  await p.waitForTimeout(100);
  await p.fill(".dlg .tbl.checks tbody tr:nth-child(1) input.kmax", "5");
  await p.press(".dlg .tbl.checks tbody tr:nth-child(1) input.kmax", "Tab");
  await p.click('.dlg .dtabs button:text-is("Inputs")');
  await p.waitForTimeout(100);
  await p.selectOption(".dlg .tbl.sinputs tbody tr:nth-child(1) select.isrc", "measured");
  await p.fill(".dlg .tbl.sinputs tbody tr:nth-child(1) td:last-child input", "bench test");
  await p.press(".dlg .tbl.sinputs tbody tr:nth-child(1) td:last-child input", "Tab");
  await p.click('.dlg .dtabs button:text-is("Study file")');
  await p.waitForTimeout(100);
  const stx = JSON.parse(await p.inputValue(".dlg textarea.studytext"));
  const c2 = stx.cases[1];
  check("the tables edit the study file: values, start, checks, sources", c2.set.J === 0.03 && c2.set.Kp === "Ki/2" && c2.from === "base" && stx.cases[0].checks[0].max === 5 && stx.cases[0].checks[0].kind === "peak" && !!stx.cases[0].checks[0].signal && stx.inputs.R.source === "measured" && stx.inputs.R.ref === "bench test", JSON.stringify(stx));
  await p.evaluate(() => { window.__calls.length = 0; });
  await p.click(".dlg .runall");
  await p.waitForTimeout(300);
  const sent = await p.evaluate(() => JSON.parse(window.__studyText));
  check("Run all sends the edited study to the engine", sent.cases.length === 2 && sent.inputs.R.source === "measured");
  const grid = await p.$$eval(".dlg .tbl.sgrid tbody tr", rs => rs.map(r => r.textContent));
  const vtext = await p.textContent(".dlg .verdict");
  check("the results show the verdict and every check with its value and limit", vtext.includes("Fail") && vtext.includes("1 passed, 2 failed") && grid.length === 3 && grid[1].includes("DC motor/i · peak") && grid[1].includes("≤ 5 A") && grid[1].includes("Fail") && grid[0].includes("Pass"), JSON.stringify(grid));
  check("the results say the open model ran", vtext.includes("unsaved changes"));
  // Global classes (.row, .grid) once broke this page's layout: every table here lays out as a table,
  // its header over its columns.
  const slay = await p.evaluate(() => [...document.querySelectorAll(".dlg .studyp table")].map(t => {
    const th = t.querySelector("thead th:last-child"), td = t.querySelector("tbody tr td:last-child");
    return getComputedStyle(t).display === "table" && (!th || !td || Math.abs(th.getBoundingClientRect().right - td.getBoundingClientRect().right) < 2);
  }));
  check("the Studies tables lay out as tables, headers over their columns", slay.length > 0 && slay.every(Boolean), JSON.stringify(slay));
  // The report (0.8.6): the engine's page in a frame, with Print and Save.
  await p.click(".dlg .verdict .report");
  await p.waitForTimeout(400);
  const srep = await p.frameLocator("iframe.report").locator("body").textContent();
  check("Report shows the engine's page: verdict, checks and plots", srep.includes("1 check(s) passed, 2 failed") && srep.includes("Where the values came from") && (await p.frameLocator("iframe.report").locator("svg.plot").count()) >= 2, srep.slice(0, 200));
  await p.click(".dlg .saverep");
  await p.waitForTimeout(200);
  check("Save as Web Page saves it and says where", (await p.evaluate(() => window.__calls.some(c => c[0] === "study_report" && c[1].save === true))) && (await p.textContent("#toast")).includes("report.html"));
  await p.locator('.dlg footer .btn:text-is("Close")').last().click();
  await p.waitForTimeout(150);
  await p.click(".dlg .tbl.sgrid tbody tr:nth-child(2)");
  await p.waitForTimeout(500);
  const sshow = await p.evaluate(() => window.__calls.filter(c => ["study_show", "study_envelope"].includes(c[0])).map(c => c[0] + ":" + c[1].case + ":" + (c[1].signal ?? "")));
  check("a failing check opens its case in the scopes with the baseline band", sshow.includes("study_show:base:") && sshow.includes("study_envelope:base:DC motor/i"), JSON.stringify(sshow));
  check("opening a case closes the Studies page and shows the scopes", (await p.$$(".dlg .studybar")).length === 0 && !!(await p.$(".scope")));
  check("the scope puts cursor A at the first failure", (await p.$$(".scope .cursbtn.on")).length >= 1, String((await p.$$(".scope .cursbtn")).length));
  await p.keyboard.press("Control+k");
  await p.keyboard.type("cases with checks");
  await p.waitForTimeout(100);
  check("Tell Me finds the Studies page", (await p.textContent(".pal")).includes("Run cases with checks"));
  await p.keyboard.press("Escape");
  await p.click('.tabs > button:text-is("Model")');

  // 13j. Model Check (0.9.2): rates written on blocks, sizes on wires, the rates in Issues.
  await p.evaluate(() => { window.__rates92 = true; });
  await p.click('.tabs > button:text-is("Simulate")');
  await p.click('.ribbon button.rb.big:has-text("Model Check")');
  await p.waitForTimeout(400);
  const ipage = await p.textContent(".page");
  check("Model Check opens Issues with the rates and the blocks fed by several rates", ipage.includes("Rates") && ipage.includes("every 1 ms") && ipage.includes("fed by several rates"), ipage.slice(0, 300));
  await p.click('nav.side button[data-k="model"]');
  await p.click('.tabs > button:text-is("Model")');
  await p.waitForTimeout(300);
  const brate = await p.$$eval(".blk .brate", ts => ts.map(t => t.textContent));
  const wsz = await p.$$eval(".wsize text", ts => ts.map(t => t.textContent));
  check("the diagram shows the rate above a discrete block and the size on its wire", brate.includes("1 ms") && wsz.includes("3"), JSON.stringify([brate, wsz]));
  check("Model Check is a working button, no longer planned", !(await p.$('.ribbon .rb.planned:has-text("Model Check")')));
  await p.evaluate(() => { window.__rates92 = false; });

  // 13i. The run report (0.9.1): the engine's report of the last run; an event opens the scopes.
  await p.click('.tabs > button:text-is("Results")');
  await p.waitForTimeout(100);
  await p.click('.ribbon button.rb.big:has-text("Run Report")');
  await p.waitForTimeout(250);
  const rr = await p.textContent(".dlg .runrep");
  check("Run Report shows the solver, the steps and the events", rr.includes("rk45") && rr.includes("accepted") && rr.includes("Relay") && rr.includes("Event search") && rr.includes("switching function") && (await p.$$(".dlg .rtl tbody tr")).length > 0, rr.slice(0, 200));
  const rows = (await p.$$(".dlg .rtl tbody tr")).length;
  await p.click(".dlg .rby tbody tr:first-child button");
  await p.waitForTimeout(100);
  check("Only these keeps one block's events", (await p.$$(".dlg .rtl tbody tr")).length > 0 && (await p.$$(".dlg .rtl tbody tr")).length <= rows);
  // The manifest (0.9.9): what the run used, and Save Manifest.
  await p.click(".dlg .rman summary");
  await p.waitForTimeout(100);
  const man = await p.textContent(".dlg .rman");
  check("Run Report lists what the run used: engine, model hash, live changes", man.includes("Datum Sim") && man.includes("Model") && man.includes("Live changes"), man.slice(0, 200));
  await p.evaluate(() => { window.__calls.length = 0; });
  await p.click(".dlg .saveman");
  await p.waitForTimeout(200);
  check("Save Manifest writes it as JSON", await p.evaluate(() => window.__calls.some(c => c[0] === "save_file" && c[1].name.endsWith(".json") && JSON.parse(c[1].data).model_sha256.length === 64)));
  await p.click(".dlg .rtl tbody tr:first-child");
  await p.waitForTimeout(300);
  check("an event opens the scopes", !(await p.$(".dlg .runrep")) && !!(await p.$(".scope")));
  await p.click('.tabs > button:text-is("Model")');
  await p.waitForTimeout(100);

  // 13h. A damaged file says what was repaired when it opens (0.8.10), never silently.
  await p.evaluate(() => { window.__repaired = true; });
  await p.keyboard.press("Control+o");
  await p.waitForTimeout(300);
  check("opening a repaired file says what was repaired", ((await p.textContent("#toast").catch(() => "")) ?? "").includes("run times (5 to 1 s) were not valid"));
  await p.evaluate(() => { window.__repaired = false; });

  // 13g. Trust (0.8.9): a model from a file with Python runs none of it until trusted.
  await p.evaluate(() => { window.__untrusted = true; window.__calls.length = 0; });
  await p.keyboard.press("Control+o");
  await p.waitForTimeout(300);
  const tb = await p.$(".trustbar");
  check("an opened model with Python shows the trust bar, naming its code", !!tb && (await tb.textContent()).includes("setup script 'Setup'") && (await tb.textContent()).includes("Python block 'P'"));
  await p.click(".trustbar .showcode");
  await p.waitForTimeout(200);
  const codes = await p.$$eval(".dlg pre.trustcode", ps => ps.map(x => x.textContent));
  check("Show Code shows every piece of Python, with its text", codes.length === 2 && codes[0].includes("import os"), JSON.stringify(codes));
  await p.keyboard.press("Escape");
  await p.waitForTimeout(150);
  await p.click(".trustbar .trustbtn");
  await p.waitForTimeout(200);
  check("Trust This Model trusts it and the bar goes", (await p.evaluate(() => window.__calls.some(c => c[0] === "trust_model"))) && !(await p.$(".trustbar")));
  await p.evaluate(() => { window.__untrusted = false; });
  // A study whose model is not trusted: the page offers to trust it by its hash, then runs.
  await p.click('.tabs > button:text-is("Simulate")');
  await p.click('.ribbon button.rb.big:has-text("Studies")');
  await p.waitForTimeout(200);
  await p.click('.dlg footer .btn:text-is("New")');
  await p.waitForTimeout(150);
  await p.evaluate(() => { window.__studyTrust = true; window.__calls.length = 0; });
  await p.click(".dlg .runall");
  await p.waitForTimeout(300);
  const ask = await p.$(".dlg p.trustask");
  check("a study's untrusted model asks to be trusted, naming its code", !!ask && (await ask.textContent()).includes("setup script 'Setup'") && !(await ask.textContent()).includes("[trust:"));
  await p.locator('.dlg footer .btn:text-is("Trust and Run")').last().click();
  await p.waitForTimeout(400);
  const tc = await p.evaluate(() => window.__calls.filter(c => ["trust_hash", "study_run"].includes(c[0])).map(c => c[0] + (c[1].sha ? ":" + c[1].sha.length : "")));
  check("Trust and Run trusts the hash and runs again", JSON.stringify(tc) === JSON.stringify(["study_run", "trust_hash:64", "study_run"]) && (await p.textContent(".dlg .verdict")).includes("1 passed"), JSON.stringify(tc));
  for (let i = 0; i < 4 && (await p.$(".dlg header .x")); i++) { await p.locator(".dlg header .x").last().click(); await p.waitForTimeout(150); }
  await p.click('.tabs > button:text-is("Model")');

  // 13k. Live tuning while running (0.9.11 bug: the panel read a stale "running" flag, so a slider
  // moved during a run sent nothing).
  await p.click('.tabs > button:text-is("Simulate")');
  if (!(await p.$(".livepanel"))) await p.click('.ribbon button:has-text("Live Tuning")');
  await p.evaluate(() => { window.__tuneKp = true; });
  await p.selectOption(".laddvar", "Kp").catch(() => {});
  await p.waitForTimeout(200);
  await p.evaluate(() => { window.__longRun = true; window.__calls.length = 0; });
  await p.keyboard.press("F5");
  await p.waitForTimeout(300);
  check("while the model runs, the Live panel says changes apply at once", (await p.textContent(".livepanel header")).includes("running: changes apply at once"));
  await p.evaluate(() => { const r = document.querySelector(".livepanel .lslider"); r.value = "150"; r.dispatchEvent(new Event("input", { bubbles: true })); });
  await p.waitForTimeout(200);
  check("moving a slider while running sends the new value", await p.evaluate(() => window.__calls.some(c => c[0] === "live_set" && c[1].name === "Kp" && c[1].value === 150)));
  await p.evaluate(() => { window.__longRun = false; window.__tuneKp = false; window.__emit("sim-done", { gen: window.__gen, ok: true, error: null, issues: [], stats: window.__f?.results?.stats ?? { steps: 1, rejected: 0, fevals: 1, zc_checks: 0, events: 0, stopped: false, ms: 1, max_h: 0, nzc: 0 }, truncated: false, files: [] }); });
  await p.waitForTimeout(300);
  await p.click('.tabs > button:text-is("Model")');

  // 14. Every view and File page opens without errors.
  for (const v of ["Variables", "Scopes", "Results", "Issues", "Diagram"]) { await p.click(`.side button[title="${v}"]`); await p.waitForTimeout(150); }
  for (const k of ["print", "options", "roadmap", "about", "home"]) { await p.evaluate(() => document.querySelector(".tabs .file").click()); await p.waitForTimeout(100); await p.click(`.bs aside button:has-text("${{ print: "Print", options: "Options", roadmap: "Roadmap", about: "Updates", home: "Home" }[k]}")`); await p.waitForTimeout(200); if (k === "roadmap") { const t = await p.textContent(".bsmain"); check("roadmap lists the planned releases and every planned feature", t.includes("Feature by feature")); check("roadmap runs to 1.0, with the modules on the way (0.7.8)", t.includes("Validated and documented") && t.includes("Signal processing module") && t.includes("State Machine")); } }
  await p.click(".bs aside .back");
  for (let i = 0; i < 3 && (await p.evaluate(() => document.documentElement.dataset.theme)) !== "dark"; i++) await p.click(".theme");
  check("theme switches to dark", (await p.evaluate(() => document.documentElement.dataset.theme)) === "dark");
  check("every view opens without errors", errors.length === 0, errors.join(" | "));

  await b.close(); srv.close();
  console.log(failed ? `\n${failed} check(s) failed` : "\nall UI checks passed");
  process.exit(failed ? 1 : 0);
})();
