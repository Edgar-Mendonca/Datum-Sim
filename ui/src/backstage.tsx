// File (backstage): home with examples and recent models, export, print, options, roadmap, updates.
import { For, Show, createSignal, createResource, onMount, JSX } from "solid-js";
import { PAPERS, PrintPage } from "./print";
import { RoadmapPage } from "./roadmap";
import { Options, Out, Example, listen, invoke } from "./api";
import { backstage, setBackstage, call, loadOut, out, setOut, opts, setOpts, toast, setThemeRaw, applyTheme, results, setBottom } from "./store";
import { OKABE } from "./scope";
import thumbs from "./thumbs.json";
import { C } from "./cmds";
import * as D from "./dialogs";
import { Icon, Text, Pick, Check } from "./ui";
import { SOLVERS } from "./panels";

type Info = { current: string; latest: string | null; beta: boolean; available: boolean; notes: string; published: string; url: string | null; sums: string | null; size: number; page: string };
export const [update, setUpdate] = createSignal<Info | null>(null);
export const [checking, setChecking] = createSignal(false), [checkedAt, setCheckedAt] = createSignal("");
export const checkUpdate = async (quiet: boolean) => {
  setChecking(true);
  try { setUpdate(await invoke<Info>("check_update")); setCheckedAt(new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })); if (!quiet) toast(update()?.available ? `Version ${update()!.latest} is available.` : "You have the latest version.", true); }
  catch (e) { if (!quiet) toast(`Could not check for updates: ${e}`); }
  finally { setChecking(false); }
};
const GH = "https://github.com/Edgar-Mendonca/Datum-Sim";
export const GitHubLinks = () => (
  <div class="ghlinks">
    <For each={[["", "GitHub", "The project and its code"], ["/releases", "Releases", "Every version and its change log"], ["/issues/new", "Report an issue", "Tell us about a bug or an idea"]]}>{([path, l, t]) =>
      <button class="btn" title={t} onClick={() => call("open_url", { url: GH + path })}><svg class="ic"><use href={path === "/issues/new" ? "#i-bug" : path ? "#i-tag" : "#i-github"} /></svg>{l}</button>}</For>
  </div>
);
const md = (s: string) => s.split("\n").map(l => {
  const e = l.replace(/[&<>]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;" })[c]!).replace(/\*\*(.+?)\*\*/g, "<b>$1</b>").replace(/`(.+?)`/g, "<code>$1</code>");
  // Items indented under an item (0.7.6) are sub-items, not paragraphs starting with "-".
  return l.startsWith("## ") ? `<h3>${e.slice(3)}</h3>` : l.startsWith("- ") ? `<li>${e.slice(2)}</li>` : /^\s+- /.test(l) ? `<li class="sub">${e.trim().slice(2)}</li>` : e.trim() ? `<p>${e}</p>` : "";
}).join("");

/** A picture of a result: up to two series on a uniform time grid, with light axes (0.6.7). */
export type Thumb = { t0: number; t1: number; y: number[][] };
const fmt = (v: number) => { const a = Math.abs(v); return a === 0 ? "0" : a >= 1000 || a < 0.01 ? v.toExponential(1).replace("e+", "e") : String(+v.toPrecision(3)); };
export const Spark = (p: { th: Thumb; w?: number; h?: number; axes?: boolean }) => {
  const W = p.w ?? 200, H = p.h ?? 96, ax = p.axes ?? true;
  const [l, r, t, b] = ax ? [34, 6, 6, 13] : [2, 2, 3, 3];
  const all = p.th.y.flat().filter(Number.isFinite);
  let lo = Math.min(...all), hi = Math.max(...all);
  if (!(hi - lo > 1e-12)) { hi += 1; lo -= 1; }
  const m = (hi - lo) * 0.08, y0 = lo - m, y1 = hi + m;
  const X = (i: number, n: number) => l + (i / (n - 1)) * (W - l - r), Y = (v: number) => t + ((y1 - v) / (y1 - y0)) * (H - t - b);
  return (
    <svg viewBox={`0 0 ${W} ${H}`} class="spark" preserveAspectRatio="none">
      <Show when={ax}>
        <path d={`M${l} ${t}V${H - b}H${W - r}`} class="sax" />
        <text x={l - 4} y={t + 7} text-anchor="end" class="stk">{fmt(hi)}</text>
        <text x={l - 4} y={H - b} text-anchor="end" class="stk">{fmt(lo)}</text>
        <text x={l} y={H - 2} class="stk">{fmt(p.th.t0)}</text>
        <text x={W - r} y={H - 2} text-anchor="end" class="stk">{fmt(p.th.t1)} s</text>
      </Show>
      <For each={p.th.y}>{(s, k) => <polyline points={s.map((v, i) => `${X(i, s.length).toFixed(1)},${Y(v).toFixed(1)}`).join(" ")} fill="none" stroke={OKABE[k() % OKABE.length]} stroke-width="1.5" stroke-linejoin="round" vector-effect="non-scaling-stroke" />}</For>
    </svg>
  );
};
const THUMBS = thumbs as unknown as Record<string, Thumb>;

/** Pictures of the last run of each saved model, for Recent (kept in this window's storage). */
const RECENT_KEY = "datumsim.recent.thumbs.v1";
export const recentThumbs = (): Record<string, Thumb> => { try { return JSON.parse(localStorage.getItem(RECENT_KEY) ?? "{}"); } catch { return {}; } };
export const keepRecentThumb = (path: string, th: Thumb) => {
  try { const all = recentThumbs(); delete all[path]; const keys = Object.keys(all).slice(-19); const keep: Record<string, Thumb> = {}; keys.forEach(k => keep[k] = all[k]); keep[path] = th; localStorage.setItem(RECENT_KEY, JSON.stringify(keep)); } catch { /* private window */ }
};

/** Drawn pictures for the New tiles. */
const NewArt = (p: { k: string }) => {
  const box = (x: number, y: number, w: number, h: number, c = "o") => <rect x={x} y={y} width={w} height={h} rx="3" class={`na na-${c}`} />;
  const ln = (d: string, c = "ink", w = 1.5) => <path d={d} class={`nl nl-${c}`} stroke-width={w} />;
  const art: Record<string, () => any> = {
    blank: () => <rect x="62" y="14" width="76" height="68" class="na-dash" />,
    loop: () => <>{box(18, 34, 30, 22, "w")}<circle cx="72" cy="45" r="9" class="na-w" />{box(96, 34, 34, 22)}{box(150, 34, 34, 22, "b")}{ln("M48 45h15M81 45h15M130 45h20M184 45h8v30H72V54")}<text x="113" y="49" class="nt">PID</text></>,
    motor: () => <>{box(20, 32, 40, 28)}<circle cx="118" cy="46" r="20" class="na-b" />{ln("M60 46h38M138 46h40", "ink", 2)}<text x="40" y="50" class="nt">PI</text><text x="118" y="50" class="nt nt-b">M</text></>,
    circuit: () => <>{ln("M30 70V24h40", "b", 1.8)}{ln("M70 24l5-7 6 14 6-14 6 14 6-14 5 7h20", "b", 1.8)}{ln("M130 24h30v18M150 42h20M150 48h20M160 48v22H30", "b", 1.8)}<circle cx="30" cy="46" r="9" class="na-w nb" />{ln("M26 46h8M30 42v8", "b", 1.4)}</>,
    mech: () => <>{box(40, 30, 34, 32, "s")}{ln("M74 46h12l4-8 6 16 6-16 6 16 6-16 4 8h12", "s", 1.6)}{box(128, 30, 40, 32, "g")}{ln("M20 80h160", "s", 1)}</>,
    robot: () => <>{ln("M60 84h50", "ink", 3)}{ln("M85 84V58l34-22 30 16", "b", 5)}<circle cx="85" cy="58" r="5" class="na-o" /><circle cx="119" cy="36" r="5" class="na-o" />{ln("M149 52l8 6M149 52l4-9", "ink", 2)}</>,
    script: () => <><rect x="44" y="14" width="112" height="68" rx="4" class="na-term" /><text x="56" y="36" class="ncode">&gt;&gt;&gt; m.add("PID")</text><text x="56" y="52" class="ncode">&gt;&gt;&gt; m.connect(…)</text><text x="56" y="68" class="ncode ny">&gt;&gt;&gt; m.run()</text></>,
    open: () => <path d="M60 26h28l8 8h46v44H60z" class="na-a" />,
    mission: () => <>{ln("M40 78V20h120v58z", "s", 1.2)}{ln("M40 78V30q0-12 12-12h96q12 0 12 12v36q0 12-12 12H52", "b", 2)}
      {[[40, 20], [160, 20], [160, 78], [40, 78]].map(([x, y]) => <circle cx={x} cy={y} r="3.5" class="na-o" />)}
      {ln("M90 18h22", "b", 3.2)}{ln("M104 9l-3 9 3 9", "b", 2.4)}{ln("M92 14v8", "b", 2)}</>,
  };
  return <svg viewBox="0 0 200 96" class="newart">{art[p.k]()}</svg>;
};

/** The New row: drawn tiles for a blank model, five starter models, a script, and Open. */
const NEW: [string, string, string, () => void][] = [
  ["blank", "Blank model", "An empty diagram: add blocks from the Library or with Add Block.", () => C.newModel(null)],
  ["loop", "Control loop", "A set point, a PID and a plant, with a scope: change the plant and tune.", () => C.newModel("new-loop")],
  ["motor", "Motor drive", "A DC motor with its speed loop; pick a typical rating or another motor.", () => C.newModel("new-drive")],
  ["circuit", "Circuit", "A source, a resistor and a capacitor with ground, as physical parts.", () => C.newModel("new-circuit")],
  ["mech", "Mechanism", "A mass on a spring and a damper pushed by a force, with a sensor.", () => C.newModel("new-mech")],
  ["robot", "Robot arm", "A two-link arm following a trajectory under a controller, with its view.", () => C.newModel("new-robot")],
  ["script", "From a script", "An empty model with the Python console open, to build it in code.", () => C.newModel(null).then(() => setBottom("console"))],
  ["open", "Open…", "A .dsim model from your computer, or one of the recent ones below.", () => C.open()],
];

/** Examples by topic and, within each, by kind (0.6.7). An example not listed goes under More. */
const TOPICS = ["Getting started", "Motors and drives", "Robotics", "Flight", "Physical parts"];
const GROUPS: Record<string, [string, string[]][]> = {
  "Getting started": [["First models", ["msd", "tank", "cruise", "thermostat"]], ["Subsystems and scripting", ["masked", "scripting"]]],
  "Motors and drives": [["DC machines", ["dcmotor", "dcpos", "dcseries", "dcdigital"]], ["AC machines", ["pmsm", "imdol", "imvf", "syncmotor", "bldc", "stepper", "srm", "imsat"]], ["Drives and inverters", ["pmsmfoc", "pmsmdigital", "drivethermal", "harmonics"]]],
  "Robotics": [["Robot arms", ["robotarm", "pick6", "pick7", "arm6swing"]]],
  "Flight": [["The Datum Trainer", ["glide", "trainercruise", "autopilot", "mission"]]],
  "Physical parts": [["Mechanics", ["gearbox", "robotjoint"]], ["Circuits", ["buck", "hbridge"]], ["Heat and fluids", ["motorheat", "press"]]],
};
const groupsOf = (tp: string, list: Example[]): [string, Example[]][] => {
  const named = (GROUPS[tp] ?? []).map(([g, ids]) => [g, ids.map(id => list.find(e => e.id === id)).filter((e): e is Example => !!e)] as [string, Example[]]);
  const listed = new Set((GROUPS[tp] ?? []).flatMap(g => g[1]));
  const rest = list.filter(e => !listed.has(e.id));
  return [...named, ...(rest.length ? [["More", rest] as [string, Example[]]] : [])].filter(g => g[1].length);
};
const [topic, setTopic] = createSignal("All");

const Home = () => {
  const [ex] = createResource(() => call<Example[]>("examples_list"));
  const [recent] = createResource(() => call<{ path: string; name: string; modified: string }[]>("recent"));
  const [q, setQ] = createSignal("");
  const rth = recentThumbs();
  const exs = () => (ex() ?? []).filter(e => e.id !== "blank");
  const hit = (e: Example) => { const s = q().trim().toLowerCase(); return !s || e.name.toLowerCase().includes(s) || e.what.toLowerCase().includes(s); };
  return (
    <div class="home">
      <div>
        <h1>Good {new Date().getHours() < 12 ? "morning" : new Date().getHours() < 18 ? "afternoon" : "evening"}</h1>
        <h2>New</h2>
        <div class="tiles four">
          <For each={NEW}>{([k, name, what, go]) => <button class="tile new" data-new={k} onClick={go}><div class="pic"><NewArt k={k} /></div><b>{name}</b><span>{what}</span></button>}</For>
        </div>
        <h2>Showcase</h2>
        <button class="tile new showcase" data-new="mission" onClick={() => C.newModel("mission")}><div class="pic"><NewArt k="mission" /></div>
          <div><b>Mission: a circuit from a script</b><span>The Datum Trainer, an invented light plane, flies a circuit that a Python setup script builds, under an autopilot you can open, through turbulence, on noisy sensors. A study script compares masses and centres of gravity.</span></div></button>
        <h2>Recent</h2>
        <div class="recent">
          <For each={recent() ?? []} fallback={<p class="muted rnone">Models you open or save appear here, with a picture of their last run.</p>}>{r =>
            <button class="rrow" onClick={() => loadOut("open", { path: r.path })} title={r.path}>
              <div class="rpic"><Show when={rth[r.path]} fallback={<Icon n="diagram" size={20} />}><Spark th={rth[r.path]} w={64} h={34} axes={false} /></Show></div>
              <div class="rt"><b>{r.name}</b><span class="mono">{r.path}</span></div><span class="rd">{r.modified}</span>
            </button>}</For>
        </div>
        <h2>Examples <small>{exs().length} ready-made models, each shown with its result</small></h2>
        <div class="exchips">
          <For each={["All", ...TOPICS]}>{c => <button class="exchip" classList={{ on: topic() === c }} onClick={() => setTopic(c)}>{c}<small>{c === "All" ? exs().length : exs().filter(x => x.topic === c).length}</small></button>}</For>
          <label class="exq"><Icon n="search" /><input placeholder="Search examples" value={q()} onInput={e => setQ(e.currentTarget.value)} /></label>
        </div>
        <For each={TOPICS.filter(tp => topic() === "All" || topic() === tp)}>{tp => (
          <Show when={exs().some(x => x.topic === tp && hit(x))}>
            <h3 class="topic">{tp}</h3>
            <For each={groupsOf(tp, exs().filter(x => x.topic === tp && hit(x)))}>{([g, list]) => <>
              <h4 class="exgroup">{g}</h4>
              <div class="tiles four">
                <For each={list}>{t => <button class="tile ex" onClick={() => C.newModel(t.id)}><div class="pic"><Show when={THUMBS[t.id]} fallback={<Icon n="diagram" />}><Spark th={THUMBS[t.id]} /></Show></div><b>{t.name}</b><span>{t.what}</span></button>}</For>
              </div>
            </>}</For>
          </Show>
        )}</For>
        <Show when={q() && !exs().some(hit)}><p class="muted">No example matches “{q()}”.</p></Show>
      </div>
      <UpdateCard />
    </div>
  );
};

const UpdateCard = () => {
  const [pct, setPct] = createSignal<number | null>(null);
  const [ver] = createResource(() => call<string>("version"));
  onMount(() => { listen("update-progress", (p: number) => setPct(p)); if (!update()) checkUpdate(true); });
  const install = async () => { const u = update(); if (!u?.url) return; setPct(0); await call("install_update", { url: u.url, sums: u.sums }); setPct(null); };
  return (
    <div class="card">
      <div class="brand"><img src="logo.svg" alt="" /><div><b>Datum Sim</b><span class="muted">Version {ver()}{opts().beta ? " · beta channel" : ""}</span></div></div>
      <Show when={update()} fallback={<><span class="pill">{checking() ? "Checking for updates…" : "Not checked yet"}</span><button class="btn wide" disabled={checking()} onClick={() => checkUpdate(false)}>{checking() ? <><i class="spin" /> Checking…</> : "Check for updates"}</button><GitHubLinks /></>}>{u => <>
        <Show when={u().available} fallback={<span class="pill ok">You have the latest version</span>}><span class="pill warn">Version {u().latest}{u().beta ? " (beta)" : ""} is ready</span></Show>
        <Show when={u().available && u().url}><button class="btn pri wide" disabled={pct() !== null} onClick={install}>{pct() === null ? `Update now (${Math.round(u().size / 1048576)} MB)` : `Downloading… ${pct()}%`}</button></Show>
        <Show when={pct() !== null}><div class="prog"><i style={{ width: `${pct()}%` }} /></div></Show>
        <button class="btn wide" disabled={checking()} onClick={() => checkUpdate(false)}>{checking() ? <><i class="spin" /> Checking…</> : "Check again"}</button>
        <Show when={checkedAt() && !checking()}><span class="muted small">Checked at {checkedAt()}</span></Show>
        <GitHubLinks />
        <div class="notes"><h4>What's new{u().latest ? ` in ${u().latest}` : ""}</h4><div innerHTML={md(u().notes || "Release notes will appear here.")} /></div>
      </>}</Show>
    </div>
  );
};

const Export = () => (
  <div><h1>Export</h1>
    <div class="tiles">
      <button class="tile" onClick={() => C.exportCsv()} disabled={!results()}><div class="pic"><svg class="ic"><use href="#i-csv" /></svg><small>.csv</small></div><b>Results as CSV</b><span>Time and every logged signal, for any spreadsheet.</span></button>
      <button class="tile" onClick={C.toPlot} disabled={!results()}><div class="pic"><svg class="ic"><use href="#i-plot" /></svg></div><b>Send to Datum Plot</b><span>The results as a CSV Datum Plot opens, to analyse and make publication graphs.</span></button>
      <button class="tile" onClick={() => setBackstage("print")}><div class="pic"><svg class="ic"><use href="#i-print" /></svg></div><b>Print or save as PDF</b><span>The diagram, the scopes and a results report.</span></button>
      <button class="tile" disabled><div class="pic"><svg class="ic"><use href="#i-export" /></svg><small>0.5</small></div><b>FMU</b><span>Export the model for other simulation tools (FMI standard). Planned for 0.5.</span></button>
    </div>
    <Show when={!results()}><p class="muted">Run the model to export its results.</p></Show>
  </div>
);

const Opt = (p: { l: string; hint?: string; children: JSX.Element }) => <div class="opt"><div><b>{p.l}</b>{p.hint && <small>{p.hint}</small>}</div><div class="ctl">{p.children}</div></div>;
const Sec = (p: { t: string; about: string; children: JSX.Element }) => <section class="osec"><h3>{p.t}</h3><p class="muted">{p.about}</p>{p.children}</section>;

const OptionsPage = () => {
  const [o, setO] = createSignal<Options>({ ...opts() });
  const save = async () => { const r = await call<Out>("set_options", { opts: o() }); if (r) { setOpts(o()); setOut(r); toast("Options saved.", true); } };
  const put = <K extends keyof Options>(k: K, v: Options[K]) => setO({ ...o(), [k]: v });
  return (
    <div class="options"><h1>Options</h1>
      <p class="muted">Settings for Datum Sim on this computer. Defaults for new models apply when a model is created; the run settings of an open model are in Simulate.</p>
      <Sec t="General" about="How the window looks.">
        <Opt l="Theme" hint="Auto follows the Windows light or dark setting."><Pick value={o().theme || "auto"} set={v => { put("theme", v); setThemeRaw(v); applyTheme(); }} options={[["auto", "Auto (follow Windows)"], ["light", "Light"], ["dark", "Dark"]]} /></Opt>
        <Opt l="Diagram grid" hint="Dots on the diagram, and blocks snapping to them while dragging."><span class="inline"><Check label="Show the grid" value={o().grid} set={v => put("grid", v)} /><Check label="Snap to the grid" value={o().snap} set={v => put("snap", v)} /></span></Opt>
      </Sec>
      <Sec t="Start-up and saving" about="What happens when Datum Sim starts, and how your work is protected.">
        <Opt l="When Datum Sim starts" hint="Show the File page, or reopen the model you used last."><Pick value={o().openLast ? "last" : "home"} set={v => put("openLast", v === "last")} options={[["home", "Show the File page"], ["last", "Reopen the last model"]]} /></Opt>
        <Opt l="Recovery copy every" hint="A copy is kept while you work, so a crash or power cut loses little. 0 turns it off."><span class="inline"><input type="number" min="0" style={{ width: "70px" }} value={o().autosave} onChange={e => put("autosave", +e.currentTarget.value)} /> minutes</span></Opt>
      </Sec>
      <Sec t="New models" about="Defaults given to every new model. Each model keeps its own settings afterwards.">
        <Opt l="Solver" hint="Variable step suits most models; Stiff is for very fast and very slow parts together."><Pick value={o().solver} set={v => put("solver", v)} options={SOLVERS} /></Opt>
        <Opt l="Stop time" hint="How long a new model runs, in seconds."><span class="inline"><input type="number" min="0" style={{ width: "90px" }} value={o().stop} onChange={e => put("stop", +e.currentTarget.value)} /> s</span></Opt>
      </Sec>
      <Sec t="Printing" about="Defaults for File › Print.">
        <Opt l="Paper" hint="Default paper for printouts."><span class="inline"><Pick value={o().paper || "A4"} set={v => put("paper", v)} options={PAPERS.map(p => p[0])} /><Pick value={o().landscape === false ? "0" : "1"} set={v => put("landscape", v === "1")} options={[["1", "Landscape"], ["0", "Portrait"]]} /></span></Opt>
        <Opt l="Company" hint="Shown in the header of printouts."><Text value={o().company} set={v => put("company", v)} /></Opt>
      </Sec>
      <Sec t="My blocks" about="Subsystems you save (Inspector › Save to My blocks) appear in the Library for every model. A model gets its own copy of a block each time you add it.">
        <Opt l="Folder" hint="Where the saved blocks are kept: leave it empty for the app's own folder, or give a folder you share with others (a network drive, for example)."><Text value={o().blocksDir ?? ""} placeholder="(the app's own folder)" set={v => put("blocksDir", v)} /></Opt>
      </Sec>
      <Sec t="Updates" about="Datum Sim checks GitHub for new versions when it starts. Updates install from File › Updates.">
        <Opt l="Beta versions" hint="Get new features early. They may have bugs."><Check label="Get beta versions" value={o().beta} set={v => put("beta", v)} /></Opt>
      </Sec>
      <p class="osave"><button class="btn pri" onClick={save}>Save options</button><span class="muted">Datum Sim keeps everything on this computer. Its only connection is the update check to GitHub.</span></p>
    </div>
  );
};

export const Backstage = () => (
  <div class="bs">
    <aside>
      <button class="back" onClick={() => out() && setBackstage(null)} title="Back">←</button>
      <For each={[["home", "home", "Home"], ["new", "new", "New"], ["open", "open", "Open"], ["save", "save", "Save"], ["saveas", "save", "Save As"], ["export", "export", "Export"], ["print", "print", "Print"], ["roadmap", "list", "Roadmap"]]}>{([k, i, l]) =>
        <button classList={{ on: backstage() === k }} onClick={() => {
          if (k === "open") C.open(); else if (k === "save") C.save(); else if (k === "saveas") C.save(true);
          else setBackstage(k === "new" ? "home" : k);
        }}><Icon n={`bs-${i}`} size={22} />{l}</button>}</For>
      <span class="grow" />
      <button classList={{ on: backstage() === "options" }} onClick={() => setBackstage("options")}><Icon n="bs-opts" size={22} />Options</button>
      <button classList={{ on: backstage() === "about" }} onClick={() => setBackstage("about")}><Icon n="bs-upd" size={22} />Updates</button>
    </aside>
    <section class="bsmain">
      <Show when={backstage() === "home"}><Home /></Show>
      <Show when={backstage() === "export"}><Export /></Show>
      <Show when={backstage() === "options"}><OptionsPage /></Show>
      <Show when={backstage() === "print"}><PrintPage /></Show>
      <Show when={backstage() === "roadmap"}><RoadmapPage /></Show>
      <Show when={backstage() === "about"}><div class="about"><h1>Updates</h1><UpdateCard /><p><button class="btn" onClick={() => D.shortcuts()}>Keyboard shortcuts</button></p></div></Show>
    </section>
  </div>
);
