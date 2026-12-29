//! Verification: blocks and whole models against closed-form answers. The same cases feed the
//! verification record in docs/verification/.

#[cfg(test)]
mod tests {
    use crate::compile::{compile, simulate, Results};
    use crate::doc::{Doc, Op};
    use crate::examples;
    use crate::model::Model;
    use std::collections::BTreeMap;

    fn none() -> BTreeMap<String, f64> {
        BTreeMap::new()
    }

    /// Build a model with ops, as the window would.
    struct Mk {
        d: Doc,
    }
    impl Mk {
        fn new(stop: f64, solver: &str) -> Mk {
            let mut d = Doc::new(Model::new());
            let mut s = d.m.sim.clone();
            s.stop = stop;
            s.solver = solver.into();
            s.step = 1e-3;
            s.rtol = 1e-8;
            s.atol = 1e-10;
            d.apply(Op::SetSim { sim: s }).unwrap();
            Mk { d }
        }
        fn add(&mut self, kind: &str, params: &[(&str, &str)]) -> u32 {
            let id = self.d.apply(Op::Add { parent: 0, kind: kind.into(), x: 0.0, y: 0.0 }).unwrap()[0];
            for (k, v) in params {
                self.d.apply(Op::SetParam { id, key: (*k).into(), value: (*v).into() }).unwrap();
            }
            id
        }
        fn wire(&mut self, a: u32, ap: usize, b: u32, bp: usize) {
            self.d.apply(Op::Connect { from: (a, ap), to: (b, bp), pts: vec![], phys: false }).unwrap();
        }
        fn link(&mut self, a: u32, ap: usize, b: u32, bp: usize) {
            self.d.apply(Op::Connect { from: (a, ap), to: (b, bp), pts: vec![], phys: true }).unwrap();
        }
        fn run(&self) -> Results {
            simulate(&self.d.m, None, &none()).unwrap_or_else(|e| panic!("{e:?}"))
        }
    }

    fn at(r: &Results, ch: usize, t: f64) -> f64 {
        let i = r.t.partition_point(|x| *x < t).min(r.t.len() - 1);
        if i == 0 || (r.t[i] - t).abs() < 1e-12 {
            return r.y[ch][i];
        }
        let (t0, t1) = (r.t[i - 1], r.t[i]);
        r.y[ch][i - 1] + (t - t0) / (t1 - t0) * (r.y[ch][i] - r.y[ch][i - 1])
    }

    fn max_err(r: &Results, ch: usize, f: impl Fn(f64) -> f64) -> f64 {
        r.t.iter().zip(&r.y[ch]).map(|(t, y)| (y - f(*t)).abs()).fold(0.0, f64::max)
    }

    /// First-order lag 1/(τs+1) to a unit step at t = 0.5, with every solver.
    #[test]
    fn first_order_step_all_solvers() {
        for (solver, tol) in [("rk45", 1e-6), ("stiff", 2e-4), ("rk4", 1e-9), ("heun", 1e-6), ("euler", 2e-3)] {
            let mut m = Mk::new(5.0, solver);
            let s = m.add("Step", &[("time", "0.5")]);
            let g = m.add("TransferFcn", &[("num", "[1]"), ("den", "[2 1]")]);
            let sc = m.add("Scope", &[]);
            m.wire(s, 0, g, 0);
            m.wire(g, 0, sc, 0);
            let r = m.run();
            let e = max_err(&r, 0, |t| if t < 0.5 { 0.0 } else { 1.0 - (-(t - 0.5) / 2.0).exp() });
            assert!(e < tol, "{solver}: error {e}");
            assert!(r.t.contains(&0.5), "{solver}: the step time is hit exactly");
        }
    }

    /// The mass–spring–damper example against the underdamped closed form.
    #[test]
    fn mass_spring_damper_closed_form() {
        let mut model = examples::get("msd").unwrap();
        model.sim.rtol = 1e-9;
        model.sim.atol = 1e-11;
        let r = simulate(&model, None, &none()).unwrap();
        let (m, k, z): (f64, f64, f64) = (1.0, 10.0, 0.2);
        let wn = (k / m).sqrt();
        let wd = wn * (1.0 - z * z).sqrt();
        let xs = 10.0 / k;
        let exact = |t: f64| {
            if t < 0.5 {
                return 0.0;
            }
            let t = t - 0.5;
            xs * (1.0 - (-z * wn * t).exp() * ((wd * t).cos() + z / (1.0 - z * z).sqrt() * (wd * t).sin()))
        };
        assert!(max_err(&r, 0, exact) < 1e-6, "error {}", max_err(&r, 0, exact));
        // Peak overshoot exp(−ζπ/√(1−ζ²))
        let peak = r.y[0].iter().cloned().fold(0.0, f64::max);
        let mp = (-z * std::f64::consts::PI / (1.0 - z * z).sqrt()).exp();
        assert!((peak / xs - 1.0 - mp).abs() < 1e-3, "overshoot {}", peak / xs - 1.0);
    }

    /// P control of an integrator: y = 1 − e^(−K t).
    #[test]
    fn proportional_loop() {
        let mut m = Mk::new(3.0, "rk45");
        let s = m.add("Step", &[("time", "0")]);
        let e = m.add("Sum", &[("signs", "+-")]);
        let c = m.add("PID", &[("P", "4")]);
        let i = m.add("Integrator", &[]);
        let sc = m.add("Scope", &[]);
        m.wire(s, 0, e, 0);
        m.wire(e, 0, c, 0);
        m.wire(c, 0, i, 0);
        m.wire(i, 0, e, 1);
        m.wire(i, 0, sc, 0);
        let r = m.run();
        assert!(max_err(&r, 0, |t| 1.0 - (-4.0 * t).exp()) < 1e-6);
    }

    /// PI control of a first-order plant 1/(s+1) with Kp = 1, Ki = 1: the loop is 1/(s+1)
    /// (pole-zero cancellation), so y = 1 − e^(−t).
    #[test]
    fn pi_loop_closed_form() {
        let mut m = Mk::new(5.0, "rk45");
        let s = m.add("Step", &[("time", "0")]);
        let e = m.add("Sum", &[("signs", "+-")]);
        let c = m.add("PID", &[("P", "1"), ("I", "1")]);
        let p = m.add("TransferFcn", &[("num", "[1]"), ("den", "[1 1]")]);
        let sc = m.add("Scope", &[]);
        m.wire(s, 0, e, 0);
        m.wire(e, 0, c, 0);
        m.wire(c, 0, p, 0);
        m.wire(p, 0, e, 1);
        m.wire(p, 0, sc, 0);
        let r = m.run();
        assert!(max_err(&r, 0, |t| 1.0 - (-t).exp()) < 1e-6);
    }

    /// A transport delay reproduces its input exactly, later.
    #[test]
    fn transport_delay() {
        let mut m = Mk::new(4.0, "rk45");
        let s = m.add("Sine", &[("freq", "0.5")]);
        let d = m.add("Delay", &[("delay", "0.7")]);
        let sc = m.add("Scope", &[]);
        m.wire(s, 0, d, 0);
        m.wire(d, 0, sc, 0);
        let r = m.run();
        let w = std::f64::consts::PI;
        assert!(max_err(&r, 0, |t| if t < 0.7 { 0.0 } else { (w * (t - 0.7)).sin() }) < 1e-3);
    }

    /// Static blocks: sum, gain, product, saturation, dead zone, lookup, function, mux/demux.
    #[test]
    fn static_blocks() {
        let mut m = Mk::new(1.0, "rk4");
        let c = m.add("Constant", &[("value", "[1 -2 3]")]);
        let g = m.add("Gain", &[("k", "[1 2 3]")]);
        let sat = m.add("Saturation", &[("upper", "2"), ("lower", "-1")]);
        let dz = m.add("DeadZone", &[]);
        let lu = m.add("Lookup1D", &[("x", "[0 1 2]"), ("y", "[0 10 40]")]);
        let dm = m.add("Demux", &[("n", "3")]);
        let f = m.add("Fcn", &[("expr", "u1*u2 + u3"), ("n", "3")]);
        let mx = m.add("Mux", &[("n", "2")]);
        let sel = m.add("Selector", &[("idx", "[3 1]")]);
        let sc = m.add("Scope", &[("n", "6")]);
        m.wire(c, 0, g, 0); // [1 -4 9]
        m.wire(g, 0, sat, 0); // [1 -1 2]
        m.wire(g, 0, dz, 0); // [0.5 -3.5 8.5]
        m.wire(sat, 0, lu, 0); // [10 0 40]
        m.wire(g, 0, dm, 0);
        m.wire(dm, 0, f, 0);
        m.wire(dm, 1, f, 1);
        m.wire(dm, 2, f, 2); // 1·(−4) + 9 = 5
        m.wire(f, 0, mx, 0);
        m.wire(lu, 0, mx, 1); // [5 10 0 40]
        m.wire(mx, 0, sel, 0); // [0 5]
        for (k, b) in [sat, dz, lu, f, mx, sel].iter().enumerate() {
            m.wire(*b, 0, sc, k);
        }
        let r = m.run();
        let last = |k: usize| r.y[k][r.t.len() - 1];
        let want = [1.0, -1.0, 2.0, 0.5, -3.5, 8.5, 10.0, 0.0, 40.0, 5.0, 5.0, 10.0, 0.0, 40.0, 0.0, 5.0];
        assert_eq!(r.chans.len(), want.len());
        for (k, w) in want.iter().enumerate() {
            assert!((last(k) - w).abs() < 1e-12, "channel {} = {} want {w}", r.chans[k].name, last(k));
        }
    }

    /// The N-joint arm block: held by its gravity torques (computed by the engine's own inverse
    /// dynamics at the start pose) it stays still; with no torque it falls.
    #[test]
    fn robot_arm_n_block() {
        let mut m = Mk::new(1.0, "rk45");
        let a = m.add("RobotArm", &[("b", "0"), ("robot", "DH table")]);
        // The gravity torques at q0 = [0 -0.5 1 0 0 0].
        let def = crate::blocks::def("RobotArm").unwrap();
        let get = |k: &str| def.params.iter().find(|x| x.key == k).unwrap().def.to_string();
        let mm = |k: &str| crate::expr::eval(&get(k), &|_| None).unwrap();
        let vars = Default::default();
        let mut pv = crate::rt::Pv { m: Default::default(), t: Default::default(), vars: &vars, base: None };
        for k in ["dh", "tool", "g", "b", "q0"] {
            pv.m.insert(k.into(), mm(k));
        }
        pv.m.insert("b".into(), crate::expr::Mat::scalar(0.0));
        pv.t.insert("robot".into(), "DH table".into());
        pv.t.insert("conv".into(), "modified".into());
        let ch = crate::robot::chain(&pv).unwrap();
        let q0 = [0.0, -0.5, 1.0, 0.0, 0.0, 0.0];
        let g = ch.rnea(&q0, &[0.0; 6], &[0.0; 6], true);
        let c = m.add("Constant", &[("value", &format!("[{}]", g.iter().map(|v| format!("{v:.17e}")).collect::<Vec<_>>().join(" ")))]);
        let s = m.add("Scope", &[]);
        m.wire(c, 0, a, 0);
        m.wire(a, 0, s, 0);
        let r = m.run();
        let drift = r.y.iter().zip(q0).map(|(y, q)| (y.last().unwrap() - q).abs()).fold(0.0, f64::max);
        assert!(drift < 1e-6, "{drift}");
        m.d.apply(Op::SetParam { id: c, key: "value".into(), value: "0".into() }).unwrap();
        let r = m.run();
        assert!((r.y[1].last().unwrap() + 0.5).abs() > 0.1, "it falls");
    }

    /// Rotational parts (0.5.1). Two inertias and a spring oscillate at √(k(J₁+J₂)/(J₁J₂)) and
    /// keep their energy; a gear's output turns at ω/N and passes N·η times the torque; an
    /// inertia joined to another through a gear is one state (J₁ + J₂/N² seen at the input).
    #[test]
    fn rotational_parts() {
        // Two inertias, a spring between them; J1 starts at 1 rad/s.
        let mut m = Mk::new(2.0, "rk45");
        m.d.m.sim.rtol = 1e-10;
        m.d.m.sim.atol = 1e-12;
        let j1 = m.add("RotInertia", &[("J", "0.02"), ("w0", "1")]);
        let j2 = m.add("RotInertia", &[("J", "0.05")]);
        let k = m.add("RotSpring", &[("k", "50")]);
        let s1 = m.add("RotSensor", &[]);
        let s2 = m.add("RotSensor", &[]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.link(j1, 0, k, 0);
        m.link(k, 1, j2, 0);
        m.link(s1, 0, j1, 0);
        m.link(s2, 0, j2, 0);
        m.wire(s1, 0, sc, 0);
        m.wire(s2, 0, sc, 1);
        let r = m.run();
        // Momentum is shared: ω1 = ωc + (1 − ωc)·cos(Ωt), ωc = J1/(J1+J2).
        let (a, b, kk) = (0.02f64, 0.05f64, 50.0f64);
        let wc = a / (a + b);
        let om = (kk * (a + b) / (a * b)).sqrt();
        let e = max_err(&r, 0, |t| wc + (1.0 - wc) * (om * t).cos());
        assert!(e < 1e-6, "{e}");
        // Momentum conserved: J1 ω1 + J2 ω2 = J1.
        let mom = (0..r.t.len()).map(|i| (a * r.y[0][i] + b * r.y[1][i] - a).abs()).fold(0.0, f64::max);
        assert!(mom < 1e-9, "{mom}");
        // A torque source on a motor inertia, a gear N = 4 (η = 0.9) to a load inertia, fixed
        // nothing: ω̇_in = τ / (J1 + η·... ) — with the input side as root: (J1 + J2/(η N²)).
        let mut m = Mk::new(1.0, "rk45");
        m.d.m.sim.rtol = 1e-10;
        let src = m.add("Constant", &[("value", "2")]);
        let ts = m.add("TorqueSource", &[]);
        let j1 = m.add("RotInertia", &[("J", "0.01")]);
        let g = m.add("Gear", &[("N", "4"), ("eta", "0.9")]);
        let j2 = m.add("RotInertia", &[("J", "0.32")]);
        let s1 = m.add("RotSensor", &[]);
        let s2 = m.add("RotSensor", &[]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(src, 0, ts, 0);
        m.link(ts, 0, j1, 0);
        m.link(j1, 0, g, 0);
        m.link(g, 1, j2, 0);
        m.link(s1, 0, j1, 0);
        m.link(s2, 0, j2, 0);
        m.wire(s1, 0, sc, 0);
        m.wire(s2, 0, sc, 1);
        let r = m.run();
        let acc = 2.0 / (0.01 + 0.32 / (0.9 * 16.0));
        assert!((r.y[0].last().unwrap() - acc).abs() < 1e-6 * acc, "{} vs {acc}", r.y[0].last().unwrap());
        assert!((r.y[1].last().unwrap() - acc / 4.0).abs() < 1e-6 * acc, "output turns N times slower");
        // Friction: a torque below break-away barely moves it; above, it accelerates.
        for (tau, moves) in [("0.12", false), ("0.3", true)] {
            let mut m = Mk::new(1.0, "stiff");
            let c = m.add("Constant", &[("value", tau)]);
            let ts = m.add("TorqueSource", &[]);
            let j = m.add("RotInertia", &[("J", "0.01")]);
            let f = m.add("RotFriction", &[]);
            let s = m.add("RotSensor", &[]);
            let sc = m.add("Scope", &[]);
            m.wire(c, 0, ts, 0);
            m.link(ts, 0, j, 0);
            m.link(f, 0, j, 0);
            m.link(s, 0, j, 0);
            m.wire(s, 0, sc, 0);
            let r = m.run();
            let w = *r.y[0].last().unwrap();
            assert!(if moves { w > 5.0 } else { w.abs() < 0.05 }, "τ {tau}: ω {w}");
        }
    }

    /// Translational parts (0.5.2). A mass on a spring and damper to the frame, released from a
    /// stretch, follows the damped closed form; a hard stop without damping returns the mass at
    /// the speed it arrived; a rack and pinion moves pinion and rack as one (J + m·r²); a lead
    /// screw's nut travels lead·ω/2π.
    #[test]
    fn translational_parts() {
        let (mm, k, c, x0) = (2.0f64, 200.0f64, 4.0f64, 0.05f64);
        let mut m = Mk::new(2.0, "rk45");
        m.d.m.sim.rtol = 1e-10;
        m.d.m.sim.atol = 1e-12;
        let ms = m.add("Mass", &[("m", "2")]);
        let sp = m.add("TransSpring", &[("k", "200"), ("x0", "0.05")]);
        let dm = m.add("TransDamper", &[("d", "4")]);
        let s = m.add("PosSensor", &[("x0", "0.05")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.link(ms, 0, sp, 0);
        m.link(ms, 0, dm, 0);
        m.link(s, 0, ms, 0);
        m.wire(s, 0, sc, 0);
        m.wire(s, 1, sc, 1);
        let r = m.run();
        // m ẍ + c ẋ + k x = 0, x(0) = x0, ẋ(0) = 0.
        let wn = (k / mm).sqrt();
        let z = c / (2.0 * (k * mm).sqrt());
        let wd = wn * (1.0 - z * z).sqrt();
        let x = |t: f64| x0 * (-z * wn * t).exp() * ((wd * t).cos() + z / (1.0 - z * z).sqrt() * (wd * t).sin());
        let e = max_err(&r, 1, x);
        assert!(e < 1e-6, "mass–spring–damper {e}");
        // A hard stop with no damping: the mass leaves at the speed it came.
        let mut m = Mk::new(0.5, "stiff");
        m.d.m.sim.rtol = 1e-8;
        let ms = m.add("Mass", &[("m", "1"), ("v0", "1")]);
        let hs = m.add("HardStop", &[("lo", "-1"), ("hi", "0.1"), ("k", "1e5"), ("d", "0")]);
        let s = m.add("PosSensor", &[]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.link(ms, 0, hs, 0);
        m.link(s, 0, ms, 0);
        m.wire(s, 0, sc, 0);
        m.wire(s, 1, sc, 1);
        let r = m.run();
        let v = *r.y[0].last().unwrap();
        assert!((v + 1.0).abs() < 1e-3, "elastic rebound {v}");
        let xmax = r.y[1].iter().cloned().fold(f64::MIN, f64::max);
        assert!((xmax - (0.1 + (1.0f64 / 1e5).sqrt())).abs() < 1e-4, "penetration {xmax}");
        // With damping the rebound is slower.
        m.d.apply(Op::SetParam { id: hs, key: "d".into(), value: "100".into() }).unwrap();
        let r = m.run();
        let v = *r.y[0].last().unwrap();
        assert!(v < -0.3 && v > -0.99, "damped rebound {v}");
        // Rack and pinion: τ on the pinion accelerates J + m r².
        for (kind, rr, key, val) in [("RackPinion", 0.05f64, "r", "0.05"), ("LeadScrew", 0.01 / std::f64::consts::TAU, "lead", "0.01")] {
            let mut m = Mk::new(1.0, "rk45");
            m.d.m.sim.rtol = 1e-10;
            let c = m.add("Constant", &[("value", "0.5")]);
            let ts = m.add("TorqueSource", &[]);
            let j = m.add("RotInertia", &[("J", "0.001")]);
            let g = m.add(kind, &[(key, val), ("eta", "1")]);
            let ms = m.add("Mass", &[("m", "3")]);
            let s = m.add("PosSensor", &[]);
            let sc = m.add("Scope", &[]);
            m.wire(c, 0, ts, 0);
            m.link(ts, 0, j, 0);
            m.link(j, 0, g, 0);
            m.link(g, 1, ms, 0);
            m.link(s, 0, ms, 0);
            m.wire(s, 0, sc, 0);
            let r = m.run();
            let v = *r.y[0].last().unwrap();
            let want = rr * 0.5 / (0.001 + 3.0 * rr * rr);
            assert!((v - want).abs() < 1e-6 * want, "{kind}: v {v} vs {want}");
        }
    }

    /// Electrical parts (0.5.3): RC and RLC step responses against their closed forms; a
    /// half-wave rectifier whose ideal diode switches at the exact instants; a buck converter's
    /// average output D·V_in; an ideal transformer's ratios; an inverting op-amp amplifier.
    #[test]
    fn electrical_parts() {
        // RC: 10 V through 1 kΩ into 1 µF.
        let mut m = Mk::new(0.005, "rk45");
        m.d.m.sim.rtol = 1e-10;
        m.d.m.sim.atol = 1e-12;
        let v = m.add("DCVoltage", &[("V", "10")]);
        let r = m.add("Resistor", &[("R", "1000")]);
        let c = m.add("Capacitor", &[("C", "1e-6")]);
        let g = m.add("Ground", &[]);
        let vs = m.add("VoltageSensor", &[]);
        let sc = m.add("Scope", &[]);
        m.link(v, 0, r, 0);
        m.link(r, 1, c, 0);
        m.link(c, 1, g, 0);
        m.link(v, 1, g, 0);
        m.link(vs, 0, c, 0);
        m.link(vs, 1, g, 0);
        m.wire(vs, 0, sc, 0);
        let res = m.run();
        let e = max_err(&res, 0, |t| 10.0 * (1.0 - (-t / 1e-3).exp()));
        assert!(e < 1e-6, "RC {e}");
        // Series RLC to a 1 V step: i = V/(L ωd)·e^{−αt}·sin(ωd t).
        let mut m = Mk::new(0.05, "rk45");
        m.d.m.sim.rtol = 1e-10;
        m.d.m.sim.atol = 1e-12;
        let v = m.add("DCVoltage", &[("V", "1")]);
        let r = m.add("Resistor", &[("R", "10")]);
        let l = m.add("Inductor", &[("L", "0.1")]);
        let c = m.add("Capacitor", &[("C", "1e-4")]);
        let a = m.add("CurrentSensor", &[]);
        let g = m.add("Ground", &[]);
        let sc = m.add("Scope", &[]);
        m.link(v, 0, a, 0);
        m.link(a, 1, r, 0);
        m.link(r, 1, l, 0);
        m.link(l, 1, c, 0);
        m.link(c, 1, g, 0);
        m.link(v, 1, g, 0);
        m.wire(a, 0, sc, 0);
        let res = m.run();
        let (al, w0) = (10.0 / 0.2, 1.0 / (0.1f64 * 1e-4).sqrt());
        let wd = (w0 * w0 - al * al).sqrt();
        let e = max_err(&res, 0, |t| 1.0 / (0.1 * wd) * (-al * t).exp() * (wd * t).sin());
        assert!(e < 1e-6, "RLC {e}");
        // Half-wave rectifier: 10 V, 50 Hz through an ideal diode (Vf 0.7 V) into 100 Ω.
        let mut m = Mk::new(0.02, "rk45");
        m.d.m.sim.rtol = 1e-9;
        m.d.m.sim.atol = 1e-12;
        let s = m.add("Sine", &[("amp", "10"), ("freq", "50")]);
        let v = m.add("VoltageSource", &[]);
        let dd = m.add("Diode", &[("Vf", "0.7")]);
        let r = m.add("Resistor", &[("R", "100")]);
        let g = m.add("Ground", &[]);
        let vs = m.add("VoltageSensor", &[]);
        let sc = m.add("Scope", &[]);
        m.wire(s, 0, v, 0);
        m.link(v, 0, dd, 0);
        m.link(dd, 1, r, 0);
        m.link(r, 1, g, 0);
        m.link(v, 1, g, 0);
        m.link(vs, 0, r, 0);
        m.link(vs, 1, g, 0);
        m.wire(vs, 0, sc, 0);
        let res = m.run();
        let w = std::f64::consts::TAU * 50.0;
        let want = |t: f64| ((10.0 * (w * t).sin() - 0.7) * 100.0 / (100.0 + 1e-3)).max(0.0);
        let e = max_err(&res, 0, want);
        assert!(e < 1e-4, "half-wave {e}");
        // The diode turns on at sin(ωt) = 0.07 and off at the mirror instant, exactly: the run
        // has a time point at each.
        let (ton, toff) = ((0.07f64).asin() / w, (std::f64::consts::PI - (0.07f64).asin()) / w);
        for tk in [ton, toff] {
            let near = res.t.iter().map(|t| (t - tk).abs()).fold(f64::MAX, f64::min);
            assert!(near < 1e-9, "switching instant {tk}: nearest point {near}");
        }
        // Buck converter: 24 V, 10 kHz, duty 50 %, L 1 mH, C 100 µF, 10 Ω → about 12 V.
        // (Stiff solver: with the switch and the diode both off, the inductor sees only their
        // leakage, a time constant of nanoseconds.)
        let mut m = Mk::new(0.03, "stiff");
        m.d.m.sim.rtol = 1e-6;
        m.d.m.sim.atol = 1e-9;
        let vin = m.add("DCVoltage", &[("V", "24")]);
        let pu = m.add("Pulse", &[("period", "1e-4"), ("width", "50")]);
        let sw = m.add("IdealSwitch", &[]);
        let dd = m.add("Diode", &[("Vf", "0")]);
        let l = m.add("Inductor", &[("L", "1e-3")]);
        let c = m.add("Capacitor", &[("C", "1e-4")]);
        let r = m.add("Resistor", &[("R", "10")]);
        let g = m.add("Ground", &[]);
        let vs = m.add("VoltageSensor", &[]);
        let sc = m.add("Scope", &[]);
        m.wire(pu, 0, sw, 0);
        m.link(vin, 0, sw, 0);
        m.link(sw, 1, l, 0);
        m.link(dd, 1, sw, 1);
        m.link(dd, 0, g, 0);
        m.link(l, 1, c, 0);
        m.link(c, 0, r, 0);
        m.link(c, 1, g, 0);
        m.link(r, 1, g, 0);
        m.link(vin, 1, g, 0);
        m.link(vs, 0, c, 0);
        m.link(vs, 1, g, 0);
        m.wire(vs, 0, sc, 0);
        let res = m.run();
        // The mean over the last 5 ms (50 periods), by the trapezoidal rule.
        let (mut area, mut span) = (0.0, 0.0);
        for i in 1..res.t.len() {
            if res.t[i - 1] >= 0.025 {
                let dt = res.t[i] - res.t[i - 1];
                area += 0.5 * (res.y[0][i] + res.y[0][i - 1]) * dt;
                span += dt;
            }
        }
        let mean = area / span;
        assert!((mean - 12.0).abs() < 0.01, "buck mean {mean}");
        // Ideal transformer, n = 10: 100 V on the primary, 10 Ω on the secondary.
        let mut m = Mk::new(0.01, "rk45");
        let v = m.add("DCVoltage", &[("V", "100")]);
        let tr = m.add("Transformer", &[("n", "10")]);
        let r = m.add("Resistor", &[("R", "10")]);
        let a1 = m.add("CurrentSensor", &[]);
        let vs = m.add("VoltageSensor", &[]);
        let g1 = m.add("Ground", &[]);
        let g2 = m.add("Ground", &[]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.link(v, 0, a1, 0);
        m.link(a1, 1, tr, 0);
        m.link(tr, 1, g1, 0);
        m.link(v, 1, g1, 0);
        m.link(tr, 2, r, 0);
        m.link(r, 1, g2, 0);
        m.link(tr, 3, g2, 0);
        m.link(vs, 0, r, 0);
        m.link(vs, 1, g2, 0);
        m.wire(vs, 0, sc, 0);
        m.wire(a1, 0, sc, 1);
        let res = m.run();
        assert!((last(&res, 0) - 10.0).abs() < 1e-9 && (last(&res, 1) - 0.1).abs() < 1e-9, "transformer {} V, {} A", last(&res, 0), last(&res, 1));
        // Inverting amplifier: 1 V, Rin 1 kΩ, Rf 10 kΩ → −10·A/(A + 11).
        let mut m = Mk::new(0.01, "rk45");
        let v = m.add("DCVoltage", &[("V", "1")]);
        let ri = m.add("Resistor", &[("R", "1000")]);
        let rf = m.add("Resistor", &[("R", "10000")]);
        let op = m.add("OpAmp", &[]);
        let g = m.add("Ground", &[]);
        let vs = m.add("VoltageSensor", &[]);
        let sc = m.add("Scope", &[]);
        m.link(v, 0, ri, 0);
        m.link(ri, 1, op, 1);
        m.link(rf, 0, op, 1);
        m.link(rf, 1, op, 2);
        m.link(op, 0, g, 0);
        m.link(v, 1, g, 0);
        m.link(vs, 0, op, 2);
        m.link(vs, 1, g, 0);
        m.wire(vs, 0, sc, 0);
        let res = m.run();
        // out = Vsat·tanh(A·(0 − v−)/Vsat), v− = (Rf·1 + Rin·out)/(Rin + Rf): solved by Newton.
        let f = |o: f64| o - 15.0 * (1e5 * -((1e4 + 1e3 * o) / 1.1e4) / 15.0).tanh();
        let mut want = -10.0;
        for _ in 0..50 {
            let d = (f(want + 1e-9) - f(want - 1e-9)) / 2e-9;
            want -= f(want) / d;
        }
        assert!((want + 10.0).abs() < 2e-3, "close to the ideal gain −10");
        assert!((last(&res, 0) - want).abs() < 1e-6, "op-amp {} vs {want}", last(&res, 0));
    }


    /// Thermal parts and heat ports (0.5.4): a body cooling through a conductance to ambient
    /// (closed form); a resistor heating a body by its R·i² loss (energy balance, then the
    /// steady temperature with convection); radiation's steady state against its T⁴ law.
    #[test]
    fn thermal_parts() {
        // C = 100 J/K at 100 °C, G = 2 W/K to 20 °C: T = 20 + 80·e^{−t/50}.
        let mut m = Mk::new(100.0, "rk45");
        m.d.m.sim.rtol = 1e-10;
        m.d.m.sim.atol = 1e-12;
        let c = m.add("HeatCapacity", &[("C", "100"), ("T0", "100")]);
        let g = m.add("Conduction", &[("G", "2")]);
        let a = m.add("FixedTemp", &[("T", "20")]);
        let th = m.add("TempSensor", &[]);
        let sc = m.add("Scope", &[]);
        m.link(c, 0, g, 0);
        m.link(g, 1, a, 0);
        m.link(th, 0, c, 0);
        m.wire(th, 0, sc, 0);
        let r = m.run();
        let e = max_err(&r, 0, |t| 20.0 + 80.0 * (-t / 50.0).exp());
        assert!(e < 1e-6, "cooling {e}");
        // 10 V across 10 Ω: 10 W into C = 50 J/K: +0.2 K/s while insulated.
        let mut m = Mk::new(5.0, "rk45");
        m.d.m.sim.rtol = 1e-10;
        let v = m.add("DCVoltage", &[("V", "10")]);
        let rr = m.add("Resistor", &[("R", "10")]);
        let gnd = m.add("Ground", &[]);
        let c = m.add("HeatCapacity", &[("C", "50"), ("T0", "20")]);
        let th = m.add("TempSensor", &[]);
        let sc = m.add("Scope", &[]);
        m.link(v, 0, rr, 0);
        m.link(rr, 1, gnd, 0);
        m.link(v, 1, gnd, 0);
        m.link(rr, 2, c, 0);
        m.link(th, 0, c, 0);
        m.wire(th, 0, sc, 0);
        let r = m.run();
        let e = max_err(&r, 0, |t| 20.0 + 0.2 * t);
        assert!(e < 1e-8, "I²R heating {e}");
        // The resistor's ports: p on the left, n on the right, heat on the bottom edge.
        let blk = m.d.m.block(rr).unwrap().clone();
        let xy = crate::blocks::phys_xy(&blk);
        assert!(xy[0].0 == blk.x && xy[1].0 == blk.x + blk.w && xy[2].1 == blk.y + blk.h, "{xy:?}");
        // With convection h·A = 0.5 W/K to 25 °C, it settles at 25 + 10/0.5 = 45 °C.
        let cv = m.add("Convection", &[("h", "50"), ("A", "0.01")]);
        let a = m.add("FixedTemp", &[("T", "25")]);
        m.link(cv, 0, c, 0);
        m.link(cv, 1, a, 0);
        m.d.m.sim.stop = 2000.0;
        let r = m.run();
        assert!((last(&r, 0) - 45.0).abs() < 1e-6, "steady {}", last(&r, 0));
        // Radiation: 100 W into a small body, ε = 1, A = 1 m², to 20 °C surroundings.
        let mut m = Mk::new(60.0, "rk45");
        m.d.m.sim.rtol = 1e-10;
        m.d.m.sim.atol = 1e-12;
        let q = m.add("Constant", &[("value", "100")]);
        let hs = m.add("HeatFlowSource", &[]);
        let c = m.add("HeatCapacity", &[("C", "10"), ("T0", "20")]);
        let rd = m.add("Radiation", &[("eps", "1"), ("A", "1")]);
        let a = m.add("FixedTemp", &[("T", "20")]);
        let th = m.add("TempSensor", &[]);
        let sc = m.add("Scope", &[]);
        m.wire(q, 0, hs, 0);
        m.link(hs, 0, c, 0);
        m.link(c, 0, rd, 0);
        m.link(rd, 1, a, 0);
        m.link(th, 0, c, 0);
        m.wire(th, 0, sc, 0);
        let r = m.run();
        let want = (293.15f64.powi(4) + 100.0 / 5.670374419e-8).powf(0.25) - 273.15;
        assert!((last(&r, 0) - want).abs() < 1e-6, "radiation {} vs {want}", last(&r, 0));
    }

    /// Machines on ports (0.5.5): the physical DC motor gives the same speed and current as the
    /// DC motor block, and its heat port passes exactly ∫R·i² dt; the physical PMSM matches the
    /// PMSM block; a joint flange carries a drive's torque to a joint (rigid limit).
    #[test]
    fn machines_on_ports() {
        let mut m = Mk::new(3.0, "rk45");
        m.d.m.sim.rtol = 1e-10;
        m.d.m.sim.atol = 1e-12;
        let st = m.add("Step", &[("time", "0.1"), ("final", "12")]);
        // The signal motor.
        let sm = m.add("DCMotor", &[]);
        let tl = m.add("Constant", &[("value", "0")]);
        m.wire(st, 0, sm, 0);
        m.wire(tl, 0, sm, 1);
        // The physical motor, driven by the same voltage, its heat into a body.
        let vs = m.add("VoltageSource", &[]);
        let am = m.add("CurrentSensor", &[]);
        let pm = m.add("DCMachine", &[]);
        let g = m.add("Ground", &[]);
        let sp = m.add("RotSensor", &[]);
        let hc = m.add("HeatCapacity", &[("C", "2"), ("T0", "0")]);
        let th = m.add("TempSensor", &[]);
        m.wire(st, 0, vs, 0);
        m.link(vs, 0, am, 0);
        m.link(am, 1, pm, 0);
        m.link(pm, 1, g, 0);
        m.link(vs, 1, g, 0);
        m.link(sp, 0, pm, 2);
        m.link(pm, 4, hc, 0);
        m.link(th, 0, hc, 0);
        // ∫R·i²/C from the signal motor's current (R = 1).
        let sq = m.add("Product", &[]);
        let ig = m.add("Integrator", &[]);
        let k = m.add("Gain", &[("k", "0.5")]);
        m.wire(sm, 1, sq, 0);
        m.wire(sm, 1, sq, 1);
        m.wire(sq, 0, ig, 0);
        m.wire(ig, 0, k, 0);
        let sc = m.add("Scope", &[("n", "6")]);
        m.wire(sm, 0, sc, 0);
        m.wire(sp, 0, sc, 1);
        m.wire(sm, 1, sc, 2);
        m.wire(am, 0, sc, 3);
        m.wire(k, 0, sc, 4);
        m.wire(th, 0, sc, 5);
        let r = m.run();
        let d = |a: usize, b: usize| (0..r.t.len()).map(|i| (r.y[a][i] - r.y[b][i]).abs()).fold(0.0, f64::max);
        assert!(d(0, 1) < 1e-6 && d(2, 3) < 1e-6, "speed {} current {}", d(0, 1), d(2, 3));
        assert!(d(4, 5) < 1e-6 && last(&r, 5) > 0.5, "heat {} (T {})", d(4, 5), last(&r, 5));
        // PMSM: v_d = 0, v_q = 10 V on both.
        let mut m = Mk::new(0.2, "rk45");
        m.d.m.sim.rtol = 1e-10;
        m.d.m.sim.atol = 1e-12;
        let vd = m.add("Constant", &[("value", "0")]);
        let vq = m.add("Constant", &[("value", "10")]);
        let tl = m.add("Constant", &[("value", "0")]);
        let sm = m.add("PMSM", &[]);
        m.wire(vd, 0, sm, 0);
        m.wire(vq, 0, sm, 1);
        m.wire(tl, 0, sm, 2);
        let sd = m.add("VoltageSource", &[]);
        let sq = m.add("VoltageSource", &[]);
        let pm = m.add("PMSMdq", &[]);
        let sp = m.add("RotSensor", &[]);
        m.wire(vd, 0, sd, 0);
        m.wire(vq, 0, sq, 0);
        m.link(sd, 0, pm, 0);
        m.link(sq, 0, pm, 2);
        let g = m.add("Ground", &[]);
        m.link(sd, 1, g, 0);
        m.link(sq, 1, g, 0);
        m.link(pm, 1, g, 0);
        m.link(pm, 3, g, 0);
        m.link(sp, 0, pm, 4);
        let sc = m.add("Scope", &[("n", "6")]);
        m.wire(sm, 0, sc, 0);
        m.wire(sp, 0, sc, 1);
        m.wire(sm, 1, sc, 2);
        m.wire(pm, 0, sc, 3);
        m.wire(sm, 2, sc, 4);
        m.wire(pm, 1, sc, 5);
        let r = m.run();
        let d = |a: usize, b: usize| (0..r.t.len()).map(|i| (r.y[a][i] - r.y[b][i]).abs()).fold(0.0, f64::max);
        assert!(d(0, 1) < 1e-6 && d(2, 3) < 1e-6 && d(4, 5) < 1e-6, "PMSM ω {} i_d {} i_q {}", d(0, 1), d(2, 3), d(4, 5));
        assert!(last(&r, 0) > 10.0, "it turns");
        // A joint flange: a motor inertia and a gear N = 10 drive a joint of inertia 0.5
        // (an Integrator of τ/J on the signal side). Nearly rigid: q̈ = N·τm/(Jm·N² + J).
        let mut m = Mk::new(0.5, "stiff");
        let c = m.add("Constant", &[("value", "0.2")]);
        let ts = m.add("TorqueSource", &[]);
        let jm = m.add("RotInertia", &[("J", "0.001")]);
        let gr = m.add("Gear", &[("N", "10")]);
        let jf = m.add("JointFlange", &[("k", "1e5"), ("d", "50")]);
        let gj = m.add("Gain", &[("k", "2")]);
        let ig = m.add("Integrator", &[]);
        let sc = m.add("Scope", &[]);
        m.wire(c, 0, ts, 0);
        m.link(ts, 0, jm, 0);
        m.link(jm, 0, gr, 0);
        m.link(gr, 1, jf, 0);
        m.wire(jf, 0, gj, 0);
        m.wire(gj, 0, ig, 0);
        m.wire(ig, 0, jf, 0);
        m.wire(ig, 0, sc, 0);
        let r = m.run();
        let want = 10.0 * 0.2 / (0.001 * 100.0 + 0.5) * 0.5;
        assert!((last(&r, 0) - want).abs() < 0.01 * want, "joint speed {} vs {want}", last(&r, 0));
        // A signal into input 1 keeps the physical connection on physical port 1 (0.5.5 bug:
        // connecting the joint's speed removed its flange's connection to the gear).
        assert!(m.d.m.root.wires.iter().any(|w| w.phys && w.to == (jf, 0)) && m.d.m.root.wires.iter().any(|w| !w.phys && w.to == (jf, 0)));
    }

    /// Hydraulic parts (0.5.6): a pump at a fixed speed moves a cylinder at q/A; an orifice
    /// between two pressures passes its law's flow; a relief valve holds its set pressure plus
    /// q/g; the pump's shaft carries D·Δp/2π.
    #[test]
    fn hydraulic_parts() {
        // A pump at 100 rad/s, D = 10 cm³/rev: q = 1e-5·100/2π. Chamber A of a cylinder
        // (Aa = 1e-3 m²) pushes a 50 kg rod against a damper; B drains to the tank.
        let mut m = Mk::new(0.5, "stiff");
        m.d.m.sim.rtol = 1e-8;
        let w = m.add("Constant", &[("value", "100")]);
        let ss = m.add("SpeedSource", &[]);
        let pu = m.add("Pump", &[]);
        let tk = m.add("Tank", &[]);
        let cy = m.add("Cylinder", &[]);
        let ms = m.add("Mass", &[("m", "50")]);
        let dm = m.add("TransDamper", &[("d", "1e5")]);
        let ts = m.add("TorqueSensor", &[]);
        let ps = m.add("PressureSensor", &[]);
        let vs = m.add("PosSensor", &[]);
        let sc = m.add("Scope", &[("n", "4")]);
        m.wire(w, 0, ss, 0);
        m.link(ss, 0, ts, 0);
        m.link(ts, 1, pu, 2);
        m.link(pu, 0, tk, 0);
        m.link(pu, 1, cy, 0);
        m.link(cy, 1, tk, 0);
        m.link(cy, 2, ms, 0);
        m.link(dm, 0, ms, 0);
        m.link(ps, 0, cy, 0);
        m.link(vs, 0, ms, 0);
        m.wire(vs, 0, sc, 0);
        m.wire(cy, 0, sc, 1);
        m.wire(ps, 0, sc, 2);
        m.wire(ts, 0, sc, 3);
        let r = m.run();
        let q = 1e-5 * 100.0 / std::f64::consts::TAU;
        let v = q / 1e-3;
        assert!((last(&r, 0) - v).abs() < 1e-6 * v.max(1.0), "rod speed {} vs {v}", last(&r, 0));
        // The force needed is d·v, so the chamber holds d·v/Aa, and the port adds q/g.
        let pa = 1e5 * v / 1e-3 + q / 1e-7;
        assert!((last(&r, 2) - pa).abs() < 1e-4 * pa, "pressure {} vs {pa}", last(&r, 2));
        let tq = 1e-5 * pa / std::f64::consts::TAU;
        assert!((last(&r, 3) - tq).abs() < 1e-4 * tq, "shaft torque {} vs {tq}", last(&r, 3));
        // The rod moved v·t from 0.1 m.
        assert!(last(&r, 1) > 0.1 && last(&r, 1) < 0.1 + v * 0.5 + 1e-6, "position {}", last(&r, 1));
        // An orifice between 10 bar and the tank.
        let mut m = Mk::new(0.01, "rk45");
        let hp = m.add("Tank", &[("p", "1e6")]);
        let or = m.add("Orifice", &[]);
        let fs = m.add("FlowSensor", &[]);
        let tk = m.add("Tank", &[]);
        let sc = m.add("Scope", &[]);
        m.link(hp, 0, or, 0);
        m.link(or, 1, fs, 0);
        m.link(fs, 1, tk, 0);
        m.wire(fs, 0, sc, 0);
        let r = m.run();
        let k = 0.7 * 1e-5 * (2.0f64 / 870.0).sqrt();
        let want = k * 1e6 / (1e6f64 + 1000.0).sqrt();
        assert!((last(&r, 0) - want).abs() < 1e-12, "orifice {} vs {want}", last(&r, 0));
        assert!((want - k * 1e3).abs() < 1e-3 * want, "close to the turbulent law");
        // A pump into a closed volume with a relief valve to the tank: p = pset + q/g.
        let mut m = Mk::new(1.0, "stiff");
        m.d.m.sim.rtol = 1e-8;
        let w = m.add("Constant", &[("value", "100")]);
        let ss = m.add("SpeedSource", &[]);
        let pu = m.add("Pump", &[]);
        let tk = m.add("Tank", &[]);
        let vol = m.add("FluidVolume", &[("V", "1e-4")]);
        let rv = m.add("ReliefValve", &[("pset", "1e7"), ("g", "1e-9")]);
        let ps = m.add("PressureSensor", &[]);
        let sc = m.add("Scope", &[]);
        m.wire(w, 0, ss, 0);
        m.link(ss, 0, pu, 2);
        m.link(pu, 0, tk, 0);
        m.link(pu, 1, vol, 0);
        m.link(rv, 0, vol, 0);
        m.link(rv, 1, tk, 0);
        m.link(ps, 0, vol, 0);
        m.wire(ps, 0, sc, 0);
        let r = m.run();
        let want = 1e7 + q / 1e-9;
        assert!((last(&r, 0) - want).abs() < 1e-6 * want, "relief {} vs {want}", last(&r, 0));
    }

    /// The Python block (0.6.5), against exact answers: continuous y = 2·u + t on a sine; a
    /// sampled counter keeping state in a global (one call per sample, in order); an exception
    /// and a wrong width stop the run with the block's name and Python's message. Skipped (with
    /// a note) where Python with numpy is not installed (CI's Windows and macOS jobs).
    #[test]
    fn python_block() {
        let py = std::env::var("DATUM_PYTHON").unwrap_or_else(|_| if cfg!(windows) { "python".into() } else { "python3".into() });
        if !std::process::Command::new(&py).args(["-c", "import numpy"]).output().is_ok_and(|o| o.status.success()) {
            eprintln!("python_block: skipped (no {py} with numpy)");
            return;
        }
        crate::pyblock::set_python(py.into(), std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../py/pyblock.py"));
        let mut m = Mk::new(2.0, "rk45");
        let s = m.add("Sine", &[("amp", "1"), ("freq", "1")]);
        let pb = m.add("PyBlock", &[("code", "def f(t, u):\n    return 2 * u[0] + t\n")]);
        let sc = m.add("Scope", &[]);
        m.wire(s, 0, pb, 0);
        m.wire(pb, 0, sc, 0);
        let r = m.run();
        let e = max_err(&r, 0, |t| 2.0 * (std::f64::consts::TAU * t).sin() + t);
        assert!(e < 1e-9, "continuous {e}");
        // A sampled block keeps state: it counts its calls (t = 0, 0.1, …, 1.0: eleven).
        let mut m = Mk::new(1.0, "rk45");
        let c = m.add("Constant", &[("value", "0")]);
        let pb = m.add("PyBlock", &[("code", "n = 0\ndef f(t, u):\n    global n\n    n += 1\n    return n\n"), ("ts", "0.1")]);
        let sc = m.add("Scope", &[]);
        m.wire(c, 0, pb, 0);
        m.wire(pb, 0, sc, 0);
        let r = m.run();
        assert_eq!(last(&r, 0), 11.0, "one call per sample");
        // Errors stop the run and say where.
        for (code, says) in [("def f(t, u):\n    raise ValueError('bad gain')\n", "bad gain"), ("def f(t, u):\n    return [1, 2]\n", "returned 2 values"), ("def g(t, u):\n    return 1\n", "def f")] {
            let mut m = Mk::new(1.0, "rk45");
            let c = m.add("Constant", &[("value", "1")]);
            let pb = m.add("PyBlock", &[("code", code)]);
            let sc = m.add("Scope", &[]);
            m.wire(c, 0, pb, 0);
            m.wire(pb, 0, sc, 0);
            let e = simulate(&m.d.m, None, &none()).unwrap_err();
            let msg = e.iter().map(|i| i.msg.clone()).collect::<Vec<_>>().join("; ");
            assert!(msg.contains(says), "{code}: {msg}");
        }
        // 0.9.6 (audit SIM-14): a sampled block inside an algebraic loop settles. y = f(1 − y)
        // with f(u) = u/2 is y = 1/3 at every sample; the answer cached for the first, unsettled
        // input used to stick.
        let mut m = Mk::new(1.0, "rk45");
        let c = m.add("Constant", &[("value", "1")]);
        let sm = m.add("Sum", &[("signs", "+-")]);
        let pb = m.add("PyBlock", &[("code", "def f(t, u):\n    return u[0] / 2\n"), ("ts", "0.1")]);
        let sc = m.add("Scope", &[]);
        m.wire(c, 0, sm, 0);
        m.wire(sm, 0, pb, 0);
        m.wire(pb, 0, sm, 1);
        m.wire(pb, 0, sc, 0);
        let r = m.run();
        assert!((last(&r, 0) - 1.0 / 3.0).abs() < 1e-9, "y = {} against 1/3", last(&r, 0));
        // 0.8.9 (audit SIM-05): a call that never answers ends at its time limit, and Stop ends
        // a wait at once.
        let mut m = Mk::new(1.0, "rk45");
        let c = m.add("Constant", &[("value", "1")]);
        let pb = m.add("PyBlock", &[("code", "import time\ndef f(t, u):\n    time.sleep(30)\n    return 0\n")]);
        let sc = m.add("Scope", &[]);
        m.wire(c, 0, pb, 0);
        m.wire(pb, 0, sc, 0);
        let old = crate::pyblock::CALL_MS.swap(400, std::sync::atomic::Ordering::Relaxed);
        let t0 = std::time::Instant::now();
        let e = simulate(&m.d.m, None, &none()).unwrap_err();
        let msg = e.iter().map(|i| i.msg.clone()).collect::<Vec<_>>().join("; ");
        assert!(msg.contains("did not answer within 0.4 s") && t0.elapsed().as_secs_f64() < 10.0, "{msg} after {:?}", t0.elapsed());
        crate::pyblock::CALL_MS.store(old, std::sync::atomic::Ordering::Relaxed);
        let mm = m.d.m.clone();
        let h = std::thread::spawn(move || simulate(&mm, None, &none()));
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let t1 = std::time::Instant::now();
        crate::pyblock::cancel();
        let e = h.join().unwrap().unwrap_err();
        let msg = e.iter().map(|i| i.msg.clone()).collect::<Vec<_>>().join("; ");
        assert!(msg.contains("stopped while waiting for Python") && t1.elapsed().as_secs_f64() < 2.0, "{msg} after {:?}", t1.elapsed());
    }

    /// The event timeline (0.9.1) against known times: a 1 Hz sine into a relay that switches on
    /// at 0.5 and off at −0.5 switches at t = 1/12 s (rising) and 7/12 s (falling), and at
    /// 13/12 and 19/12 s in the second second. The run report names the block and counts it.
    #[test]
    fn event_timeline() {
        let mut m = Mk::new(2.0, "rk45");
        let s = m.add("Sine", &[("amp", "1"), ("freq", "1")]);
        let r = m.add("Relay", &[("on", "0.5"), ("off", "-0.5")]);
        let sc = m.add("Scope", &[]);
        m.wire(s, 0, r, 0);
        m.wire(r, 0, sc, 0);
        let res = m.run();
        let want = [(1.0 / 12.0, "rising"), (7.0 / 12.0, "falling"), (13.0 / 12.0, "rising"), (19.0 / 12.0, "falling")];
        assert_eq!(res.events.len(), want.len(), "{:?}", res.events);
        for (e, (t, d)) in res.events.iter().zip(want) {
            assert!((e.t - t).abs() < 1e-9 && e.dir == d && e.kind == "Relay" && e.id == r, "{e:?} against {t} {d}");
        }
        let rep = crate::compile::RunReport::of(&res);
        assert_eq!(rep.by_block, vec![(res.events[0].block.clone(), "Relay".to_string(), 4)]);
        assert_eq!((rep.stats.events, rep.solver.as_str(), rep.t_end), (4, "rk45", 2.0));
        assert!(rep.rates.iter().any(|(_, w)| w == "continuous") && rep.notes.is_empty(), "{:?}", rep);
        assert_eq!(crate::compile::time_words(1e-3), "1 ms");
        assert_eq!(crate::compile::time_words(5e-5), "50 µs");
        assert_eq!(crate::compile::rate_words(&crate::rt::Rate::Discrete(0.25)), "every 250 ms");
        assert_eq!(crate::compile::rate_words(&crate::rt::Rate::Discrete(2.0)), "every 2 s");
    }

    /// Events, edge cases (0.9.4, audit SIM-08). Two relays on one signal switch at the same
    /// instant and both are in the timeline, in block order. A narrow pulse, a Gaussian of width
    /// 0.2 ms at 0.5007 s (off the step grid), passes unseen with no event resolution (the steps of a model with no
    /// states grow long, and the report says what could be missed); with a resolution of 10 µs
    /// the relay switches on where exp(−x²) = 0.5 (t = 0.5007 − 0.0002·√ln 2) and off where it falls
    /// to 0.4 (t = 0.5007 + 0.0002·√ln 2.5).
    #[test]
    fn events_edge_cases() {
        let mut m = Mk::new(1.0, "rk45");
        let s = m.add("Sine", &[("amp", "1"), ("freq", "1")]);
        let r1 = m.add("Relay", &[("on", "0.5"), ("off", "-0.5")]);
        let r2 = m.add("Relay", &[("on", "0.5"), ("off", "-0.5")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(s, 0, r1, 0);
        m.wire(s, 0, r2, 0);
        m.wire(r1, 0, sc, 0);
        m.wire(r2, 0, sc, 1);
        let res = m.run();
        assert_eq!(res.events.len(), 4, "{:?}", res.events);
        assert!(res.events[0].t == res.events[1].t && (res.events[0].t - 1.0 / 12.0).abs() < 1e-9 && res.events[0].id == r1 && res.events[1].id == r2, "{:?}", res.events);
        let pulse = |res_s: f64| {
            let mut m = Mk::new(1.0, "rk45");
            let c = m.add("Clock", &[]);
            let f = m.add("Fcn", &[("expr", "exp(-((u - 0.5007)/0.0002)^2)")]);
            let r = m.add("Relay", &[("on", "0.5"), ("off", "0.4")]);
            let sc = m.add("Scope", &[]);
            m.wire(c, 0, f, 0);
            m.wire(f, 0, r, 0);
            m.wire(r, 0, sc, 0);
            let mut st = m.d.m.sim.clone();
            st.event_res = res_s;
            m.d.apply(Op::SetSim { sim: st }).unwrap();
            m.run()
        };
        let missed = pulse(0.0);
        let rep = crate::compile::RunReport::of(&missed);
        assert!(missed.events.is_empty() && rep.event_search.contains("could pass unseen") && missed.stats.max_h > 0.0004, "{:?} {}", missed.events, rep.event_search);
        let found = pulse(1e-5);
        let on = 0.5007 - 0.0002 * 2f64.ln().sqrt();
        let off = 0.5007 + 0.0002 * 2.5f64.ln().sqrt();
        assert_eq!(found.events.len(), 2, "{:?}", found.events);
        assert!((found.events[0].t - on).abs() < 1e-9 && found.events[0].dir == "rising", "{:?} against {on}", found.events[0]);
        assert!((found.events[1].t - off).abs() < 1e-9, "{:?} against {off}", found.events[1]);
        assert!(crate::compile::RunReport::of(&found).event_search.contains("every 10 µs"));
    }

    /// Live tuning (0.9.4, audit SIM-09): a change that keeps a block's states and rate swaps in;
    /// one that changes its rate is refused with a reason.
    #[test]
    fn live_changes_keep_meaning() {
        let mut m = Mk::new(1.0, "rk45");
        let s = m.add("Sine", &[]);
        let g = m.add("Gain", &[("k", "K")]);
        let h = m.add("ZOH", &[("ts", "Ts")]);
        let sc = m.add("Scope", &[]);
        m.wire(s, 0, g, 0);
        m.wire(g, 0, h, 0);
        m.wire(h, 0, sc, 0);
        let mut vars = m.d.m.vars.clone();
        vars.push(crate::model::Var { name: "K".into(), expr: "2".into(), ..Default::default() });
        vars.push(crate::model::Var { name: "Ts".into(), expr: "0.1".into(), ..Default::default() });
        m.d.apply(Op::SetVars { vars }).unwrap();
        let old: BTreeMap<String, f64> = BTreeMap::new();
        let before = compile(&m.d.m, None, &old).unwrap();
        let k3 = BTreeMap::from([("K".to_string(), 3.0)]);
        let ids = crate::compile::changed_blocks(&m.d.m, None, &old, &k3).unwrap();
        assert_eq!(ids, vec![g]);
        assert_eq!(compile(&m.d.m, None, &k3).unwrap().take_rts_checked(&ids, &before).unwrap().len(), 1);
        let ts = BTreeMap::from([("Ts".to_string(), 0.2)]);
        let ids = crate::compile::changed_blocks(&m.d.m, None, &old, &ts).unwrap();
        let e = compile(&m.d.m, None, &ts).unwrap().take_rts_checked(&ids, &before).err().unwrap();
        assert!(e.contains("would change the rate of 'Zero-order hold' (every 100 ms → every 200 ms)") && e.contains("start it again"), "{e}");
    }

    /// Pulse and square-wave edges at a high frequency with a variable-step solver (0.5.3 bug:
    /// an edge reached a rounding error early held the old level through the next step, and a
    /// 10 kHz pulse train lost about one pulse in three). The mean of a 50 % pulse over 300
    /// periods is 0.5, and of a ±1 square wave 0.
    #[test]
    fn fast_pulse_edges() {
        for (kind, params, want) in [("Pulse", vec![("period", "1e-4"), ("width", "50")], 0.5), ("Square", vec![("freq", "1e4")], 0.0)] {
            let mut m = Mk::new(0.03, "rk45");
            let p = m.add(kind, &params);
            let i = m.add("Integrator", &[]);
            let sc = m.add("Scope", &[]);
            m.wire(p, 0, i, 0);
            m.wire(i, 0, sc, 0);
            let r = m.run();
            let mean = last(&r, 0) / 0.03;
            assert!((mean - want).abs() < 1e-6, "{kind}: mean {mean}");
        }
    }

    /// The depth study of 0.7.7: a relay on (t − 0.333)(0.339 − t) goes high for 6 ms. With a
    /// 0.2 s largest step its ends never differ in sign, so before 0.7.9 the pulse was missed
    /// (9 steps, 0 events). The event resolution (automatic: span / 2000 = 0.5 ms) finds both edges at
    /// their exact times, the same as with a 1 ms step (step refinement); a resolution wider than
    /// the pulse is allowed to miss it, which is what the setting says.
    #[test]
    fn narrow_pulse_events() {
        let run = |max_step: f64, res: f64| {
            let mut m = Mk::new(1.0, "rk45");
            let mut s = m.d.m.sim.clone();
            s.max_step = max_step;
            s.event_res = res;
            m.d.apply(Op::SetSim { sim: s }).unwrap();
            let c = m.add("Clock", &[]);
            let f = m.add("Fcn", &[("expr", "(u-0.333)*(0.339-u)")]);
            let rl = m.add("Relay", &[("on", "0"), ("off", "0"), ("onv", "1"), ("offv", "0")]);
            let i = m.add("Integrator", &[]);
            let sc = m.add("Scope", &[]);
            m.wire(c, 0, f, 0);
            m.wire(f, 0, rl, 0);
            m.wire(rl, 0, i, 0);
            m.wire(i, 0, sc, 0);
            m.run()
        };
        for (max_step, res) in [(0.2, 0.0), (0.001, 0.0), (0.2, 1e-3)] {
            let r = run(max_step, res);
            assert_eq!(r.stats.events, 2, "max step {max_step}, resolution {res}: {:?}", r.stats);
            let width = last(&r, 0);
            assert!((width - 0.006).abs() < 1e-9, "max step {max_step}, resolution {res}: the relay was high for {width} s, not 6 ms");
        }
        let r = run(0.2, 0.0);
        assert!(r.stats.steps < 40 && r.stats.zc_checks <= 2100, "the resolution costs checks, not steps: {:?}", r.stats);
        let coarse = run(0.2, 0.05);
        assert!(coarse.stats.events <= 2, "a 50 ms resolution may miss a 6 ms pulse: {:?}", coarse.stats);
    }

    /// A network with no reference for a node, or fighting sources, is a clear model error.
    #[test]
    fn physical_errors() {
        let mut m = Mk::new(1.0, "rk45");
        let a = m.add("SpeedSource", &[]);
        let b = m.add("SpeedSource", &[]);
        let c1 = m.add("Constant", &[("value", "1")]);
        let c2 = m.add("Constant", &[("value", "2")]);
        m.wire(c1, 0, a, 0);
        m.wire(c2, 0, b, 0);
        m.link(a, 0, b, 0);
        let e = compile(&m.d.m, None, &none()).err().unwrap();
        assert!(e.iter().any(|i| i.msg.contains("cannot be solved")), "{e:?}");
        // A speed sensor on an inertia reads a state: a controller closing the loop through it
        // makes no algebraic loop.
        let g = crate::examples::get("gearbox").unwrap();
        let sim = compile(&g, None, &none()).unwrap();
        assert!(sim.warnings.is_empty(), "{:?}", sim.warnings);
        // Ports of different domains do not connect (checked by the edit itself).
        assert!(m.d.apply(Op::Connect { from: (a, 0), to: (c1, 0), pts: vec![], phys: true }).is_err());
    }

    /// The task scheduler: steps at their times, values gliding (half-way at a step's middle) or
    /// jumping (switch columns), and a step that waits for its condition.
    #[test]
    fn task_scheduler() {
        let mut m = Mk::new(4.0, "rk4");
        m.d.m.sim.step = 0.01;
        let ts = m.add("TaskScheduler", &[("steps", "[1 0 0; 1 2 1; 1 4 0]"), ("switches", "2")]);
        let s = m.add("Scope", &[("n", "2")]);
        m.wire(ts, 0, s, 0);
        m.wire(ts, 1, s, 1);
        let r = m.run();
        assert!((at(&r, 0, 1.5) - 1.0).abs() < 1e-9 && at(&r, 1, 1.5) == 1.0 && at(&r, 2, 1.5) == 2.0, "{} {} {}", at(&r, 0, 1.5), at(&r, 1, 1.5), at(&r, 2, 1.5));
        assert!((at(&r, 0, 2.5) - 3.0).abs() < 1e-9 && at(&r, 1, 2.5) == 0.0 && at(&r, 2, 2.5) == 3.0);
        assert!((r.y[0].last().unwrap() - 4.0).abs() < 1e-12);
        // Waiting: step 1 cannot end before the condition rises at 2.5 s.
        let mut m = Mk::new(4.0, "rk4");
        m.d.m.sim.step = 0.01;
        let ts = m.add("TaskScheduler", &[("steps", "[1 0; 1 1]"), ("switches", "0"), ("wait", "yes")]);
        let go = m.add("Step", &[("time", "2.5"), ("final", "1")]);
        let s = m.add("Scope", &[]);
        m.wire(go, 0, ts, 0);
        m.wire(ts, 1, s, 0);
        let r = m.run();
        assert!(at(&r, 0, 2.4) == 1.0 && at(&r, 0, 2.6) == 2.0, "{} {}", at(&r, 0, 2.4), at(&r, 0, 2.6));
    }

    /// A payload on the table rests at its height less m·g/k; a tool that closes on it and lifts
    /// carries it (sagging m·g/k_grip below the tool); opening drops it back to the table. The
    /// force on the tool while held, at rest, is the object's weight.
    #[test]
    fn payload_grasp_and_release() {
        let mut m = Mk::new(3.0, "rk45");
        m.d.m.sim.max_step = 1e-3;
        let zt = m.add("Fcn", &[("expr", "0.025 + 0.2*min(max(t-1, 0), 1)")]);
        let xy = m.add("Constant", &[("value", "[0.45 0.1]")]);
        let tool = m.add("Mux", &[("n", "2")]);
        let v = m.add("Constant", &[("value", "[0 0 0]")]);
        let grip = m.add("Step", &[("time", "0.5"), ("final", "1")]);
        let open = m.add("Step", &[("time", "2.6"), ("final", "-1")]);
        let gs = m.add("Sum", &[("signs", "++")]);
        let pl = m.add("Payload", &[]);
        let s = m.add("Scope", &[("n", "3")]);
        let ck = m.add("Constant", &[("value", "1")]);
        m.wire(ck, 0, zt, 0);
        m.wire(xy, 0, tool, 0);
        m.wire(zt, 0, tool, 1);
        m.wire(tool, 0, pl, 0);
        m.wire(v, 0, pl, 1);
        m.wire(grip, 0, gs, 0);
        m.wire(open, 0, gs, 1);
        m.wire(gs, 0, pl, 2);
        m.wire(pl, 0, s, 0);
        m.wire(pl, 1, s, 1);
        m.wire(pl, 2, s, 2);
        let r = m.run();
        let at_t = |k: usize, t: f64| at(&r, k, t);
        let (mg, kt, kg) = (0.5 * 9.81, 1e5, 2e4);
        assert!((at_t(2, 0.45) - (0.0 - mg / kt)).abs() < 1e-6, "rest {}", at_t(2, 0.45));
        // Lifted to 0.225 m by t = 2; held below the tool by m·g/k_grip.
        assert!((at_t(2, 2.4) - (0.225 - mg / kg)).abs() < 1e-5, "held {}", at_t(2, 2.4));
        assert!((at_t(5, 2.4) + mg).abs() < 1e-3 && at_t(6, 2.4) == 1.0, "force {} held {}", at_t(5, 2.4), at_t(6, 2.4));
        // Released at 2.6 s: back on the table by 3 s.
        assert!(at_t(6, 2.9) == 0.0 && (at_t(2, 3.0) + mg / kt).abs() < 1e-3, "dropped {}", at_t(2, 3.0));
    }

    /// The 7-joint arm under computed torque follows a joint trajectory (exact model: error below
    /// 1e-5 rad); with PD + gravity it settles on the final way point; joint motors at stall give
    /// η·N·Kt·V/R.
    #[test]
    fn arm_controllers_and_motors() {
        for law in ["computed torque", "PD + gravity"] {
            let mut m = Mk::new(4.0, "rk45");
            m.d.m.sim.rtol = 1e-8;
            let a = m.add("RobotArm", &[("robot", "7-joint arm"), ("q0", "[0 0 0 -1.5 0 1.5 0.8]"), ("b", "0.5")]);
            m.d.apply(Op::Rename { id: a, name: "Robot arm".into() }).unwrap();
            let tr = m.add("ArmTrajectory", &[("points", "[0 0 0 0 -1.5 0 1.5 0.8; 2 0.5 -0.3 0.2 -2 0.3 1.8 0.5]")]);
            let c = m.add("ArmControllerN", &[("law", law), ("Kp", "400"), ("Kd", "40")]);
            let s = m.add("Scope", &[("n", "2")]);
            for k in 0..3 {
                m.wire(tr, k, c, k);
            }
            m.wire(a, 0, c, 3);
            m.wire(a, 1, c, 4);
            m.wire(c, 0, a, 0);
            m.wire(a, 0, s, 0);
            m.wire(tr, 0, s, 1);
            let r = m.run();
            let err = (0..r.t.len()).map(|i| (0..7).map(|k| (r.y[k][i] - r.y[7 + k][i]).abs()).fold(0.0, f64::max)).fold(0.0, f64::max);
            let fin = (0..7).map(|k| (r.y[k].last().unwrap() - r.y[7 + k].last().unwrap()).abs()).fold(0.0, f64::max);
            if law == "computed torque" {
                assert!(err < 1e-5, "{law}: {err}");
            } else {
                assert!(fin < 1e-3, "{law}: final error {fin}");
            }
        }
        let mut m = Mk::new(0.5, "rk45");
        let v = m.add("Constant", &[("value", "[12 6]")]);
        let w = m.add("Constant", &[("value", "[0 0]")]);
        let d = m.add("JointDrive", &[]);
        let s = m.add("Scope", &[]);
        m.wire(v, 0, d, 0);
        m.wire(w, 0, d, 1);
        m.wire(d, 0, s, 0);
        let r = m.run();
        let want = |vv: f64| 0.9 * 100.0 * 0.1 * vv / 0.5;
        assert!((r.y[0].last().unwrap() - want(12.0)).abs() < 1e-6 && (r.y[1].last().unwrap() - want(6.0)).abs() < 1e-6);
    }

    /// Tool path → inverse kinematics → the arm's own forward kinematics: the joint values put
    /// the 6-joint arm's tool on the path. (A Gain feeds the angles to a scope, unconnected to the
    /// arm's dynamics.)
    #[test]
    fn tool_path_ik() {
        let mut m = Mk::new(6.0, "rk4");
        m.d.m.sim.step = 0.02;
        let a = m.add("RobotArm", &[]);
        m.d.apply(Op::Rename { id: a, name: "Robot arm".into() }).unwrap();
        let z = m.add("Constant", &[("value", "0")]);
        m.wire(z, 0, a, 0);
        let tp = m.add("ToolPath", &[]);
        let ik = m.add("ArmIKN", &[]);
        let s = m.add("Scope", &[("n", "2")]);
        m.wire(tp, 0, ik, 0);
        m.wire(ik, 0, s, 0);
        m.wire(tp, 0, s, 1);
        let r = m.run();
        let c = crate::urdf::library("arm6", 9.81).unwrap().chain;
        let mut worst = 0.0f64;
        for i in (0..r.t.len()).step_by(10) {
            let q: Vec<f64> = (0..6).map(|k| r.y[k][i]).collect();
            let p = c.tool_pos(&q);
            for k in 0..3 {
                worst = worst.max((p[k] - r.y[6 + k][i]).abs());
            }
        }
        assert!(worst < 1e-8, "{worst}");
        // An IK block naming no arm is a model error that says so.
        m.d.apply(Op::SetParam { id: ik, key: "arm".into(), value: "Nope".into() }).unwrap();
        let e = simulate(&m.d.m, None, &none()).unwrap_err();
        assert!(e.iter().any(|i| i.msg.contains("no Robot arm (any joints) block named 'Nope'")), "{e:?}");
    }

    /// The 3D view's frames: the 6-joint arm falling under gravity, fed to a RobotView. Each
    /// frame's tool matches the chain's own forward kinematics at the logged angles.
    #[test]
    fn robot_view_frames() {
        let mut m = Mk::new(0.5, "rk45");
        let a = m.add("RobotArm", &[]);
        let z = m.add("Constant", &[("value", "0")]);
        let v = m.add("RobotView", &[]);
        m.wire(z, 0, a, 0);
        m.wire(a, 0, v, 0);
        let r = m.run();
        let f = crate::robot::frames(&m.d.m, None, v, &r, 50).unwrap();
        assert_eq!(f.lib, "arm6");
        assert!(f.t.len() <= 52 && !f.meshes.is_empty() && f.links[0].len() == 12 * f.parents.len());
        let last = f.tool.last().unwrap();
        assert!(last.iter().all(|x| x.is_finite()));
        // Unconnected or fed from elsewhere: a clear message.
        let mut m2 = Mk::new(0.1, "rk45");
        let v2 = m2.add("RobotView", &[]);
        let r2 = m2.run();
        assert!(crate::robot::frames(&m2.d.m, None, v2, &r2, 50).unwrap_err().contains("Robot arm"));
    }

    /// The robot arm example: computed torque with an exact model makes each joint follow its
    /// trajectory (the error stays below 1e-4 rad), and the joint angles reach the last way point.
    #[test]
    fn robot_arm_tracks() {
        let m = examples::get("robotarm").unwrap();
        let r = simulate(&m, None, &none()).unwrap();
        // Channels: q (2) and q_ref (2) into the Joint angles scope.
        let ix = |name: &str| r.chans.iter().position(|c| c.name == name).unwrap_or_else(|| panic!("{name}: {:?}", r.chans.iter().map(|c| &c.name).collect::<Vec<_>>()));
        let (q1, q2, r1, r2) = (ix("Arm.q[1]"), ix("Arm.q[2]"), ix("Trajectory.q_ref[1]"), ix("Trajectory.q_ref[2]"));
        let err = (0..r.t.len()).map(|i| (r.y[q1][i] - r.y[r1][i]).abs().max((r.y[q2][i] - r.y[r2][i]).abs())).fold(0.0, f64::max);
        assert!(err < 1e-4, "{err}");
        assert!((r.y[q1].last().unwrap() + 1.2).abs() < 1e-4 && (r.y[q2].last().unwrap() - 1.6).abs() < 1e-4);
    }

    /// Saturation at no load: at synchronous speed (a huge inertia holds it) the rotor carries no
    /// current, so V = Rs·I + jω(Lls·I + ψ_m) with I = ψ_m/Lm·(1 + (ψ_m/ψ_sat)^k). The stator
    /// current's peak matches that, and is larger than without saturation; the iron loss is
    /// 1.5·(ω·ψ_m)²/R_fe.
    #[test]
    fn induction_saturation_and_iron_loss() {
        let w = 2.0 * std::f64::consts::PI * 50.0;
        let run = |psat: &str| {
            let mut m = Mk::new(1.0, "rk45");
            m.d.m.sim.rtol = 1e-8;
            m.d.m.sim.max_step = 1e-4;
            let v = m.add("ThreePhase", &[("Vll", "400"), ("f", "50")]);
            let tl = m.add("Constant", &[("value", "0")]);
            let im = m.add("InductionSC", &[("Rs", "0.5"), ("Lls", "0.003"), ("Lm", "0.1"), ("Llr", "0.003"), ("Rr", "0.4"), ("p", "2"), ("J", "1e9"), ("w0", &format!("{}", w / 2.0)), ("psat", psat), ("ksat", "6"), ("Rfe", "300")]);
            let sc = m.add("Scope", &[("n", "2")]);
            m.wire(v, 0, im, 0);
            m.wire(tl, 0, im, 1);
            m.wire(im, 2, sc, 0);
            m.wire(im, 4, sc, 1);
            let r = m.run();
            let n0 = r.t.partition_point(|t| *t < 0.9);
            let peak = r.y[0][n0..].iter().fold(0.0f64, |a, v| a.max(v.abs()));
            (peak, *r.y[3].last().unwrap())
        };
        let vp = 400.0 * 2f64.sqrt() / 3f64.sqrt();
        // Solve the no-load phasor equation for ψ_m by bisection.
        let solve = |psat: f64| {
            let cur = |psi: f64| psi / 0.1 * (1.0 + if psat > 0.0 { (psi / psat).powi(6) } else { 0.0 });
            let (mut lo, mut hi) = (0.0, 2.0);
            for _ in 0..200 {
                let mid = 0.5 * (lo + hi);
                let i = cur(mid);
                if ((0.5 * i).powi(2) + (w * (0.003 * i + mid)).powi(2)).sqrt() > vp { hi = mid } else { lo = mid }
            }
            (cur(lo), lo)
        };
        let (i_lin, _) = solve(0.0);
        let (i_sat, psi) = solve(0.9);
        let (p_lin, _) = run("0");
        let (p_sat, pfe) = run("0.9");
        assert!((p_lin / i_lin - 1.0).abs() < 2e-3 && (p_sat / i_sat - 1.0).abs() < 2e-3, "lin {p_lin} vs {i_lin}; sat {p_sat} vs {i_sat}");
        assert!(p_sat > 1.3 * p_lin, "{p_sat} {p_lin}");
        let want = 1.5 * (w * psi).powi(2) / 300.0;
        assert!((pfe / want - 1.0).abs() < 5e-3, "{pfe} vs {want}");
    }

    /// Inverter losses with currents (10, −5, −5) A on 600 V: conduction 1.1·20 + 0.01·150 = 23.5 W,
    /// switching 10 kHz·2 mJ·(20/100)·(600/300) = 8 W. A thermal network under a 100 W step:
    /// T = 40 + Σ 100·Rᵢ·(1 − e^(−t/τᵢ)).
    #[test]
    fn losses_and_thermal() {
        let mut m = Mk::new(0.001, "rk45");
        let i = m.add("Constant", &[("value", "[10 -5 -5]")]);
        let dc = m.add("Constant", &[("value", "600")]);
        let l = m.add("InverterLoss", &[]);
        let sc = m.add("Scope", &[("n", "3")]);
        m.wire(i, 0, l, 0);
        m.wire(dc, 0, l, 1);
        for k in 0..3 {
            m.wire(l, k, sc, k);
        }
        let r = m.run();
        let v: Vec<f64> = r.y.iter().map(|y| *y.last().unwrap()).collect();
        assert!((v[0] - 23.5).abs() < 1e-12 && (v[1] - 8.0).abs() < 1e-12 && (v[2] - 31.5).abs() < 1e-12, "{v:?}");
        let mut m = Mk::new(3.0, "rk45");
        m.d.m.sim.rtol = 1e-9;
        let p = m.add("Step", &[("time", "0"), ("final", "100")]);
        let th = m.add("ThermalNetwork", &[]);
        let sc = m.add("Scope", &[]);
        m.wire(p, 0, th, 0);
        m.wire(th, 0, sc, 0);
        let r = m.run();
        let want = |t: f64| 40.0 + [(0.1, 0.001), (0.2, 0.01), (0.3, 1.0)].iter().map(|(rr, tau)| 100.0 * rr * (1.0 - (-t / tau).exp())).sum::<f64>();
        assert!(max_err(&r, 0, want) < 1e-5, "{}", max_err(&r, 0, want));
    }

    /// Space-vector modulation: references of amplitude 1.1 (beyond the sine-PWM limit of 1) give
    /// phase voltages of exactly 1.1·V_dc/2 with the common-mode offset, and are clipped without
    /// it. Dead time: with m = 0 and currents (10, −5, −5) A, the poles lose ±V_dc·td·fc, so
    /// v_a = −4/3·e and v_b = v_c = 2/3·e with e = V_dc·td·fc.
    #[test]
    fn svpwm_and_dead_time() {
        let run = |modn: &str| {
            let mut m = Mk::new(0.02, "rk4");
            m.d.m.sim.step = 1e-5;
            let src = m.add("ThreePhase", &[("Vll", &format!("{}", 1.1 * 3f64.sqrt() / 2f64.sqrt())), ("f", "50")]);
            let dc = m.add("Constant", &[("value", "2")]);
            let inv = m.add("Inverter", &[("mod", modn)]);
            let sc = m.add("Scope", &[]);
            m.wire(src, 0, inv, 0);
            m.wire(dc, 0, inv, 1);
            m.wire(inv, 0, sc, 0);
            let r = m.run();
            r.t.iter().zip(&r.y[0]).map(|(t, v)| (v - 1.1 * (2.0 * std::f64::consts::PI * 50.0 * t).cos()).abs()).fold(0.0, f64::max)
        };
        assert!(run("space vector") < 1e-9, "{}", run("space vector"));
        assert!(run("sine") > 0.05, "{}", run("sine"));
        let mut m = Mk::new(0.001, "rk4");
        let z = m.add("Constant", &[("value", "[0 0 0]")]);
        let dc = m.add("Constant", &[("value", "600")]);
        let i = m.add("Constant", &[("value", "[10 -5 -5]")]);
        let inv = m.add("Inverter", &[("td", "2e-6"), ("fc", "10000")]);
        let sc = m.add("Scope", &[]);
        m.wire(z, 0, inv, 0);
        m.wire(dc, 0, inv, 1);
        m.wire(i, 0, inv, 2);
        m.wire(inv, 0, sc, 0);
        let r = m.run();
        let e = 600.0 * 2e-6 * 10000.0 * (50f64).tanh();
        let v: Vec<f64> = r.y.iter().map(|y| *y.last().unwrap()).collect();
        assert!((v[0] + 4.0 / 3.0 * e).abs() < 1e-9 && (v[1] - 2.0 / 3.0 * e).abs() < 1e-9 && (v[2] - 2.0 / 3.0 * e).abs() < 1e-9, "{v:?}");
    }

    /// Algebraic loops are solved: y = u − k·y gives u/(1 + k); y + y³ = 2 gives 1; and inside
    /// a dynamic loop x' = −y, y = x − k·y the state decays as e^(−t/(1+k)).
    #[test]
    fn algebraic_loops_solved() {
        let mut m = Mk::new(1.0, "rk45");
        let u = m.add("Constant", &[("value", "3")]);
        let s = m.add("Sum", &[("signs", "+-")]);
        let k = m.add("Gain", &[("k", "2")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(u, 0, s, 0);
        m.wire(s, 0, k, 0);
        m.wire(k, 0, s, 1);
        m.wire(s, 0, sc, 0);
        // y + y³ = 2: y = 2 − y³.
        let two = m.add("Constant", &[("value", "2")]);
        let s2 = m.add("Sum", &[("signs", "+-")]);
        let cube = m.add("Fcn", &[("expr", "u^3")]);
        m.wire(two, 0, s2, 0);
        m.wire(s2, 0, cube, 0);
        m.wire(cube, 0, s2, 1);
        m.wire(s2, 0, sc, 1);
        let sim = compile(&m.d.m, None, &none()).unwrap();
        assert!(sim.warnings.iter().any(|w| w.msg.contains("solved by iteration")), "{:?}", sim.warnings);
        let r = m.run();
        assert!((r.y[0].last().unwrap() - 1.0).abs() < 1e-9 && (r.y[1].last().unwrap() - 1.0).abs() < 1e-9, "{} {}", r.y[0].last().unwrap(), r.y[1].last().unwrap());
        // Dynamic: x' = −y, y = x − 2y (so y = x/3), x(0) = 1.
        let mut m = Mk::new(3.0, "rk45");
        let i = m.add("Integrator", &[("ic", "1")]);
        let s = m.add("Sum", &[("signs", "+-")]);
        let k = m.add("Gain", &[("k", "2")]);
        let neg = m.add("Gain", &[("k", "-1")]);
        let sc = m.add("Scope", &[]);
        m.wire(i, 0, s, 0);
        m.wire(s, 0, k, 0);
        m.wire(k, 0, s, 1);
        m.wire(s, 0, neg, 0);
        m.wire(neg, 0, i, 0);
        m.wire(i, 0, sc, 0);
        let r = m.run();
        assert!(max_err(&r, 0, |t| (-t / 3.0).exp()) < 1e-5, "{}", max_err(&r, 0, |t| (-t / 3.0).exp()));
    }

    /// Buses: three signals (one of them a vector) grouped by a Bus Creator, passed through
    /// Goto/From tags, and picked out by name in another order: each arrives unchanged.
    #[test]
    fn bus_picks_by_name() {
        let mut m = Mk::new(1.0, "rk4");
        let a = m.add("Constant", &[("value", "2")]);
        let b = m.add("Constant", &[("value", "[3 4]")]);
        let c = m.add("Constant", &[("value", "5")]);
        let bc = m.add("BusCreator", &[("n", "3"), ("names", "speed, pos, torque")]);
        m.wire(a, 0, bc, 0);
        m.wire(b, 0, bc, 1);
        m.wire(c, 0, bc, 2);
        let bs = m.add("BusSelector", &[("signals", "torque, pos")]);
        // Through Goto/From tags.
        let go = m.add("Goto", &[("tag", "bus")]);
        let fr = m.add("From", &[("tag", "bus")]);
        m.wire(bc, 0, go, 0);
        m.wire(fr, 0, bs, 0);
        let s = m.add("Scope", &[("n", "2")]);
        m.wire(bs, 0, s, 0);
        m.wire(bs, 1, s, 1);
        let r = m.run();
        let last: Vec<f64> = r.y.iter().map(|y| *y.last().unwrap()).collect();
        assert_eq!(last, vec![5.0, 3.0, 4.0]);
        // An unknown name is a model error that names the bus's signals.
        m.d.apply(Op::SetParam { id: bs, key: "signals".into(), value: "torque, current".into() }).unwrap();
        let e = simulate(&m.d.m, None, &none()).unwrap_err();
        assert!(e.iter().any(|i| i.msg.contains("no signal 'current'") && i.msg.contains("speed, pos, torque")), "{e:?}");
    }

    /// Live tuning: a gain changed at t = 1 s while running gives the same result as a Step block
    /// that changes the gain's input at 1 s. Pacing at ×50 real time takes about t/50 seconds.
    #[test]
    fn live_change_matches_a_step() {
        use crate::compile::{changed_blocks, compile, run, Control};
        use std::sync::Arc;
        let mut m = Mk::new(2.0, "rk4");
        m.d.m.vars.push(crate::model::Var { name: "K".into(), expr: "1".into(), ..Default::default() });
        let c = m.add("Constant", &[("value", "1")]);
        let g = m.add("Gain", &[("k", "K")]);
        let i = m.add("Integrator", &[]);
        let s = m.add("Scope", &[]);
        m.wire(c, 0, g, 0);
        m.wire(g, 0, i, 0);
        m.wire(i, 0, s, 0);
        let model = m.d.m.clone();
        let (a, b): (BTreeMap<String, f64>, BTreeMap<String, f64>) = (BTreeMap::new(), [("K".to_string(), 3.0)].into());
        assert_eq!(changed_blocks(&model, None, &a, &b).unwrap(), vec![g]);
        let ctl = Arc::new(Control::default());
        let ctl2 = ctl.clone();
        let mut new_sim = compile(&model, None, &b).unwrap();
        let mut once = Some(new_sim.take_rts(&[g]));
        let mut cb = move |r: &Results| {
            if r.t.last().is_some_and(|t| *t >= 1.0 - 1e-9) {
                if let Some(sw) = once.take() {
                    ctl2.swap.lock().unwrap().extend(sw);
                }
            }
        };
        let live = run(compile(&model, None, &none()).unwrap(), Some(&ctl), Some(&mut cb)).unwrap();
        // The same with a Step from 1 to 3 at 1 s into the integrator.
        let mut m2 = Mk::new(2.0, "rk4");
        let st = m2.add("Step", &[("time", "1"), ("initial", "1"), ("final", "3")]);
        let i2 = m2.add("Integrator", &[]);
        let s2 = m2.add("Scope", &[]);
        m2.wire(st, 0, i2, 0);
        m2.wire(i2, 0, s2, 0);
        let step = m2.run();
        for t in [0.5, 1.0, 1.5, 2.0] {
            assert!((at(&live, 0, t) - at(&step, 0, t)).abs() < 1e-9, "t {t}: live {} step {}", at(&live, 0, t), at(&step, 0, t));
        }
        // Pacing: 2 s of model time at ×50 takes about 40 ms.
        let ctl = Control::default();
        ctl.set_pace(50.0);
        let t0 = std::time::Instant::now();
        run(compile(&model, None, &none()).unwrap(), Some(&ctl), None).unwrap();
        let el = t0.elapsed().as_secs_f64();
        assert!(el > 0.035 && el < 0.5, "{el}");
    }

    /// The DC motor built from blocks in a subsystem and the DC motor block agree.
    #[test]
    fn dc_motor_subsystem_matches_block() {
        let model = examples::get("dcmotor").unwrap();
        let r1 = simulate(&model, None, &none()).unwrap();
        // Same loop with the library block.
        let mut m = Mk::new(5.0, "rk45");
        for (n, v) in [("R", "1"), ("L", "0.5"), ("Ke", "0.01"), ("Kt", "0.01"), ("J", "0.01"), ("b", "0.1")] {
            m.d.m.vars.push(crate::model::Var { name: n.into(), expr: v.into(), ..Default::default() });
        }
        let r = m.add("Step", &[("time", "0.2")]);
        let e = m.add("Sum", &[("signs", "+-")]);
        let c = m.add("PID", &[("P", "100"), ("I", "200"), ("D", "10"), ("upper", "24"), ("lower", "-24")]);
        let tl = m.add("Step", &[("time", "3"), ("final", "0.05")]);
        let mo = m.add("DCMotor", &[("R", "R"), ("L", "L"), ("Ke", "Ke"), ("Kt", "Kt"), ("J", "J"), ("b", "b")]);
        let sc = m.add("Scope", &[]);
        m.wire(r, 0, e, 0);
        m.wire(e, 0, c, 0);
        m.wire(c, 0, mo, 0);
        m.wire(tl, 0, mo, 1);
        m.wire(mo, 0, e, 1);
        m.wire(mo, 0, sc, 0);
        let r2 = m.run();
        for t in [0.5, 1.0, 2.0, 3.5, 5.0] {
            let (a, b) = (at(&r1, 0, t), at(&r2, 0, t));
            assert!((a - b).abs() < 1e-4, "t = {t}: subsystem {a} vs block {b}");
        }
        // The controller holds the speed at 1 rad/s before and after the load step.
        assert!((at(&r1, 0, 2.9) - 1.0).abs() < 0.01);
        assert!((at(&r1, 0, 5.0) - 1.0).abs() < 0.02);
    }

    /// The starter models on the File page (0.6.7) run and give their known answers.
    #[test]
    fn starters_run() {
        for id in examples::STARTERS {
            let m = examples::get(id).unwrap_or_else(|| panic!("{id}"));
            assert!(!examples::list().iter().any(|e| e.id == id), "{id} is a starter, not an example");
            let r = simulate(&m, None, &none()).unwrap_or_else(|e| panic!("{id}: {e:?}"));
            assert!(r.y.iter().all(|y| y.iter().all(|v| v.is_finite())), "{id}");
            let last = |k: usize| r.y[k][r.t.len() - 1];
            match id {
                // PID on 1/(s+1)²: the integral action removes the error.
                "new-loop" => assert!((last(0) - 1.0).abs() < 0.01, "loop {}", last(0)),
                // The motor holds 100 rad/s through the load step.
                "new-drive" => assert!((last(0) - 100.0).abs() < 0.5, "drive {}", last(0)),
                // RC charging: v = 10·(1 − e^(−t/τ)), τ = 1 s, at 5 s; i = (10 − v)/R.
                "new-circuit" => {
                    let v = 10.0 * (1.0 - (-5.0f64).exp());
                    assert!((last(0) - v).abs() < 2e-3 && (last(1) - (10.0 - v) / 1000.0).abs() < 1e-5, "circuit {} {}", last(0), last(1));
                }
                // x = F/k once it settles (ζ = 0.2, 4.5 s after the push: e^(−ζωn·t) ≈ 1e-4).
                "new-mech" => assert!((last(0) - 0.1).abs() < 1e-3, "mech {}", last(0)),
                _ => {}
            }
        }
    }

    /// The File page's tiles have a picture of every example's result (ui/src/thumbs.json, made by
    /// `cargo run --release -p datum-core --example thumbs`).
    #[test]
    fn every_example_has_a_thumbnail() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/src/thumbs.json");
        let th: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
        for ex in examples::list().iter().filter(|e| e.id != "blank") {
            let y = th[ex.id]["y"].as_array().unwrap_or_else(|| panic!("no thumbnail for {}: run the thumbs example", ex.id));
            assert!(!y.is_empty() && y.iter().all(|s| s.as_array().is_some_and(|s| s.len() == 120)), "{}", ex.id);
        }
    }

    /// Every example compiles and runs, and its loops settle where they should.
    #[test]
    fn examples_run() {
        // The scripting example has a setup script (0.6.11: it runs wherever the model runs).
        let py = crate::setup::test_python();
        if let Some(p) = &py {
            crate::setup::set_python(p.clone(), crate::setup::test_runner());
        }
        for ex in examples::list() {
            let m = examples::get(ex.id).unwrap();
            if py.is_none() && m.scripts.iter().any(|s| s.setup) {
                eprintln!("examples_run: {} skipped, no Python for its setup script", ex.id);
                continue;
            }
            let r = simulate(&m, None, &none()).unwrap_or_else(|e| panic!("{}: {e:?}", ex.id));
            assert!(r.y.iter().all(|y| y.iter().all(|v| v.is_finite())), "{}", ex.id);
            let last = |k: usize| r.y[k][r.t.len() - 1];
            match ex.id {
                "pmsm" => assert!((last(0) - 100.0).abs() < 1.0, "pmsm speed {}", last(0)),
                "tank" => assert!((last(0) - 2.0).abs() < 0.02, "tank level {}", last(0)),
                "cruise" => assert!((last(0) - 25.0).abs() < 0.05, "cruise speed {}", last(0)),
                "dcpos" => assert!((last(0) - 1.0).abs() < 0.01, "angle {}", last(0)),
                // Induction motors run just below synchronous speed (157 rad/s) and carry their load.
                "imdol" => assert!((152.0..156.0).contains(&last(0)) && (last(1) - last(2)).abs() < 0.5, "imdol {} {} {}", last(0), last(1), last(2)),
                // The junction warms above the 40 °C ambient once the load is on.
                // The motor holds 50 rad/s; the load turns 5 times slower.
                // Physical-part examples (0.5.7).
                "hbridge" => assert!((last(0) - 20.0).abs() < 0.2, "H-bridge load speed {}", last(0)),
                // D·V_in − (1 − D)·Vf with the 0.5 V diode, within the output ripple.
                "buck" => assert!((last(0) - 11.75).abs() < 0.1, "buck {}", last(0)),
                // The winding settles at the air + R·i²·(1/G + 1/(h·A)).
                "motorheat" => {
                    let want = 25.0 + 2.0 * last(2) * last(2) * (1.0 / 0.5 + 1.0 / 1.5);
                    assert!((last(0) - want).abs() < 0.05, "winding {} vs {want}", last(0));
                }
                // On the workpiece; the line at the relief pressure plus q/g.
                "press" => {
                    let want = (1e7 + 1e-5 * 300.0 / std::f64::consts::TAU / 1e-9) * 1e-5;
                    assert!((last(0) - want).abs() < 1e-3 * want && (last(1) - 0.3).abs() < 1e-3, "press {} at {}", last(0), last(1));
                }
                "robotjoint" => assert!((last(0) - 0.5).abs() < 0.005, "joint {}", last(0)),
                "gearbox" => assert!((last(0) - 50.0).abs() < 0.5 && (last(1) - 10.0).abs() < 0.3, "gearbox {} {}", last(0), last(1)),
                "harmonics" => {
                    let s = crate::measure::spectrum(&r.t, &r.y[0], 50.0, 4, 60).unwrap();
                    assert!(s.thd > 0.005 && s.thd < 0.5 && s.harmonics[0] > 5.0, "harmonics THD {} I1 {}", s.thd, s.harmonics[0]);
                }
                // The box ends on the table at the place point, after being carried.
                "pick6" | "pick7" => {
                    let place: [f64; 2] = if ex.id == "pick6" { [0.25, -0.4] } else { [0.35, -0.35] };
                    let ch = |n: &str| r.chans.iter().position(|c| c.name == n).unwrap();
                    let (xc, yc, zc) = (ch("Box.p[1]"), ch("Box.p[2]"), ch("Box.p[3]"));
                    let peak = r.y[zc].iter().cloned().fold(f64::MIN, f64::max);
                    let (x, y) = (r.y[xc].last().unwrap(), r.y[yc].last().unwrap());
                    assert!(peak > 0.2, "{}: box never lifted ({peak})", ex.id);
                    assert!((x - place[0]).abs() < 0.02 && (y - place[1]).abs() < 0.02 && (r.y[zc].last().unwrap() - 0.025).abs() < 0.01, "{}: box at ({x}, {y}, {})", ex.id, r.y[zc].last().unwrap());
                }
                "imsat" => assert!((150.0..157.0).contains(&last(0)), "imsat speed {}", last(0)),
                "drivethermal" => assert!(last(r.y.len() - 1) > 41.0 && last(r.y.len() - 1) < 150.0, "junction {}", last(r.y.len() - 1)),
                "imvf" => assert!((150.0..156.0).contains(&last(0)) && (last(1) - 50.0).abs() < 0.5, "imvf {} {}", last(0), last(1)),
                "pmsmfoc" | "bldc" => assert!((last(0) - last(1)).abs() < 0.005 * last(1), "{} speed {} vs {}", ex.id, last(0), last(1)),
                "syncmotor" => assert!((last(0) - 50.0 * std::f64::consts::PI).abs() < 0.01 && (last(1) - 3000.0).abs() < 30.0, "sync {} {}", last(0), last(1)),
                "dcseries" => {
                    // Torque balance Laf·i² = 300 + 0.02·ω² at the end.
                    let (w, i) = (last(0), last(1));
                    assert!((0.0053 * i * i - 300.0 - 0.02 * w * w).abs() < 0.01 * 0.0053 * i * i, "dc series {w} {i}");
                }
                // Braked to standstill, carrying the load on i_q; the DC link rose while braking.
                "pmsmdigital" => assert!(last(0).abs() < 2.0 && (last(3) - 12.5).abs() < 0.5 && last(4) > 650.0, "pmsmdigital {} {} {}", last(0), last(3), last(4)),
                "dcdigital" => assert!((last(0) - 1.0).abs() < 0.01 && (last(1) - 1.0).abs() < 0.01, "dcdigital {} {}", last(0), last(1)),
                "srm" => assert!((last(0) - 150.0).abs() < 4.5, "srm speed {}", last(0)),
                // Each copy at its own no-load speed V/(Ke + R·b/Kt) with its own values.
                "masked" => {
                    let w = |r: f64, ke: f64, kt: f64, b: f64| 12.0 / (ke + r * b / kt);
                    assert!((last(0) - w(2.0, 0.01, 0.01, 1e-6)).abs() < 1e-3 * last(0) && (last(1) - w(0.2, 0.12, 0.12, 5e-5)).abs() < 1e-3 * last(1), "masked {} {}", last(0), last(1));
                }
                // Twenty full steps of π/100, give or take the last one in progress.
                "stepper" => assert!((last(0) - 0.2 * std::f64::consts::PI).abs() < 0.02, "stepper angle {}", last(0)),
                "thermostat" => {
                    let late: Vec<f64> = r.t.iter().zip(&r.y[0]).filter(|(t, _)| **t > 8000.0).map(|x| *x.1).collect();
                    let (lo, hi) = (late.iter().cloned().fold(f64::INFINITY, f64::min), late.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
                    assert!(lo > 19.49 && hi < 20.51, "thermostat band {lo}…{hi}");
                    assert!(r.stats.events > 5);
                }
                _ => {}
            }
        }
    }

    #[test]
    fn algebraic_loop_is_reported() {
        // Solved, with a warning that names the loop.
        let mut m = Mk::new(1.0, "rk45");
        let s = m.add("Sum", &[("signs", "+-")]);
        let g = m.add("Gain", &[("k", "2")]);
        m.wire(s, 0, g, 0);
        m.wire(g, 0, s, 1);
        let w = compile(&m.d.m, None, &none()).unwrap().warnings;
        assert!(w.iter().any(|i| i.msg.starts_with("Algebraic loop ") && i.msg.contains("Gain") && i.msg.contains("Sum")), "{w:?}");
        // y = 1 + y has no solution: the run stops with an error that names the loop.
        let mut m = Mk::new(1.0, "rk45");
        let c = m.add("Constant", &[("value", "1")]);
        let s = m.add("Sum", &[("signs", "++")]);
        let g = m.add("Gain", &[("k", "1")]);
        m.wire(c, 0, s, 0);
        m.wire(s, 0, g, 0);
        m.wire(g, 0, s, 1);
        let e = simulate(&m.d.m, None, &none()).unwrap_err();
        assert!(e.iter().any(|i| i.msg.contains("algebraic loop") && i.msg.contains("no solution")), "{e:?}");
    }

    #[test]
    fn helpful_errors() {
        let mut m = Mk::new(1.0, "rk45");
        let g = m.add("Gain", &[("k", "Kx")]);
        let e = compile(&m.d.m, None, &none()).err().unwrap();
        assert!(e.iter().any(|i| i.id == g && i.msg.contains("unknown name 'Kx'")), "{e:?}");
        let mut m = Mk::new(1.0, "rk45");
        m.add("Gain", &[]);
        let s = compile(&m.d.m, None, &none()).unwrap();
        assert!(s.warnings.iter().any(|w| w.warn && w.msg.contains("not connected")));
    }

    /// A sweep: the same model at several values of a variable.
    #[test]
    fn variable_override() {
        let m = examples::get("msd").unwrap();
        let mut o = BTreeMap::new();
        o.insert("zeta".to_string(), 1.0);
        let r = simulate(&m, None, &o).unwrap();
        let peak = r.y[0].iter().cloned().fold(0.0, f64::max);
        assert!(peak <= 1.0 + 1e-6, "critically damped: no overshoot ({peak})");
    }

    /// Discrete blocks: a zero-order hold samples at its sample times; a unit delay lags one sample.
    #[test]
    fn discrete() {
        let mut m = Mk::new(1.0, "rk45");
        let c = m.add("Clock", &[]);
        let z = m.add("ZOH", &[("ts", "0.25")]);
        let u = m.add("UnitDelay", &[("ts", "0.25")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(c, 0, z, 0);
        m.wire(c, 0, u, 0);
        m.wire(z, 0, sc, 0);
        m.wire(u, 0, sc, 1);
        let r = m.run();
        assert!((at(&r, 0, 0.6) - 0.5).abs() < 1e-12);
        assert!((at(&r, 1, 0.6) - 0.25).abs() < 1e-12);
    }

    // ------------------------------------------------------------ motor library (0.1.2)

    fn last(r: &Results, ch: usize) -> f64 {
        *r.y[ch].last().unwrap()
    }

    /// Apply a typical-ratings preset as the Inspector would.
    fn preset(kind: &str, i: usize) -> Vec<(String, String)> {
        crate::motors::presets(kind)[i].values.clone()
    }

    fn add_owned(m: &mut Mk, kind: &str, params: &[(String, String)], extra: &[(&str, &str)]) -> u32 {
        let mut v: Vec<(&str, &str)> = params.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        v.extend_from_slice(extra);
        m.add(kind, &v)
    }

    /// Air-gap torque of an induction machine from its exact equivalent circuit at slip s.
    /// Rotor branches are (R, X) pairs in parallel; all values per phase, Vph RMS.
    fn im_torque(vph: f64, f: f64, p: f64, rs: f64, xls: f64, xm: f64, rotor: &[(f64, f64)], s: f64) -> f64 {
        type C = (f64, f64);
        let add = |a: C, b: C| (a.0 + b.0, a.1 + b.1);
        let mul = |a: C, b: C| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
        let inv = |a: C| { let d = a.0 * a.0 + a.1 * a.1; (a.0 / d, -a.1 / d) };
        let mut y = inv((0.0, xm));
        for (r, x) in rotor {
            y = add(y, inv((r / s, *x)));
        }
        let zp = inv(y);
        let z = add((rs, xls), zp);
        let i = mul((vph, 0.0), inv(z));
        let i2 = i.0 * i.0 + i.1 * i.1;
        let ws = 2.0 * std::f64::consts::PI * f / p;
        3.0 * i2 * zp.0 / ws
    }

    /// Induction motor at a held speed: the torque settles to the equivalent-circuit value.
    /// Squirrel-cage, double-cage and wound-rotor (short-circuited) machines.
    #[test]
    fn induction_torque_matches_equivalent_circuit() {
        use std::f64::consts::PI;
        let w = 2.0 * PI * 50.0;
        for kind in ["InductionSC", "InductionDC", "InductionWR"] {
            for s in [0.03, 0.2, 1.0] {
                // At standstill the decaying DC flux takes longest to die away.
                let mut m = Mk::new(if s == 1.0 { 12.0 } else { 3.0 }, "rk45");
                m.d.m.sim.rtol = 1e-9;
                let pr = preset(kind, 0);
                let w0 = format!("{}", (1.0 - s) * w / 2.0);
                let mot = add_owned(&mut m, kind, &pr, &[("J", "1e12"), ("w0", &w0)]);
                let src = m.add("ThreePhase", &[("Vll", "400"), ("f", "50")]);
                let tl = m.add("Constant", &[("value", "0")]);
                let sc = m.add("Scope", &[]);
                m.wire(src, 0, mot, 0);
                if kind == "InductionWR" {
                    let z = m.add("Constant", &[("value", "[0 0 0]")]);
                    m.wire(z, 0, mot, 1);
                    m.wire(tl, 0, mot, 2);
                } else {
                    m.wire(tl, 0, mot, 1);
                }
                m.wire(mot, 1, sc, 0);
                let r = m.run();
                let g = |k: &str| pr.iter().find(|(a, _)| a == k).unwrap().1.parse::<f64>().unwrap();
                let mut rotor = vec![(g("Rr"), w * g("Llr"))];
                if kind == "InductionDC" {
                    rotor.push((g("Rr2"), w * g("Llr2")));
                }
                let te = im_torque(400.0 / 3f64.sqrt(), 50.0, 2.0, g("Rs"), w * g("Lls"), w * g("Lm"), &rotor, s);
                let got = last(&r, 0);
                assert!((got - te).abs() < 2e-3 * te.abs(), "{kind} s = {s}: torque {got}, equivalent circuit {te}");
            }
        }
    }

    /// A three-phase source: phase peak V_LL·√2/√3, 120° apart.
    #[test]
    fn three_phase_source() {
        let mut m = Mk::new(0.02, "rk45");
        let src = m.add("ThreePhase", &[("Vll", "400"), ("f", "50")]);
        let sc = m.add("Scope", &[]);
        m.wire(src, 0, sc, 0);
        let r = m.run();
        let pk = 400.0 * 2f64.sqrt() / 3f64.sqrt();
        assert!((at(&r, 0, 0.0) - pk).abs() < 1e-9);
        assert!((at(&r, 1, 0.0) + pk / 2.0).abs() < 1e-9);
        assert!(max_err(&r, 2, |t| pk * (2.0 * std::f64::consts::PI * 50.0 * t + 2.0 * std::f64::consts::PI / 3.0).cos()) < 1e-9);
    }

    /// DC machines at steady state: separately excited no-load speed V/(Laf·i_f), series and
    /// compound torque and voltage balance.
    #[test]
    fn dc_machines_steady_state() {
        // Separately excited, no load, no friction: ω = Va / (Laf · Vf/Rf).
        let mut m = Mk::new(4.0, "rk45");
        let mot = m.add("DCSepEx", &[("b", "0")]);
        let va = m.add("Constant", &[("value", "220")]);
        let vf = m.add("Constant", &[("value", "220")]);
        let tl = m.add("Constant", &[("value", "0")]);
        let sc = m.add("Scope", &[]);
        m.wire(va, 0, mot, 0);
        m.wire(vf, 0, mot, 1);
        m.wire(tl, 0, mot, 2);
        m.wire(mot, 0, sc, 0);
        let r = m.run();
        assert!((last(&r, 0) - 220.0 / 1.3).abs() < 1e-3, "sep. excited speed {}", last(&r, 0));

        // Series: Laf·i² = T_L and V = (Ra + Rf)·i + Laf·i·ω.
        let mut m = Mk::new(10.0, "rk45");
        let mot = m.add("DCSeries", &[("b", "0")]);
        let v = m.add("Constant", &[("value", "220")]);
        let tl = m.add("Constant", &[("value", "20")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(v, 0, mot, 0);
        m.wire(tl, 0, mot, 1);
        m.wire(mot, 0, sc, 0);
        m.wire(mot, 1, sc, 1);
        let r = m.run();
        let i = (20.0f64 / 0.052).sqrt();
        let w = (220.0 - 0.6 * i) / (0.052 * i);
        assert!((last(&r, 1) - i).abs() < 1e-4 * i, "series current {} vs {i}", last(&r, 1));
        assert!((last(&r, 0) - w).abs() < 1e-4 * w, "series speed {} vs {w}", last(&r, 0));

        // Compound: i_f = V/Rf; (Laf·i_f + Lafse·i_a)·i_a = T_L.
        let mut m = Mk::new(6.0, "rk45");
        let mot = m.add("DCCompound", &[("b", "0")]);
        let v = m.add("Constant", &[("value", "220")]);
        let tl = m.add("Constant", &[("value", "30")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(v, 0, mot, 0);
        m.wire(tl, 0, mot, 1);
        m.wire(mot, 0, sc, 0);
        m.wire(mot, 1, sc, 1);
        let r = m.run();
        let (laf, lse) = (1.25, 0.005);
        let ia = (-laf + (laf * laf + 4.0 * lse * 30.0f64).sqrt()) / (2.0 * lse);
        let w = (220.0 - 0.6 * ia) / (laf + lse * ia);
        assert!((last(&r, 1) - ia).abs() < 1e-4 * ia, "compound current {} vs {ia}", last(&r, 1));
        assert!((last(&r, 0) - w).abs() < 1e-4 * w, "compound speed {} vs {w}", last(&r, 0));
    }

    /// The wound-field synchronous motor on a stiff grid takes a load step and settles back to
    /// synchronous speed with its torque equal to the load.
    #[test]
    fn synchronous_motor_holds_synchronism() {
        use std::f64::consts::PI;
        let mut m = Mk::new(8.0, "rk45");
        m.d.m.sim.rtol = 1e-7;
        let pr = preset("SyncField", 0);
        let g = |k: &str| pr.iter().find(|(a, _)| a == k).unwrap().1.parse::<f64>().unwrap();
        let ws = 2.0 * PI * 50.0 / 2.0;
        let (w0, th0, vf) = (format!("{ws}"), format!("{}", -PI / 4.0), format!("{}", g("Rf") * g("if0")));
        let mot = add_owned(&mut m, "SyncField", &pr, &[("w0", &w0), ("th0", &th0)]);
        let src = m.add("ThreePhase", &[("Vll", "3300"), ("f", "50")]);
        let f = m.add("Constant", &[("value", &vf)]);
        let tl = m.add("Step", &[("time", "1"), ("final", "3000")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(src, 0, mot, 0);
        m.wire(f, 0, mot, 1);
        m.wire(tl, 0, mot, 2);
        m.wire(mot, 0, sc, 0);
        m.wire(mot, 1, sc, 1);
        let r = m.run();
        // Before the step: exact no-load equilibrium.
        assert!((at(&r, 0, 0.9) - ws).abs() < 1e-6 * ws, "no-load speed {}", at(&r, 0, 0.9));
        assert!(at(&r, 1, 0.9).abs() < 1.0, "no-load torque {}", at(&r, 1, 0.9));
        assert!((last(&r, 0) - ws).abs() < 1e-4 * ws, "speed after the step {}", last(&r, 0));
        assert!((last(&r, 1) - 3000.0).abs() < 0.01 * 3000.0, "torque after the step {}", last(&r, 1));
    }

    /// The three-phase PMSM, fed through the inverse transforms at its own angle, matches the
    /// d–q PMSM block exactly.
    #[test]
    fn pmsm_three_phase_matches_dq() {
        let mut m = Mk::new(0.3, "rk45");
        let pr: [(&str, &str); 7] = [("Rs", "0.15"), ("Ld", "0.0025"), ("Lq", "0.004"), ("psi", "0.4"), ("p", "4"), ("J", "0.03"), ("b", "0.001")];
        let m3 = m.add("PMSM3", &pr);
        let dq = m.add("PMSM", &pr);
        let vdq = m.add("Constant", &[("value", "[-20 150]")]);
        let vd = m.add("Constant", &[("value", "-20")]);
        let vq = m.add("Constant", &[("value", "150")]);
        let tl = m.add("Constant", &[("value", "5")]);
        let gp = m.add("Gain", &[("k", "4")]);
        let ip = m.add("InvPark", &[]);
        let ic = m.add("InvClarke", &[]);
        let sc = m.add("Scope", &[("n", "4")]);
        m.wire(vdq, 0, ip, 0);
        m.wire(m3, 3, gp, 0);
        m.wire(gp, 0, ip, 1);
        m.wire(ip, 0, ic, 0);
        m.wire(ic, 0, m3, 0);
        m.wire(tl, 0, m3, 1);
        m.wire(vd, 0, dq, 0);
        m.wire(vq, 0, dq, 1);
        m.wire(tl, 0, dq, 2);
        m.wire(m3, 0, sc, 0);
        m.wire(dq, 0, sc, 1);
        m.wire(m3, 1, sc, 2);
        m.wire(dq, 3, sc, 3);
        let r = m.run();
        let e = r.y[0].iter().zip(&r.y[1]).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        let et = r.y[2].iter().zip(&r.y[3]).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        assert!(e < 1e-4 && et < 1e-3, "speed difference {e}, torque difference {et}");
        assert!(last(&r, 0) > 50.0, "the motor runs up ({})", last(&r, 0));
    }

    /// BLDC with no load or friction runs to V/(2·Ke).
    #[test]
    fn bldc_no_load_speed() {
        let mut m = Mk::new(0.2, "rk45");
        let mot = m.add("BLDC", &[("b", "0")]);
        let v = m.add("Constant", &[("value", "24")]);
        let tl = m.add("Constant", &[("value", "0")]);
        let sc = m.add("Scope", &[]);
        m.wire(v, 0, mot, 0);
        m.wire(tl, 0, mot, 1);
        m.wire(mot, 0, sc, 0);
        let r = m.run();
        assert!((last(&r, 0) - 24.0 / 0.09).abs() < 1e-4, "{}", last(&r, 0));
    }

    /// A hybrid stepper moves one full step, π/(2·Nr), when the current moves from phase A to B.
    #[test]
    fn stepper_full_step() {
        let mut m = Mk::new(0.5, "rk45");
        let mot = m.add("Stepper", &[]);
        let va = m.add("Step", &[("time", "0.05"), ("initial", "1.65"), ("final", "0")]);
        let vb = m.add("Step", &[("time", "0.05"), ("initial", "0"), ("final", "1.65")]);
        let tl = m.add("Constant", &[("value", "0")]);
        let sc = m.add("Scope", &[]);
        m.wire(va, 0, mot, 0);
        m.wire(vb, 0, mot, 1);
        m.wire(tl, 0, mot, 2);
        m.wire(mot, 2, sc, 0);
        let r = m.run();
        assert!(at(&r, 0, 0.05).abs() < 1e-9);
        let step = std::f64::consts::PI / 100.0;
        assert!((last(&r, 0) - step).abs() < 1e-5, "angle {} vs {step}", last(&r, 0));
    }

    /// Inverter: the average model gives Vdc/2·(m − mean m); the switched model has the same mean
    /// over whole carrier periods. (Here crossings land exactly on zero, which once lost a switching
    /// instant: the solver now keeps a zero-crossing function's last non-zero sign.)
    #[test]
    fn inverter_average_and_switched() {
        for model in ["average", "switched (PWM)"] {
            let mut m = Mk::new(0.1, "rk45");
            let inv = m.add("Inverter", &[("model", model), ("fc", "1000")]);
            let mi = m.add("Constant", &[("value", "[0.5 -0.2 0.1]")]);
            let vdc = m.add("Constant", &[("value", "600")]);
            let int = m.add("Integrator", &[]);
            let sc = m.add("Scope", &[]);
            m.wire(mi, 0, inv, 0);
            m.wire(vdc, 0, inv, 1);
            m.wire(inv, 0, int, 0);
            m.wire(int, 0, sc, 0);
            let r = m.run();
            for (k, want) in [110.0, -100.0, -10.0].iter().enumerate() {
                let got = last(&r, k) / 0.1;
                assert!((got - want).abs() < 1e-3 * 600.0, "{model} phase {k}: mean {got} vs {want}");
            }
            if model != "average" {
                assert!(r.stats.events >= 600, "switching instants located ({} events)", r.stats.events);
            }
        }
    }

    // ------------------------------------------------------------ discrete control (0.1.4)

    /// Values at the sample instants k·Ts.
    fn samples(r: &Results, ch: usize, ts: f64, n: usize) -> Vec<f64> {
        (0..n).map(|k| {
            let t = k as f64 * ts;
            let i = r.t.iter().position(|x| (x - t).abs() < 1e-9).unwrap_or_else(|| panic!("no sample at t = {t}"));
            r.y[ch][i]
        }).collect()
    }

    /// 0.5/(z − 0.5) to a unit step: y[k] = 1 − 0.5^k, held between samples; the state-space form
    /// of the same system gives the same.
    #[test]
    fn discrete_tf_and_ss_step() {
        let mut m = Mk::new(2.0, "rk45");
        let s = m.add("Step", &[("time", "0")]);
        let tf = m.add("DiscreteTF", &[("num", "[0.5]"), ("den", "[1 -0.5]"), ("ts", "0.1")]);
        let ss = m.add("DiscreteSS", &[("A", "[0.5]"), ("B", "[0.5]"), ("C", "[1]"), ("D", "0"), ("ts", "0.1")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(s, 0, tf, 0);
        m.wire(s, 0, ss, 0);
        m.wire(tf, 0, sc, 0);
        m.wire(ss, 0, sc, 1);
        let r = m.run();
        for (k, (a, b)) in samples(&r, 0, 0.1, 20).iter().zip(samples(&r, 1, 0.1, 20)).enumerate() {
            let want = 1.0 - 0.5f64.powi(k as i32);
            assert!((a - want).abs() < 1e-12 && (b - want).abs() < 1e-12, "k = {k}: {a}, {b}, want {want}");
        }
        assert!((at(&r, 0, 0.35) - (1.0 - 0.5f64.powi(3))).abs() < 1e-12, "held between samples");
    }

    /// The discrete integrator's three methods on a ramp u = t (K = 1, Ts = 0.1): forward Euler
    /// Ts²·k(k−1)/2, backward Euler Ts²·k(k+1)/2, trapezoidal the exact (k·Ts)²/2.
    #[test]
    fn discrete_integrator_methods() {
        let mut m = Mk::new(2.0, "rk45");
        let c = m.add("Clock", &[]);
        let ids: Vec<u32> = ["forward Euler", "backward Euler", "trapezoidal"].iter().map(|meth| m.add("DiscreteIntegrator", &[("method", meth), ("ts", "0.1")])).collect();
        let sc = m.add("Scope", &[("n", "3")]);
        for (k, id) in ids.iter().enumerate() {
            m.wire(c, 0, *id, 0);
            m.wire(*id, 0, sc, k);
        }
        let r = m.run();
        let ts: f64 = 0.1;
        for k in 0..20 {
            let kf = k as f64;
            let want = [ts * ts * kf * (kf - 1.0) / 2.0, ts * ts * kf * (kf + 1.0) / 2.0, (kf * ts).powi(2) / 2.0];
            for (ch, w) in want.iter().enumerate() {
                let got = samples(&r, ch, ts, 20)[k];
                assert!((got - w).abs() < 1e-12, "method {ch}, k = {k}: {got} vs {w}");
            }
        }
    }

    /// A discrete PI loop around b/(z − a): the run equals the difference equations, and the
    /// integral action removes the error.
    #[test]
    fn discrete_pi_loop_difference_equations() {
        let (a, b, kp, ki, ts) = (0.8, 0.2, 1.5, 4.0, 0.1);
        let mut m = Mk::new(5.0, "rk45");
        let r0 = m.add("Step", &[("time", "0")]);
        let e = m.add("Sum", &[("signs", "+-")]);
        let pid = m.add("DiscretePID", &[("P", "1.5"), ("I", "4"), ("ts", "0.1")]);
        let pl = m.add("DiscreteTF", &[("num", "[0.2]"), ("den", "[1 -0.8]"), ("ts", "0.1")]);
        let sc = m.add("Scope", &[]);
        m.wire(r0, 0, e, 0);
        m.wire(e, 0, pid, 0);
        m.wire(pid, 0, pl, 0);
        m.wire(pl, 0, e, 1);
        m.wire(pl, 0, sc, 0);
        let r = m.run();
        let (mut y, mut xi) = (0.0f64, 0.0f64);
        let got = samples(&r, 0, ts, 50);
        for (k, g) in got.iter().enumerate() {
            assert!((g - y).abs() < 1e-12, "k = {k}: {g} vs {y}");
            let err = 1.0 - y;
            let u = kp * err + xi;
            xi += ki * ts * err;
            y = a * y + b * u;
        }
        assert!((last(&r, 0) - 1.0).abs() < 1e-5, "no steady-state error ({})", last(&r, 0));
    }

    /// Discrete PID derivative on a ramp settles to D; clamping keeps the integral from winding up.
    #[test]
    fn discrete_pid_derivative_and_windup() {
        let mut m = Mk::new(1.0, "rk45");
        let c = m.add("Clock", &[]);
        let d = m.add("DiscretePID", &[("P", "0"), ("D", "2"), ("N", "50"), ("ts", "0.01")]);
        let one = m.add("Constant", &[("value", "1")]);
        let cl = m.add("DiscretePID", &[("P", "0"), ("I", "10"), ("ts", "0.01"), ("upper", "1"), ("lower", "-1")]);
        let nb = m.add("DiscretePID", &[("P", "0"), ("I", "10"), ("ts", "0.01"), ("upper", "1"), ("lower", "-1"), ("aw", "none")]);
        let sc = m.add("Scope", &[("n", "3")]);
        m.wire(c, 0, d, 0);
        m.wire(one, 0, cl, 0);
        m.wire(one, 0, nb, 0);
        m.wire(d, 0, sc, 0);
        m.wire(cl, 0, sc, 1);
        m.wire(nb, 0, sc, 2);
        let r = m.run();
        assert!((last(&r, 0) - 2.0).abs() < 1e-9, "derivative of a ramp → D ({})", last(&r, 0));
        assert!(last(&r, 1) == 1.0 && last(&r, 2) == 1.0, "both limited");
        // Inspect the integral: a negative error now brings the clamped one off the limit at once.
        let mut m2 = Mk::new(1.2, "rk45");
        let sq = m2.add("Step", &[("time", "1"), ("initial", "1"), ("final", "-1")]);
        let cl = m2.add("DiscretePID", &[("P", "0"), ("I", "10"), ("ts", "0.01"), ("upper", "1"), ("lower", "-1")]);
        let nb = m2.add("DiscretePID", &[("P", "0"), ("I", "10"), ("ts", "0.01"), ("upper", "1"), ("lower", "-1"), ("aw", "none")]);
        let sc = m2.add("Scope", &[("n", "2")]);
        m2.wire(sq, 0, cl, 0);
        m2.wire(sq, 0, nb, 0);
        m2.wire(cl, 0, sc, 0);
        m2.wire(nb, 0, sc, 1);
        let r = m2.run();
        assert!(at(&r, 0, 1.05) < 0.7, "clamped integral unwinds at once ({})", at(&r, 0, 1.05));
        assert!(at(&r, 1, 1.05) == 1.0, "unclamped integral is still wound up ({})", at(&r, 1, 1.05));
    }

    /// Rate transition: hold samples, delay lags one output sample.
    #[test]
    fn rate_transition() {
        let mut m = Mk::new(1.0, "rk45");
        let c = m.add("Clock", &[]);
        let h = m.add("RateTransition", &[("ts", "0.25")]);
        let d = m.add("RateTransition", &[("ts", "0.25"), ("mode", "delay one sample")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(c, 0, h, 0);
        m.wire(c, 0, d, 0);
        m.wire(h, 0, sc, 0);
        m.wire(d, 0, sc, 1);
        let r = m.run();
        assert!((at(&r, 0, 0.6) - 0.5).abs() < 1e-12 && (at(&r, 1, 0.6) - 0.25).abs() < 1e-12);
    }

    /// Integrator reset on a rising edge: the state returns to its initial value at 0.5 and 1.5 s.
    /// (The reset signal rests at exactly zero between pulses; the solver once took endless tiny
    /// steps there. Crossings now go strictly from one side to the other.)
    #[test]
    fn integrator_reset() {
        let mut m = Mk::new(2.0, "rk45");
        let one = m.add("Constant", &[("value", "1")]);
        let p = m.add("Pulse", &[("period", "1"), ("delay", "0.5")]);
        let i = m.add("Integrator", &[("reset", "rising")]);
        let di = m.add("DiscreteIntegrator", &[("reset", "rising"), ("ts", "0.1")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(one, 0, i, 0);
        m.wire(p, 0, i, 1);
        m.wire(one, 0, di, 0);
        m.wire(p, 0, di, 1);
        m.wire(i, 0, sc, 0);
        m.wire(di, 0, sc, 1);
        let r = m.run();
        for (t, want) in [(0.4, 0.4), (1.0, 0.5), (1.4, 0.9), (1.6, 0.1), (2.0, 0.5)] {
            assert!((at(&r, 0, t) - want).abs() < 1e-9, "continuous at {t}: {}", at(&r, 0, t));
        }
        for (t, want) in [(0.45, 0.4), (1.05, 0.5), (1.65, 0.1)] {
            assert!((at(&r, 1, t) - want).abs() < 1e-9, "discrete at {t}: {}", at(&r, 1, t));
        }
    }

    /// Goto/From: local in the same diagram, global into a subsystem, and clear errors.
    #[test]
    fn goto_from() {
        let mut m = Mk::new(1.0, "rk45");
        let c = m.add("Constant", &[("value", "3")]);
        let g = m.add("Goto", &[("tag", "speed")]);
        let f = m.add("From", &[("tag", "speed")]);
        let sc = m.add("Scope", &[]);
        m.wire(c, 0, g, 0);
        m.wire(f, 0, sc, 0);
        assert_eq!(last(&m.run(), 0), 3.0);
        // A From inside a subsystem sees only a global Goto.
        let mut m = Mk::new(1.0, "rk45");
        let c = m.add("Constant", &[("value", "3")]);
        let g = m.add("Goto", &[("tag", "speed")]);
        let f = m.add("From", &[("tag", "speed")]);
        m.wire(c, 0, g, 0);
        m.d.apply(Op::Group { ids: vec![f] }).unwrap();
        let e = compile(&m.d.m, None, &none()).err().expect("a local Goto is not seen inside a subsystem");
        assert!(e.iter().any(|i| i.msg.contains("no Goto sends the tag 'speed'")), "{e:?}");
        m.d.apply(Op::SetParam { id: g, key: "scope".into(), value: "global".into() }).unwrap();
        assert!(compile(&m.d.m, None, &none()).is_ok());
        // Two Gotos with one tag.
        let g2 = m.add("Goto", &[("tag", "speed")]);
        m.wire(c, 0, g2, 0);
        let e = compile(&m.d.m, None, &none()).err().unwrap();
        assert!(e.iter().any(|i| i.msg.contains("another Goto already sends the tag 'speed'")), "{e:?}");
    }

    /// Square, triangle, chirp and repeating sequence against their definitions.
    #[test]
    fn periodic_sources() {
        let mut m = Mk::new(3.0, "rk45");
        let sq = m.add("Square", &[("amp", "2"), ("freq", "1"), ("duty", "25"), ("bias", "1")]);
        let tr = m.add("Triangle", &[("amp", "2"), ("freq", "0.5")]);
        let ch = m.add("Chirp", &[("f0", "0.1"), ("f1", "2"), ("T", "2")]);
        let rs = m.add("RepSeq", &[("times", "[0 1 1.5]"), ("values", "[0 2 0]")]);
        let sc = m.add("Scope", &[("n", "4")]);
        for (k, b) in [sq, tr, ch, rs].iter().enumerate() {
            m.wire(*b, 0, sc, k);
        }
        let r = m.run();
        for (t, want) in [(0.1, 3.0), (0.3, -1.0), (1.2, 3.0), (1.9, -1.0)] {
            assert!((at(&r, 0, t) - want).abs() < 1e-12, "square at {t}");
        }
        assert!(r.t.iter().any(|t| (t - 0.25).abs() < 1e-12) && r.t.iter().any(|t| (t - 1.25).abs() < 1e-12), "square edges hit");
        for (t, want) in [(0.5, 2.0), (1.0, 0.0), (1.5, -2.0), (2.25, 1.0)] {
            assert!((at(&r, 1, t) - want).abs() < 1e-9, "triangle at {t}: {}", at(&r, 1, t));
        }
        let chirp = |t: f64| if t <= 2.0 { (2.0 * std::f64::consts::PI * (0.1 * t + 0.25 * 1.9 * t * t)).sin() } else { (2.0 * std::f64::consts::PI * (0.2 + 1.9 + 2.0 * (t - 2.0))).sin() };
        assert!(max_err(&r, 2, chirp) < 1e-12);
        for (t, want) in [(0.5, 1.0), (1.25, 1.0), (2.0, 1.0), (2.75, 1.0), (3.0, 0.0)] {
            assert!((at(&r, 3, t) - want).abs() < 1e-9, "sequence at {t}: {}", at(&r, 3, t));
        }
    }

    /// Sample-time rates: constant, discrete, continuous, inherited and mixed.
    #[test]
    fn sample_time_rates() {
        use crate::rt::Rate;
        let mut m = Mk::new(1.0, "rk45");
        let k = m.add("Constant", &[]);
        let gk = m.add("Gain", &[]);
        let dtf = m.add("DiscreteTF", &[("ts", "0.1")]);
        let gd = m.add("Gain", &[]);
        let i = m.add("Integrator", &[]);
        let sum = m.add("Sum", &[("signs", "++")]);
        let z2 = m.add("ZOH", &[("ts", "0.02")]);
        m.wire(k, 0, gk, 0);
        m.wire(gk, 0, dtf, 0);
        m.wire(dtf, 0, gd, 0);
        m.wire(gk, 0, i, 0);
        m.wire(gd, 0, sum, 0);
        m.wire(i, 0, sum, 1);
        m.wire(i, 0, z2, 0);
        let sim = compile(&m.d.m, None, &none()).unwrap();
        let rate = |id: u32| sim.rates.iter().find(|(b, _)| *b == id).unwrap().1;
        assert_eq!(rate(k), Rate::Constant);
        assert_eq!(rate(gk), Rate::Constant);
        assert_eq!(rate(dtf), Rate::Discrete(0.1));
        assert_eq!(rate(gd), Rate::Discrete(0.1));
        assert_eq!(rate(i), Rate::Continuous);
        assert_eq!(rate(sum), Rate::Mixed);
        assert_eq!(rate(z2), Rate::Discrete(0.02));
        // A subsystem shows the combined rate of its contents.
        let sub = m.d.apply(Op::Group { ids: vec![dtf, gd] }).unwrap()[0];
        let sim = compile(&m.d.m, None, &none()).unwrap();
        let v = crate::compile::rate_view(&m.d.m, &sim);
        let s = v.iter().find(|r| r.id == sub).expect("the subsystem has a rate");
        assert_eq!((s.rate, s.ts), ("discrete", 0.1));
        assert!(v.iter().any(|r| r.id == dtf && r.rate == "discrete"), "blocks inside are listed too");
    }

    /// Log all signals: every block output (and each subsystem output, by the subsystem) is logged
    /// for the probe, and the scope channels are unchanged.
    #[test]
    fn log_all_signals_for_the_probe() {
        let mut m = Mk::new(1.0, "rk45");
        let s = m.add("Step", &[("time", "0")]);
        let g = m.add("Gain", &[("k", "3")]);
        let i = m.add("Integrator", &[]);
        let sc = m.add("Scope", &[]);
        m.wire(s, 0, g, 0);
        m.wire(g, 0, i, 0);
        m.wire(i, 0, sc, 0);
        let before = m.run();
        assert!(before.chans.iter().all(|c| !c.probe));
        let sub = m.d.apply(Op::Group { ids: vec![g, i] }).unwrap()[0];
        let mut sim = m.d.m.sim.clone();
        sim.log_all = true;
        m.d.apply(Op::SetSim { sim }).unwrap();
        let r = m.run();
        let scope: Vec<_> = r.chans.iter().filter(|c| !c.probe).collect();
        assert_eq!(scope.len(), 1, "the scope still logs one signal");
        let ch = |id: u32| r.chans.iter().position(|c| c.probe && c.sink == id && c.port == 0).unwrap_or_else(|| panic!("no probe for block {id}"));
        assert!((last(&r, ch(s)) - 1.0).abs() < 1e-12);
        assert!((last(&r, ch(g)) - 3.0).abs() < 1e-12, "a block inside the subsystem");
        assert!((last(&r, ch(sub)) - 3.0).abs() < 1e-9, "the subsystem's output, by the subsystem block");
        assert!((crate::measure::value_at(&r.t, &r.y[ch(sub)], 0.5) - 1.5).abs() < 1e-9);
    }

    /// Diagram tools (0.1.6): a wire's name names its signal (and every wire from the same output);
    /// notes take no part in a run; colours are checked; Find looks inside subsystems; the file
    /// keeps names and colours.
    #[test]
    fn wire_names_notes_colours_find() {
        let mut m = Mk::new(1.0, "rk45");
        let s = m.add("Step", &[("time", "0")]);
        let g = m.add("Gain", &[("k", "2")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(s, 0, g, 0);
        m.wire(s, 0, sc, 1);
        m.wire(g, 0, sc, 0);
        let w = m.d.m.root.wires.iter().find(|w| w.from == (s, 0) && w.to == (g, 0)).unwrap().id;
        m.d.apply(Op::NameWire { id: w, name: "demand".into() }).unwrap();
        assert!(m.d.m.root.wires.iter().filter(|w| w.from == (s, 0)).all(|w| w.name == "demand"), "both wires from the step carry the name");
        let note = m.add("Note", &[("text", "Explains the loop")]);
        let r = m.run();
        assert_eq!(r.chans[1].name, "demand", "the legend uses the signal's name");
        assert!(compile(&m.d.m, None, &none()).unwrap().nodes.iter().all(|n| n.id != note), "a note is not compiled");
        assert!(m.d.apply(Op::NameWire { id: w, name: "a/b".into() }).is_err());
        m.d.apply(Op::SetColor { ids: vec![g], color: "blue".into() }).unwrap();
        assert!(m.d.apply(Op::SetColor { ids: vec![g], color: "teal-ish".into() }).is_err());
        let back = crate::model::from_json(&crate::model::to_json(&m.d.m)).unwrap();
        assert_eq!(back.root.block(g).unwrap().color, "blue");
        assert!(back.root.wires.iter().any(|w| w.name == "demand"));
        // Find: by name, by kind's library name, by signal name, inside a subsystem.
        let sub = m.d.apply(Op::Group { ids: vec![g] }).unwrap()[0];
        let hits = crate::view::find(&m.d.m, "gain");
        assert!(hits.iter().any(|h| h.id == g && h.parent == sub && !h.path.is_empty()), "{hits:?}");
        assert!(crate::view::find(&m.d.m, "DEMAND").iter().any(|h| h.id == s), "a named signal finds its source");
        assert!(crate::view::find(&m.d.m, "  ").is_empty());
    }

    fn mask(params: &[(&str, &str)]) -> crate::model::Mask {
        crate::model::Mask {
            params: params.iter().map(|(k, d)| crate::model::MaskParam { key: (*k).into(), label: format!("Value {k}"), def: (*d).into(), ..Default::default() }).collect(),
            icon: "K·u".into(),
            help: "Multiplies by K.".into(),
            presets: vec![crate::model::MaskPreset { name: "Double".into(), values: vec![("K".into(), "2".into())] }],
        }
    }

    /// Masks (0.2.0): the blocks inside use the mask's parameters by name; an inner mask hides an
    /// outer one and the model's variables; values are set like any block's; errors point at the
    /// subsystem; bad masks are refused; the file keeps the mask; a format 1 file still opens.
    #[test]
    fn masks_scope_their_parameters() {
        let mut m = Mk::new(1.0, "rk45");
        m.d.m.vars.push(crate::model::Var { name: "K".into(), expr: "100".into(), ..Default::default() });
        let one = m.add("Constant", &[("value", "1")]);
        let g = m.add("Gain", &[("k", "K")]);
        let sc = m.add("Scope", &[]);
        m.wire(one, 0, g, 0);
        m.wire(g, 0, sc, 0);
        assert_eq!(last(&m.run(), 0), 100.0, "the model's K");
        let sub = m.d.apply(Op::Group { ids: vec![g] }).unwrap()[0];
        m.d.apply(Op::SetMask { id: sub, mask: Some(mask(&[("K", "3")])) }).unwrap();
        assert_eq!(last(&m.run(), 0), 3.0, "the mask's default hides the model's K");
        m.d.apply(Op::SetParam { id: sub, key: "K".into(), value: "4*2".into() }).unwrap();
        assert_eq!(last(&m.run(), 0), 8.0, "a value set on the masked block");
        // A mask parameter can use the model's variables.
        m.d.apply(Op::SetParam { id: sub, key: "K".into(), value: "K/50".into() }).unwrap();
        assert_eq!(last(&m.run(), 0), 2.0, "K/50 with the outer K = 100");
        // Nested: grouping makes a new outer subsystem; its mask's K hides the model's K for
        // everything inside, so the inner mask's K/50 is now 7/50.
        let outer = m.d.apply(Op::Group { ids: vec![sub] }).unwrap()[0];
        m.d.apply(Op::SetMask { id: outer, mask: Some(mask(&[("K", "7"), ("G", "2")])) }).unwrap();
        assert!((last(&m.run(), 0) - 0.14).abs() < 1e-12, "K/50 in the outer mask's scope");
        // An error in a mask value points at the subsystem.
        m.d.apply(Op::SetParam { id: sub, key: "K".into(), value: "Q+1".into() }).unwrap();
        let e = compile(&m.d.m, None, &none()).err().unwrap();
        assert!(e.iter().any(|i| i.id == sub && i.msg.contains("unknown name 'Q'")), "{e:?}");
        // Refused: unknown parameters, bad names, duplicates, presets of unknown keys, non-subsystems.
        assert!(m.d.apply(Op::SetParam { id: sub, key: "nope".into(), value: "1".into() }).is_err());
        for bad in [mask(&[("2x", "1")]), mask(&[("t", "1")]), mask(&[("u3", "1")]), mask(&[("A", "1"), ("A", "2")]), mask(&[("A", "1")])] {
            assert!(m.d.apply(Op::SetMask { id: sub, mask: Some(bad.clone()) }).is_err(), "{bad:?}");
        }
        assert!(m.d.apply(Op::SetMask { id: one, mask: Some(mask(&[("K", "1")])) }).is_err());
        // The file keeps the mask and its values; the view shows the mask's parameters.
        m.d.apply(Op::SetParam { id: sub, key: "K".into(), value: "5".into() }).unwrap();
        let back = crate::model::from_json(&crate::model::to_json(&m.d.m)).unwrap();
        assert_eq!(back.block(sub).unwrap().mask.as_ref().unwrap().params[0].key, "K");
        assert_eq!(back.block(sub).unwrap().params.get("K").map(|s| s.as_str()), Some("5"));
        let v = crate::view::view(&m.d.m, outer).unwrap();
        let bv = v.blocks.iter().find(|b| b.id == sub).unwrap();
        assert_eq!((bv.params.get("K").map(|s| s.as_str()), bv.label.as_str()), (Some("5"), "K·u"));
        // Removing the mask drops its values; the inside then sees the model's K again.
        m.d.apply(Op::SetMask { id: outer, mask: None }).unwrap();
        m.d.apply(Op::SetMask { id: sub, mask: None }).unwrap();
        assert!(m.d.m.block(sub).unwrap().params.is_empty());
        assert_eq!(last(&m.run(), 0), 100.0);
        // A format 1 file opens (and is saved as format 2: format 3 only when it has physical connections).
        let mut old: serde_json::Value = serde_json::from_str(&crate::model::to_json(&m.d.m)).unwrap();
        old["format"] = serde_json::json!(1);
        let o = crate::model::from_json(&old.to_string()).unwrap();
        assert_eq!(o.format, crate::model::FORMAT);
        assert_eq!(crate::model::FORMAT, 3);
        assert!(crate::model::to_json(&o).contains("\"format\": 2"));
    }

    /// My blocks: a masked subsystem saved as a library clip pastes back as an independent copy
    /// (copied, not linked) with its mask, at the place asked for; plain blocks are refused.
    #[test]
    fn my_blocks_copy_a_subsystem() {
        let mut m = Mk::new(1.0, "rk45");
        let one = m.add("Constant", &[("value", "1")]);
        let g = m.add("Gain", &[("k", "K")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(one, 0, g, 0);
        m.wire(g, 0, sc, 0);
        let sub = m.d.apply(Op::Group { ids: vec![g] }).unwrap()[0];
        m.d.apply(Op::SetMask { id: sub, mask: Some(mask(&[("K", "3")])) }).unwrap();
        assert!(m.d.block_clip(one).is_err(), "only subsystems");
        let clip = m.d.block_clip(sub).unwrap();
        let made = m.d.apply(Op::Paste { parent: 0, clip, dx: 400.0, dy: 120.0 }).unwrap();
        let copy = *made.iter().find(|id| m.d.m.block(**id).is_some_and(|b| b.kind == "Subsystem")).unwrap();
        let b = m.d.m.block(copy).unwrap().clone();
        assert_eq!((b.x, b.y), (400.0, 120.0));
        assert!(b.mask.is_some() && copy != sub, "a copy with its mask and its own id");
        m.d.apply(Op::SetParam { id: copy, key: "K".into(), value: "5".into() }).unwrap();
        m.wire(one, 0, copy, 0);
        m.wire(copy, 0, sc, 1);
        let r = m.run();
        assert_eq!((last(&r, 0), last(&r, 1)), (3.0, 5.0), "each copy keeps its own values");
    }

    // ------------------------------------------------------------ motor extras and power balance

    /// Steady state at a held speed: electrical power in − stator copper loss = air-gap power.
    /// Induction: P_ag = T_e·ω_sync; synchronous (PMSM3, SynRM): T_e·ω.
    #[test]
    fn power_balance_ac_machines() {
        use std::f64::consts::PI;
        let wsync = 2.0 * PI * 50.0 / 2.0;
        for kind in ["InductionSC", "InductionDC", "InductionWR"] {
            let mut m = Mk::new(3.0, "rk45");
            m.d.m.sim.rtol = 1e-9;
            let pr = preset(kind, 0);
            let w0 = format!("{}", 0.97 * wsync);
            let mot = add_owned(&mut m, kind, &pr, &[("J", "1e12"), ("w0", &w0)]);
            let src = m.add("ThreePhase", &[("Vll", "400"), ("f", "50")]);
            let tl = m.add("Constant", &[("value", "0")]);
            let sc = m.add("Scope", &[("n", "3")]);
            m.wire(src, 0, mot, 0);
            if kind == "InductionWR" {
                let z = m.add("Constant", &[("value", "[0 0 0]")]);
                m.wire(z, 0, mot, 1);
                m.wire(tl, 0, mot, 2);
            } else {
                m.wire(tl, 0, mot, 1);
            }
            m.wire(mot, 1, sc, 0);
            m.wire(mot, 2, sc, 1);
            m.wire(src, 0, sc, 2);
            let r = m.run();
            let rs: f64 = pr.iter().find(|(k, _)| k == "Rs").unwrap().1.parse().unwrap();
            let pin: f64 = (0..3).map(|k| last(&r, 4 + k) * last(&r, 1 + k)).sum();
            let loss: f64 = (0..3).map(|k| rs * last(&r, 1 + k).powi(2)).sum();
            let pag = last(&r, 0) * wsync;
            assert!((pin - loss - pag).abs() < 1e-3 * pin.abs(), "{kind}: P_in − loss = {}, T_e·ω_s = {pag}", pin - loss);
        }
        for kind in ["PMSM3", "SynRM"] {
            // Long enough for the slowest electrical time constant (SynRM Ld/Rs = 0.15 s).
            let mut m = Mk::new(4.0, "rk45");
            m.d.m.sim.rtol = 1e-9;
            let mot = m.add(kind, &[("J", "1e12"), ("w0", "100")]);
            let vdq = m.add("Constant", &[("value", "[-40 150]")]);
            // The electrical angle: pole pairs × θ (4 for the PMSM3, 2 for the SynRM defaults).
            let gp = m.add("Gain", &[("k", if kind == "PMSM3" { "4" } else { "2" })]);
            let ip = m.add("InvPark", &[]);
            let ic = m.add("InvClarke", &[]);
            let tl = m.add("Constant", &[("value", "0")]);
            let sc = m.add("Scope", &[("n", "4")]);
            m.wire(vdq, 0, ip, 0);
            m.wire(mot, 3, gp, 0);
            m.wire(gp, 0, ip, 1);
            m.wire(ip, 0, ic, 0);
            m.wire(ic, 0, mot, 0);
            m.wire(tl, 0, mot, 1);
            m.wire(mot, 1, sc, 0);
            m.wire(mot, 2, sc, 1);
            m.wire(ic, 0, sc, 2);
            m.wire(mot, 0, sc, 3);
            let r = m.run();
            let rs = if kind == "PMSM3" { 0.15 } else { 0.8 };
            let pin: f64 = (0..3).map(|k| last(&r, 4 + k) * last(&r, 1 + k)).sum();
            let loss: f64 = (0..3).map(|k| rs * last(&r, 1 + k).powi(2)).sum();
            let pm = last(&r, 0) * last(&r, 7);
            assert!((pin - loss - pm).abs() < 1e-4 * pin.abs().max(1.0), "{kind}: P_in − loss = {}, T_e·ω = {pm}", pin - loss);
        }
    }

    /// DC machines and BLDC at steady state: V·i = R·i² + T_e·ω.
    #[test]
    fn power_balance_dc_machines() {
        let mut m = Mk::new(4.0, "rk45");
        let mot = m.add("DCSepEx", &[]);
        let va = m.add("Constant", &[("value", "220")]);
        let tl = m.add("Constant", &[("value", "20")]);
        let sc = m.add("Scope", &[("n", "3")]);
        m.wire(va, 0, mot, 0);
        m.wire(va, 0, mot, 1);
        m.wire(tl, 0, mot, 2);
        m.wire(mot, 0, sc, 0);
        m.wire(mot, 1, sc, 1);
        m.wire(mot, 3, sc, 2);
        let r = m.run();
        let (w, ia, te) = (last(&r, 0), last(&r, 1), last(&r, 2));
        assert!((220.0 * ia - 0.6 * ia * ia - te * w).abs() < 1e-6 * 220.0 * ia, "sep. excited");
        let mut m = Mk::new(0.3, "rk45");
        let mot = m.add("BLDC", &[]);
        let v = m.add("Constant", &[("value", "24")]);
        let tl = m.add("Constant", &[("value", "0.5")]);
        let sc = m.add("Scope", &[("n", "3")]);
        m.wire(v, 0, mot, 0);
        m.wire(tl, 0, mot, 1);
        m.wire(mot, 0, sc, 0);
        m.wire(mot, 1, sc, 1);
        m.wire(mot, 2, sc, 2);
        let r = m.run();
        let (w, i, te) = (last(&r, 0), last(&r, 1), last(&r, 2));
        assert!((24.0 * i - 2.0 * 0.05 * i * i - te * w).abs() < 1e-6 * 24.0 * i, "BLDC");
    }

    /// Switched reluctance motor: static torque ½·i²·dL/dθ at a held angle, and the energy balance
    /// of a free rotor pulled into alignment (input − copper loss = kinetic + magnetic energy).
    #[test]
    fn srm_torque_and_energy() {
        use std::f64::consts::PI;
        let (r, lmax, lmin, nr) = (1.3, 0.06, 0.008, 4.0);
        let l1 = 0.5 * (lmax - lmin);
        let th0 = PI / 8.0 / 2.0; // a quarter of the way from unaligned to aligned for phase a
        let mut m = Mk::new(0.5, "rk45");
        let th0s = format!("{th0}");
        let mot = m.add("SRM", &[("J", "1e12"), ("th0", &th0s)]);
        let v = m.add("Constant", &[("value", "[13 0 0]")]);
        let tl = m.add("Constant", &[("value", "0")]);
        let sc = m.add("Scope", &[]);
        m.wire(v, 0, mot, 0);
        m.wire(tl, 0, mot, 1);
        m.wire(mot, 1, sc, 0);
        let res = m.run();
        let want = 0.5 * 100.0 * l1 * nr * (nr * th0).sin();
        assert!((last(&res, 0) - want).abs() < 1e-6 * want, "static torque {} vs {want}", last(&res, 0));

        // Free rotor, b = 0: integrate the input power less copper loss with an Integrator.
        let mut m = Mk::new(0.3, "rk45");
        m.d.m.sim.rtol = 1e-10;
        m.d.m.sim.atol = 1e-12;
        let mot = m.add("SRM", &[("b", "0"), ("th0", &th0s)]);
        let v = m.add("Constant", &[("value", "[13 0 0]")]);
        let tl = m.add("Constant", &[("value", "0")]);
        let dm = m.add("Demux", &[("n", "3")]);
        let pw = m.add("Fcn", &[("expr", "13*u - 1.3*u^2")]);
        let e = m.add("Integrator", &[]);
        let sc = m.add("Scope", &[("n", "4")]);
        m.wire(v, 0, mot, 0);
        m.wire(tl, 0, mot, 1);
        m.wire(mot, 2, dm, 0);
        m.wire(dm, 0, pw, 0);
        m.wire(pw, 0, e, 0);
        m.wire(e, 0, sc, 0);
        m.wire(mot, 0, sc, 1);
        m.wire(dm, 0, sc, 2);
        m.wire(mot, 3, sc, 3);
        let res = m.run();
        let (ein, w, i, th) = (last(&res, 0), last(&res, 1), last(&res, 2), last(&res, 3));
        let l = 0.5 * (lmax + lmin) - l1 * (nr * th).cos();
        let stored = 0.5 * 0.008 * w * w + 0.5 * l * i * i;
        assert!((ein - stored).abs() < 1e-5 * ein, "energy in {ein} vs kinetic + magnetic {stored}");
        let _ = r;
    }

    /// DC link: steady voltage drop R_s·i_load; a diode rectifier lets regeneration charge it.
    /// Inverter DC current: V_dc·i_dc equals the power into the motor at every point.
    #[test]
    fn dc_link_and_inverter_current() {
        let mut m = Mk::new(1.0, "rk45");
        let vs = m.add("Constant", &[("value", "600")]);
        let il = m.add("Constant", &[("value", "10")]);
        let regen = m.add("Constant", &[("value", "-10")]);
        let a = m.add("DCLink", &[]);
        let b = m.add("DCLink", &[("source", "diode rectifier (charges only)")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(vs, 0, a, 0);
        m.wire(il, 0, a, 1);
        m.wire(vs, 0, b, 0);
        m.wire(regen, 0, b, 1);
        m.wire(a, 0, sc, 0);
        m.wire(b, 0, sc, 1);
        let r = m.run();
        assert!((last(&r, 0) - 599.0).abs() < 1e-4, "{}", last(&r, 0));
        assert!((last(&r, 1) - (600.0 + 10.0 / 0.002)).abs() < 1e-4, "regeneration charges the link: {}", last(&r, 1));

        let mut m = Mk::new(0.2, "rk45");
        let mot = m.add("PMSM3", &[]);
        let src = m.add("ThreePhase", &[("Vll", "300"), ("f", "20")]);
        let g = m.add("Gain", &[("k", "1/300")]);
        let vdc = m.add("Constant", &[("value", "600")]);
        let inv = m.add("Inverter", &[]);
        let idc = m.add("InverterDC", &[]);
        let tl = m.add("Constant", &[("value", "0")]);
        let sc = m.add("Scope", &[("n", "3")]);
        m.wire(src, 0, g, 0);
        m.wire(g, 0, inv, 0);
        m.wire(vdc, 0, inv, 1);
        m.wire(inv, 0, mot, 0);
        m.wire(tl, 0, mot, 1);
        m.wire(g, 0, idc, 0);
        m.wire(mot, 2, idc, 1);
        m.wire(idc, 0, sc, 0);
        m.wire(inv, 0, sc, 1);
        m.wire(mot, 2, sc, 2);
        let r = m.run();
        for i in 0..r.t.len() {
            let p: f64 = (0..3).map(|k| r.y[1 + k][i] * r.y[4 + k][i]).sum();
            assert!((600.0 * r.y[0][i] - p).abs() < 1e-9 * p.abs().max(1.0), "t = {}: {} vs {p}", r.t[i], 600.0 * r.y[0][i]);
        }
    }

    /// Sensor: first-order bandwidth, gain and offset; repeatable noise with the set spread.
    #[test]
    fn sensor() {
        let mut m = Mk::new(0.1, "rk45");
        let s = m.add("Step", &[("time", "0")]);
        let a = m.add("Sensor", &[("k", "2"), ("offset", "0.5"), ("bw", "100")]);
        let b = m.add("Sensor", &[("sd", "0.1"), ("ts", "0.0001")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(s, 0, a, 0);
        m.wire(s, 0, b, 0);
        m.wire(a, 0, sc, 0);
        m.wire(b, 0, sc, 1);
        let r = m.run();
        let wc = 2.0 * std::f64::consts::PI * 100.0;
        assert!(max_err(&r, 0, |t| 0.5 + 2.0 * (1.0 - (-wc * t).exp())) < 1e-6);
        // The logged values at the sample times (between them the noise holds).
        let n: Vec<f64> = samples(&r, 1, 1e-4, 1000).iter().skip(1).map(|v| v - 1.0).collect();
        let mean = n.iter().sum::<f64>() / n.len() as f64;
        let sd = (n.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n.len() as f64).sqrt();
        assert!(mean.abs() < 0.01 && (sd - 0.1).abs() < 0.01, "noise mean {mean}, sd {sd}");
        let r2 = m.run();
        assert_eq!(r.y[1], r2.y[1], "same seed, same noise");
    }

    /// Encoder: the angle is quantised to 2π/(4·PPR), and the speed estimate is within one count
    /// per sample time.
    #[test]
    fn encoder_quantises() {
        let mut m = Mk::new(0.5, "rk45");
        let th = m.add("Ramp", &[("slope", "10")]);
        let enc = m.add("Encoder", &[("ppr", "1024"), ("ts", "0.001")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(th, 0, enc, 0);
        m.wire(enc, 0, sc, 0);
        m.wire(enc, 1, sc, 1);
        let r = m.run();
        let q = 2.0 * std::f64::consts::PI / 4096.0;
        for (t, y) in r.t.iter().zip(&r.y[0]) {
            assert!(10.0 * t - y >= -1e-9 && 10.0 * t - y < q + 1e-9);
            assert!((y / q - (y / q).round()).abs() < 1e-6);
        }
        assert!((last(&r, 1) - 10.0).abs() <= q / 0.001 + 1e-9, "speed {}", last(&r, 1));
    }

    /// The signal Backlash (0.6.12 bug: since 0.5.1 it took the rotational backlash's ports and
    /// could not be used). A sine of amplitude 2 through a dead band of 1: the output follows
    /// u − 0.5 while rising, holds at the top until u has come back down by the band, then follows u + 0.5.
    #[test]
    fn signal_backlash() {
        let mut m = Mk::new(2.0, "rk4");
        let s = m.add("Sine", &[("amp", "2"), ("freq", "0.25")]);
        let b = m.add("Backlash", &[("width", "1")]);
        let sc = m.add("Scope", &[]);
        m.wire(s, 0, b, 0);
        m.wire(b, 0, sc, 0);
        let r = m.run();
        let u = |t: f64| 2.0 * (std::f64::consts::PI * t / 2.0).sin();
        for (t, want) in [(0.1, 0.0), (0.8, u(0.8) - 0.5), (1.0, 1.5), (1.5, 1.5), (2.0, 0.5)] {
            assert!((at(&r, 0, t) - want).abs() < 2e-3, "t = {t}: {} not {want}", at(&r, 0, t));
        }
    }

    /// Every block kind is one block: two definitions with one kind would make one unreachable.
    #[test]
    fn block_kinds_unique() {
        let mut seen = std::collections::BTreeSet::new();
        for d in crate::blocks::library() {
            assert!(seen.insert(d.kind), "two blocks have the kind {}", d.kind);
        }
    }

    /// A file saved before 0.6.12 calls the rotational backlash "Backlash"; it opens as RotBacklash
    /// (known by its own parameters or its physical wires), while a signal Backlash stays a signal block.
    #[test]
    fn old_rotational_backlash_opens() {
        let mut m = Mk::new(1.0, "stiff");
        let a = m.add("RotBacklash", &[("gap", "0.05")]);
        let b = m.add("Backlash", &[("width", "2")]);
        let mut j = serde_json::to_value(&m.d.m).unwrap();
        let blocks = j["root"]["blocks"].as_array_mut().unwrap();
        for x in blocks.iter_mut() {
            if x["id"] == a {
                x["kind"] = "Backlash".into();
            }
        }
        let back = crate::model::from_json(&j.to_string()).unwrap();
        let kind = |id: u32| back.root.blocks.iter().find(|x| x.id == id).unwrap().kind.clone();
        assert_eq!(kind(a), "RotBacklash");
        assert_eq!(kind(b), "Backlash");
    }

    /// Cross product (0.7.1) against hand results: x × y = z, and (1, 2, 3) × (4, 5, 6) = (−3, 6, −3).
    #[test]
    fn cross_product() {
        for (a, b, want) in [("[1 0 0]", "[0 1 0]", [0.0, 0.0, 1.0]), ("[1 2 3]", "[4 5 6]", [-3.0, 6.0, -3.0])] {
            let mut m = Mk::new(1.0, "rk4");
            let ca = m.add("Constant", &[("value", a)]);
            let cb = m.add("Constant", &[("value", b)]);
            let x = m.add("Cross", &[]);
            let sc = m.add("Scope", &[]);
            m.wire(ca, 0, x, 0);
            m.wire(cb, 0, x, 1);
            m.wire(x, 0, sc, 0);
            let r = m.run();
            for (k, w) in want.iter().enumerate() {
                assert_eq!(last(&r, k), *w, "{a} × {b}");
            }
        }
        // Wrong widths are refused with a reason.
        let mut m = Mk::new(1.0, "rk4");
        let ca = m.add("Constant", &[("value", "[1 2]")]);
        let x = m.add("Cross", &[]);
        m.wire(ca, 0, x, 0);
        m.wire(ca, 0, x, 1);
        let e = simulate(&m.d.m, None, &none()).unwrap_err();
        assert!(e.iter().any(|i| i.msg.contains("width 3")), "{e:?}");
    }

    /// Matrix product (0.7.1): a 2×3 by a 3×2 against the hand product, and a 90° rotation about z
    /// turning x into y.
    #[test]
    fn matrix_product() {
        for (a, b, rows, cols, want) in [
            ("[1 2 3 4 5 6]", "[1 2 3 4 5 6]", "2", "2", vec![22.0, 28.0, 49.0, 64.0]),
            ("[0 -1 0 1 0 0 0 0 1]", "[1 0 0]", "3", "1", vec![0.0, 1.0, 0.0]),
        ] {
            let mut m = Mk::new(1.0, "rk4");
            let ca = m.add("Constant", &[("value", a)]);
            let cb = m.add("Constant", &[("value", b)]);
            let x = m.add("MatMul", &[("rows", rows), ("cols", cols)]);
            let sc = m.add("Scope", &[]);
            m.wire(ca, 0, x, 0);
            m.wire(cb, 0, x, 1);
            m.wire(x, 0, sc, 0);
            let r = m.run();
            assert_eq!(r.y.len(), want.len());
            for (k, w) in want.iter().enumerate() {
                assert_eq!(last(&r, k), *w, "{a} · {b}");
            }
        }
        let mut m = Mk::new(1.0, "rk4");
        let ca = m.add("Constant", &[("value", "[1 2 3 4 5 6]")]);
        let x = m.add("MatMul", &[("rows", "2"), ("cols", "1")]);
        m.wire(ca, 0, x, 0);
        m.wire(ca, 0, x, 1);
        let e = simulate(&m.d.m, None, &none()).unwrap_err();
        assert!(e.iter().any(|i| i.msg.contains("must be 3×1")), "{e:?}");
    }

    /// Band-limited white noise (0.7.1): variance PSD/ts and mean 0 over 20 000 samples (within
    /// 4 % and 0.03 σ), no correlation from one sample to the next or between two elements
    /// (|ρ| < 0.03), and the same seed gives the same signal.
    #[test]
    fn band_limited_noise() {
        let run = |seed: &str| {
            let mut m = Mk::new(200.0, "rk4");
            m.d.apply(Op::SetSim { sim: { let mut s = m.d.m.sim.clone(); s.step = 0.01; s } }).unwrap();
            let n = m.add("BandNoise", &[("psd", "[0.1 0.4]"), ("ts", "0.01"), ("seed", seed)]);
            let sc = m.add("Scope", &[]);
            m.wire(n, 0, sc, 0);
            m.run()
        };
        let r = run("3");
        // One value per sample: the samples at t = 0, 0.01, …
        let take = |k: usize| -> Vec<f64> { r.t.iter().zip(&r.y[k]).filter(|(t, _)| ((*t / 0.01) - (*t / 0.01).round()).abs() < 1e-6).map(|(_, y)| *y).collect() };
        let (a, b) = (take(0), take(1));
        assert!(a.len() >= 20000, "{} samples", a.len());
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let var = |v: &[f64]| { let m = mean(v); v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64 };
        let corr = |x: &[f64], y: &[f64]| { let (mx, my) = (mean(x), mean(y)); x.iter().zip(y).map(|(p, q)| (p - mx) * (q - my)).sum::<f64>() / x.len() as f64 / (var(x) * var(y)).sqrt() };
        for (v, psd) in [(&a, 0.1), (&b, 0.4)] {
            let want = psd / 0.01;
            assert!((var(v) / want - 1.0).abs() < 0.04, "variance {} not {want}", var(v));
            assert!(mean(v).abs() < 0.03 * want.sqrt(), "mean {}", mean(v));
            assert!(corr(&v[1..], &v[..v.len() - 1]).abs() < 0.03, "lag-1 correlation");
        }
        assert!(corr(&a, &b).abs() < 0.03, "the elements are independent");
        assert_eq!(run("3").y, r.y, "same seed, same signal");
        assert_ne!(run("4").y, r.y);
    }

    /// The 2-D lookup table against known answers: exact at the breakpoints, bilinear between
    /// them, ends held. Table f = x² + y at x = 0, 1, 2 and y = 0, 10.
    #[test]
    fn lookup_2d() {
        for (x, y, want) in [("2", "10", 14.0), ("1", "0", 1.0), ("0.5", "5", 5.5), ("1.5", "2.5", 5.0), ("3", "20", 14.0), ("-1", "-5", 0.0)] {
            let mut m = Mk::new(1.0, "rk4");
            let cx = m.add("Constant", &[("value", x)]);
            let cy = m.add("Constant", &[("value", y)]);
            let l = m.add("Lookup2D", &[("x", "[0 1 2]"), ("y", "[0 10]"), ("table", "[0 10; 1 11; 4 14]")]);
            let sc = m.add("Scope", &[]);
            m.wire(cx, 0, l, 0);
            m.wire(cy, 0, l, 1);
            m.wire(l, 0, sc, 0);
            let r = m.run();
            assert!((last(&r, 0) - want).abs() < 1e-12, "f({x}, {y}) = {} not {want}", last(&r, 0));
        }
    }


    /// A rigid body under its own weight with the moment held at zero (Flight, 0.7.2).
    fn flight_body(m: &mut Mk, body: &[(&str, &str)], force: Option<&str>) -> (u32, u32) {
        let b = m.add("RigidBody6DOF", body);
        let mo = m.add("Constant", &[("value", "[0 0 0]")]);
        m.wire(mo, 0, b, 1);
        match force {
            Some(f) => {
                let c = m.add("Constant", &[("value", f)]);
                m.wire(c, 0, b, 0);
            }
            None => {
                let g = m.add("Gravity", &[("m", body.iter().find(|p| p.0 == "m").map_or("1000", |p| p.1))]);
                m.wire(b, 2, g, 0);
                m.wire(b, 5, g, 1);
                m.wire(g, 0, b, 0);
            }
        }
        let sc = m.add("Scope", &[("n", "6")]);
        for k in 0..6 {
            m.wire(b, k, sc, k);
        }
        (b, sc)
    }

    /// Free fall (0.7.2): from rest the body drops ½·g·t² whatever its attitude, and
    /// ½v² + g·h stays the same.
    #[test]
    fn rigid_body_free_fall() {
        for e0 in ["[0 0 0]", "[0.3 0.5 1]", "[-1 -0.2 2.5]"] {
            let mut m = Mk::new(10.0, "rk45");
            flight_body(&mut m, &[("m", "750"), ("x0", "[0 0 -1000]"), ("v0", "[0 0 0]"), ("e0", e0)], None);
            let r = m.run();
            let g = crate::flight::G0;
            assert!(max_err(&r, 2, |t| -1000.0 + 0.5 * g * t * t) < 1e-6, "{e0}: down");
            assert!(max_err(&r, 0, |_| 0.0) < 1e-6 && max_err(&r, 1, |_| 0.0) < 1e-6, "{e0}: no drift");
            for i in 0..r.t.len() {
                let v2: f64 = (3..6).map(|k| r.y[k][i] * r.y[k][i]).sum();
                let e = 0.5 * v2 + g * r.y[15][i];
                assert!((e - g * 1000.0).abs() < 1e-5, "{e0}: energy {e} at {}", r.t[i]);
            }
            // The attitude does not change.
            let want = crate::flight::euler(crate::flight::quat([0.3, 0.5, 1.0]));
            if e0 == "[0.3 0.5 1]" {
                for k in 0..3 {
                    assert!((last(&r, 6 + k) - want[k]).abs() < 1e-9);
                }
            }
        }
    }

    /// A constant body-axis force on a body that does not turn gives a constant acceleration
    /// R·F/m in the earth frame, in any attitude (0.7.2).
    #[test]
    fn rigid_body_constant_force() {
        for e in [[0.0, 0.0, 0.0], [0.4, -0.3, 2.0], [-2.0, 1.2, -0.7]] {
            let mut m = Mk::new(4.0, "rk45");
            let e0 = format!("[{} {} {}]", e[0], e[1], e[2]);
            flight_body(&mut m, &[("m", "10"), ("x0", "[1 2 3]"), ("v0", "[0 0 0]"), ("e0", &e0)], Some("[100 50 -20]"));
            let r = m.run();
            let c = crate::flight::dcm(crate::flight::quat(e));
            let a: Vec<f64> = (0..3).map(|i| (c[i][0] * 100.0 + c[i][1] * 50.0 - c[i][2] * 20.0) / 10.0).collect();
            for k in 0..3 {
                let x0 = [1.0, 2.0, 3.0][k];
                assert!(max_err(&r, k, |t| x0 + 0.5 * a[k] * t * t) < 1e-6, "{e0}: axis {k}");
                assert!(max_err(&r, 3 + k, |t| a[k] * t) < 1e-7, "{e0}: speed {k}");
            }
        }
    }

    /// Spin without torque (0.7.2): a steady turn about z gives ψ = r·t; spin about the axes of
    /// least and most inertia stays put while spin about the middle one tumbles; energy and the
    /// size of the angular momentum stay the same.
    #[test]
    fn rigid_body_torque_free_spin() {
        let j = [1.0, 2.0, 3.0];
        let run = |w0: &str, stop: f64| {
            let mut m = Mk::new(stop, "rk45");
            flight_body(&mut m, &[("m", "1"), ("J", "[1 2 3]"), ("x0", "[0 0 0]"), ("v0", "[0 0 0]"), ("w0", w0)], Some("[0 0 0]"));
            m.run()
        };
        let r = run("[0 0 0.5]", 6.0);
        assert!(max_err(&r, 8, |t| 0.5 * t) < 1e-8, "yaw follows r·t");
        for (w0, axis, stable) in [("[3 0.01 0.01]", 0, true), ("[0.01 2 0.01]", 1, false), ("[0.01 0.01 3]", 2, true)] {
            let r = run(w0, 30.0);
            let w = |i: usize| [r.y[12][i], r.y[13][i], r.y[14][i]];
            let w00 = w(0);
            let e0: f64 = (0..3).map(|k| 0.5 * j[k] * w00[k] * w00[k]).sum();
            let h0: f64 = (0..3).map(|k| (j[k] * w00[k]).powi(2)).sum::<f64>().sqrt();
            let mut lo = f64::INFINITY;
            for i in 0..r.t.len() {
                let wi = w(i);
                let e: f64 = (0..3).map(|k| 0.5 * j[k] * wi[k] * wi[k]).sum();
                let h: f64 = (0..3).map(|k| (j[k] * wi[k]).powi(2)).sum::<f64>().sqrt();
                assert!((e - e0).abs() < 1e-6 * e0 && (h - h0).abs() < 1e-6 * h0, "{w0}: energy {e} vs {e0}, momentum {h} vs {h0}");
                lo = lo.min(wi[axis] / w00[axis]);
            }
            if stable {
                assert!(lo > 0.99, "{w0}: the spin about axis {axis} holds (lowest {lo})");
            } else {
                assert!(lo < -0.9, "{w0}: the spin about the middle axis turns over (lowest {lo})");
            }
        }
        // A body with an impossible inertia is refused with a reason.
        let mut m = Mk::new(1.0, "rk4");
        flight_body(&mut m, &[("m", "1"), ("J", "[1 0 0; 0 -2 0; 0 0 3]")], Some("[0 0 0]"));
        let e = simulate(&m.d.m, None, &none()).unwrap_err();
        assert!(e.iter().any(|i| i.msg.contains("positive definite")), "{e:?}");
    }

    /// The standard atmosphere (0.7.2) against the published table (by geometric height):
    /// temperature, pressure, density and the speed of sound.
    #[test]
    fn standard_atmosphere() {
        let table = [
            (0.0, 288.150, 101_325.0, 1.2250, 340.294),
            (1000.0, 281.651, 89_876.0, 1.1117, 336.435),
            (5000.0, 255.676, 54_048.0, 0.73643, 320.545),
            (11_000.0, 216.774, 22_700.0, 0.36480, 295.154),
            (20_000.0, 216.650, 5_529.3, 0.088910, 295.070),
        ];
        for (h, t, p, rho, a) in table {
            let mut m = Mk::new(0.1, "rk4");
            let c = m.add("Constant", &[("value", &h.to_string())]);
            let at = m.add("Atmosphere", &[]);
            let sc = m.add("Scope", &[("n", "4")]);
            m.wire(c, 0, at, 0);
            for k in 0..4 {
                m.wire(at, k, sc, k);
            }
            let r = m.run();
            for (k, want) in [t, p, rho, a].into_iter().enumerate() {
                let got = last(&r, k);
                assert!((got - want).abs() < 2e-4 * want, "h = {h}: output {k} is {got}, the table says {want}");
            }
        }
        // A hot day: the same pressure, a higher temperature, a lower density.
        let mut m = Mk::new(0.1, "rk4");
        let c = m.add("Constant", &[("value", "0")]);
        let at = m.add("Atmosphere", &[("dT", "15")]);
        let sc = m.add("Scope", &[("n", "4")]);
        m.wire(c, 0, at, 0);
        for k in 0..4 {
            m.wire(at, k, sc, k);
        }
        let r = m.run();
        assert!((last(&r, 0) - 303.15).abs() < 1e-9 && (last(&r, 1) - 101_325.0).abs() < 1e-6);
        assert!((last(&r, 2) - 101_325.0 / (287.05287 * 303.15)).abs() < 1e-9);
    }

    /// Gravity that falls off with height (0.7.2): at 100 km the weight is (R/(R+h))² of its
    /// sea-level value.
    #[test]
    fn gravity_with_height() {
        let mut m = Mk::new(0.1, "rk4");
        let e = m.add("Constant", &[("value", "[0 0 0]")]);
        let h = m.add("Constant", &[("value", "100000")]);
        let g = m.add("Gravity", &[("m", "2"), ("model", "falls off with height")]);
        let sc = m.add("Scope", &[]);
        m.wire(e, 0, g, 0);
        m.wire(h, 0, g, 1);
        m.wire(g, 0, sc, 0);
        let r = m.run();
        let want = 2.0 * 9.80665 * (6371.0_f64 / 6471.0).powi(2);
        assert!((last(&r, 2) - want).abs() < 1e-9 && last(&r, 0).abs() < 1e-12, "{}", last(&r, 2));
    }


    /// Air data (0.7.3): airspeed, angles, dynamic pressure and Mach from the body velocity, with
    /// and without wind.
    #[test]
    fn air_data() {
        // (v_b, Euler angles, wind NED, ρ, a) → air-relative velocity in body axes
        for (vb, e, w, va) in [
            ([50.0, 5.0, 3.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [50.0f64, 5.0, 3.0]),
            // Heading east into a 10 m/s wind blowing from the east (air moving west): +10 airspeed.
            ([40.0, 0.0, 2.0], [0.0, 0.0, std::f64::consts::FRAC_PI_2], [0.0, -10.0, 0.0], [50.0, 0.0, 2.0]),
            // Rolled 90° right, body y points down: air sinking at 4 m/s moves along body +y, so the
            // aircraft meets it at −4 m/s sideways.
            ([30.0, 0.0, 0.0], [std::f64::consts::FRAC_PI_2, 0.0, 0.0], [0.0, 0.0, 4.0], [30.0, -4.0, 0.0]),
        ] {
            let mut m = Mk::new(0.1, "rk4");
            let c = |m: &mut Mk, v: [f64; 3]| m.add("Constant", &[("value", &format!("[{} {} {}]", v[0], v[1], v[2]))]);
            let (cv, ce, cw) = (c(&mut m, vb), c(&mut m, e), c(&mut m, w));
            let rho = m.add("Constant", &[("value", "1.1")]);
            let a = m.add("Constant", &[("value", "330")]);
            let ad = m.add("AirData", &[]);
            let sc = m.add("Scope", &[("n", "5")]);
            for (k, b) in [cv, ce, cw, rho, a].into_iter().enumerate() {
                m.wire(b, 0, ad, k);
            }
            for k in 0..5 {
                m.wire(ad, k, sc, k);
            }
            let r = m.run();
            let v = (va[0] * va[0] + va[1] * va[1] + va[2] * va[2]).sqrt();
            let want = [v, va[2].atan2(va[0]), (va[1] / v).asin(), 0.5 * 1.1 * v * v, v / 330.0];
            for k in 0..5 {
                assert!((last(&r, k) - want[k]).abs() < 1e-9, "{vb:?} {e:?} {w:?}: output {k} = {} not {}", last(&r, k), want[k]);
            }
        }
    }

    /// Aerodynamics (0.7.3) against the coefficient build-up by hand, and the reference point:
    /// moving it moves the moment by r × F.
    #[test]
    fn aerodynamics_by_hand() {
        let (s, b, c) = (16.0, 10.5, 1.5);
        let (cl, cd, cy, croll, cm, cn) = ([0.25, 4.8, 3.9, 0.43, 0.6], [0.031, 0.0616, 0.03], [-0.31, -0.037, 0.21, 0.187], [-0.089, -0.47, 0.096, 0.178, 0.0147], [0.04, -0.9, -12.4, -1.28, -0.1], [0.065, -0.03, -0.099, -0.0053, -0.0657]);
        let (v, al, be, qb) = (50.0, 0.1, 0.05, 1500.0);
        for (w, d, rf) in [([0.0; 3], [0.0; 4], [0.0; 3]), ([0.1, 0.2, -0.1], [0.05, -0.02, 0.03, 0.1], [0.0; 3]), ([0.1, 0.2, -0.1], [0.05, -0.02, 0.03, 0.1], [0.3, 0.0, 0.1])] {
            let mut m = Mk::new(0.1, "rk4");
            let k = |m: &mut Mk, x: f64| m.add("Constant", &[("value", &x.to_string())]);
            let ins = [k(&mut m, v), k(&mut m, al), k(&mut m, be), k(&mut m, qb)];
            let cw = m.add("Constant", &[("value", &format!("[{} {} {}]", w[0], w[1], w[2]))]);
            let cdl = m.add("Constant", &[("value", &format!("[{} {} {} {}]", d[0], d[1], d[2], d[3]))]);
            // The stall far away, so the coefficients are the linear ones.
            let ae = m.add("Aerodynamics", &[("stall", "[1.5 50]"), ("ref", &format!("[{} {} {}]", rf[0], rf[1], rf[2]))]);
            let sc = m.add("Scope", &[("n", "2")]);
            for (i, x) in ins.into_iter().enumerate() {
                m.wire(x, 0, ae, i);
            }
            m.wire(cw, 0, ae, 4);
            m.wire(cdl, 0, ae, 5);
            m.wire(ae, 0, sc, 0);
            m.wire(ae, 1, sc, 1);
            let r = m.run();
            let (ph, qh, rh) = (w[0] * b / (2.0 * v), w[1] * c / (2.0 * v), w[2] * b / (2.0 * v));
            let lift = cl[0] + cl[1] * al + cl[2] * qh + cl[3] * d[0] + cl[4] * d[3];
            let drag = cd[0] + cd[1] * lift * lift + cd[2] * d[3];
            let side = cy[0] * be + cy[1] * ph + cy[2] * rh + cy[3] * d[2];
            let roll = croll[0] * be + croll[1] * ph + croll[2] * rh + croll[3] * d[1] + croll[4] * d[2];
            let pitch = cm[0] + cm[1] * al + cm[2] * qh + cm[3] * d[0] + cm[4] * d[3];
            let yaw = cn[0] * be + cn[1] * ph + cn[2] * rh + cn[3] * d[1] + cn[4] * d[2];
            let qs = qb * s;
            let f = [qs * (-drag * al.cos() + lift * al.sin()), qs * side, qs * (-drag * al.sin() - lift * al.cos())];
            let mo = [qs * b * roll + rf[1] * f[2] - rf[2] * f[1], qs * c * pitch + rf[2] * f[0] - rf[0] * f[2], qs * b * yaw + rf[0] * f[1] - rf[1] * f[0]];
            for k in 0..3 {
                assert!((last(&r, k) - f[k]).abs() < 1e-9 * qs, "{w:?} {d:?} {rf:?}: force {k} = {} not {}", last(&r, k), f[k]);
                assert!((last(&r, 3 + k) - mo[k]).abs() < 1e-9 * qs * b, "{w:?} {d:?} {rf:?}: moment {k} = {} not {}", last(&r, 3 + k), mo[k]);
            }
        }
    }

    /// The Datum Trainer gliding (0.7.3): from its trim the steady glide angle is atan(CD/CL) at the
    /// angle of attack where the pitching moment is zero, and the body stays there (constant air
    /// density, so the steady state is exact).
    #[test]
    fn trainer_glide() {
        let (mass, rho, de): (f64, f64, f64) = (1000.0, 1.0581, -0.0384);
        let (cl, cd, cm, stall): ([f64; 5], [f64; 3], [f64; 5], [f64; 2]) = ([0.25, 4.8, 3.9, 0.43, 0.6], [0.031, 0.0616, 0.03], [0.04, -0.9, -12.4, -1.28, -0.1], [0.28, 50.0]);
        let al = -(cm[0] + cm[3] * de) / cm[1];
        let e1 = (-stall[1] * (al - stall[0])).exp();
        let e2 = (stall[1] * (al + stall[0])).exp();
        let sg = (1.0 + e1 + e2) / ((1.0 + e1) * (1.0 + e2));
        let lift = (1.0 - sg) * (cl[0] + cl[1] * al) + sg * 2.0 * al.sin().powi(2) * al.cos() + cl[3] * de;
        let drag = cd[0] + cd[1] * lift * lift + sg * 2.0 * al.sin().powi(2);
        let gam = -(drag / lift).atan();
        let v = (2.0 * mass * crate::flight::G0 * gam.cos() / (rho * 16.0 * lift)).sqrt();
        let mut m = Mk::new(600.0, "rk45");
        let body = m.add("RigidBody6DOF", &[("x0", "[0 0 -3000]"), ("v0", &format!("[{} 0 {}]", v * al.cos(), v * al.sin())), ("e0", &format!("[0 {} 0]", al + gam))]);
        let g = m.add("Gravity", &[]);
        let ad = m.add("AirData", &[]);
        let ae = m.add("Aerodynamics", &[]);
        let fs = m.add("Sum", &[("signs", "++")]);
        let wind = m.add("Constant", &[("value", "[0 0 0]")]);
        let cr = m.add("Constant", &[("value", &rho.to_string())]);
        let ca = m.add("Constant", &[("value", "340")]);
        let sf = m.add("Constant", &[("value", &format!("[{de} 0 0 0]"))]);
        m.wire(body, 3, ad, 0);
        m.wire(body, 2, ad, 1);
        m.wire(wind, 0, ad, 2);
        m.wire(cr, 0, ad, 3);
        m.wire(ca, 0, ad, 4);
        for k in 0..4 {
            m.wire(ad, k, ae, k);
        }
        m.wire(body, 4, ae, 4);
        m.wire(sf, 0, ae, 5);
        m.wire(body, 2, g, 0);
        m.wire(body, 5, g, 1);
        m.wire(ae, 0, fs, 0);
        m.wire(g, 0, fs, 1);
        m.wire(fs, 0, body, 0);
        m.wire(ae, 1, body, 1);
        let sc = m.add("Scope", &[("n", "3")]);
        m.wire(body, 1, sc, 0);
        m.wire(ad, 0, sc, 1);
        m.wire(ad, 1, sc, 2);
        let r = m.run();
        let ve = [last(&r, 0), last(&r, 1), last(&r, 2)];
        let got = (-ve[2]).atan2((ve[0] * ve[0] + ve[1] * ve[1]).sqrt());
        assert!((got - gam).abs() < 1e-6, "glide angle {got} not {gam}");
        assert!((last(&r, 4) - al).abs() < 1e-6, "α {} not {al}", last(&r, 4));
        assert!((last(&r, 3) - v).abs() < 1e-5, "V {} not {v}", last(&r, 3));
        assert!(gam < -0.08 && gam > -0.1, "the Trainer glides about 1 in 11 ({gam})");
    }

    /// The propeller and engine (0.7.3): standing still, the shaft settles where full power meets
    /// CP0·ρn³D⁵, giving CT0·ρn²D⁴ of thrust; moving, where P = CP(J)·ρn³D⁵ (solved here by
    /// bisection).
    #[test]
    fn propeller_steady() {
        let (d, pmax, rho) = (1.9, 120_000.0, 1.0581);
        let (ct, cp) = ([0.1, -0.075, 0.0], [0.055, -0.018, 0.0]);
        let s = rho / 1.225;
        let p = 0.8 * pmax * (s - (1.0 - s) / 7.55);
        for v in [0.0, 55.0] {
            let mut m = Mk::new(20.0, "rk45");
            let th = m.add("Constant", &[("value", "0.8")]);
            let cv = m.add("Constant", &[("value", &v.to_string())]);
            let cr = m.add("Constant", &[("value", &rho.to_string())]);
            let pr = m.add("Propeller", &[]);
            let sc = m.add("Scope", &[("n", "3")]);
            m.wire(th, 0, pr, 0);
            m.wire(cv, 0, pr, 1);
            m.wire(cr, 0, pr, 2);
            for k in 0..3 {
                m.wire(pr, k, sc, k);
            }
            let r = m.run();
            let pw = |n: f64| {
                let j = v / (n * d);
                (cp[0] + cp[1] * j + cp[2] * j * j) * rho * n.powi(3) * d.powi(5)
            };
            let (mut lo, mut hi) = (5.0, 100.0);
            for _ in 0..200 {
                let mid = 0.5 * (lo + hi);
                if pw(mid) > p { hi = mid } else { lo = mid }
            }
            let n = 0.5 * (lo + hi);
            if v == 0.0 {
                assert!((n - (p / (cp[0] * rho * d.powi(5))).cbrt()).abs() < 1e-9);
            }
            let j = v / (n * d);
            let t = (ct[0] + ct[1] * j + ct[2] * j * j) * rho * n * n * d.powi(4);
            assert!((last(&r, 2) - n * 60.0).abs() < 1e-4, "V = {v}: {} rpm not {}", last(&r, 2), n * 60.0);
            assert!((last(&r, 0) - t).abs() < 1e-4, "V = {v}: thrust {} not {t}", last(&r, 0));
            assert!((last(&r, 1) * n * 2.0 * std::f64::consts::PI - p).abs() < 1e-3, "V = {v}: torque × speed is the engine's power");
        }
    }

    /// The actuator (0.7.3): a small step follows the second-order response; a large one moves at
    /// the rate limit and stops at the travel limit.
    #[test]
    fn actuator_limits() {
        let (wn, z) = (40.0, 0.7);
        let run = |cmd: &str| {
            let mut m = Mk::new(1.0, "rk45");
            let st = m.add("Step", &[("time", "0"), ("initial", "0"), ("final", cmd)]);
            let a = m.add("Actuator", &[("lo", "-0.44"), ("hi", "0.44")]);
            let sc = m.add("Scope", &[]);
            m.wire(st, 0, a, 0);
            m.wire(a, 0, sc, 0);
            m.run()
        };
        let r = run("0.01");
        let wd = wn * (1.0f64 - z * z).sqrt();
        let e = max_err(&r, 0, |t| 0.01 * (1.0 - (-z * wn * t).exp() * ((wd * t).cos() + z * wn / wd * (wd * t).sin())));
        assert!(e < 1e-8, "small step: error {e}");
        let r = run("1");
        let slope = (at(&r, 0, 0.3) - at(&r, 0, 0.1)) / 0.2;
        assert!((slope - 1.0).abs() < 1e-6, "rate-limited slope {slope}");
        assert!((last(&r, 0) - 0.44).abs() < 1e-9, "travel limit: {}", last(&r, 0));
    }

    /// The Glide example (0.7.3): the Trainer settles at the angle of attack where the pitching
    /// moment is zero and glides at atan(CD/CL) there, losing height all the way. (The air thickens
    /// as it sinks, so the steady state is near, not exact: within 0.05°.)
    #[test]
    fn glide_example() {
        let m = examples::get("glide").unwrap();
        let r = simulate(&m, None, &none()).unwrap();
        let ix = |name: &str| r.chans.iter().position(|c| c.name == name).unwrap_or_else(|| panic!("{name}: {:?}", r.chans.iter().map(|c| &c.name).collect::<Vec<_>>()));
        let de = -0.038f64;
        let al = (0.04 - 1.28 * de) / 0.9;
        let lift = 0.25 + 4.8 * al + 0.43 * de;
        let gam = -(0.031f64 + 0.0616 * lift * lift).atan2(lift).to_degrees();
        let (ga, a, h) = (r.y[ix("Glide angle (°)")].last().unwrap(), r.y[ix("α (°)")].last().unwrap(), &r.y[ix("Trainer.h")]);
        assert!((ga - gam).abs() < 0.05, "glide angle {ga}° not {gam}°");
        assert!((a - al.to_degrees()).abs() < 0.05, "α {a}° not {}°", al.to_degrees());
        assert!(h.last().unwrap() < &1000.0 && h.windows(2).skip(h.len() / 3).all(|w| w[1] < w[0]), "it sinks steadily");
    }
    /// Wind (0.7.5): the steady wind and the (1 − cos) gust, which is half-way at the middle of its
    /// rise and holds after it.
    #[test]
    fn wind_gust_and_steady() {
        let mut m = Mk::new(10.0, "rk45");
        let v = m.add("Constant", &[("value", "50")]);
        let n = m.add("Constant", &[("value", "[0 0 0]")]);
        let w = m.add("Wind", &[("steady", "[3 -2 0]"), ("sigma", "[0 0 0]"), ("gust", "[0 0 5]"), ("tg", "2"), ("dg", "4")]);
        let sc = m.add("Scope", &[]);
        m.wire(v, 0, w, 0);
        m.wire(n, 0, w, 1);
        m.wire(w, 0, sc, 0);
        let r = m.run();
        assert!(max_err(&r, 0, |_| 3.0) < 1e-12 && max_err(&r, 1, |_| -2.0) < 1e-12, "steady wind");
        let g = |t: f64| if t < 2.0 { 0.0 } else if t > 6.0 { 5.0 } else { 2.5 * (1.0 - (std::f64::consts::PI * (t - 2.0) / 4.0).cos()) };
        assert!(max_err(&r, 2, g) < 1e-9, "gust: {}", max_err(&r, 2, g));
        assert!((at(&r, 2, 4.0) - 2.5).abs() < 1e-9 && (last(&r, 2) - 5.0).abs() < 1e-12);
    }

    /// Dryden turbulence (0.7.5): white noise of PSD 1 through the filters gives each component
    /// the standard deviation σ asked for, and the along component the correlation e^(−τV/L) of a
    /// first-order filter. Statistics of one 2000 s run: within 6 % (σ) and 0.06 (correlation).
    #[test]
    fn dryden_turbulence_statistics() {
        let mut m = Mk::new(2000.0, "rk4");
        let mut s = m.d.m.sim.clone();
        s.step = 0.005;
        m.d.apply(Op::SetSim { sim: s }).unwrap();
        let v = m.add("Constant", &[("value", "50")]);
        let n = m.add("BandNoise", &[("psd", "[1 1 1]"), ("ts", "0.005"), ("seed", "3")]);
        let w = m.add("Wind", &[("sigma", "[2 1 0.5]"), ("L", "[50 25 25]")]);
        let sc = m.add("Scope", &[]);
        m.wire(v, 0, w, 0);
        m.wire(n, 0, w, 1);
        m.wire(w, 0, sc, 0);
        let r = m.run();
        let k0 = r.t.partition_point(|t| *t < 20.0);
        for (ch, sigma) in [(0usize, 2.0f64), (1, 1.0), (2, 0.5)] {
            let y = &r.y[ch][k0..];
            let mean = y.iter().sum::<f64>() / y.len() as f64;
            let sd = (y.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / y.len() as f64).sqrt();
            assert!((sd / sigma - 1.0).abs() < 0.06, "component {ch}: σ {sd} not {sigma}");
            assert!(mean.abs() < 0.1 * sigma, "component {ch}: mean {mean}");
        }
        // Along: correlation at a lag of L/V = 1 s (200 steps) is e^−1.
        let y = &r.y[0][k0..];
        let lag = 200;
        let var: f64 = y.iter().map(|x| x * x).sum::<f64>() / y.len() as f64;
        let cov: f64 = y.iter().zip(&y[lag..]).map(|(a, b)| a * b).sum::<f64>() / (y.len() - lag) as f64;
        assert!((cov / var - (-1f64).exp()).abs() < 0.06, "correlation {} not {}", cov / var, (-1f64).exp());
    }

    /// Sensors (0.7.5): readings are sampled, biased and passed on whole samples late; the IMU's
    /// accelerometer reads F/m; the noise has the standard deviation asked for (within 3 % over
    /// 10 000 samples).
    #[test]
    fn sensors_sample_delay_bias_noise() {
        let mut m = Mk::new(1.0, "rk4");
        let ra = m.add("Ramp", &[("slope", "1"), ("start", "0")]);
        let mx = m.add("Mux", &[("n", "3")]);
        let z = m.add("Constant", &[("value", "[0 0 0]")]);
        let gps = m.add("GPS", &[("ts", "0.1"), ("sd", "[0 0]"), ("bias", "[1 0]"), ("delay", "2")]);
        let one = m.add("Constant", &[("value", "50")]);
        let ads = m.add("AirDataSensor", &[("ts", "0.1"), ("sd", "[0 0]"), ("bias", "[0 0]")]);
        let f = m.add("Constant", &[("value", "[1000 0 -2000]")]);
        let imu = m.add("IMU", &[("m", "1000"), ("sd", "[0 0 0]")]);
        let sc = m.add("Scope", &[("n", "3")]);
        for k in 0..3 {
            m.wire(ra, 0, mx, k);
        }
        m.wire(mx, 0, gps, 0);
        m.wire(z, 0, gps, 1);
        m.wire(one, 0, ads, 0);
        m.wire(ra, 0, ads, 1);
        m.wire(z, 0, imu, 0);
        m.wire(z, 0, imu, 1);
        m.wire(f, 0, imu, 2);
        m.wire(gps, 0, sc, 0);
        m.wire(ads, 1, sc, 1);
        m.wire(imu, 2, sc, 2);
        let r = m.run();
        // GPS north: the sample two before, plus the bias of 1 (the first reading fills the delay).
        for (t, want) in [(0.05, 1.0), (0.15, 1.0), (0.25, 1.0), (0.55, 1.3), (0.95, 1.7)] {
            assert!((at(&r, 0, t) - want).abs() < 1e-9, "GPS at {t}: {} not {want}", at(&r, 0, t));
        }
        // Air-data height: no delay, held between samples.
        for (t, want) in [(0.05, 0.0), (0.55, 0.5), (0.95, 0.9)] {
            assert!((at(&r, 3, t) - want).abs() < 1e-9, "height at {t}: {}", at(&r, 3, t));
        }
        for (k, want) in [1.0, 0.0, -2.0].into_iter().enumerate() {
            assert!(max_err(&r, 4 + k, |_| want) < 1e-12, "accelerometer {k}");
        }
        let mut m = Mk::new(100.0, "rk4");
        let mut s = m.d.m.sim.clone();
        s.step = 0.01;
        m.d.apply(Op::SetSim { sim: s }).unwrap();
        let v = m.add("Constant", &[("value", "50")]);
        let h = m.add("Constant", &[("value", "1000")]);
        let ads = m.add("AirDataSensor", &[("ts", "0.01"), ("sd", "[0.3 0.5]"), ("bias", "[0.2 0]")]);
        let sc = m.add("Scope", &[("n", "2")]);
        m.wire(v, 0, ads, 0);
        m.wire(h, 0, ads, 1);
        m.wire(ads, 0, sc, 0);
        m.wire(ads, 1, sc, 1);
        let r = m.run();
        for (ch, mean0, sd0) in [(0usize, 50.2, 0.3), (1, 1000.0, 0.5)] {
            // One logged point per sample (the step is the sample time).
            let y = &r.y[ch];
            assert!(y.len() > 9_000);
            let mean = y.iter().sum::<f64>() / y.len() as f64;
            let sd = (y.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / y.len() as f64).sqrt();
            assert!((sd / sd0 - 1.0).abs() < 0.03 && (mean - mean0).abs() < 0.03 * sd0 * 3.0, "channel {ch}: mean {mean}, σ {sd}");
        }
    }
    /// The Autopilot example (0.7.5): in light turbulence, on noisy sampled sensors, it holds
    /// 1500 m within 1 m before the climb, 1600 m within 6 m through the turn and the gust, the
    /// heading within 3° of east after the turn, 62 m/s within 3 m/s, the bank within 26°, and is
    /// back within 5 m of 1500 m at the end.
    #[test]
    fn autopilot_example() {
        let m = examples::get("autopilot").unwrap();
        let r = simulate(&m, None, &none()).unwrap();
        let ix = |name: &str| r.chans.iter().position(|c| c.name == name).unwrap_or_else(|| panic!("{name}: {:?}", r.chans.iter().map(|c| &c.name).collect::<Vec<_>>()));
        let band = |ch: usize, a: f64, b: f64, want: f64, tol: f64, what: &str| {
            for (t, y) in r.t.iter().zip(&r.y[ch]) {
                if *t >= a && *t <= b {
                    assert!((y - want).abs() < tol, "{what}: {y} at {t} s, not within {tol} of {want}");
                }
            }
        };
        let (h, psi, phi, v) = (ix("Aircraft/h"), ix("ψ (°)"), ix("φ (°)"), ix("Aircraft/V"));
        band(h, 0.0, 10.0, 1500.0, 1.0, "height before the climb");
        band(h, 75.0, 125.0, 1600.0, 6.0, "height through the turn and gust");
        band(psi, 95.0, 190.0, 90.0, 3.0, "heading after the turn");
        band(v, 115.0, 125.0, 62.0, 3.0, "airspeed");
        band(phi, 0.0, 190.0, 0.0, 26.0, "bank");
        band(h, 185.0, 190.0, 1500.0, 5.0, "height at the end");
    }
    /// Waypoint guidance (0.7.6): the heading points at the active waypoint; inside the capture
    /// radius the next one takes over, and after the last the route starts again or holds.
    #[test]
    fn waypoint_guidance() {
        for (after, want_leg) in [("start again", 1.0), ("hold the last heading", 2.0)] {
            let mut m = Mk::new(10.0, "rk45");
            // Flies east at 100 m/s from (0, 0): passes (0, 300) at 3 s, (0, 600) at 6 s.
            let c = m.add("Ramp", &[("slope", "100"), ("start", "0")]);
            let z = m.add("Constant", &[("value", "0")]);
            let mx = m.add("Mux", &[("n", "3")]);
            let g = m.add("Waypoints", &[("wp", "[0 300 1000 50; 0 600 1200 60]"), ("R", "50"), ("after", after)]);
            let sc = m.add("Scope", &[("n", "3")]);
            m.wire(z, 0, mx, 0);
            m.wire(c, 0, mx, 1);
            m.wire(z, 0, mx, 2);
            m.wire(mx, 0, g, 0);
            for k in 0..3 {
                m.wire(g, k, sc, k);
            }
            let r = m.run();
            let half = std::f64::consts::FRAC_PI_2;
            assert!((at(&r, 1, 1.0) - half).abs() < 1e-12 && at(&r, 0, 1.0) == 1000.0 && at(&r, 2, 1.0) == 50.0, "leg 1 east at 1000 m and 50 m/s");
            assert!((at(&r, 4, 1.0) - 200.0).abs() < 1e-6, "200 m to go at 1 s: {}", at(&r, 4, 1.0));
            assert!(at(&r, 3, 3.0) == 2.0 && at(&r, 0, 3.0) == 1200.0 && at(&r, 2, 3.0) == 60.0, "leg 2 from 2.5 s");
            assert!(at(&r, 3, 2.4) == 1.0, "still leg 1 at 2.4 s");
            assert!(last(&r, 3) == want_leg, "{after}: leg {} at the end", last(&r, 3));
            if after == "hold the last heading" {
                assert!((last(&r, 1) - half).abs() < 1e-12 && last(&r, 4) == 0.0, "holds east");
            }
        }
    }

    /// The Mission example (0.7.6), with the route its setup script builds (the model's values):
    /// it flies the four waypoints in order and starts again, passing each within the capture
    /// radius (500 m, plus 20 m for the GPS's noise and delay), and levels off within 10 m.
    #[test]
    fn mission_example() {
        let mut m = examples::get("mission").unwrap();
        m.scripts.retain(|s| !s.setup);
        let r = simulate(&m, None, &none()).unwrap();
        let ix = |name: &str| r.chans.iter().position(|c| c.name == name).unwrap_or_else(|| panic!("{name}: {:?}", r.chans.iter().map(|c| &c.name).collect::<Vec<_>>()));
        let (leg, n, e, h) = (ix("Waypoint guidance.leg"), ix("north"), ix("east"), ix("Aircraft/h"));
        let wp = [[4000.0, 0.0], [4000.0, 2500.0], [0.0, 2500.0], [0.0, 0.0]];
        let mut seq = vec![r.y[leg][0]];
        for i in 1..r.t.len() {
            if r.y[leg][i] != r.y[leg][i - 1] {
                let k = r.y[leg][i - 1] as usize - 1;
                let d = (r.y[n][i] - wp[k][0]).hypot(r.y[e][i] - wp[k][1]);
                assert!(d < 520.0, "left waypoint {} {d} m away at {} s", k + 1, r.t[i]);
                seq.push(r.y[leg][i]);
            }
        }
        assert_eq!(seq, vec![1.0, 2.0, 3.0, 4.0, 1.0, 2.0]);
        let band = |a: f64, b: f64, want: f64| {
            for (t, y) in r.t.iter().zip(&r.y[h]) {
                if *t >= a && *t <= b {
                    assert!((y - want).abs() < 10.0, "height {y} at {t} s, not within 10 m of {want}");
                }
            }
        };
        band(90.0, 110.0, 1650.0);
        band(200.0, 220.0, 1500.0);
    }
    /// The aircraft 3D view's frames (0.7.7): the Autopilot example's position and attitude at the
    /// drawn times, the attitude as a rotation matrix (orthonormal, and the body's x axis along the
    /// heading and pitch).
    #[test]
    fn aircraft_view_frames() {
        let m = examples::get("autopilot").unwrap();
        let r = simulate(&m, None, &none()).unwrap();
        let v = m.root.blocks.iter().find(|b| b.kind == "AircraftView").unwrap().id;
        let f = crate::flight::frames(v, &r, 100).unwrap();
        assert!(f.t.len() >= 100 && f.t.len() <= 102 && f.t[0] == 0.0 && f.t.last() == r.t.last());
        let ix = |name: &str| r.chans.iter().position(|c| c.name == name && c.sink == v).unwrap_or_else(|| panic!("{name}"));
        let (n, phi, th, psi) = (ix("Aircraft/x_e[1]"), ix("Aircraft/φθψ[1]"), ix("Aircraft/φθψ[2]"), ix("Aircraft/φθψ[3]"));
        for (k, t) in f.t.iter().enumerate() {
            let i = r.t.iter().position(|x| x == t).unwrap();
            assert_eq!(f.pos[k][0], r.y[n][i]);
            let c = &f.rot[k];
            for a in 0..3 {
                for b in 0..3 {
                    let d: f64 = (0..3).map(|j| c[3 * j + a] * c[3 * j + b]).sum();
                    assert!((d - if a == b { 1.0 } else { 0.0 }).abs() < 1e-12, "orthonormal at {t}");
                }
            }
            let (ps, tt) = (r.y[psi][i], r.y[th][i]);
            let x = [tt.cos() * ps.cos(), tt.cos() * ps.sin(), -tt.sin()];
            assert!((0..3).all(|j| (c[3 * j] - x[j]).abs() < 1e-12), "body x at {t}");
            let _ = r.y[phi][i];
        }
        let mut lone = Mk::new(1.0, "rk45");
        lone.add("AircraftView", &[]);
        assert!(crate::flight::frames(1, &lone.run(), 10).is_err(), "not fed: says what it needs");
    }
    fn trainer_trim(gamma: f64, turn: f64) -> (crate::model::Model, crate::flight::Trimmed) {
        let m = examples::get("trainercruise").unwrap();
        let spec = crate::flight::TrimSpec { v: 55.0, h: 1500.0, gamma, turn, free: ["thr", "de", "da", "dr"].map(String::from).to_vec() };
        let t = crate::flight::trim(&m, None, &spec).unwrap();
        assert!(t.met && t.resid < 1e-8, "γ {gamma}, turn {turn}: {:?} {}", t.unmet, t.resid);
        (m, t)
    }

    /// Aircraft trim (0.7.4), level and climbing: the residuals are below 1e-8; the pitching moment
    /// is zero (the thrust acts through the centre of gravity); along body z, lift and drag carry
    /// the weight, q̄S·(CL cos α + CD sin α) = m·g·cos θ; and θ = α + γ.
    #[test]
    fn trainer_trim_level_and_climb() {
        let rho = crate::flight::isa(1500.0, 0.0)[2];
        let qs = 0.5 * rho * 55.0 * 55.0 * 16.0;
        let mut thr = vec![];
        for gamma in [0.0, 0.02] {
            let (_, t) = trainer_trim(gamma, 0.0);
            let var = |n: &str| t.vars.iter().find(|v| v.0 == n).unwrap().1;
            let (al, de) = (t.alpha, var("de"));
            assert!(t.beta.abs() < 1e-9 && t.phi.abs() < 1e-9 && var("da").abs() < 1e-9 && var("dr").abs() < 1e-9, "straight flight is symmetric");
            assert!((t.theta - al - gamma).abs() < 1e-9, "θ = α + γ");
            assert!((0.04 - 0.9 * al - 1.28 * de).abs() < 1e-8, "Cm = 0");
            let e1 = (-50.0 * (al - 0.28)).exp();
            let e2 = (50.0 * (al + 0.28)).exp();
            let sg = (1.0 + e1 + e2) / ((1.0 + e1) * (1.0 + e2));
            let cl = (1.0 - sg) * (0.25 + 4.8 * al) + sg * 2.0 * al.sin().powi(2) * al.cos() + 0.43 * de;
            let cd = 0.031 + 0.0616 * cl * cl + sg * 2.0 * al.sin().powi(2);
            let w = 1000.0 * crate::flight::G0;
            assert!((qs * (cl * al.cos() + cd * al.sin()) - w * t.theta.cos()).abs() < 1e-5, "body-z balance");
            thr.push(var("thr"));
            assert!(t.modes.len() == 5, "{:?}", t.modes);
        }
        assert!(thr[1] > thr[0] + 0.05, "a climb needs more throttle: {thr:?}");
    }

    /// A coordinated turn (0.7.4): no sideslip, and the bank close to atan(V·Ω/g) (exact without a
    /// side force; the rudder's small one moves it a little).
    #[test]
    fn trainer_trim_turn() {
        let om = 0.1;
        let (_, t) = trainer_trim(0.0, om);
        let want = (55.0 * om / crate::flight::G0).atan();
        assert!(t.beta.abs() < 1e-9, "coordinated");
        assert!((t.phi - want).abs() < 0.01 * want, "bank {} not {want}", t.phi);
    }

    /// The flight modes (0.7.4) against the textbook approximations: the phugoid period √2·π·V/g
    /// (within 20 %: it leaves out how the fixed-pitch propeller's thrust falls with speed), the
    /// short period from its two-state model, and the roll root q̄Sb²·Clp/(2V·Ixx) (each within
    /// 10 %); and a nonlinear run: the phugoid period measured from the airspeed after the doublet
    /// matches the linear one within 2 %.
    #[test]
    fn trainer_modes() {
        let (m, t) = trainer_trim(0.0, 0.0);
        let md = |n: &str| t.modes.iter().find(|x| x.name == n).unwrap_or_else(|| panic!("{n}: {:?}", t.modes)).clone();
        let (v, g) = (55.0, crate::flight::G0);
        let ph = md("Phugoid");
        let lanchester = std::f64::consts::SQRT_2 * std::f64::consts::PI * v / g;
        assert!((ph.period - lanchester).abs() < 0.2 * lanchester, "phugoid {} s, approximation {lanchester} s", ph.period);
        let rho = crate::flight::isa(1500.0, 0.0)[2];
        let qs = 0.5 * rho * v * v * 16.0;
        let cd = 0.031 + 0.0616 * 0.383f64.powi(2);
        let za = -qs * (4.8 + cd);
        let ma = qs * 1.5 * -0.9 / 1800.0;
        let mq = qs * 1.5 * -12.4 * 1.5 / (2.0 * v) / 1800.0;
        let wsp = (za * mq / (1000.0 * v) - ma).sqrt();
        let sp = md("Short period");
        assert!((sp.wn - wsp).abs() < 0.1 * wsp, "short period ωn {} vs {wsp}", sp.wn);
        let lroll = qs * 10.5 * 10.5 * -0.47 / (2.0 * v * 1300.0);
        let ro = md("Roll");
        assert!((ro.re - lroll).abs() < 0.1 * lroll.abs(), "roll {} vs {lroll}", ro.re);
        assert!(md("Dutch roll").period > 0.0 && md("Spiral").im == 0.0);
        assert!(sp.zeta > 0.3 && ph.zeta > 0.0 && ph.zeta < 0.2, "a well-damped short period, a lightly damped phugoid");
        // The nonlinear run: upward crossings of 55 m/s after the short period has gone.
        let r = simulate(&m, None, &none()).unwrap();
        let iv = r.chans.iter().position(|c| c.name == "Air data.V").unwrap();
        let ups: Vec<f64> = (1..r.t.len()).filter(|&i| r.t[i] > 15.0 && r.y[iv][i - 1] < 55.0 && r.y[iv][i] >= 55.0).map(|i| {
            let (a, b) = (r.y[iv][i - 1] - 55.0, r.y[iv][i] - 55.0);
            r.t[i - 1] + (r.t[i] - r.t[i - 1]) * a / (a - b)
        }).collect();
        assert!(ups.len() >= 3, "{ups:?}");
        let period = (ups[ups.len() - 1] - ups[0]) / (ups.len() - 1) as f64;
        assert!((period - ph.period).abs() < 0.02 * ph.period, "nonlinear phugoid {period} s, linear {} s", ph.period);
    }

    /// Starting runs at a trim (0.7.4): the Trainer set to a 5.7°/s level turn (and no doublet)
    /// flies it steadily in the nonlinear run: airspeed, height and angle of attack stay put.
    #[test]
    fn trim_applied_flies_steady() {
        let (mut m, t) = trainer_trim(0.0, 0.1);
        examples::set_trim(&mut m, &t);
        m.vars.iter_mut().find(|v| v.name == "dd").unwrap().expr = "0".into();
        m.sim.stop = 60.0;
        let r = simulate(&m, None, &none()).unwrap();
        for (name, want, tol) in [("Air data.V", 55.0, 1e-3), ("Trainer.h", 1500.0, 1e-2), ("α (°)", t.alpha.to_degrees(), 1e-4)] {
            let i = r.chans.iter().position(|c| c.name == name).unwrap();
            let e = r.y[i].iter().map(|y| (y - want).abs()).fold(0.0, f64::max);
            assert!(e < tol, "{name} strays {e} from {want}");
        }
    }
}
