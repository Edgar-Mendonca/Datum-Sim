// The aircraft 3D view (0.7.7): the aircraft flying its path after a run, drawn with three.js
// (MIT), as the robot's 3D view. The engine sends each frame's position (north, east, down) and
// attitude (the body-to-earth matrix); here they are only placed in the picture: x north, y west,
// z up. The path is drawn in the air, its track on the ground over a grid, and the aircraft
// larger than life. Play (faster than real time), a time slider and an orbit camera.
import { Show, createSignal, createEffect, on, onCleanup, onMount } from "solid-js";
import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { num, invoke } from "./api";
import { results, running, liveTick, themeTick, dview } from "./store";

interface Frames { t: number[]; pos: number[][]; rot: number[][] }

/** Earth (north, east, down) to the picture (north, west, up). */
const W = (p: number[]) => new THREE.Vector3(p[0], -p[1], -p[2]);

/** A light plane in body axes (x forward, y right, z down), in metres, about 10 m across. */
const plane = () => {
  const g = new THREE.Group();
  const mat = (c: number) => new THREE.MeshStandardMaterial({ color: c, metalness: 0.1, roughness: 0.6 });
  const box = (sx: number, sy: number, sz: number, x: number, y: number, z: number, c: number) => {
    const m = new THREE.Mesh(new THREE.BoxGeometry(sx, sy, sz), mat(c));
    m.position.set(x, y, z);
    g.add(m);
  };
  box(7.2, 1.1, 1.2, 0, 0, 0, 0xc2410c);        // fuselage
  box(0.6, 0.7, 0.7, 3.9, 0, 0, 0x3b4859);      // nose and engine
  box(1.5, 10.5, 0.15, 0.6, 0, -0.55, 0xe8edf2); // wing, on top
  box(0.8, 3.4, 0.1, -3.2, 0, 0, 0xe8edf2);     // tailplane
  box(1.0, 0.1, 1.5, -3.3, 0, -0.8, 0xc2410c);  // fin (up is −z)
  box(0.08, 1.9, 0.18, 4.25, 0, 0, 0x0c1a2b);   // propeller
  return g;
};

export const Aircraft3D = (p: { id: number }) => {
  let host!: HTMLDivElement, cv!: HTMLDivElement;
  const [f, setF] = createSignal<Frames | null>(null), [err, setErr] = createSignal("");
  const [k, setK] = createSignal(0), [play, setPlay] = createSignal(false);
  const renderer = (() => { try { return new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true }); } catch { return null; } })();
  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(40, 1, 1, 1e6);
  camera.up.set(0, 0, 1);
  scene.add(new THREE.HemisphereLight(0xffffff, 0x445566, 1.6));
  const sun = new THREE.DirectionalLight(0xffffff, 1.4);
  sun.position.set(1, -2, 3);
  scene.add(sun);
  const world = new THREE.Group();
  scene.add(world);
  const craft = plane();
  craft.matrixAutoUpdate = false;
  let flown: THREE.Line | null = null, drop: THREE.Line | null = null;
  const param = (key: string, def: number) => { const v = parseFloat(dview()?.blocks.find(b => b.id === p.id)?.params?.[key] ?? ""); return isFinite(v) && v > 0 ? v : def; };
  let controls: OrbitControls | null = null;
  const draw = () => renderer?.render(scene, camera);

  const fit = () => {
    if (!renderer || !host) return;
    const w = Math.max(160, cv.clientWidth), h = Math.max(120, cv.clientHeight);
    renderer.setSize(w, h);
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    draw();
  };

  /** The aircraft where frame i says, the path flown so far, and the line down to its track. */
  const place = (i: number) => {
    const x = f(); if (!x || !x.t.length) return;
    i = Math.min(i, x.t.length - 1);
    const R = x.rot[i], P = W(x.pos[i]), s = param("scale", 60);
    // Body to picture: S·R with S = diag(1, −1, −1), then the drawing's scale.
    craft.matrix.set(R[0] * s, R[1] * s, R[2] * s, P.x, -R[3] * s, -R[4] * s, -R[5] * s, P.y, -R[6] * s, -R[7] * s, -R[8] * s, P.z, 0, 0, 0, 1);
    flown?.geometry.setDrawRange(0, i + 1);
    drop?.geometry.setFromPoints([P, new THREE.Vector3(P.x, P.y, 0)]);
    host.dataset.frame = String(i);
    draw();
  };

  const build = (x: Frames) => {
    world.clear();
    const pts = x.pos.map(W), ground = pts.map(v => new THREE.Vector3(v.x, v.y, 0));
    const box = new THREE.Box3().setFromPoints([...pts, ...ground]);
    const c = box.getCenter(new THREE.Vector3()), sz = box.getSize(new THREE.Vector3());
    const span = Math.max(sz.x, sz.y, 200);
    // The ground grid: a round spacing, about ten lines across the track.
    const raw = span / 10, e = Math.pow(10, Math.floor(Math.log10(raw))), step = [1, 2, 5, 10].map(m => m * e).find(v => v >= raw) ?? 10 * e;
    const n = Math.ceil((span * 1.3) / step), grid = new THREE.GridHelper(n * step, n, 0x8899aa, 0xc8d0d8);
    grid.rotation.x = Math.PI / 2;
    grid.position.set(Math.round(c.x / step) * step, Math.round(c.y / step) * step, 0);
    world.add(grid);
    const all = new THREE.Line(new THREE.BufferGeometry().setFromPoints(pts), new THREE.LineDashedMaterial({ color: 0x8a96a3, dashSize: span / 120, gapSize: span / 160 }));
    all.computeLineDistances();
    world.add(all);
    flown = new THREE.Line(new THREE.BufferGeometry().setFromPoints(pts), new THREE.LineBasicMaterial({ color: 0xc2410c }));
    world.add(flown);
    world.add(new THREE.Line(new THREE.BufferGeometry().setFromPoints(ground), new THREE.LineBasicMaterial({ color: 0x5b6878, transparent: true, opacity: 0.5 })));
    drop = new THREE.Line(new THREE.BufferGeometry(), new THREE.LineBasicMaterial({ color: 0x5b6878, transparent: true, opacity: 0.4 }));
    world.add(drop);
    world.add(craft);
    const top = box.max.z;
    camera.near = span / 1000;
    camera.far = span * 50;
    camera.position.set(c.x - 0.9 * span, c.y - 1.1 * span, top + 0.8 * span);
    camera.updateProjectionMatrix();
    controls?.target.set(c.x, c.y, top * 0.6);
    controls?.update();
    // For checks: the frames drawn and the grid's spacing.
    host.dataset.frames = String(x.t.length);
    host.dataset.grid = String(step);
    place(k());
  };

  createEffect(on([liveTick, running], async () => {
    if (running() || !results()) return;
    try { const x = await invoke<Frames>("aircraft_frames", { id: p.id }); setErr(""); setF(x); setK(x.t.length - 1); build(x); }
    catch (e) { setErr(String(e)); }
  }));
  createEffect(on(themeTick, () => { renderer?.setClearColor(getComputedStyle(document.documentElement).getPropertyValue("--bg2").trim() || "#ffffff"); draw(); }));

  let raf = 0;
  const stop = () => { cancelAnimationFrame(raf); setPlay(false); };
  const start = () => {
    const x = f(); if (!x) return;
    if (k() >= x.t.length - 1) setK(0);
    const t0 = x.t[k()], w0 = performance.now(), speed = param("speed", 10);
    setPlay(true);
    const step = () => {
      const t = t0 + (speed * (performance.now() - w0)) / 1000;
      let j = k(); while (j < x.t.length - 1 && x.t[j + 1] <= t) j++;
      setK(j); place(j);
      if (j >= x.t.length - 1) return stop();
      raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
  };
  onMount(() => {
    if (!renderer) return;
    renderer.setPixelRatio(Math.min(2, window.devicePixelRatio || 1));
    cv.appendChild(renderer.domElement);
    controls = new OrbitControls(camera, renderer.domElement);
    controls.addEventListener("change", draw);
    const ro = new ResizeObserver(fit);
    ro.observe(cv);
    fit();
    onCleanup(() => { ro.disconnect(); stop(); controls?.dispose(); renderer.dispose(); });
  });
  return <div class="plot robot3d air3d" ref={host}>
    <div class="r3canvas" ref={cv} />
    <Show when={renderer} fallback={<p class="muted pempty">3D drawing is not available on this computer (no WebGL).</p>}>
      <Show when={!err()} fallback={<p class="muted pempty">{err()}</p>}>
        <Show when={f()} fallback={<p class="muted pempty r3wait">Run the model to see the aircraft.</p>}>{x =>
          <div class="armbar">
            <button class="btn sm armplay" onClick={() => (play() ? stop() : start())}>{play() ? "Pause" : "Play"}</button>
            <input type="range" class="armtime" min="0" max={x().t.length - 1} value={k()} onInput={e => { stop(); setK(+e.currentTarget.value); place(k()); }} />
            <span class="mono small">t = {num(x().t[k()], 3)} s · h = {num(-x().pos[k()][2], 4)} m</span>
          </div>}
        </Show>
      </Show>
    </Show>
  </div>;
};
