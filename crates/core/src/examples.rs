//! Worked examples and templates, built in code so they always match the current block library.

use crate::model::{Block, Diagram, Mask, MaskParam, MaskPreset, Model, Var, Wire};
use serde::Serialize;

#[derive(Serialize)]
pub struct Example {
    /// The topic it is listed under: "Getting started", "Motors and drives", "Robotics",
    /// "Flight" (0.7.3) or "Physical parts" (0.6.1).
    pub topic: &'static str,
    pub id: &'static str,
    pub name: &'static str,
    pub what: &'static str,
}

/// The topic each example is listed under.
pub fn topic(id: &str) -> &'static str {
    match id {
        "blank" | "msd" | "tank" | "cruise" | "thermostat" | "masked" | "scripting" => "Getting started",
        "robotarm" | "pick6" | "pick7" | "arm6swing" => "Robotics",
        "glide" | "trainercruise" | "autopilot" | "mission" => "Flight",
        "gearbox" | "hbridge" | "buck" | "motorheat" | "press" | "robotjoint" => "Physical parts",
        _ => "Motors and drives",
    }
}

pub fn list() -> Vec<Example> {
    let mut v = all();
    for e in &mut v {
        e.topic = topic(e.id);
    }
    v
}

fn all() -> Vec<Example> {
    vec![
        Example { topic: "", id: "blank", name: "Blank model", what: "An empty diagram." },
        Example { topic: "", id: "scripting", name: "Scripting: build, tune and compare from Python", what: "The mass–spring–damper with three scripts: a setup script that picks the damping from a wanted settling time, a study comparing overshoots, and one that adds blocks from code." },
        Example { topic: "", id: "msd", name: "Mass–spring–damper", what: "A mass on a spring and damper pushed by a step force: the classic second-order response." },
        Example { topic: "", id: "dcmotor", name: "DC motor speed control (PID)", what: "A DC motor built from blocks inside a subsystem, held at speed by a PID controller while a load torque is applied." },
        Example { topic: "", id: "dcpos", name: "DC motor position control", what: "The DC motor block with a PID position loop and voltage limits." },
        Example { topic: "", id: "pmsm", name: "PMSM speed control (field-oriented)", what: "A permanent-magnet synchronous motor in the d–q frame with a speed loop and two current loops." },
        Example { topic: "", id: "imdol", name: "Induction motor: direct-on-line start", what: "A 400 V, 11 kW squirrel-cage motor switched straight onto the mains, starting a fan: the inrush current, the torque and the run-up." },
        Example { topic: "", id: "imvf", name: "Induction motor: V/f speed control", what: "A variable-frequency supply built from blocks (angle integrator and inverse transforms) ramps the motor up with constant volts per hertz." },
        Example { topic: "", id: "pmsmfoc", name: "PMSM: field-oriented control with an inverter", what: "A 15 kW interior-magnet motor fed by a three-phase inverter: currents measured in abc, Clarke and Park transforms, current and speed loops." },
        Example { topic: "", id: "pmsmshaft", name: "PMSM drive: flexible shaft and load", what: "The 15 kW field-oriented drive turns a load through a flexible shaft: start, a load step and a stop, with the shaft's mode ringing. Average or switched inverter from the same parameters; the drive study runs both." },
        Example { topic: "", id: "bldc", name: "BLDC motor speed control", what: "A 48 V brushless DC motor held at speed by a PI controller through a load step." },
        Example { topic: "", id: "syncmotor", name: "Synchronous motor on the grid (3.3 kV)", what: "A 1 MVA wound-field salient-pole motor on a 3.3 kV supply takes a load step: the rotor swings and the dampers settle it back to synchronous speed." },
        Example { topic: "", id: "dcseries", name: "DC series motor: traction start", what: "A 600 V series motor starts a heavy load as its voltage is ramped up: high torque at low speed." },
        Example { topic: "", id: "stepper", name: "Stepper motor: full steps", what: "A hybrid stepper driven with two-phase-on full steps at 200 steps per second." },
        Example { topic: "", id: "pmsmdigital", name: "PMSM: digital drive with a DC link", what: "Field-oriented control as a microcontroller runs it: a 10 kHz current loop and a 1 kHz speed loop, Goto/From tags, and a DC link fed by a diode rectifier that rises while the motor brakes." },
        Example { topic: "", id: "dcdigital", name: "DC motor: digital and continuous PID", what: "The same DC motor speed loop twice, with a continuous PID and a discrete PID at 5 ms: compare the responses and the staircase of the digital controller." },
        Example { topic: "", id: "srm", name: "Switched reluctance motor speed control", what: "A 6/4 switched reluctance motor with angle-based phase switching from an asymmetric bridge and a PI speed loop." },
        Example { topic: "", id: "masked", name: "A masked motor block, used twice", what: "The DC motor built from blocks, masked as a block of its own with parameters and typical ratings, and used for two different motors in one model." },
        Example { topic: "", id: "tank", name: "Pump and tank level control", what: "A pump fills a tank that drains through a valve (flow ∝ √level); a PI controller holds the level." },
        Example { topic: "", id: "cruise", name: "Vehicle cruise control", what: "A car with aerodynamic drag and rolling resistance; a PI controller sets the drive force to hold the speed." },
        Example { topic: "", id: "glide", name: "Glide: the Datum Trainer with the engine off", what: "An invented light plane glides from 1500 m: the rigid body, the standard atmosphere, air data, aerodynamics and the surface actuators. It settles at about 1 in 11, the angle whose tangent is drag over lift." },
        Example { topic: "", id: "trainercruise", name: "Trimmed cruise and flight modes", what: "The Datum Trainer trimmed for level cruise at 55 m/s and 1500 m, engine running. An elevator doublet shows the short period (quick, well damped) and the phugoid (a slow exchange of speed and height). Modules › Flight › Aircraft Trim finds the trim and lists the modes." },
        Example { topic: "", id: "autopilot", name: "Autopilot: climb, turn, speed and descent", what: "The Aircraft and Autopilot masked blocks: altitude, heading and airspeed hold through a climb, a 90° turn, a speed change and a descent, in light turbulence and a gust, flying on noisy, sampled sensors." },
        Example { topic: "", id: "mission", name: "Mission: a circuit from a script", what: "The showcase: a setup script builds a rectangular circuit, Waypoint guidance and the Autopilot fly it, and a study script compares masses and centres of gravity. The Track graph shows the path over the ground." },
        Example { topic: "", id: "robotarm", name: "Robot arm: pick and place", what: "A two-link arm follows a smooth joint trajectory through four way points under computed-torque control; the Arm view animates the motion." },
        Example { topic: "", id: "gearbox", name: "Physical parts: motor, gearbox and flexible shaft", what: "Drawn as it is built: a motor's inertia, a 5:1 gearbox, a flexible shaft (spring and damper) and a load with friction, connected by physical ports. A PID holds the motor speed through a torque source." },
        Example { topic: "", id: "hbridge", name: "Physical parts: DC motor from an H-bridge, with a gearbox", what: "Four switches driven by PWM make an H-bridge that drives a physical DC motor; a 10:1 gearbox turns a load with friction. A PI holds the load speed." },
        Example { topic: "", id: "buck", name: "Physical parts: buck converter", what: "A switch, a diode, an inductor and a capacitor turn 24 V into 12 V; at 15 ms the load doubles. The diode switches at its exact instants." },
        Example { topic: "", id: "motorheat", name: "Physical parts: a motor heating up", what: "A DC motor's copper loss heats its winding, which heats the housing, which cools in the air. Over an hour the winding settles at its working temperature." },
        Example { topic: "", id: "press", name: "Physical parts: hydraulic press", what: "A pump, a relief valve, a valve and a cylinder: the valve opens, the ram runs down, meets the workpiece and presses until the relief valve opens." },
        Example { topic: "", id: "robotjoint", name: "Physical parts: a robot joint with its motor and gearbox", what: "Joint 1 of a two-link arm is driven by a physical DC motor through a 50:1 gearbox and a joint flange; a PID on the motor voltage moves the joint to 0.5 rad." },
        Example { topic: "", id: "pick6", name: "Pick and place: 6-joint arm", what: "The 6-joint industrial arm picks a box off the table and puts it down elsewhere: a task scheduler, inverse kinematics, computed-torque control, a gripper, and the box's weight felt by the arm. Watch it in the 3D view." },
        Example { topic: "", id: "pick7", name: "Pick and place: 7-joint arm", what: "The same task with the 7-joint arm: scheduler, inverse kinematics, computed-torque control, gripper and 3D view." },
        Example { topic: "", id: "arm6swing", name: "6-joint arm in 3D: swinging under gravity", what: "The 6-joint industrial arm, with no motor torque, swings down under its own weight and settles through joint friction; double-click the 3D view and press Play." },
        Example { topic: "", id: "drivethermal", name: "PMSM drive: inverter losses and junction temperature", what: "The 15 kW field-oriented drive with the inverter's conduction and switching losses and a junction-to-ambient thermal network: watch the junction warm up as the load comes on." },
        Example { topic: "", id: "harmonics", name: "Inverter harmonics: switched PWM into an induction motor", what: "A switched two-level inverter at 2 kHz feeds an 11 kW motor: run it, then Analyze › Spectrum on a stator current for its harmonics and THD; try space-vector modulation." },
        Example { topic: "", id: "imsat", name: "Induction motor start with saturation and iron loss", what: "The direct-on-line start of the 11 kW motor with a saturating magnetising inductance and an iron-loss estimate: compare the magnetising current with the linear motor (set ψ_sat to 0)." },
        Example { topic: "", id: "thermostat", name: "Room thermostat (relay)", what: "A heater switched by a relay with hysteresis keeps a room warm; switching times are located exactly." },
    ]
}

struct B {
    m: Model,
    stack: Vec<Diagram>,
}

impl B {
    fn new(name: &str, notes: &str, stop: f64) -> B {
        let mut m = Model::new();
        m.name = name.into();
        m.notes = notes.into();
        m.sim.stop = stop;
        B { m, stack: vec![Diagram::default()] }
    }
    fn var(&mut self, name: &str, expr: &str, unit: &str, note: &str) {
        self.m.vars.push(Var { name: name.into(), expr: expr.into(), unit: unit.into(), note: note.into(), ..Default::default() });
    }
    fn d(&mut self) -> &mut Diagram {
        self.stack.last_mut().unwrap()
    }
    fn blk(&mut self, kind: &str, name: &str, x: f64, y: f64, params: &[(&str, &str)]) -> u32 {
        let id = self.m.id();
        let (w, h) = crate::blocks::size(kind);
        let mut b = Block { id, kind: kind.into(), name: name.into(), x, y, w, h, ..Default::default() };
        for (k, v) in params {
            b.params.insert((*k).into(), (*v).into());
        }
        self.d().blocks.push(b);
        id
    }
    /// A motor block with a typical-ratings preset, plus overrides.
    fn motor(&mut self, kind: &str, preset: usize, name: &str, x: f64, y: f64, extra: &[(&str, &str)]) -> u32 {
        let pr = crate::motors::presets(kind).swap_remove(preset).values;
        let mut v: Vec<(&str, &str)> = pr.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        v.extend_from_slice(extra);
        self.blk(kind, name, x, y, &v)
    }
    fn flip(&mut self, id: u32) {
        if let Some(b) = self.d().blocks.iter_mut().find(|b| b.id == id) {
            b.flip = true;
        }
    }
    fn size(&mut self, id: u32, w: f64, h: f64) {
        if let Some(b) = self.d().blocks.iter_mut().find(|b| b.id == id) {
            b.w = w;
            b.h = h;
        }
    }
    fn w(&mut self, from: u32, fp: usize, to: u32, tp: usize) {
        let id = self.m.id();
        self.d().wires.push(Wire { id, from: (from, fp), to: (to, tp), ..Default::default() });
    }
    /// An analysis point on every wire from a block's output (Analyze › Loop Analysis).
    fn point(&mut self, from: u32, kind: &str) {
        for w in self.d().wires.iter_mut().filter(|w| w.from.0 == from) {
            w.point = kind.into();
        }
    }
    fn begin(&mut self) {
        self.stack.push(Diagram::default());
    }
    fn end(&mut self, name: &str, x: f64, y: f64, w: f64, h: f64) -> u32 {
        let sub = self.stack.pop().unwrap();
        let id = self.m.id();
        self.d().blocks.push(Block { id, kind: "Subsystem".into(), name: name.into(), x, y, w, h, sub: Some(sub), ..Default::default() });
        id
    }
    fn done(mut self) -> Model {
        self.m.root = self.stack.pop().unwrap();
        self.m
    }
}

/// The starter models on the File page's New row (0.6.7): small working models to build on. They
/// are not listed with the examples.
pub const STARTERS: [&str; 5] = ["new-loop", "new-drive", "new-circuit", "new-mech", "new-robot"];

pub fn get(id: &str) -> Option<Model> {
    Some(match id {
        "blank" => Model::new(),
        "new-loop" => start_loop(),
        "new-drive" => start_drive(),
        "new-circuit" => start_circuit(),
        "new-mech" => start_mech(),
        "new-robot" => {
            let mut m = robot_arm();
            m.name = "Robot arm".into();
            m
        }
        "msd" => msd(),
        "scripting" => scripting(),
        "robotarm" => robot_arm(),
        "glide" => glide(),
        "trainercruise" => trainer_cruise(),
        "autopilot" => autopilot(),
        "mission" => mission(),
        "arm6swing" => arm6_swing(),
        "gearbox" => gearbox(),
        "hbridge" => hbridge(),
        "buck" => buck(),
        "motorheat" => motor_heat(),
        "press" => press(),
        "robotjoint" => robot_joint(),
        "pick6" => pick_place("arm6", "6-joint industrial arm", [0.45, 0.15], [0.25, -0.4]),
        "pick7" => pick_place("arm7", "7-joint arm", [0.5, 0.15], [0.35, -0.35]),
        "drivethermal" => drive_thermal(),
        "harmonics" => harmonics(),
        "imsat" => im_saturation(),
        "dcmotor" => dc_motor_speed(),
        "dcpos" => dc_motor_position(),
        "pmsm" => pmsm(),
        "imdol" => im_dol(),
        "imvf" => im_vf(),
        "pmsmfoc" => pmsm_foc(),
        "pmsmshaft" => pmsm_shaft(),
        "bldc" => bldc(),
        "syncmotor" => sync_motor(),
        "dcseries" => dc_series(),
        "stepper" => stepper(),
        "pmsmdigital" => pmsm_digital(),
        "dcdigital" => dc_digital(),
        "srm" => srm(),
        "masked" => masked(),
        "tank" => tank(),
        "cruise" => cruise(),
        "thermostat" => thermostat(),
        _ => return None,
    })
}

/// Starter: a set point, a PID and a plant in a loop, with a scope.
fn start_loop() -> Model {
    let mut b = B::new(
        "Control loop",
        "A PID holds the plant's output at the set point. Replace the plant (double-click it to set its numerator and denominator) and tune the gains: Analyze › PID Tuner, or change Kp, Ki and Kd in Variables.",
        10.0,
    );
    b.var("Kp", "2", "", "Proportional gain");
    b.var("Ki", "1", "1/s", "Integral gain");
    b.var("Kd", "0.5", "s", "Derivative gain");
    let r = b.blk("Step", "Set point", 30.0, 80.0, &[("time", "1"), ("final", "1")]);
    let e = b.blk("Sum", "Error", 150.0, 82.0, &[("signs", "+-")]);
    let c = b.blk("PID", "PID", 230.0, 78.0, &[("P", "Kp"), ("I", "Ki"), ("D", "Kd")]);
    let p = b.blk("TransferFcn", "Plant", 380.0, 78.0, &[("num", "[1]"), ("den", "[1 2 1]")]);
    let sc = b.blk("Scope", "Output", 560.0, 70.0, &[("n", "2")]);
    b.w(r, 0, e, 0);
    b.w(e, 0, c, 0);
    b.w(c, 0, p, 0);
    b.w(p, 0, e, 1);
    b.w(p, 0, sc, 0);
    b.w(r, 0, sc, 1);
    b.done()
}

/// Starter: a DC motor with a speed loop; the motor block offers typical ratings.
fn start_drive() -> Model {
    let mut b = B::new(
        "Motor drive",
        "A DC motor held at speed by a PI controller, with its voltage limited to the supply. Select the motor and pick a typical rating in the Inspector, or swap it for another motor from Library › Motors.",
        2.0,
    );
    b.var("Vdc", "24", "V", "Supply voltage: the PI output is limited to ±Vdc");
    let r = b.blk("Step", "Speed reference", 30.0, 80.0, &[("time", "0.1"), ("final", "100")]);
    let e = b.blk("Sum", "Error", 150.0, 82.0, &[("signs", "+-")]);
    let c = b.blk("PID", "Speed PI", 230.0, 78.0, &[("P", "0.5"), ("I", "10"), ("D", "0"), ("upper", "Vdc"), ("lower", "-Vdc")]);
    let tl = b.blk("Step", "Load torque", 230.0, 170.0, &[("time", "1"), ("final", "0.05")]);
    let m = b.blk("DCMotor", "Motor", 380.0, 80.0, &[("R", "1"), ("L", "0.005"), ("Ke", "0.1"), ("Kt", "0.1"), ("J", "1e-3"), ("b", "1e-4")]);
    let s1 = b.blk("Scope", "Speed", 580.0, 40.0, &[("n", "2")]);
    let s2 = b.blk("Scope", "Voltage and current", 580.0, 170.0, &[("n", "2")]);
    b.w(r, 0, e, 0);
    b.w(e, 0, c, 0);
    b.w(c, 0, m, 0);
    b.w(tl, 0, m, 1);
    b.w(m, 0, e, 1);
    b.w(m, 0, s1, 0);
    b.w(r, 0, s1, 1);
    b.w(c, 0, s2, 0);
    b.w(m, 1, s2, 1);
    b.done()
}

/// Starter: a source charging a capacitor through a resistor, as physical parts.
fn start_circuit() -> Model {
    let mut b = B::new(
        "Circuit",
        "A 10 V source charges a 1 mF capacitor through a 1 kΩ resistor: τ = R·C = 1 s, so the voltage reaches 63 % in 1 s and 99 % in 5 s. Add parts from Library › Physical parts › Electrical and join their ports.",
        5.0,
    );
    let v = b.blk("DCVoltage", "10 V", 60.0, 150.0, &[("V", "10")]);
    let r = b.blk("Resistor", "R 1 kΩ", 180.0, 60.0, &[("R", "1000")]);
    let c = b.blk("Capacitor", "C 1 mF", 440.0, 150.0, &[("C", "1e-3")]);
    let g = b.blk("Ground", "Ground", 260.0, 280.0, &[]);
    let am = b.blk("CurrentSensor", "Current", 320.0, 60.0, &[]);
    let vs = b.blk("VoltageSensor", "Capacitor voltage", 580.0, 150.0, &[]);
    let sc = b.blk("Scope", "Voltage and current", 740.0, 100.0, &[("n", "2")]);
    plink(&mut b, (v, 0), (r, 0));
    plink(&mut b, (r, 1), (am, 0));
    plink(&mut b, (am, 1), (c, 0));
    plink(&mut b, (c, 1), (g, 0));
    plink(&mut b, (v, 1), (g, 0));
    plink(&mut b, (vs, 0), (c, 0));
    plink(&mut b, (vs, 1), (g, 0));
    b.w(vs, 0, sc, 0);
    b.w(am, 0, sc, 1);
    b.done()
}

/// Starter: a mass on a spring and a damper pushed by a force, as physical parts.
fn start_mech() -> Model {
    let mut b = B::new(
        "Mechanism",
        "A 1 kg mass on a 100 N/m spring and a 4 N·s/m damper, pushed by 10 N from t = 0.5 s: it rings at ωn = 10 rad/s (ζ = 0.2) and settles at F/k = 0.1 m. Add parts from Library › Physical parts and join their ports.",
        5.0,
    );
    let f = b.blk("Step", "Push", 30.0, 130.0, &[("time", "0.5"), ("final", "10")]);
    let fs = b.blk("ForceSource", "Force", 170.0, 130.0, &[]);
    let m = b.blk("Mass", "Mass 1 kg", 330.0, 130.0, &[("m", "1")]);
    let k = b.blk("TransSpring", "Spring", 500.0, 70.0, &[("k", "100")]);
    let d = b.blk("TransDamper", "Damper", 500.0, 200.0, &[("d", "4")]);
    let ps = b.blk("PosSensor", "Position", 330.0, 280.0, &[]);
    let sc = b.blk("Scope", "Position and velocity", 520.0, 300.0, &[("n", "2")]);
    b.w(f, 0, fs, 0);
    plink(&mut b, (fs, 0), (m, 0));
    plink(&mut b, (k, 0), (m, 0));
    plink(&mut b, (d, 0), (m, 0));
    plink(&mut b, (ps, 0), (m, 0));
    b.w(ps, 1, sc, 0);
    b.w(ps, 0, sc, 1);
    b.done()
}

fn msd() -> Model {
    let mut b = B::new("Mass–spring–damper", "m·x'' + c·x' + k·x = F. With these values ζ = 0.2 and ωn = 3.16 rad/s: about 53 % overshoot.", 10.0);
    b.var("m", "1", "kg", "Mass");
    b.var("k", "10", "N/m", "Spring stiffness");
    b.var("zeta", "0.2", "", "Damping ratio");
    b.var("c", "2*zeta*sqrt(k*m)", "N·s/m", "Damping coefficient");
    let f = b.blk("Step", "Force", 40.0, 100.0, &[("time", "0.5"), ("final", "10")]);
    let s = b.blk("Sum", "Sum", 160.0, 102.0, &[("signs", "+--")]);
    let g = b.blk("Gain", "1/m", 250.0, 100.0, &[("k", "1/m")]);
    let v = b.blk("Integrator", "Velocity", 360.0, 100.0, &[]);
    let x = b.blk("Integrator", "Position", 480.0, 100.0, &[]);
    let kc = b.blk("Gain", "Damper", 360.0, 200.0, &[("k", "c")]);
    let kk = b.blk("Gain", "Spring", 480.0, 270.0, &[("k", "k")]);
    b.flip(kc);
    b.flip(kk);
    let sc = b.blk("Scope", "Scope", 640.0, 95.0, &[("n", "2")]);
    b.w(f, 0, s, 0);
    b.w(s, 0, g, 0);
    b.w(g, 0, v, 0);
    b.w(v, 0, x, 0);
    b.w(x, 0, sc, 0);
    b.w(v, 0, sc, 1);
    b.w(v, 0, kc, 0);
    b.w(kc, 0, s, 1);
    b.w(x, 0, kk, 0);
    b.w(kk, 0, s, 2);
    b.done()
}

/// The mass–spring–damper with scripts (0.6.4): a setup script, a study and a build from code.
fn scripting() -> Model {
    let mut m = msd();
    m.name = "Scripting: build, tune and compare from Python".into();
    m.notes = "Model › Scripts shows three scripts kept in this file. Setup runs before every Run: it picks ζ from a wanted settling time (the model's own ζ stays 0.2; the console notes the value used). ▶ Run Compare dampings: it runs the model five times from Python and plots the overshoot against ζ. ▶ Run Build from code: it adds a filter and a scope with model.add and model.connect; Undo takes them back.".into();
    let s = |name: &str, setup: bool, code: &str| crate::model::Script { name: name.into(), code: code.into(), setup };
    m.scripts = vec![
        s("Setup", true, "# The setup script runs before every run, sweep and analysis. Here: choose the damping from a wanted\n# settling time instead of typing zeta. The model keeps its own zeta; this run uses ours.\nts = 3.0                        # wanted 2 % settling time, s\nwn = math.sqrt(k / m)           # m and k are the model's variables, as numbers\nzeta = min(1.0, 4 / (ts * wn))\nprint(f\"setup: wn = {wn:.3f} rad/s, zeta = {zeta:.3f} for a {ts} s settling time\")\n"),
        s("Compare dampings", false, "# Run once per damping ratio and compare the overshoots (zeta is put back after).\nz0 = model.vars[\"zeta\"]\nrows = []\nfor z in [0.1, 0.2, 0.4, 0.7, 1.0]:\n    model.vars[\"zeta\"] = z\n    x = model.run()[\"Position\"]\n    final = x[-1]\n    rows.append((z, 100 * (x.max() - final) / final))\n    print(f\"zeta = {z:.1f}: overshoot {rows[-1][1]:5.1f} %\")\nmodel.vars[\"zeta\"] = z0\nplot([z for z, _ in rows], [o for _, o in rows], title=\"Overshoot against zeta\", xlabel=\"zeta\", ylabel=\"%\")\n"),
        s("Build from code", false, "# Add blocks and wires from code: a first-order filter on the position, with its scope.\nf = model.add(\"TransferFcn\", \"Filter\", num=[1], den=[0.5, 1])\nsc = model.add(\"Scope\", \"Filtered\")\nmodel.connect(\"Position\", f)\nmodel.connect(f, sc)\nprint(\"Added\", f, \"and\", sc, \"- run the model to see the filtered position. Undo takes them back.\")\n"),
    ];
    m
}

/// The DC motor built from blocks inside a subsystem (inputs V and T_L; outputs ω and i).
fn motor_sub(b: &mut B, x: f64, y: f64) -> u32 {
    b.begin();
    let v = b.blk("Inport", "V", 20.0, 60.0, &[("port", "1")]);
    let tl = b.blk("Inport", "T_L", 20.0, 240.0, &[("port", "2")]);
    let se = b.blk("Sum", "Voltage balance", 120.0, 62.0, &[("signs", "+--")]);
    let gl = b.blk("Gain", "1/L", 200.0, 60.0, &[("k", "1/L")]);
    let ii = b.blk("Integrator", "Current", 300.0, 60.0, &[]);
    let kt = b.blk("Gain", "Kt", 400.0, 60.0, &[("k", "Kt")]);
    let sm = b.blk("Sum", "Torque balance", 500.0, 62.0, &[("signs", "+--")]);
    let gj = b.blk("Gain", "1/J", 580.0, 60.0, &[("k", "1/J")]);
    let wi = b.blk("Integrator", "Speed", 680.0, 60.0, &[]);
    let r = b.blk("Gain", "R", 300.0, 150.0, &[("k", "R")]);
    let ke = b.blk("Gain", "Ke", 560.0, 300.0, &[("k", "Ke")]);
    let bf = b.blk("Gain", "Friction b", 680.0, 160.0, &[("k", "b")]);
    for id in [r, ke, bf] {
        b.flip(id);
    }
    let ow = b.blk("Outport", "ω", 820.0, 68.0, &[("port", "1")]);
    let oi = b.blk("Outport", "i", 820.0, 140.0, &[("port", "2")]);
    b.w(v, 0, se, 0);
    b.w(se, 0, gl, 0);
    b.w(gl, 0, ii, 0);
    b.w(ii, 0, kt, 0);
    b.w(kt, 0, sm, 0);
    b.w(sm, 0, gj, 0);
    b.w(gj, 0, wi, 0);
    b.w(wi, 0, ow, 0);
    b.w(ii, 0, oi, 0);
    b.w(ii, 0, r, 0);
    b.w(r, 0, se, 1);
    b.w(wi, 0, ke, 0);
    b.w(ke, 0, se, 2);
    b.w(wi, 0, bf, 0);
    b.w(bf, 0, sm, 1);
    b.w(tl, 0, sm, 2);
    b.end("DC motor", x, y, 110.0, 70.0)
}

fn motor_vars(b: &mut B) {
    b.var("R", "1", "Ω", "Armature resistance");
    b.var("L", "0.5", "H", "Armature inductance");
    b.var("Ke", "0.01", "V·s/rad", "Back-EMF constant");
    b.var("Kt", "0.01", "N·m/A", "Torque constant");
    b.var("J", "0.01", "kg·m²", "Rotor inertia");
    b.var("b", "0.1", "N·m·s/rad", "Viscous friction");
}

fn dc_motor_speed() -> Model {
    let mut b = B::new(
        "DC motor speed control",
        "A permanent-magnet DC motor (open the DC motor subsystem to see its equations) with a PID speed controller. The reference steps to 1 rad/s at 0.2 s; at 3 s a load torque is applied and the controller recovers.",
        5.0,
    );
    motor_vars(&mut b);
    b.var("Kp", "100", "", "Proportional gain");
    b.var("Ki", "200", "1/s", "Integral gain");
    b.var("Kd", "10", "s", "Derivative gain");
    let r = b.blk("Step", "Speed reference", 30.0, 80.0, &[("time", "0.2"), ("final", "1")]);
    let e = b.blk("Sum", "Error", 150.0, 82.0, &[("signs", "+-")]);
    let c = b.blk("PID", "PID", 230.0, 78.0, &[("P", "Kp"), ("I", "Ki"), ("D", "Kd"), ("upper", "24"), ("lower", "-24")]);
    let tl = b.blk("Step", "Load torque", 230.0, 180.0, &[("time", "3"), ("final", "0.05")]);
    let m = motor_sub(&mut b, 380.0, 90.0);
    let s1 = b.blk("Scope", "Speed", 580.0, 40.0, &[("n", "2")]);
    let s2 = b.blk("Scope", "Current and voltage", 580.0, 180.0, &[("n", "2")]);
    b.w(r, 0, e, 0);
    b.w(e, 0, c, 0);
    b.w(c, 0, m, 0);
    b.w(tl, 0, m, 1);
    b.w(m, 0, e, 1);
    b.w(m, 0, s1, 0);
    b.w(r, 0, s1, 1);
    b.w(m, 1, s2, 0);
    b.w(c, 0, s2, 1);
    b.point(c, "open");
    b.done()
}

fn dc_motor_position() -> Model {
    let mut b = B::new(
        "DC motor position control",
        "The DC motor library block turns to 1 rad. The PID output (the armature voltage) is limited to ±12 V; the integrator stops winding up while it is limited.",
        3.0,
    );
    let r = b.blk("Step", "Angle reference", 30.0, 80.0, &[("time", "0.1"), ("final", "1")]);
    let e = b.blk("Sum", "Error", 150.0, 82.0, &[("signs", "+-")]);
    let c = b.blk("PID", "PID", 230.0, 78.0, &[("P", "50"), ("I", "5"), ("D", "5"), ("upper", "12"), ("lower", "-12")]);
    let tl = b.blk("Constant", "No load", 230.0, 160.0, &[("value", "0")]);
    let m = b.blk("DCMotor", "Motor", 380.0, 80.0, &[("R", "2"), ("L", "0.002"), ("Ke", "0.05"), ("Kt", "0.05"), ("J", "1e-4"), ("b", "1e-5")]);
    let s1 = b.blk("Scope", "Angle", 580.0, 40.0, &[("n", "2")]);
    let s2 = b.blk("Scope", "Voltage and current", 580.0, 170.0, &[("n", "2")]);
    b.w(r, 0, e, 0);
    b.w(e, 0, c, 0);
    b.w(c, 0, m, 0);
    b.w(tl, 0, m, 1);
    b.w(m, 2, e, 1);
    b.w(m, 2, s1, 0);
    b.w(r, 0, s1, 1);
    b.w(c, 0, s2, 0);
    b.w(m, 1, s2, 1);
    b.done()
}

fn pmsm() -> Model {
    let mut b = B::new(
        "PMSM speed control",
        "Field-oriented control of a permanent-magnet synchronous motor: the speed loop asks for q-axis current (torque); i_d is held at zero; two PI current loops set v_d and v_q. A load torque is applied at 0.1 s.",
        0.2,
    );
    b.var("Rs", "0.5", "Ω", "Stator resistance");
    b.var("Ls", "1e-3", "H", "Stator inductance (Ld = Lq)");
    b.var("psi", "0.05", "Wb", "Magnet flux");
    b.var("pp", "4", "", "Pole pairs");
    b.var("Jm", "5e-4", "kg·m²", "Inertia");
    b.var("wc", "2000", "rad/s", "Current loop bandwidth");
    b.var("Kt", "1.5*pp*psi", "N·m/A", "Torque constant");
    b.var("ws", "300", "rad/s", "Speed loop bandwidth");
    let wr = b.blk("Step", "Speed reference", 20.0, 60.0, &[("time", "0.005"), ("final", "100")]);
    let ew = b.blk("Sum", "Speed error", 130.0, 62.0, &[("signs", "+-")]);
    let pw = b.blk("PID", "Speed PI", 200.0, 58.0, &[("P", "Jm*ws/Kt"), ("I", "Jm*ws/Kt*ws/4"), ("upper", "15"), ("lower", "-15")]);
    let idr = b.blk("Constant", "i_d reference", 200.0, 160.0, &[("value", "0")]);
    let eq = b.blk("Sum", "i_q error", 340.0, 62.0, &[("signs", "+-")]);
    let ed = b.blk("Sum", "i_d error", 340.0, 162.0, &[("signs", "+-")]);
    let pq = b.blk("PID", "i_q PI", 410.0, 58.0, &[("P", "Ls*wc"), ("I", "Rs*wc"), ("upper", "48"), ("lower", "-48")]);
    let pd = b.blk("PID", "i_d PI", 410.0, 158.0, &[("P", "Ls*wc"), ("I", "Rs*wc"), ("upper", "48"), ("lower", "-48")]);
    let tl = b.blk("Step", "Load torque", 410.0, 260.0, &[("time", "0.1"), ("final", "1")]);
    let m = b.blk("PMSM", "Motor", 580.0, 120.0, &[("Rs", "Rs"), ("Ld", "Ls"), ("Lq", "Ls"), ("psi", "psi"), ("p", "pp"), ("J", "Jm"), ("b", "1e-4")]);
    b.size(m, 100.0, 110.0);
    let s1 = b.blk("Scope", "Speed", 760.0, 40.0, &[("n", "2")]);
    let s2 = b.blk("Scope", "Currents", 760.0, 140.0, &[("n", "2")]);
    let s3 = b.blk("Scope", "Torque", 760.0, 240.0, &[]);
    b.w(wr, 0, ew, 0);
    b.w(ew, 0, pw, 0);
    b.w(pw, 0, eq, 0);
    b.w(idr, 0, ed, 0);
    b.w(eq, 0, pq, 0);
    b.w(ed, 0, pd, 0);
    b.w(pd, 0, m, 0);
    b.w(pq, 0, m, 1);
    b.w(tl, 0, m, 2);
    b.w(m, 0, ew, 1);
    b.w(m, 1, ed, 1);
    b.w(m, 2, eq, 1);
    b.w(m, 0, s1, 0);
    b.w(wr, 0, s1, 1);
    b.w(m, 1, s2, 0);
    b.w(m, 2, s2, 1);
    b.w(m, 3, s3, 0);
    // Ready for Control: the speed loop opens at the speed PI.
    b.point(pw, "open");
    b.done()
}

/// A block added to a finished example (used to extend one example into another).
fn add_block(m: &mut Model, kind: &str, name: &str, x: f64, y: f64, params: &[(&str, &str)]) -> u32 {
    let id = m.id();
    let (w, h) = crate::blocks::size(kind);
    m.root.blocks.push(Block { id, kind: kind.into(), name: name.into(), x, y, w, h, params: params.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), ..Default::default() });
    id
}
fn add_wire(m: &mut Model, from: (u32, usize), to: (u32, usize)) {
    let id = m.id();
    m.root.wires.push(Wire { id, from, to, ..Default::default() });
}
fn named(m: &Model, name: &str) -> u32 {
    m.root.blocks.iter().find(|b| b.name == name).map(|b| b.id).unwrap_or(0)
}

fn drive_thermal() -> Model {
    let mut m = pmsm_foc();
    m.name = "PMSM drive: inverter losses and junction temperature".into();
    m.notes = "The field-oriented PMSM drive, with the inverter's losses (from data-sheet values: 1.1 V, 10 mΩ, 2 mJ at 100 A and 300 V, 10 kHz) heating a junction through a three-stage thermal network (junction–case, case–sink, sink–ambient). The losses are instantaneous; the junction temperature follows their average.".into();
    let (mot, dc) = (named(&m, "Motor 15 kW"), named(&m, "DC link"));
    let l = add_block(&mut m, "InverterLoss", "Inverter losses", 900.0, 330.0, &[]);
    let t = add_block(&mut m, "ThermalNetwork", "Junction temperature", 1020.0, 330.0, &[("R", "[0.05 0.1 0.25]"), ("tau", "[0.002 0.05 0.3]"), ("Tamb", "40"), ("T0", "40")]);
    let s = add_block(&mut m, "Scope", "Losses and temperature", 1140.0, 320.0, &[("n", "2"), ("layout", "stacked")]);
    add_wire(&mut m, (mot, 2), (l, 0));
    add_wire(&mut m, (dc, 0), (l, 1));
    add_wire(&mut m, (l, 2), (t, 0));
    add_wire(&mut m, (l, 2), (s, 0));
    add_wire(&mut m, (t, 0), (s, 1));
    m
}

fn harmonics() -> Model {
    let mut b = B::new(
        "Inverter harmonics: switched PWM into an induction motor",
        "A two-level inverter switching at 2 kHz (sine-triangle PWM, modulation 0.9) feeds an 11 kW motor that starts near its running speed. After the run, Analyze › Spectrum on a stator current gives its harmonics and THD (sidebands around 2 kHz = harmonic 40). Set the inverter's Modulation to space vector, or its switching frequency, and compare.",
        0.4,
    );
    b.m.sim.max_step = 2e-5;
    let r = b.blk("ThreePhase", "Modulation 0.9", 20.0, 60.0, &[("Vll", "0.9*sqrt(3)/sqrt(2)"), ("f", "50")]);
    let dc = b.blk("Constant", "DC link 650 V", 20.0, 160.0, &[("value", "650")]);
    let inv = b.blk("Inverter", "Inverter", 160.0, 70.0, &[("model", "switched (PWM)"), ("fc", "2000")]);
    let m = b.motor("InductionSC", 0, "Motor 11 kW", 320.0, 70.0, &[("w0", "150")]);
    let tl = b.blk("Constant", "Load torque", 160.0, 200.0, &[("value", "30")]);
    let s1 = b.blk("Scope", "Stator currents", 520.0, 40.0, &[]);
    let s2 = b.blk("Scope", "Phase voltages", 520.0, 160.0, &[]);
    b.w(r, 0, inv, 0);
    b.w(dc, 0, inv, 1);
    b.w(inv, 0, m, 0);
    b.w(tl, 0, m, 1);
    b.w(m, 2, s1, 0);
    b.w(inv, 0, s2, 0);
    b.done()
}

fn im_saturation() -> Model {
    let mut m = im_dol();
    m.name = "Induction motor start with saturation and iron loss".into();
    m.notes = "The direct-on-line start of the 11 kW fan drive, with the magnetising inductance saturating (ψ_sat = 1 Wb, so it halves at 1 Wb) and an iron-loss estimate (R_fe = 400 Ω, the last output). Set ψ_sat to 0 to compare with the linear motor: the no-load current is lower, and the inrush differs.".into();
    for b in m.root.blocks.iter_mut().filter(|b| b.kind == "InductionSC") {
        b.params.insert("psat".into(), "1".into());
        b.params.insert("Rfe".into(), "400".into());
    }
    let mot = m.root.blocks.iter().find(|b| b.kind == "InductionSC").map(|b| b.id).unwrap_or(0);
    let s = add_block(&mut m, "Scope", "Iron loss", 400.0, 260.0, &[]);
    add_wire(&mut m, (mot, 4), (s, 0));
    m
}

/// A pick-and-place cell: task scheduler → inverse kinematics → computed-torque controller →
/// arm, with a payload on a table, its weight fed back to the arm, and a 3D view.
fn pick_place(lib: &str, robot: &str, pick: [f64; 2], place: [f64; 2]) -> Model {
    let (up, down) = (0.3, 0.035);
    let steps = format!(
        "[1 {px} {py} {up} 0; 1.5 {px} {py} {down} 0; 0.5 {px} {py} {down} 1; 1.5 {px} {py} {up} 1; 2 {qx} {qy} {up} 1; 1.5 {qx} {qy} {down} 1; 0.5 {qx} {qy} {down} 0; 1.5 {qx} {qy} {up} 0]",
        px = pick[0], py = pick[1], qx = place[0], qy = place[1]
    );
    // Start exactly on the first target: solve it here.
    let c = crate::urdf::library(lib, 9.81).expect("library robot").chain;
    let seed: Vec<f64> = c.bodies.iter().filter(|b| b.dof.is_some()).map(|b| if b.lo.is_finite() && b.hi.is_finite() { 0.5 * (b.lo + b.hi) } else { 0.0 }).collect();
    let seed: Vec<f64> = seed.iter().enumerate().map(|(i, v)| v + [0.0, -0.6, 0.9, -0.3, 0.2, 0.3, 0.0][i.min(6)]).collect();
    let (q0, _, _) = c.ik([pick[0], pick[1], up], None, &seed, 500);
    let q0s = format!("[{}]", q0.iter().map(|v| format!("{v:.6}")).collect::<Vec<_>>().join(" "));
    let zeros = format!("[{}]", vec!["0"; c.n].join(" "));
    let mut b = B::new(
        &format!("Pick and place: {robot}"),
        &format!("The {robot} picks the green box off the table at ({}, {}) and puts it down at ({}, {}). The Task scheduler gives the tool position and the grip step by step; Inverse kinematics turns the position into joint angles; the Arm controller (computed torque) makes the joints follow; the Payload is held while the grip is closed near it, and its weight acts on the arm through the Tool force input. Double-click the 3D view and press Play.", pick[0], pick[1], place[0], place[1]),
        11.0,
    );
    b.m.sim.max_step = 2e-3;
    let ts = b.blk("TaskScheduler", "Task", 20.0, 60.0, &[("steps", &steps), ("switches", "4")]);
    let sp = b.blk("Selector", "Position", 150.0, 40.0, &[("idx", "[1 2 3]")]);
    let sg = b.blk("Selector", "Grip", 150.0, 120.0, &[("idx", "[4]")]);
    let ik = b.blk("ArmIKN", "Inverse kinematics", 260.0, 30.0, &[("seed", &q0s)]);
    let dq = b.blk("Derivative", "Joint speed reference", 380.0, 30.0, &[]);
    let z = b.blk("Constant", "No acceleration feedforward", 380.0, 110.0, &[("value", &zeros)]);
    let ctl = b.blk("ArmControllerN", "Arm controller", 520.0, 40.0, &[("Kp", "400"), ("Kd", "40")]);
    let arm = b.blk("RobotArm", "Robot arm", 700.0, 40.0, &[("robot", robot), ("q0", &q0s), ("b", "0.5"), ("ext", "yes")]);
    let pl = b.blk("Payload", "Box", 700.0, 220.0, &[("p0", &format!("[{} {} 0.025]", pick[0], pick[1])), ("table", "0.025")]);
    let v = b.blk("RobotView", "3D view", 900.0, 20.0, &[("object", "yes")]);
    let s1 = b.blk("Scope", "Box height and grip", 900.0, 140.0, &[("n", "2")]);
    let s2 = b.blk("Scope", "Joint torques", 900.0, 240.0, &[]);
    b.w(ts, 0, sp, 0);
    b.w(ts, 0, sg, 0);
    b.w(sp, 0, ik, 0);
    b.w(ik, 0, dq, 0);
    b.w(ik, 0, ctl, 0);
    b.w(dq, 0, ctl, 1);
    b.w(z, 0, ctl, 2);
    b.w(arm, 0, ctl, 3);
    b.w(arm, 1, ctl, 4);
    b.w(ctl, 0, arm, 0);
    b.w(pl, 1, arm, 1);
    b.w(arm, 2, pl, 0);
    b.w(arm, 3, pl, 1);
    b.w(sg, 0, pl, 2);
    b.w(arm, 0, v, 0);
    b.w(pl, 0, v, 1);
    b.w(pl, 0, s1, 0);
    b.w(sg, 0, s1, 1);
    b.w(ctl, 0, s2, 0);
    b.done()
}

/// A physical connection in a finished example's top diagram.
fn plink(b: &mut B, a: (u32, usize), c: (u32, usize)) {
    let id = b.m.id();
    b.d().wires.push(Wire { id, from: a, to: c, phys: true, ..Default::default() });
}

fn gearbox() -> Model {
    let mut b = B::new(
        "Physical parts: motor, gearbox and flexible shaft",
        "The mechanics are drawn as they are built and joined by physical ports (grey squares): the motor's inertia, a 5:1 gearbox, a flexible shaft (a torsion spring and a damper side by side) and the load's inertia with friction. The app writes the equations. A PID holds the motor at 50 rad/s through a torque source; at 2 s a load torque comes on. Watch the shaft twist and the load speed ring.",
        4.0,
    );
    b.m.sim.solver = "stiff".into();
    let r = b.blk("Step", "Speed reference", 20.0, 40.0, &[("time", "0.1"), ("final", "50")]);
    let e = b.blk("Sum", "", 120.0, 42.0, &[("signs", "+-")]);
    let c = b.blk("PID", "PI", 180.0, 38.0, &[("P", "0.05"), ("I", "0.5"), ("upper", "2"), ("lower", "-2")]);
    let ts = b.blk("TorqueSource", "Motor torque", 300.0, 36.0, &[]);
    let j1 = b.blk("RotInertia", "Motor inertia", 300.0, 140.0, &[("J", "0.001")]);
    let g = b.blk("Gear", "Gearbox 5:1", 420.0, 140.0, &[("N", "5"), ("eta", "0.95")]);
    let k = b.blk("RotSpring", "Shaft stiffness", 540.0, 110.0, &[("k", "20")]);
    let d = b.blk("RotDamper", "Shaft damping", 540.0, 180.0, &[("d", "0.05")]);
    let j2 = b.blk("RotInertia", "Load inertia", 660.0, 140.0, &[("J", "0.02")]);
    let f = b.blk("RotFriction", "Load friction", 660.0, 230.0, &[("Tc", "0.05"), ("Ts", "0.08")]);
    let tl = b.blk("Step", "Load torque", 520.0, 300.0, &[("time", "2"), ("final", "0.5")]);
    let lt = b.blk("TorqueSource", "Load", 760.0, 300.0, &[]);
    let s1 = b.blk("RotSensor", "Motor speed", 300.0, 240.0, &[]);
    let s2 = b.blk("RotSensor", "Load speed", 780.0, 140.0, &[]);
    let sc = b.blk("Scope", "Speeds", 900.0, 120.0, &[("n", "2")]);
    let gl = b.blk("Gain", "Load torque (sign)", 640.0, 300.0, &[("k", "-1")]);
    b.w(r, 0, e, 0);
    b.w(e, 0, c, 0);
    b.w(c, 0, ts, 0);
    b.w(s1, 0, e, 1);
    b.w(s1, 0, sc, 0);
    b.w(s2, 0, sc, 1);
    b.w(tl, 0, gl, 0);
    b.w(gl, 0, lt, 0);
    plink(&mut b, (ts, 0), (j1, 0));
    plink(&mut b, (j1, 0), (g, 0));
    plink(&mut b, (s1, 0), (j1, 0));
    plink(&mut b, (g, 1), (k, 0));
    plink(&mut b, (g, 1), (d, 0));
    plink(&mut b, (k, 1), (j2, 0));
    plink(&mut b, (d, 1), (j2, 0));
    plink(&mut b, (f, 0), (j2, 0));
    plink(&mut b, (lt, 0), (j2, 0));
    plink(&mut b, (s2, 0), (j2, 0));
    b.done()
}

fn hbridge() -> Model {
    let mut b = B::new(
        "Physical parts: DC motor from an H-bridge, with a gearbox",
        "An H-bridge of four switches drives a DC motor drawn with physical ports. The PWM block (2 kHz, 0/1) closes switches 1 and 4 while its output is 1, and 2 and 3 while it is 0, so the motor sees +24 V or −24 V and, on average, the PI's reference times 24 V. The motor turns a 10:1 gearbox and a load with friction. The PI holds the load at 20 rad/s; at 0.5 s a load torque comes on. Watch the motor current ripple at the switching frequency (zoom in).",
        0.8,
    );
    b.m.sim.solver = "stiff".into();
    b.m.sim.rtol = 1e-4;
    let r = b.blk("Step", "Speed reference", 20.0, 40.0, &[("time", "0.05"), ("final", "20")]);
    let e = b.blk("Sum", "", 120.0, 42.0, &[("signs", "+-")]);
    let c = b.blk("PID", "PI", 180.0, 38.0, &[("P", "0.05"), ("I", "0.6"), ("upper", "1"), ("lower", "-1")]);
    let pw = b.blk("PWM", "PWM", 300.0, 36.0, &[("fc", "2000"), ("levels", "0 / 1")]);
    let inv = b.blk("Fcn", "Complement", 300.0, 120.0, &[("expr", "1 - u")]);
    let vdc = b.blk("DCVoltage", "24 V supply", 330.0, 220.0, &[("V", "24")]);
    let g = b.blk("Ground", "Ground", 340.0, 340.0, &[]);
    let s1 = b.blk("IdealSwitch", "S1", 470.0, 150.0, &[]);
    let s2 = b.blk("IdealSwitch", "S2", 470.0, 270.0, &[]);
    let s3 = b.blk("IdealSwitch", "S3", 650.0, 150.0, &[]);
    let s4 = b.blk("IdealSwitch", "S4", 650.0, 270.0, &[]);
    let am = b.blk("CurrentSensor", "Motor current", 560.0, 60.0, &[]);
    let m = b.blk("DCMachine", "Motor", 740.0, 90.0, &[("R", "1"), ("L", "0.005"), ("K", "0.05"), ("J", "1e-4"), ("b", "1e-5")]);
    let gr = b.blk("Gear", "Gearbox 10:1", 870.0, 100.0, &[("N", "10"), ("eta", "0.95")]);
    let jl = b.blk("RotInertia", "Load", 980.0, 100.0, &[("J", "0.01")]);
    let fr = b.blk("RotFriction", "Load friction", 980.0, 190.0, &[("Tc", "0.05"), ("Ts", "0.08"), ("ws", "0.5")]);
    let tl = b.blk("Step", "Load torque", 860.0, 280.0, &[("time", "0.5"), ("final", "-0.5")]);
    let ts = b.blk("TorqueSource", "Load torque source", 980.0, 270.0, &[]);
    let sp = b.blk("RotSensor", "Load speed", 1090.0, 100.0, &[]);
    let sc = b.blk("Scope", "Speed and current", 1200.0, 60.0, &[("n", "2")]);
    b.w(r, 0, e, 0);
    b.w(e, 0, c, 0);
    b.w(c, 0, pw, 0);
    b.w(pw, 0, s1, 0);
    b.w(pw, 0, s4, 0);
    b.w(pw, 0, inv, 0);
    b.w(inv, 0, s2, 0);
    b.w(inv, 0, s3, 0);
    b.w(sp, 0, e, 1);
    b.w(sp, 0, sc, 0);
    b.w(am, 0, sc, 1);
    b.w(tl, 0, ts, 0);
    // Upper switches from +24 V to each motor terminal; lower ones from each terminal to 0 V.
    plink(&mut b, (vdc, 0), (s1, 0));
    plink(&mut b, (vdc, 0), (s3, 0));
    plink(&mut b, (vdc, 1), (g, 0));
    plink(&mut b, (s2, 1), (g, 0));
    plink(&mut b, (s4, 1), (g, 0));
    plink(&mut b, (s1, 1), (s2, 0));
    plink(&mut b, (s3, 1), (s4, 0));
    plink(&mut b, (s1, 1), (am, 0));
    plink(&mut b, (am, 1), (m, 0));
    plink(&mut b, (m, 1), (s3, 1));
    plink(&mut b, (m, 2), (gr, 0));
    plink(&mut b, (gr, 1), (jl, 0));
    plink(&mut b, (fr, 0), (jl, 0));
    plink(&mut b, (ts, 0), (jl, 0));
    plink(&mut b, (sp, 0), (jl, 0));
    b.done()
}

fn buck() -> Model {
    let mut b = B::new(
        "Physical parts: buck converter",
        "A buck converter drawn as a circuit: the switch (10 kHz, 50 %) chops 24 V; when it opens, the diode carries the inductor's current. The LC filter smooths the output to D·V_in = 12 V. At 15 ms a second 10 Ω load is switched in: the output dips and recovers. The diode is ideal and switches at its exact instants (zoom into the inductor current).",
        0.03,
    );
    b.m.sim.solver = "stiff".into();
    b.m.sim.rtol = 1e-6;
    b.m.sim.atol = 1e-9;
    let pu = b.blk("Pulse", "Gate 10 kHz, 50 %", 20.0, 40.0, &[("period", "1e-4"), ("width", "50")]);
    let vin = b.blk("DCVoltage", "24 V", 120.0, 160.0, &[("V", "24")]);
    let sw = b.blk("IdealSwitch", "Switch", 220.0, 60.0, &[]);
    let dd = b.blk("Diode", "Diode", 330.0, 160.0, &[("Vf", "0.5")]);
    let am = b.blk("CurrentSensor", "Inductor current", 330.0, 70.0, &[]);
    let l = b.blk("Inductor", "L 1 mH", 440.0, 70.0, &[("L", "1e-3")]);
    let c = b.blk("Capacitor", "C 100 µF", 550.0, 160.0, &[("C", "1e-4")]);
    let r1 = b.blk("Resistor", "Load 10 Ω", 650.0, 160.0, &[("R", "10")]);
    let lp = b.blk("Step", "Load step", 620.0, 260.0, &[("time", "0.015"), ("final", "1")]);
    let s2 = b.blk("IdealSwitch", "Load switch", 740.0, 70.0, &[]);
    let r2 = b.blk("Resistor", "Extra load 10 Ω", 760.0, 160.0, &[("R", "10")]);
    let g = b.blk("Ground", "Ground", 440.0, 300.0, &[]);
    let vs = b.blk("VoltageSensor", "Output voltage", 870.0, 60.0, &[]);
    let sc = b.blk("Scope", "Output and inductor current", 990.0, 40.0, &[("n", "2")]);
    b.w(pu, 0, sw, 0);
    b.w(lp, 0, s2, 0);
    b.w(vs, 0, sc, 0);
    b.w(am, 0, sc, 1);
    plink(&mut b, (vin, 0), (sw, 0));
    plink(&mut b, (vin, 1), (g, 0));
    plink(&mut b, (sw, 1), (am, 0));
    plink(&mut b, (dd, 1), (am, 0));
    plink(&mut b, (dd, 0), (g, 0));
    plink(&mut b, (am, 1), (l, 0));
    plink(&mut b, (l, 1), (c, 0));
    plink(&mut b, (c, 1), (g, 0));
    plink(&mut b, (r1, 0), (c, 0));
    plink(&mut b, (r1, 1), (g, 0));
    plink(&mut b, (s2, 0), (c, 0));
    plink(&mut b, (s2, 1), (r2, 0));
    plink(&mut b, (r2, 1), (g, 0));
    plink(&mut b, (vs, 0), (c, 0));
    plink(&mut b, (vs, 1), (g, 0));
    b.done()
}

fn motor_heat() -> Model {
    let mut b = B::new(
        "Physical parts: a motor heating up",
        "A DC motor on 24 V drives a fan-like load (a damper). Its heat port passes the copper loss R·i² to the winding's heat capacity; the winding conducts to the housing, which loses heat to 25 °C air by convection. The winding settles at about 25 + P·(R_cond + R_conv) °C. The stiff solver takes the fast electrical start and the slow heating in one run (an hour).",
        3600.0,
    );
    b.m.sim.solver = "stiff".into();
    let v = b.blk("DCVoltage", "24 V", 20.0, 160.0, &[("V", "24")]);
    let g = b.blk("Ground", "Ground", 20.0, 260.0, &[]);
    let am = b.blk("CurrentSensor", "Current", 140.0, 80.0, &[]);
    let m = b.blk("DCMachine", "Motor", 260.0, 80.0, &[("R", "2"), ("L", "0.002"), ("K", "0.05"), ("J", "2e-4"), ("b", "1e-5")]);
    let ld = b.blk("RotDamper", "Load (fan)", 400.0, 60.0, &[("d", "2e-4")]);
    let cw = b.blk("HeatCapacity", "Winding", 280.0, 240.0, &[("C", "50"), ("T0", "25")]);
    let k = b.blk("Conduction", "Winding to housing", 380.0, 240.0, &[("G", "0.5")]);
    let ch = b.blk("HeatCapacity", "Housing", 480.0, 240.0, &[("C", "400"), ("T0", "25")]);
    let cv = b.blk("Convection", "Housing to air", 580.0, 240.0, &[("h", "15"), ("A", "0.1")]);
    let air = b.blk("FixedTemp", "Air 25 °C", 690.0, 240.0, &[("T", "25")]);
    let t1 = b.blk("TempSensor", "Winding temperature", 280.0, 340.0, &[]);
    let t2 = b.blk("TempSensor", "Housing temperature", 480.0, 340.0, &[]);
    let sc = b.blk("Scope", "Temperatures and current", 640.0, 340.0, &[("n", "3")]);
    b.w(t1, 0, sc, 0);
    b.w(t2, 0, sc, 1);
    b.w(am, 0, sc, 2);
    plink(&mut b, (v, 0), (am, 0));
    plink(&mut b, (am, 1), (m, 0));
    plink(&mut b, (m, 1), (g, 0));
    plink(&mut b, (v, 1), (g, 0));
    plink(&mut b, (m, 2), (ld, 0));
    plink(&mut b, (m, 4), (cw, 0));
    plink(&mut b, (cw, 0), (k, 0));
    plink(&mut b, (k, 1), (ch, 0));
    plink(&mut b, (ch, 0), (cv, 0));
    plink(&mut b, (cv, 1), (air, 0));
    plink(&mut b, (t1, 0), (cw, 0));
    plink(&mut b, (t2, 0), (ch, 0));
    b.done()
}

fn press() -> Model {
    let mut b = B::new(
        "Physical parts: hydraulic press",
        "A motor turns a pump (10 cm³/rev at 300 rad/s) into a line with a relief valve set at 100 bar. At 0.2 s the valve opens: the ram (a 20 kg platen) runs down, meets the workpiece at 0.3 m (a stiff stop) and presses. The line pressure rises until the relief valve opens; the press force is then the relief pressure times the piston area. Pressures are in Pa (1 bar = 10⁵ Pa).",
        2.5,
    );
    b.m.sim.solver = "stiff".into();
    b.m.sim.rtol = 1e-5;
    let w = b.blk("Constant", "Pump speed", 20.0, 40.0, &[("value", "300")]);
    let ss = b.blk("SpeedSource", "Motor", 120.0, 40.0, &[]);
    let pu = b.blk("Pump", "Pump", 240.0, 120.0, &[("D", "1e-5")]);
    let tk = b.blk("Tank", "Tank", 240.0, 260.0, &[]);
    let ln = b.blk("FluidVolume", "Line", 380.0, 220.0, &[("V", "5e-4")]);
    let rv = b.blk("ReliefValve", "Relief 100 bar", 380.0, 300.0, &[("pset", "1e7"), ("g", "1e-9")]);
    let op = b.blk("Step", "Valve command", 380.0, 30.0, &[("time", "0.2"), ("final", "1")]);
    let vv = b.blk("Valve", "Valve", 500.0, 110.0, &[("Amax", "2e-5")]);
    let cy = b.blk("Cylinder", "Cylinder", 640.0, 120.0, &[("Aa", "2e-3"), ("Ab", "1e-3"), ("stroke", "0.5"), ("x0", "0.05")]);
    let ms = b.blk("Mass", "Platen 20 kg", 800.0, 60.0, &[("m", "20")]);
    let wp = b.blk("HardStop", "Workpiece", 800.0, 160.0, &[("lo", "-1"), ("hi", "0.3"), ("k", "1e8"), ("d", "1e5"), ("x0", "0.05")]);
    let dm = b.blk("TransDamper", "Guide friction", 800.0, 240.0, &[("d", "5000")]);
    let ps = b.blk("PressureSensor", "Line pressure", 500.0, 260.0, &[]);
    let bar = b.blk("Gain", "Pa to bar", 620.0, 262.0, &[("k", "1e-5")]);
    let sc = b.blk("Scope", "Line pressure (bar)", 760.0, 330.0, &[]);
    let sx = b.blk("Scope", "Ram position (m)", 980.0, 110.0, &[]);
    b.w(w, 0, ss, 0);
    b.w(op, 0, vv, 0);
    b.w(ps, 0, bar, 0);
    b.w(bar, 0, sc, 0);
    b.w(cy, 0, sx, 0);
    plink(&mut b, (ss, 0), (pu, 2));
    plink(&mut b, (pu, 0), (tk, 0));
    plink(&mut b, (pu, 1), (ln, 0));
    plink(&mut b, (rv, 0), (ln, 0));
    plink(&mut b, (rv, 1), (tk, 0));
    plink(&mut b, (vv, 0), (ln, 0));
    plink(&mut b, (vv, 1), (cy, 0));
    plink(&mut b, (cy, 1), (tk, 0));
    plink(&mut b, (cy, 2), (ms, 0));
    plink(&mut b, (wp, 0), (ms, 0));
    plink(&mut b, (dm, 0), (ms, 0));
    plink(&mut b, (ps, 0), (ln, 0));
    b.done()
}

fn robot_joint() -> Model {
    let mut b = B::new(
        "Physical parts: a robot joint with its motor and gearbox",
        "Joint 1 of a two-link arm is driven the way it is built: a DC motor (drawn with ports) turns a 50:1 gearbox, and a joint flange passes the gearbox's torque to the arm and the arm's speed back. A PID sets the motor voltage (±24 V) to move joint 1 to 0.5 rad against gravity; joint 2 is held at 0 by a PD torque. The motor's back-EMF through the gearbox damps the joint strongly.",
        2.0,
    );
    b.m.sim.solver = "stiff".into();
    b.m.sim.rtol = 1e-5;
    let arm = b.blk("RobotArm2", "Arm", 700.0, 200.0, &[]);
    let qs = b.blk("Selector", "q1", 860.0, 160.0, &[("idx", "[1]")]);
    let ws = b.blk("Selector", "q̇1", 860.0, 240.0, &[("idx", "[1]")]);
    let q2 = b.blk("Selector", "q2", 860.0, 320.0, &[("idx", "[2]")]);
    let r = b.blk("Step", "Target 0.5 rad", 20.0, 40.0, &[("time", "0.1"), ("final", "0.5")]);
    let e = b.blk("Sum", "", 120.0, 42.0, &[("signs", "+-")]);
    let c = b.blk("PID", "Position PID", 180.0, 38.0, &[("P", "300"), ("I", "300"), ("D", "5"), ("upper", "24"), ("lower", "-24")]);
    let vs = b.blk("VoltageSource", "Drive", 320.0, 36.0, &[]);
    let g = b.blk("Ground", "Ground", 320.0, 160.0, &[]);
    let m = b.blk("DCMachine", "Joint motor", 420.0, 60.0, &[("R", "0.5"), ("L", "0.001"), ("K", "0.1"), ("J", "1e-4"), ("b", "1e-5")]);
    let gr = b.blk("Gear", "Gearbox 50:1", 540.0, 70.0, &[("N", "50"), ("eta", "0.9")]);
    let jf = b.blk("JointFlange", "Joint 1 flange", 640.0, 60.0, &[]);
    let pd = b.blk("Gain", "Joint 2 PD", 960.0, 320.0, &[("k", "-50")]);
    let mx = b.blk("Mux", "", 640.0, 200.0, &[("n", "2")]);
    let sc = b.blk("Scope", "Joint 1 angle", 1000.0, 140.0, &[]);
    b.w(r, 0, e, 0);
    b.w(e, 0, c, 0);
    b.w(c, 0, vs, 0);
    b.w(arm, 0, qs, 0);
    b.w(arm, 0, q2, 0);
    b.w(arm, 1, ws, 0);
    b.w(qs, 0, e, 1);
    b.w(qs, 0, sc, 0);
    b.w(ws, 0, jf, 0);
    b.w(jf, 0, mx, 0);
    b.w(q2, 0, pd, 0);
    b.w(pd, 0, mx, 1);
    b.w(mx, 0, arm, 0);
    plink(&mut b, (vs, 0), (m, 0));
    plink(&mut b, (vs, 1), (g, 0));
    plink(&mut b, (m, 1), (g, 0));
    plink(&mut b, (m, 2), (gr, 0));
    plink(&mut b, (gr, 1), (jf, 0));
    b.done()
}

fn arm6_swing() -> Model {
    let mut b = B::new(
        "6-joint arm in 3D: swinging under gravity",
        "The 6-joint industrial arm from the robot library starts stretched out with no motor torque: it swings down under its own weight and comes to rest through joint friction. Double-click the 3D view, press Play, and drag to turn the camera. The joint angles are on the scope.",
        4.0,
    );
    let z = b.blk("Constant", "No torque", 30.0, 80.0, &[("value", "0")]);
    let a = b.blk("RobotArm", "Robot arm", 180.0, 60.0, &[("robot", "6-joint industrial arm"), ("q0", "[0 -0.3 0.3 0 0 0]"), ("b", "2")]);
    let v = b.blk("RobotView", "3D view", 380.0, 30.0, &[]);
    let s = b.blk("Scope", "Joint angles", 380.0, 130.0, &[]);
    b.w(z, 0, a, 0);
    b.w(a, 0, v, 0);
    b.w(a, 0, s, 0);
    b.done()
}

/// The Datum Trainer's data as model variables (stage FL): the ones named, or all when none are.
fn trainer_vars(b: &mut B, names: &[&str]) {
    for (n, v, u, note) in crate::flight::TRAINER {
        if names.is_empty() || names.contains(n) {
            b.var(n, v, u, note);
        }
    }
}

/// Glide (0.7.3): the Datum Trainer without its engine, trimmed for its best glide.
fn glide() -> Model {
    let mut b = B::new(
        "Glide: the Datum Trainer with the engine off",
        "The Datum Trainer, an invented 1000 kg two-seat light plane, glides with its engine off from 1500 m. The elevator is set for the angle of attack of the best glide (about 5.7°), so the aircraft settles at about 40 m/s, sinking 3.5 m/s: a glide angle of about 5°, whose tangent is drag over lift. It starts a little fast and nose-high, so first it rises and slows, then a long, slow oscillation (the phugoid) dies away. Its data are the model's variables: try another elevator (de), a heavier aircraft (m), or flaps (the fourth surface).",
        180.0,
    );
    trainer_vars(&mut b, &["m", "J", "S", "b", "c", "CL", "CD", "CY", "Cl", "Cm", "Cn", "stall"]);
    b.var("de", "-0.038", "rad", "Elevator for the best glide (trailing edge up is negative)");
    let cmd = b.blk("Constant", "Surfaces", 20.0, 300.0, &[("value", "[de 0 0 0]")]);
    let act = b.blk("Actuator", "Actuators", 140.0, 300.0, &[]);
    let ae = b.blk("Aerodynamics", "Aerodynamics", 240.0, 60.0, &[("S", "S"), ("b", "b"), ("c", "c"), ("CL", "CL"), ("CD", "CD"), ("CY", "CY"), ("Cl", "Cl"), ("Cm", "Cm"), ("Cn", "Cn"), ("stall", "stall")]);
    let fs = b.blk("Sum", "Forces", 400.0, 66.0, &[("signs", "++")]);
    let body = b.blk("RigidBody6DOF", "Trainer", 480.0, 50.0, &[("m", "m"), ("J", "J"), ("x0", "[0 0 -1500]"), ("v0", "[42 0 2]"), ("e0", "[0 0.05 0]")]);
    let g = b.blk("Gravity", "Weight", 470.0, 240.0, &[("m", "m")]);
    b.flip(g);
    let at = b.blk("Atmosphere", "Air", 660.0, 240.0, &[]);
    let wind = b.blk("Constant", "Still air", 660.0, 160.0, &[("value", "[0 0 0]")]);
    let ad = b.blk("AirData", "Air data", 780.0, 40.0, &[]);
    let dm = b.blk("Demux", "Split", 660.0, 360.0, &[("n", "3")]);
    let ga = b.blk("Fcn", "Glide angle (°)", 720.0, 370.0, &[("expr", "atan2(-u3, sqrt(u1^2 + u2^2))*180/pi"), ("n", "3")]);
    let sh = b.blk("Scope", "Height", 940.0, 180.0, &[]);
    let sv = b.blk("Scope", "Airspeed", 940.0, 260.0, &[]);
    let sa = b.blk("Scope", "Angle of attack and glide angle (°)", 940.0, 340.0, &[("n", "2")]);
    let al = b.blk("Gain", "α (°)", 900.0, 100.0, &[("k", "180/pi")]);
    b.w(cmd, 0, act, 0);
    b.w(act, 0, ae, 5);
    for k in 0..4 {
        b.w(ad, k, ae, k);
    }
    b.w(body, 4, ae, 4);
    b.w(ae, 0, fs, 0);
    b.w(g, 0, fs, 1);
    b.w(fs, 0, body, 0);
    b.w(ae, 1, body, 1);
    b.w(body, 2, g, 0);
    b.w(body, 5, g, 1);
    b.w(body, 5, at, 0);
    b.w(body, 3, ad, 0);
    b.w(body, 2, ad, 1);
    b.w(wind, 0, ad, 2);
    b.w(at, 2, ad, 3);
    b.w(at, 3, ad, 4);
    b.w(body, 1, dm, 0);
    for k in 0..3 {
        b.w(dm, k, ga, k);
    }
    b.w(body, 5, sh, 0);
    b.w(ad, 0, sv, 0);
    b.w(ad, 1, al, 0);
    b.w(al, 0, sa, 0);
    b.w(ga, 0, sa, 1);
    b.done()
}

/// Set a model to a trim: its free variables and the starting states of its body, propeller and
/// actuators.
pub(crate) fn set_trim(m: &mut Model, t: &crate::flight::Trimmed) {
    for (name, v) in &t.vars {
        if let Some(var) = m.vars.iter_mut().find(|x| &x.name == name) {
            var.expr = format!("{}", (v * 1e9).round() / 1e9 + 0.0);
        }
    }
    for (id, k, v) in &t.apply {
        if let Some(b) = m.block_mut(*id) {
            b.params.insert(k.clone(), v.clone());
        }
    }
}

/// Trimmed cruise and modes (0.7.4): the Trainer with its engine, trimmed when the example is
/// built, and an elevator doublet.
fn trainer_cruise() -> Model {
    let mut b = B::new(
        "Trimmed cruise and flight modes",
        "The Datum Trainer, an invented 1000 kg light plane, cruises level at 55 m/s and 1500 m with its engine running. The example was trimmed when it was made (Modules › Flight › Aircraft Trim does the same): the throttle (thr), the elevator (de) and the starting attitude hold it steady. At 5 s an elevator doublet (up, down, back) disturbs it. Watch the pitch rate: the short period, quick and well damped, is over in a second or two. Then the airspeed and height trade back and forth for minutes: the phugoid, with a period close to √2·π·V/g ≈ 25 s. Open Aircraft Trim to see the table of all five flight modes, or trim for a climb or a turn.",
        150.0,
    );
    trainer_vars(&mut b, &[]);
    b.var("thr", "0.7", "", "Throttle, 0 to 1 (trimmed)");
    b.var("de", "0.01", "rad", "Elevator (trimmed)");
    b.var("da", "0", "rad", "Aileron (trimmed)");
    b.var("dr", "0", "rad", "Rudder (trimmed)");
    b.var("dd", "0.02", "rad", "Elevator doublet size");
    let ec = b.blk("Constant", "Elevator trim", 20.0, 360.0, &[("value", "de")]);
    let s1 = b.blk("Step", "Doublet up", 20.0, 420.0, &[("time", "5"), ("initial", "0"), ("final", "dd")]);
    let s2 = b.blk("Step", "Doublet down", 20.0, 480.0, &[("time", "6"), ("initial", "0"), ("final", "-2*dd")]);
    let s3 = b.blk("Step", "Doublet back", 20.0, 540.0, &[("time", "7"), ("initial", "0"), ("final", "dd")]);
    let es = b.blk("Sum", "Elevator", 150.0, 446.0, &[("signs", "++++")]);
    let lat = b.blk("Constant", "Aileron, rudder, flap", 150.0, 540.0, &[("value", "[da dr 0]")]);
    let mx = b.blk("Mux", "Surfaces", 270.0, 460.0, &[("n", "2")]);
    let act = b.blk("Actuator", "Actuators", 320.0, 470.0, &[]);
    let ae = b.blk("Aerodynamics", "Aerodynamics", 240.0, 60.0, &[("S", "S"), ("b", "b"), ("c", "c"), ("CL", "CL"), ("CD", "CD"), ("CY", "CY"), ("Cl", "Cl"), ("Cm", "Cm"), ("Cn", "Cn"), ("stall", "stall")]);
    let th = b.blk("Constant", "Throttle", 20.0, 220.0, &[("value", "thr")]);
    let pr = b.blk("Propeller", "Engine", 120.0, 205.0, &[("D", "Dp"), ("CT", "CT"), ("CP", "CP"), ("Pmax", "Pmax"), ("Jp", "Jp")]);
    let tz = b.blk("Constant", "No side or down thrust", 120.0, 300.0, &[("value", "[0 0]")]);
    let tv = b.blk("Mux", "Thrust", 270.0, 220.0, &[("n", "2")]);
    let fs = b.blk("Sum", "Forces", 400.0, 66.0, &[("signs", "+++")]);
    let body = b.blk("RigidBody6DOF", "Trainer", 480.0, 50.0, &[("m", "m"), ("J", "J"), ("x0", "[0 0 -1500]"), ("v0", "[55 0 0]")]);
    let g = b.blk("Gravity", "Weight", 470.0, 240.0, &[("m", "m")]);
    b.flip(g);
    let at = b.blk("Atmosphere", "Air", 660.0, 240.0, &[]);
    let wind = b.blk("Constant", "Still air", 660.0, 160.0, &[("value", "[0 0 0]")]);
    let ad = b.blk("AirData", "Air data", 780.0, 40.0, &[]);
    let pitch = b.blk("Selector", "θ", 660.0, 360.0, &[("idx", "[2]")]);
    let qsel = b.blk("Selector", "q", 660.0, 420.0, &[("idx", "[2]")]);
    let deg = b.blk("Gain", "θ (°)", 740.0, 360.0, &[("k", "180/pi")]);
    let adeg = b.blk("Gain", "α (°)", 900.0, 100.0, &[("k", "180/pi")]);
    let qdeg = b.blk("Gain", "q (°/s)", 740.0, 420.0, &[("k", "180/pi")]);
    let sv = b.blk("Scope", "Airspeed", 960.0, 180.0, &[]);
    let sh = b.blk("Scope", "Height", 960.0, 260.0, &[]);
    let sp = b.blk("Scope", "Pitch and angle of attack (°)", 960.0, 340.0, &[("n", "2")]);
    let sq = b.blk("Scope", "Pitch rate (°/s)", 960.0, 420.0, &[]);
    for (k, s) in [ec, s1, s2, s3].into_iter().enumerate() {
        b.w(s, 0, es, k);
    }
    b.w(es, 0, mx, 0);
    b.w(lat, 0, mx, 1);
    b.w(mx, 0, act, 0);
    b.w(act, 0, ae, 5);
    for k in 0..4 {
        b.w(ad, k, ae, k);
    }
    b.w(body, 4, ae, 4);
    b.w(th, 0, pr, 0);
    b.w(ad, 0, pr, 1);
    b.w(at, 2, pr, 2);
    b.w(pr, 0, tv, 0);
    b.w(tz, 0, tv, 1);
    b.w(ae, 0, fs, 0);
    b.w(g, 0, fs, 1);
    b.w(tv, 0, fs, 2);
    b.w(fs, 0, body, 0);
    b.w(ae, 1, body, 1);
    b.w(body, 2, g, 0);
    b.w(body, 5, g, 1);
    b.w(body, 5, at, 0);
    b.w(body, 3, ad, 0);
    b.w(body, 2, ad, 1);
    b.w(wind, 0, ad, 2);
    b.w(at, 2, ad, 3);
    b.w(at, 3, ad, 4);
    b.w(body, 2, pitch, 0);
    b.w(pitch, 0, deg, 0);
    b.w(body, 4, qsel, 0);
    b.w(qsel, 0, qdeg, 0);
    b.w(ad, 1, adeg, 0);
    b.w(ad, 0, sv, 0);
    b.w(body, 5, sh, 0);
    b.w(deg, 0, sp, 0);
    b.w(adeg, 0, sp, 1);
    b.w(qdeg, 0, sq, 0);
    let mut m = b.done();
    let spec = crate::flight::TrimSpec { v: 55.0, h: 1500.0, gamma: 0.0, turn: 0.0, free: ["thr", "de", "da", "dr"].map(String::from).to_vec() };
    if let Ok(t) = crate::flight::trim(&m, None, &spec) {
        set_trim(&mut m, &t);
    }
    m
}

fn mask_param(key: &str, label: &str, def: &str, unit: &str, hint: &str) -> MaskParam {
    MaskParam { key: key.into(), label: label.into(), def: def.into(), unit: unit.into(), hint: hint.into(), ..Default::default() }
}

/// Mask a subsystem block and give it its parameters' values.
fn set_mask(b: &mut B, id: u32, mk: Mask, values: &[(&str, &str)]) {
    if let Some(blk) = b.d().blocks.iter_mut().find(|x| x.id == id) {
        for p in &mk.params {
            blk.params.insert(p.key.clone(), p.def.clone());
        }
        for (k, v) in values {
            blk.params.insert((*k).into(), (*v).into());
        }
        blk.mask = Some(mk);
    }
}

/// The Aircraft masked subsystem (0.7.5): the Trainer's body, aerodynamics, engine, weight,
/// atmosphere, air data and actuators as one block. In: surfaces (4), throttle, wind (earth axes).
/// Out: x_e, v_e, φθψ, ω, h, V, α, β and the force without gravity (for an IMU).
fn aircraft_sub(b: &mut B, x: f64, y: f64) -> u32 {
    b.begin();
    let i1 = b.blk("Inport", "surfaces", 20.0, 380.0, &[("port", "1")]);
    let i2 = b.blk("Inport", "throttle", 20.0, 220.0, &[("port", "2")]);
    let i3 = b.blk("Inport", "wind", 640.0, 160.0, &[("port", "3")]);
    let act = b.blk("Actuator", "Actuators", 120.0, 370.0, &[]);
    let ae = b.blk("Aerodynamics", "Aerodynamics", 240.0, 60.0, &[("S", "S"), ("b", "b"), ("c", "c"), ("CL", "CL"), ("CD", "CD"), ("CY", "CY"), ("Cl", "Cl"), ("Cm", "Cm"), ("Cn", "Cn"), ("stall", "stall"), ("ref", "ref")]);
    let pr = b.blk("Propeller", "Engine", 120.0, 205.0, &[("D", "Dp"), ("CT", "CT"), ("CP", "CP"), ("Pmax", "Pmax"), ("Jp", "Jp")]);
    let tz = b.blk("Constant", "No side or down thrust", 120.0, 300.0, &[("value", "[0 0]")]);
    let tv = b.blk("Mux", "Thrust", 270.0, 220.0, &[("n", "2")]);
    let fa = b.blk("Sum", "Air loads", 380.0, 140.0, &[("signs", "++")]);
    let fs = b.blk("Sum", "Forces", 420.0, 66.0, &[("signs", "++")]);
    let body = b.blk("RigidBody6DOF", "Body", 480.0, 50.0, &[("m", "m"), ("J", "J"), ("x0", "[0 0 -1500]"), ("v0", "[55 0 0]")]);
    let g = b.blk("Gravity", "Weight", 470.0, 240.0, &[("m", "m")]);
    b.flip(g);
    let at = b.blk("Atmosphere", "Air", 660.0, 240.0, &[]);
    let ad = b.blk("AirData", "Air data", 780.0, 40.0, &[]);
    let names = ["x_e", "v_e", "φθψ", "ω", "h", "V", "α", "β", "F"];
    let outs: Vec<u32> = names.iter().enumerate().map(|(k, n)| b.blk("Outport", n, 940.0, 20.0 + 50.0 * k as f64, &[("port", &(k + 1).to_string())])).collect();
    b.w(i1, 0, act, 0);
    b.w(act, 0, ae, 5);
    for k in 0..4 {
        b.w(ad, k, ae, k);
    }
    b.w(body, 4, ae, 4);
    b.w(i2, 0, pr, 0);
    b.w(ad, 0, pr, 1);
    b.w(at, 2, pr, 2);
    b.w(pr, 0, tv, 0);
    b.w(tz, 0, tv, 1);
    b.w(ae, 0, fa, 0);
    b.w(tv, 0, fa, 1);
    b.w(fa, 0, fs, 0);
    b.w(g, 0, fs, 1);
    b.w(fs, 0, body, 0);
    b.w(ae, 1, body, 1);
    b.w(body, 2, g, 0);
    b.w(body, 5, g, 1);
    b.w(body, 5, at, 0);
    b.w(body, 3, ad, 0);
    b.w(body, 2, ad, 1);
    b.w(i3, 0, ad, 2);
    b.w(at, 2, ad, 3);
    b.w(at, 3, ad, 4);
    for (k, (blk, port)) in [(body, 0), (body, 1), (body, 2), (body, 4), (body, 5), (ad, 0), (ad, 1), (ad, 2), (fa, 0)].into_iter().enumerate() {
        b.w(blk, port, outs[k], 0);
    }
    let id = b.end("Aircraft", x, y, 130.0, 260.0);
    let mk = Mask {
        params: crate::flight::TRAINER.iter().map(|(k, v, u, note)| mask_param(k, note, v, u, "")).chain([mask_param("ref", "Aerodynamic reference point from the CG", "[0 0 0]", "m", "Body axes (x forward); [d 0 0] when the CG is d metres aft of it")]).collect(),
        icon: "aircraft · 6 DOF".into(),
        help: "A whole aircraft as one block: the rigid body, aerodynamics, engine and propeller, weight, the standard atmosphere, air data and the surface actuators (look under the mask to see them). Its parameters are the aircraft's data, the Datum Trainer's by default. Inputs: surface commands [δe δa δr δf], throttle (0 to 1) and the wind in earth axes. Outputs: position x_e and velocity v_e (north, east, down), Euler angles, body rates ω, height h, airspeed V, angle of attack α, sideslip β and the force without gravity F (for an IMU).".into(),
        presets: vec![],
    };
    set_mask(b, id, mk, &[]);
    id
}

/// The Autopilot masked subsystem (0.7.5), built from gains and PID blocks. In: ω, φθψ (IMU),
/// V, h (air data), v_e (GPS) and targets [h ψ V]. Out: surfaces [δe δa δr δf] and throttle.
fn autopilot_sub(b: &mut B, x: f64, y: f64) -> u32 {
    b.begin();
    let names = ["ω", "φθψ", "V", "h", "v_e", "targets"];
    let ins: Vec<u32> = names.iter().enumerate().map(|(k, n)| b.blk("Inport", n, 20.0, 40.0 + 90.0 * k as f64, &[("port", &(k + 1).to_string())])).collect();
    let sel = |b: &mut B, name: &str, i: usize, x: f64, y: f64| b.blk("Selector", name, x, y, &[("idx", &format!("[{i}]"))]);
    let (pp, qq, rr) = (sel(b, "p", 1, 100.0, 20.0), sel(b, "q", 2, 100.0, 70.0), sel(b, "r", 3, 100.0, 120.0));
    let (ph, th, ps) = (sel(b, "φ", 1, 100.0, 170.0), sel(b, "θ", 2, 100.0, 220.0), sel(b, "ψ", 3, 100.0, 270.0));
    let vd = sel(b, "climb (down)", 3, 100.0, 470.0);
    let (hr, psr, vr) = (sel(b, "h_ref", 1, 100.0, 520.0), sel(b, "ψ_ref", 2, 100.0, 570.0), sel(b, "V_ref", 3, 100.0, 620.0));
    // Height → climb rate → pitch attitude → elevator, with pitch-rate damping.
    let eh = b.blk("Sum", "height error", 220.0, 520.0, &[("signs", "+-")]);
    let kh = b.blk("Gain", "Kh", 280.0, 520.0, &[("k", "Kh")]);
    let vz = b.blk("Saturation", "climb limit", 360.0, 520.0, &[("upper", "vzmax"), ("lower", "-vzmax")]);
    let ez = b.blk("Sum", "climb error", 440.0, 470.0, &[("signs", "++")]);
    let pz = b.blk("PID", "climb PI", 500.0, 470.0, &[("P", "Kvz"), ("I", "Ivz"), ("D", "0"), ("upper", "0.25"), ("lower", "-0.25")]);
    let tc = b.blk("Sum", "θ command", 620.0, 470.0, &[("signs", "++")]);
    let t0 = b.blk("Constant", "θ trim", 540.0, 560.0, &[("value", "th0")]);
    let et = b.blk("Sum", "θ error", 700.0, 220.0, &[("signs", "+-")]);
    let kt = b.blk("Gain", "Kθ", 760.0, 220.0, &[("k", "Ktheta")]);
    let kq = b.blk("Gain", "Kq", 760.0, 70.0, &[("k", "Kq")]);
    let d0 = b.blk("Constant", "δe trim", 760.0, 140.0, &[("value", "de0")]);
    let de = b.blk("Sum", "δe", 860.0, 140.0, &[("signs", "+-+")]);
    // Heading → bank → aileron, with roll-rate damping; a washed-out yaw damper on the rudder.
    let ep = b.blk("Sum", "heading error", 220.0, 570.0, &[("signs", "+-")]);
    let wrap = b.blk("Fcn", "wrap ±180°", 280.0, 570.0, &[("expr", "atan2(sin(u), cos(u))")]);
    let kp = b.blk("Gain", "Kψ", 380.0, 570.0, &[("k", "Kpsi")]);
    let bl = b.blk("Saturation", "bank limit", 440.0, 570.0, &[("upper", "phimax"), ("lower", "-phimax")]);
    let ef = b.blk("Sum", "φ error", 700.0, 300.0, &[("signs", "+-")]);
    let kf = b.blk("Gain", "Kφ", 760.0, 300.0, &[("k", "Kphi")]);
    let kpp = b.blk("Gain", "Kp", 760.0, 20.0, &[("k", "Kp")]);
    let da = b.blk("Sum", "δa", 860.0, 280.0, &[("signs", "+-")]);
    let wo = b.blk("TransferFcn", "washout", 220.0, 120.0, &[("num", "[1 0]"), ("den", "[1 0.5]")]);
    let kr = b.blk("Gain", "Kr", 380.0, 120.0, &[("k", "Kr")]);
    // Airspeed → throttle.
    let ev = b.blk("Sum", "speed error", 220.0, 620.0, &[("signs", "+-")]);
    let pv = b.blk("PID", "speed PI", 300.0, 620.0, &[("P", "Kv"), ("I", "Iv"), ("D", "0"), ("upper", "1-thr0"), ("lower", "-thr0")]);
    let tr = b.blk("Constant", "throttle trim", 300.0, 700.0, &[("value", "thr0")]);
    let ts = b.blk("Sum", "throttle", 440.0, 640.0, &[("signs", "++")]);
    let tl = b.blk("Saturation", "0 to 1", 520.0, 640.0, &[("upper", "1"), ("lower", "0")]);
    let fl = b.blk("Constant", "no flap", 860.0, 380.0, &[("value", "0")]);
    let mx = b.blk("Mux", "surfaces", 960.0, 160.0, &[("n", "4")]);
    let o1 = b.blk("Outport", "surfaces", 1040.0, 180.0, &[("port", "1")]);
    let o2 = b.blk("Outport", "throttle", 1040.0, 640.0, &[("port", "2")]);
    for (blk, inp) in [(pp, 0), (qq, 0), (rr, 0), (ph, 1), (th, 1), (ps, 1), (vd, 4), (hr, 5), (psr, 5), (vr, 5)] {
        b.w(ins[inp], 0, blk, 0);
    }
    b.w(hr, 0, eh, 0);
    b.w(ins[3], 0, eh, 1);
    b.w(eh, 0, kh, 0);
    b.w(kh, 0, vz, 0);
    b.w(vz, 0, ez, 0);
    b.w(vd, 0, ez, 1);
    b.w(ez, 0, pz, 0);
    b.w(pz, 0, tc, 0);
    b.w(t0, 0, tc, 1);
    b.w(tc, 0, et, 0);
    b.w(th, 0, et, 1);
    b.w(et, 0, kt, 0);
    b.w(qq, 0, kq, 0);
    b.w(d0, 0, de, 0);
    b.w(kt, 0, de, 1);
    b.w(kq, 0, de, 2);
    b.w(psr, 0, ep, 0);
    b.w(ps, 0, ep, 1);
    b.w(ep, 0, wrap, 0);
    b.w(wrap, 0, kp, 0);
    b.w(kp, 0, bl, 0);
    b.w(bl, 0, ef, 0);
    b.w(ph, 0, ef, 1);
    b.w(ef, 0, kf, 0);
    b.w(pp, 0, kpp, 0);
    b.w(kf, 0, da, 0);
    b.w(kpp, 0, da, 1);
    b.w(rr, 0, wo, 0);
    b.w(wo, 0, kr, 0);
    b.w(vr, 0, ev, 0);
    b.w(ins[2], 0, ev, 1);
    b.w(ev, 0, pv, 0);
    b.w(pv, 0, ts, 0);
    b.w(tr, 0, ts, 1);
    b.w(ts, 0, tl, 0);
    b.w(de, 0, mx, 0);
    b.w(da, 0, mx, 1);
    b.w(kr, 0, mx, 2);
    b.w(fl, 0, mx, 3);
    b.w(mx, 0, o1, 0);
    b.w(tl, 0, o2, 0);
    let id = b.end("Autopilot", x, y, 120.0, 200.0);
    let p = mask_param;
    let mk = Mask {
        params: vec![
            p("thr0", "Throttle trim", "0.7", "", "The throttle for level flight at the target speed"),
            p("de0", "Elevator trim", "0.013", "rad", ""),
            p("th0", "Pitch trim", "0.02", "rad", "The pitch attitude in level flight"),
            p("Kh", "Height gain", "0.15", "1/s", "Climb rate asked per metre of height error"),
            p("vzmax", "Climb rate limit", "2", "m/s", "Within the climb the engine can give"),
            p("Kvz", "Climb P", "0.03", "rad·s/m", ""),
            p("Ivz", "Climb I", "0.006", "rad/m", ""),
            p("Ktheta", "Pitch gain Kθ", "1.2", "", "Elevator per radian of pitch error"),
            p("Kq", "Pitch damping Kq", "0.3", "s", ""),
            p("Kpsi", "Heading gain Kψ", "1", "", "Bank per radian of heading error"),
            p("phimax", "Bank limit", "0.44", "rad", "0.44 ≈ 25°"),
            p("Kphi", "Roll gain Kφ", "0.6", "", "Aileron per radian of bank error"),
            p("Kp", "Roll damping Kp", "0.12", "s", ""),
            p("Kr", "Yaw damper Kr", "0.4", "s", "Rudder per rad/s of yaw rate, washed out"),
            p("Kv", "Speed P", "0.06", "s/m", ""),
            p("Iv", "Speed I", "0.015", "1/m", ""),
        ],
        icon: "height · heading · speed".into(),
        help: "Altitude, heading and airspeed hold, built from gains and PID blocks you can open (look under the mask). Height error asks for a climb rate (limited), and a PI on the climb-rate error sets the pitch attitude; the elevator holds the pitch, damped by the pitch rate. Heading error asks for a bank angle (limited); the aileron holds the bank, damped by the roll rate. A washed-out yaw damper drives the rudder. A PI on the airspeed sets the throttle. Inputs: body rates ω and Euler angles (from an IMU), airspeed V and height h (air-data sensor), velocity v_e (GPS) and targets [h ψ V]. Outputs: surfaces [δe δa δr δf] and throttle. Set the trims to a trimmed flight (Aircraft Trim finds them).".into(),
        presets: vec![],
    };
    set_mask(b, id, mk, &[]);
    id
}

/// Autopilot (0.7.5): the Aircraft and Autopilot masked blocks, sensors, wind and turbulence;
/// a climb, a turn, a speed change and a descent. It starts in the trimmed cruise.
fn autopilot() -> Model {
    let mut b = B::new(
        "Autopilot: climb, turn, speed and descent",
        "The Datum Trainer flies a short mission under an autopilot, in light turbulence, on noisy sampled sensors: an IMU (100 Hz), a GPS (5 Hz, one sample late) and an air-data sensor (20 Hz). It starts in the trimmed cruise (55 m/s, 1500 m, heading north). At 10 s it climbs to 1600 m at 2 m/s, at full throttle (the airspeed sags to about 52 m/s: that is all the engine has); at 65 s it turns to the east (90°); at 85 s a gust from the west, with an updraft, arrives and stays; at 100 s it speeds up to 62 m/s; at 125 s it descends back to 1500 m. The Aircraft and Autopilot blocks are masked subsystems: select one to see its parameters, or look under the mask to see the blocks. Double-click the 3D view after a run to watch the flight. Try stronger turbulence (Wind σ), a slower GPS, or other gains.",
        190.0,
    );
    let h1 = b.blk("Constant", "Height 1500 m", 20.0, 40.0, &[("value", "1500")]);
    let h2 = b.blk("Step", "Climb +100 m", 20.0, 100.0, &[("time", "10"), ("initial", "0"), ("final", "100")]);
    let h3 = b.blk("Step", "Descend −100 m", 20.0, 160.0, &[("time", "125"), ("initial", "0"), ("final", "-100")]);
    let hs = b.blk("Sum", "h_ref", 130.0, 92.0, &[("signs", "+++")]);
    let psi = b.blk("Step", "Turn east", 20.0, 230.0, &[("time", "65"), ("initial", "0"), ("final", "pi/2")]);
    let vr = b.blk("Step", "Speed up", 20.0, 300.0, &[("time", "100"), ("initial", "55"), ("final", "62")]);
    let tg = b.blk("Mux", "Targets", 200.0, 160.0, &[("n", "3")]);
    let Fly { ap, ac, wd, .. } = fly(&mut b, &[("gust", "[0 4 -2]"), ("tg", "85"), ("dg", "3")], "1000");
    let hdg = b.blk("Selector", "ψ", 760.0, 20.0, &[("idx", "[3]")]);
    let hdeg = b.blk("Gain", "ψ (°)", 840.0, 20.0, &[("k", "180/pi")]);
    let rdeg = b.blk("Gain", "ψ_ref (°)", 840.0, 80.0, &[("k", "180/pi")]);
    let bk = b.blk("Selector", "φ", 760.0, 140.0, &[("idx", "[1]")]);
    let bdeg = b.blk("Gain", "φ (°)", 840.0, 140.0, &[("k", "180/pi")]);
    let sh = b.blk("Scope", "Height", 980.0, 20.0, &[("n", "2")]);
    let sp = b.blk("Scope", "Heading and bank (°)", 980.0, 100.0, &[("n", "3")]);
    let sv = b.blk("Scope", "Airspeed", 980.0, 200.0, &[("n", "2")]);
    let sc = b.blk("Scope", "Surfaces and throttle", 980.0, 280.0, &[("n", "2")]);
    let sw = b.blk("Scope", "Wind", 980.0, 360.0, &[]);
    let v3 = b.blk("AircraftView", "3D view", 1100.0, 200.0, &[]);
    b.w(ac, 0, v3, 0);
    b.w(ac, 2, v3, 1);
    b.w(h1, 0, hs, 0);
    b.w(h2, 0, hs, 1);
    b.w(h3, 0, hs, 2);
    b.w(hs, 0, tg, 0);
    b.w(psi, 0, tg, 1);
    b.w(vr, 0, tg, 2);
    b.w(tg, 0, ap, 5);
    b.w(ac, 4, sh, 0);
    b.w(hs, 0, sh, 1);
    b.w(ac, 2, hdg, 0);
    b.w(hdg, 0, hdeg, 0);
    b.w(psi, 0, rdeg, 0);
    b.w(ac, 2, bk, 0);
    b.w(bk, 0, bdeg, 0);
    b.w(hdeg, 0, sp, 0);
    b.w(rdeg, 0, sp, 1);
    b.w(bdeg, 0, sp, 2);
    b.w(ac, 5, sv, 0);
    b.w(vr, 0, sv, 1);
    b.w(ap, 0, sc, 0);
    b.w(ap, 1, sc, 1);
    b.w(wd, 0, sw, 0);
    let mut m = b.done();
    start_trimmed(&mut m, ap, ac);
    m
}

/// The blocks every autopilot example shares: the Autopilot and the Aircraft, wind with its white
/// noise, an IMU, a GPS and an air-data sensor, wired up except for the Autopilot's targets (its
/// sixth input). Aircraft outputs: x_e 0, v_e 1, φθψ 2, ω 3, h 4, V 5, α 6, β 7, F 8.
struct Fly {
    ap: u32,
    ac: u32,
    gps: u32,
    wd: u32,
}

/// The circuit the Mission's setup script builds (the model's defaults are the same):
/// [north east height speed] for each corner.
const ROUTE: [[f64; 4]; 4] = [[4000.0, 0.0, 1650.0, 55.0], [4000.0, 2500.0, 1650.0, 62.0], [0.0, 2500.0, 1500.0, 62.0], [0.0, 0.0, 1500.0, 55.0]];

const MISSION_SETUP: &str = r#"# The setup script runs before every run. It builds the route, a rectangular circuit, from its
# size and heights, and sets the waypoint variables n1, e1, h1, v1 ... n4, e4, h4, v4.
length, width = 4000.0, 2500.0   # m: the first leg flies north, the second east
base, top = 1500.0, 1650.0       # m: climb on the first leg, descend on the third
slow, fast = 55.0, 62.0          # m/s
corners = [(length, 0.0, top, slow), (length, width, top, fast), (0.0, width, base, fast), (0.0, 0.0, base, slow)]
here = (0.0, 0.0)
print("leg  to (north, east) m  height  speed  bearing  length")
for i, (n, e, h, v) in enumerate(corners, 1):
    globals().update({f"n{i}": n, f"e{i}": e, f"h{i}": h, f"v{i}": v})
    d = math.hypot(n - here[0], e - here[1])
    brg = math.degrees(math.atan2(e - here[1], n - here[0])) % 360
    print(f"{i}    ({n:5.0f}, {e:5.0f})    {h:6.0f}  {v:5.1f}  {brg:5.0f}°   {d / 1000:.1f} km, {d / v:.0f} s")
    here = (n, e)
"#;

const MISSION_STUDY: &str = r#"# Fly the mission at other masses and centres of gravity, and compare how well the autopilot
# holds the height and what it takes: throttle and elevator. The model's own values are put back.
m0, x0 = model.vars["mass"], model.vars["xcg"]
cases = [(900, 0.0), (1000, 0.0), (1100, 0.0), (1000, -0.15), (1000, 0.15)]
t = np.linspace(0, 330, 661)
heights, labels = [], []
print(" mass  CG aft  height held within  mean throttle  mean elevator")
for mass, xcg in cases:
    model.vars["mass"], model.vars["xcg"] = mass, xcg
    r = model.run()
    # Holding: from when the aircraft first comes within 1 m of each new height, until the next.
    href, err = r["h_ref"], 0.0
    cut = np.r_[0, np.flatnonzero(np.diff(href)) + 1, href.size]
    for a, b in zip(cut[:-1], cut[1:]):
        e = np.abs(r["Aircraft/h"][a:b] - href[a:b])
        got = np.flatnonzero(e < 1)
        err = max(err, e[got[0]:].max()) if got.size else err
    thr, de = r["Autopilot/throttle"].mean(), np.degrees(r["Autopilot/surfaces[1]"].mean())
    print(f"{mass:5.0f}  {xcg:+5.2f} m   {err:5.1f} m            {thr:.2f}          {de:+.2f}°")
    heights.append(np.interp(t, r.t, r["Aircraft/h"]))
    labels.append(f"{mass} kg, CG {xcg:+.2f} m")
model.vars["mass"], model.vars["xcg"] = m0, x0
plot(t, *heights, labels=labels, title="Height through the mission", xlabel="Time (s)", ylabel="Height (m)")
"#;

fn fly(b: &mut B, wind: &[(&str, &str)], mass: &str) -> Fly {
    let ap = autopilot_sub(b, 300.0, 100.0);
    let ac = aircraft_sub(b, 520.0, 60.0);
    let nz = b.blk("BandNoise", "White noise", 300.0, 420.0, &[("psd", "[1 1 1]"), ("ts", "0.01"), ("seed", "7")]);
    let mut wp = vec![("sigma", "[1 1 0.7]")];
    wp.extend_from_slice(wind);
    let wd = b.blk("Wind", "Wind", 420.0, 380.0, &wp);
    let imu = b.blk("IMU", "IMU", 740.0, 360.0, &[("m", mass)]);
    let gps = b.blk("GPS", "GPS", 740.0, 460.0, &[]);
    let ads = b.blk("AirDataSensor", "Air-data sensor", 740.0, 540.0, &[]);
    for k in [imu, gps, ads] {
        b.flip(k);
    }
    // Autopilot inputs: ω, φθψ (IMU), V, h (air data), v_e (GPS), targets.
    b.w(imu, 0, ap, 0);
    b.w(imu, 1, ap, 1);
    b.w(ads, 0, ap, 2);
    b.w(ads, 1, ap, 3);
    b.w(gps, 1, ap, 4);
    b.w(ap, 0, ac, 0);
    b.w(ap, 1, ac, 1);
    b.w(wd, 0, ac, 2);
    b.w(ac, 5, wd, 0);
    b.w(nz, 0, wd, 1);
    b.w(ac, 3, imu, 0);
    b.w(ac, 2, imu, 1);
    b.w(ac, 8, imu, 2);
    b.w(ac, 0, gps, 0);
    b.w(ac, 1, gps, 1);
    b.w(ac, 5, ads, 0);
    b.w(ac, 4, ads, 1);
    Fly { ap, ac, gps, wd }
}

/// Start in the trimmed cruise: the trims and starting states of the Trimmed cruise example.
fn start_trimmed(m: &mut Model, ap: u32, ac: u32) {
    let cr = trainer_cruise();
    let var = |n: &str| cr.vars.iter().find(|v| v.name == n).map(|v| v.expr.clone()).unwrap_or_default();
    let find = |kind: &str| cr.root.blocks.iter().find(|x| x.kind == kind).map(|x| x.params.clone()).unwrap_or_default();
    let (body, prop, act) = (find("RigidBody6DOF"), find("Propeller"), find("Actuator"));
    let theta = body.get("e0").and_then(|e| crate::expr::eval(e, &|_| None).ok()).and_then(|x| x.d.get(1).cloned()).unwrap_or(0.0);
    if let Some(a) = m.block_mut(ap) {
        a.params.insert("thr0".into(), var("thr"));
        a.params.insert("de0".into(), var("de"));
        a.params.insert("th0".into(), format!("{}", (theta * 1e9).round() / 1e9));
    }
    if let Some(sub) = m.block_mut(ac).and_then(|a| a.sub.as_mut()) {
        for blk in sub.blocks.iter_mut() {
            let (src, keys): (&std::collections::BTreeMap<String, String>, &[&str]) = match blk.kind.as_str() {
                "RigidBody6DOF" => (&body, &["x0", "v0", "e0", "w0"]),
                "Propeller" => (&prop, &["rpm0"]),
                "Actuator" => (&act, &["x0"]),
                _ => continue,
            };
            for k in keys {
                if let Some(v) = src.get(*k) {
                    blk.params.insert((*k).into(), v.clone());
                }
            }
        }
    }
}

/// Mission (0.7.6): the Trainer flies a rectangular circuit that a setup script builds, under the
/// Autopilot and Waypoint guidance; a script compares masses and centres of gravity.
fn mission() -> Model {
    let mut b = B::new(
        "Mission: a circuit from a script",
        "The showcase of the flight module. The Datum Trainer flies a rectangular circuit, 4 km by 2.5 km, under its autopilot, in light turbulence, on its sensors. The route comes from the setup script (Model › Scripts › Setup): it works out the four corners from the circuit's size, heights and speeds, sets the waypoint variables and prints a table of the legs. Waypoint guidance turns the GPS position into the targets (height, heading, airspeed): it climbs to 1650 m on the first leg, speeds up on the second, descends on the third and starts again. ▶ Run Mass and CG study (Model › Scripts) flies it at three masses and with the centre of gravity 15 cm forward and aft, then plots the heights. The Track graph shows the path over the ground, and the 3D view (double-click it after a run) plays the flight; Results › Send to Datum Plot takes the flight data further.",
        330.0,
    );
    b.var("mass", "1000", "kg", "The aircraft's mass (the study script changes it)");
    b.var("xcg", "0", "m", "Centre of gravity aft of the aerodynamic reference point");
    for (i, w) in ROUTE.iter().enumerate() {
        let k = i + 1;
        for (j, (p, unit, what)) in [("n", "m", "north"), ("e", "m", "east"), ("h", "m", "height"), ("v", "m/s", "airspeed")].iter().enumerate() {
            b.var(&format!("{p}{k}"), &format!("{}", w[j]), unit, &format!("Waypoint {k}: {what} (set by the setup script)"));
        }
    }
    let route = (1..=4).map(|k| format!("n{k} e{k} h{k} v{k}")).collect::<Vec<_>>().join("; ");
    let gd = b.blk("Waypoints", "Waypoint guidance", 120.0, 160.0, &[("wp", &format!("[{route}]")), ("R", "500")]);
    b.flip(gd);
    let Fly { ap, ac, gps, wd } = fly(&mut b, &[], "mass");
    b.w(gps, 0, gd, 0);
    b.w(gd, 0, ap, 5);
    let sel = |b: &mut B, name: &str, i: usize, x: f64, y: f64| b.blk("Selector", name, x, y, &[("idx", &format!("[{i}]"))]);
    let (hr, pr, vr) = (sel(&mut b, "h_ref", 1, 760.0, 20.0), sel(&mut b, "ψ_ref", 2, 760.0, 80.0), sel(&mut b, "V_ref", 3, 760.0, 200.0));
    let hdg = sel(&mut b, "ψ", 3, 760.0, 140.0);
    let (no, ea) = (sel(&mut b, "north", 1, 760.0, 270.0), sel(&mut b, "east", 2, 760.0, 320.0));
    let hdeg = b.blk("Fcn", "ψ (°)", 840.0, 140.0, &[("expr", "mod(u*180/pi + 45, 360) - 45")]);
    let rdeg = b.blk("Fcn", "ψ_ref (°)", 840.0, 80.0, &[("expr", "mod(u*180/pi + 45, 360) - 45")]);
    let sh = b.blk("Scope", "Height", 980.0, 20.0, &[("n", "2")]);
    let sp = b.blk("Scope", "Heading (°)", 980.0, 100.0, &[("n", "2")]);
    let sv = b.blk("Scope", "Airspeed", 980.0, 180.0, &[("n", "2")]);
    let sl = b.blk("Scope", "Waypoint", 980.0, 440.0, &[]);
    let st = b.blk("XY", "Track (north against east, m)", 980.0, 280.0, &[]);
    let sc = b.blk("Scope", "Surfaces and throttle", 980.0, 520.0, &[("n", "2")]);
    let v3 = b.blk("AircraftView", "3D view", 1100.0, 280.0, &[]);
    b.w(ac, 0, v3, 0);
    b.w(ac, 2, v3, 1);
    b.w(gd, 0, hr, 0);
    b.w(gd, 0, pr, 0);
    b.w(gd, 0, vr, 0);
    b.w(ac, 4, sh, 0);
    b.w(hr, 0, sh, 1);
    b.w(ac, 2, hdg, 0);
    b.w(hdg, 0, hdeg, 0);
    b.w(pr, 0, rdeg, 0);
    b.w(hdeg, 0, sp, 0);
    b.w(rdeg, 0, sp, 1);
    b.w(ac, 5, sv, 0);
    b.w(vr, 0, sv, 1);
    b.w(ac, 0, no, 0);
    b.w(ac, 0, ea, 0);
    b.w(ea, 0, st, 0);
    b.w(no, 0, st, 1);
    b.w(gd, 1, sl, 0);
    b.w(ap, 0, sc, 0);
    b.w(ap, 1, sc, 1);
    let _ = wd;
    let mut m = b.done();
    if let Some(a) = m.block_mut(ac) {
        a.params.insert("m".into(), "mass".into());
        a.params.insert("ref".into(), "[xcg 0 0]".into());
    }
    start_trimmed(&mut m, ap, ac);
    let s = |name: &str, setup: bool, code: &str| crate::model::Script { name: name.into(), code: code.into(), setup };
    m.scripts = vec![s("Setup", true, MISSION_SETUP), s("Mass and CG study", false, MISSION_STUDY)];
    m
}

fn robot_arm() -> Model {
    let mut b = B::new(
        "Robot arm: pick and place",
        "A two-link planar arm (1 kg and 0.8 kg links, 0.5 m and 0.4 m long) moves through four way points. The joint trajectory gives smooth references; the computed-torque controller cancels the arm's dynamics, so each joint follows its reference closely. Double-click the Arm view to play the motion. Try the PD + gravity law, or a controller model that is 20 % off (m2 in the controller), and watch the tracking error grow.",
        6.0,
    );
    let tr = b.blk("ArmTrajectory", "Trajectory", 30.0, 80.0, &[]);
    let ctl = b.blk("ArmController", "Controller", 190.0, 60.0, &[]);
    let arm = b.blk("RobotArm2", "Arm", 380.0, 60.0, &[]);
    let view = b.blk("ArmView", "Arm view", 560.0, 30.0, &[]);
    let sq = b.blk("Scope", "Joint angles", 560.0, 120.0, &[("n", "2")]);
    let st = b.blk("Scope", "Joint torques", 560.0, 220.0, &[]);
    b.w(tr, 0, ctl, 0);
    b.w(tr, 1, ctl, 1);
    b.w(tr, 2, ctl, 2);
    b.w(arm, 0, ctl, 3);
    b.w(arm, 1, ctl, 4);
    b.w(ctl, 0, arm, 0);
    b.w(arm, 0, view, 0);
    b.w(arm, 0, sq, 0);
    b.w(tr, 0, sq, 1);
    b.w(ctl, 0, st, 0);
    b.done()
}

fn tank() -> Model {
    let mut b = B::new(
        "Pump and tank level control",
        "A·dh/dt = q_in − q_out, with q_out = Cv·√h through the drain valve. The pump responds with a 2 s lag; the PI controller's output (the pump command) is limited to 0…3 m³/s. The set point rises from 1 m to 2 m at 10 s.",
        60.0,
    );
    b.var("A", "2", "m²", "Tank cross-section");
    b.var("Cv", "0.5", "m^2.5/s", "Drain valve coefficient");
    let sp = b.blk("Step", "Level set point", 20.0, 80.0, &[("time", "10"), ("initial", "1"), ("final", "2")]);
    let e = b.blk("Sum", "Error", 140.0, 82.0, &[("signs", "+-")]);
    let c = b.blk("PID", "PI", 210.0, 78.0, &[("P", "2"), ("I", "0.2"), ("upper", "3"), ("lower", "0"), ("ic", "2.5")]);
    let p = b.blk("TransferFcn", "Pump", 340.0, 78.0, &[("num", "[1]"), ("den", "[2 1]")]);
    let s = b.blk("Sum", "Flow balance", 470.0, 82.0, &[("signs", "+-")]);
    let ga = b.blk("Gain", "1/A", 540.0, 80.0, &[("k", "1/A")]);
    let h = b.blk("Integrator", "Level", 640.0, 80.0, &[("ic", "1"), ("lower", "0")]);
    let v = b.blk("Fcn", "Drain valve", 520.0, 190.0, &[("expr", "Cv*sqrt(max(u, 0))")]);
    b.flip(v);
    let sc = b.blk("Scope", "Level", 780.0, 40.0, &[("n", "2")]);
    let sf = b.blk("Scope", "Flows", 780.0, 170.0, &[("n", "2")]);
    b.w(sp, 0, e, 0);
    b.w(e, 0, c, 0);
    b.w(c, 0, p, 0);
    b.w(p, 0, s, 0);
    b.w(s, 0, ga, 0);
    b.w(ga, 0, h, 0);
    b.w(h, 0, v, 0);
    b.w(v, 0, s, 1);
    b.w(h, 0, e, 1);
    b.w(h, 0, sc, 0);
    b.w(sp, 0, sc, 1);
    b.w(p, 0, sf, 0);
    b.w(v, 0, sf, 1);
    // Ready for Control: the level is an output (trim holds it), the loop opens at the PI.
    b.point(h, "out");
    b.point(c, "open");
    b.done()
}

fn cruise() -> Model {
    let mut b = B::new(
        "Vehicle cruise control",
        "m·dv/dt = F − ½·ρ·Cd·A·v² − Crr·m·g. The PI controller sets the drive force (limited to −5 kN…5 kN); the set speed rises from 20 to 25 m/s at 5 s.",
        40.0,
    );
    b.var("mass", "1200", "kg", "Vehicle mass");
    b.var("rho", "1.2", "kg/m³", "Air density");
    b.var("CdA", "0.3*2.2", "m²", "Drag coefficient × frontal area");
    b.var("Crr", "0.015", "", "Rolling resistance coefficient");
    let sp = b.blk("Step", "Set speed", 20.0, 80.0, &[("time", "5"), ("initial", "20"), ("final", "25")]);
    let e = b.blk("Sum", "Error", 140.0, 82.0, &[("signs", "+-")]);
    let c = b.blk("PID", "PI", 210.0, 78.0, &[("P", "1000"), ("I", "100"), ("upper", "5000"), ("lower", "-5000"), ("ic", "3.4")]);
    let s = b.blk("Sum", "Forces", 360.0, 82.0, &[("signs", "+-")]);
    let gm = b.blk("Gain", "1/m", 430.0, 80.0, &[("k", "1/mass")]);
    let v = b.blk("Integrator", "Speed", 530.0, 80.0, &[("ic", "20")]);
    let r = b.blk("Fcn", "Resistance", 400.0, 190.0, &[("expr", "0.5*rho*CdA*u*abs(u) + Crr*mass*9.81")]);
    b.flip(r);
    let sc = b.blk("Scope", "Speed", 680.0, 40.0, &[("n", "2")]);
    let sf = b.blk("Scope", "Drive force", 680.0, 170.0, &[]);
    b.w(sp, 0, e, 0);
    b.w(e, 0, c, 0);
    b.w(c, 0, s, 0);
    b.w(s, 0, gm, 0);
    b.w(gm, 0, v, 0);
    b.w(v, 0, r, 0);
    b.w(r, 0, s, 1);
    b.w(v, 0, e, 1);
    b.w(v, 0, sc, 0);
    b.w(sp, 0, sc, 1);
    b.w(c, 0, sf, 0);
    b.done()
}

fn thermostat() -> Model {
    let mut b = B::new(
        "Room thermostat",
        "C·dT/dt = Q − (T − T_out)/R. The relay switches the 3 kW heater on below 19.5 °C and off above 20.5 °C. Every switching time is located exactly.",
        20000.0,
    );
    b.var("C", "2e6", "J/K", "Heat capacity of the room");
    b.var("Rth", "0.01", "K/W", "Thermal resistance to outside");
    b.var("Tout", "5", "°C", "Outside temperature");
    let sp = b.blk("Constant", "Set point", 20.0, 80.0, &[("value", "20")]);
    let e = b.blk("Sum", "Error", 140.0, 82.0, &[("signs", "+-")]);
    let r = b.blk("Relay", "Thermostat", 210.0, 80.0, &[("on", "0.5"), ("off", "-0.5"), ("onv", "3000"), ("offv", "0")]);
    let s = b.blk("Sum", "Heat balance", 340.0, 82.0, &[("signs", "+-")]);
    let gc = b.blk("Gain", "1/C", 410.0, 80.0, &[("k", "1/C")]);
    let t = b.blk("Integrator", "Room temperature", 520.0, 80.0, &[("ic", "15")]);
    let l = b.blk("Fcn", "Heat loss", 400.0, 190.0, &[("expr", "(u - Tout)/Rth")]);
    b.flip(l);
    let sc = b.blk("Scope", "Temperature", 680.0, 40.0, &[]);
    let sq = b.blk("Scope", "Heater", 680.0, 170.0, &[]);
    b.w(sp, 0, e, 0);
    b.w(e, 0, r, 0);
    b.w(r, 0, s, 0);
    b.w(s, 0, gc, 0);
    b.w(gc, 0, t, 0);
    b.w(t, 0, l, 0);
    b.w(l, 0, s, 1);
    b.w(t, 0, e, 1);
    b.w(t, 0, sc, 0);
    b.w(r, 0, sq, 0);
    b.done()
}

fn im_dol() -> Model {
    let mut b = B::new(
        "Induction motor: direct-on-line start",
        "A 400 V, 50 Hz, 11 kW, 4-pole squirrel-cage motor (typical values) switched onto the mains at t = 0 with a fan on its shaft (torque ∝ speed²). Watch the starting current of several times rated, the torque pulsations while the flux builds, and the run-up to just below 1500 rpm (157 rad/s).",
        0.6,
    );
    b.var("Tn", "72", "N·m", "Fan torque at synchronous speed");
    b.var("wsync", "2*pi*50/2", "rad/s", "Synchronous speed");
    let src = b.blk("ThreePhase", "Mains 400 V", 20.0, 60.0, &[("Vll", "400"), ("f", "50")]);
    let m = b.motor("InductionSC", 0, "Motor 11 kW", 200.0, 60.0, &[]);
    let fan = b.blk("Fcn", "Fan load", 200.0, 200.0, &[("expr", "Tn*(u/wsync)^2")]);
    b.flip(fan);
    let s1 = b.blk("Scope", "Speed", 400.0, 20.0, &[]);
    let s2 = b.blk("Scope", "Torque", 400.0, 100.0, &[("n", "2")]);
    let s3 = b.blk("Scope", "Stator currents", 400.0, 180.0, &[]);
    b.w(src, 0, m, 0);
    b.w(fan, 0, m, 1);
    b.w(m, 0, fan, 0);
    b.w(m, 0, s1, 0);
    b.w(m, 1, s2, 0);
    b.w(fan, 0, s2, 1);
    b.w(m, 2, s3, 0);
    b.done()
}

fn im_vf() -> Model {
    let mut b = B::new(
        "Induction motor: V/f speed control",
        "Open-loop volts-per-hertz control. The frequency ramps to 50 Hz in 2 s; its integral is the supply angle; the voltage rises in proportion to the frequency (with a small boost at low speed). The inverse Park and Clarke transforms turn amplitude and angle into three phase voltages. A load torque of 50 N·m is applied at 3 s.",
        4.0,
    );
    b.var("Vpk", "400*sqrt(2/3)", "V", "Rated phase peak voltage");
    b.var("boost", "0.03", "", "Voltage boost at zero frequency (fraction of rated)");
    let fr = b.blk("Ramp", "Frequency ramp", 20.0, 40.0, &[("slope", "25")]);
    let sat = b.blk("Saturation", "Up to 50 Hz", 110.0, 40.0, &[("upper", "50"), ("lower", "0")]);
    let we = b.blk("Gain", "2π", 200.0, 40.0, &[("k", "2*pi")]);
    let th = b.blk("Integrator", "Supply angle", 290.0, 40.0, &[]);
    let vf = b.blk("Fcn", "V/f", 200.0, 120.0, &[("expr", "Vpk*(boost + (1 - boost)*u/50)")]);
    let z = b.blk("Constant", "q = 0", 200.0, 190.0, &[("value", "0")]);
    let mx = b.blk("Mux", "", 300.0, 120.0, &[]);
    let ip = b.blk("InvPark", "", 360.0, 110.0, &[]);
    let ic = b.blk("InvClarke", "", 450.0, 110.0, &[]);
    let tl = b.blk("Step", "Load torque", 450.0, 200.0, &[("time", "3"), ("final", "50")]);
    let m = b.motor("InductionSC", 0, "Motor 11 kW", 560.0, 120.0, &[]);
    let s1 = b.blk("Scope", "Speed", 740.0, 40.0, &[]);
    let s2 = b.blk("Scope", "Torque", 740.0, 120.0, &[]);
    let s3 = b.blk("Scope", "Stator currents", 740.0, 200.0, &[]);
    b.w(fr, 0, sat, 0);
    b.w(sat, 0, we, 0);
    b.w(we, 0, th, 0);
    b.w(sat, 0, vf, 0);
    b.w(vf, 0, mx, 0);
    b.w(z, 0, mx, 1);
    b.w(mx, 0, ip, 0);
    b.w(th, 0, ip, 1);
    b.w(ip, 0, ic, 0);
    b.w(ic, 0, m, 0);
    b.w(tl, 0, m, 1);
    b.w(m, 0, s1, 0);
    b.w(m, 1, s2, 0);
    b.w(m, 2, s3, 0);
    b.done()
}

fn pmsm_foc() -> Model {
    let mut b = B::new(
        "PMSM: field-oriented control with an inverter",
        "A 400 V, 15 kW interior-magnet motor fed by a 600 V three-phase inverter (average model; set the Inverter to switched to see the PWM). The phase currents are measured in abc, turned into d and q with the Clarke and Park transforms at the electrical angle p·θ, and held by two PI loops; the speed loop asks for q-axis current. Speed reference 150 rad/s; a 50 N·m load at 0.3 s.",
        0.5,
    );
    b.var("pp", "4", "", "Pole pairs");
    b.var("Jm", "0.03", "kg·m²", "Inertia");
    b.var("Kt", "1.5*pp*0.4", "N·m/A", "Torque constant 1.5·p·ψ");
    b.var("wc", "2000", "rad/s", "Current loop bandwidth");
    b.var("ws", "100", "rad/s", "Speed loop bandwidth");
    b.var("Vdc", "600", "V", "DC link voltage");
    let wr = b.blk("Step", "Speed reference", 20.0, 40.0, &[("time", "0.01"), ("final", "150")]);
    let ew = b.blk("Sum", "", 120.0, 42.0, &[("signs", "+-")]);
    let pw = b.blk("PID", "Speed PI", 180.0, 38.0, &[("P", "Jm*ws/Kt"), ("I", "Jm*ws/Kt*ws/4"), ("upper", "40"), ("lower", "-40")]);
    let idr = b.blk("Constant", "i_d reference", 180.0, 130.0, &[("value", "0")]);
    let eq = b.blk("Sum", "", 300.0, 42.0, &[("signs", "+-")]);
    let ed = b.blk("Sum", "", 300.0, 132.0, &[("signs", "+-")]);
    let pq = b.blk("PID", "i_q PI", 360.0, 38.0, &[("P", "0.004*wc"), ("I", "0.15*wc"), ("upper", "Vdc/2"), ("lower", "-Vdc/2")]);
    let pd = b.blk("PID", "i_d PI", 360.0, 128.0, &[("P", "0.0025*wc"), ("I", "0.15*wc"), ("upper", "Vdc/2"), ("lower", "-Vdc/2")]);
    let mx = b.blk("Mux", "", 480.0, 60.0, &[]);
    let ip = b.blk("InvPark", "", 520.0, 60.0, &[]);
    let ic = b.blk("InvClarke", "", 600.0, 60.0, &[]);
    let gm = b.blk("Gain", "Modulation", 680.0, 60.0, &[("k", "2/Vdc")]);
    let dc = b.blk("Constant", "DC link", 680.0, 140.0, &[("value", "Vdc")]);
    let inv = b.blk("Inverter", "Inverter", 780.0, 70.0, &[("model", "average"), ("fc", "10000")]);
    let tl = b.blk("Step", "Load torque", 780.0, 180.0, &[("time", "0.3"), ("final", "50")]);
    let m = b.motor("PMSM3", 1, "Motor 15 kW", 900.0, 70.0, &[]);
    let gp = b.blk("Gain", "p", 900.0, 220.0, &[("k", "pp")]);
    b.flip(gp);
    let cl = b.blk("Clarke", "", 700.0, 260.0, &[]);
    b.flip(cl);
    let pk = b.blk("Park", "", 600.0, 260.0, &[]);
    b.flip(pk);
    let dm = b.blk("Demux", "", 540.0, 250.0, &[]);
    b.flip(dm);
    let s1 = b.blk("Scope", "Speed", 1080.0, 20.0, &[("n", "2")]);
    let s2 = b.blk("Scope", "Torque", 1080.0, 100.0, &[]);
    let s3 = b.blk("Scope", "Phase currents", 1080.0, 180.0, &[]);
    let s4 = b.blk("Scope", "i_d, i_q", 420.0, 260.0, &[("n", "2")]);
    b.w(wr, 0, ew, 0);
    b.w(ew, 0, pw, 0);
    b.w(pw, 0, eq, 0);
    b.w(idr, 0, ed, 0);
    b.w(eq, 0, pq, 0);
    b.w(ed, 0, pd, 0);
    b.w(pd, 0, mx, 0);
    b.w(pq, 0, mx, 1);
    b.w(mx, 0, ip, 0);
    b.w(gp, 0, ip, 1);
    b.w(ip, 0, ic, 0);
    b.w(ic, 0, gm, 0);
    b.w(gm, 0, inv, 0);
    b.w(dc, 0, inv, 1);
    b.w(inv, 0, m, 0);
    b.w(tl, 0, m, 1);
    b.w(m, 3, gp, 0);
    b.w(m, 2, cl, 0);
    b.w(cl, 0, pk, 0);
    b.w(gp, 0, pk, 1);
    b.w(pk, 0, dm, 0);
    b.w(dm, 0, ed, 1);
    b.w(dm, 1, eq, 1);
    b.w(m, 0, ew, 1);
    b.w(m, 0, s1, 0);
    b.w(wr, 0, s1, 1);
    b.w(m, 1, s2, 0);
    b.w(m, 2, s3, 0);
    b.w(dm, 0, s4, 0);
    b.w(dm, 1, s4, 1);
    b.done()
}

/// The PMSM drive of `pmsm_foc` turning a load through a flexible shaft (0.8.6): the example
/// the first drive study runs (start, load step, stop; average and switched inverter).
fn pmsm_shaft() -> Model {
    let mut b = B::new(
        "PMSM drive: flexible shaft and load",
        "The 15 kW field-oriented drive of the inverter example turns a load through a flexible shaft (a spring and a damper). The speed loop measures the motor and is tuned for the motor and load together; the shaft's own mode, near 46 Hz, rings when the load changes. The Inverter's model chooses average or switched PWM from the same parameters. Speed reference wref from 0.01 s; a load torque TL at tload.",
        0.8,
    );
    b.var("pp", "4", "", "Pole pairs");
    b.var("Jm", "0.03", "kg·m²", "Motor inertia");
    b.var("JL", "0.1", "kg·m²", "Load inertia");
    b.var("ks", "2000", "N·m/rad", "Shaft stiffness");
    b.var("cs", "1", "N·m·s/rad", "Shaft damping");
    b.var("Kt", "1.5*pp*0.4", "N·m/A", "Torque constant 1.5·p·ψ");
    b.var("wc", "2000", "rad/s", "Current loop bandwidth");
    b.var("ws", "60", "rad/s", "Speed loop bandwidth");
    b.var("Vdc", "600", "V", "DC link voltage");
    b.var("wref", "150", "rad/s", "Speed reference");
    b.var("TL", "50", "N·m", "Load torque");
    b.var("tload", "0.5", "s", "When the load torque comes on");
    let wr = b.blk("Step", "Speed reference", 20.0, 40.0, &[("time", "0.01"), ("final", "wref")]);
    let ew = b.blk("Sum", "", 120.0, 42.0, &[("signs", "+-")]);
    let pw = b.blk("PID", "Speed PI", 180.0, 38.0, &[("P", "(Jm+JL)*ws/Kt"), ("I", "(Jm+JL)*ws/Kt*ws/4"), ("upper", "40"), ("lower", "-40")]);
    let idr = b.blk("Constant", "i_d reference", 180.0, 130.0, &[("value", "0")]);
    let eq = b.blk("Sum", "", 300.0, 42.0, &[("signs", "+-")]);
    let ed = b.blk("Sum", "", 300.0, 132.0, &[("signs", "+-")]);
    let pq = b.blk("PID", "i_q PI", 360.0, 38.0, &[("P", "0.004*wc"), ("I", "0.15*wc"), ("upper", "Vdc/2"), ("lower", "-Vdc/2")]);
    let pd = b.blk("PID", "i_d PI", 360.0, 128.0, &[("P", "0.0025*wc"), ("I", "0.15*wc"), ("upper", "Vdc/2"), ("lower", "-Vdc/2")]);
    let mx = b.blk("Mux", "", 480.0, 60.0, &[]);
    let ip = b.blk("InvPark", "", 520.0, 60.0, &[]);
    let ic = b.blk("InvClarke", "", 600.0, 60.0, &[]);
    let gm = b.blk("Gain", "Modulation", 680.0, 60.0, &[("k", "2/Vdc")]);
    let dc = b.blk("Constant", "DC link", 680.0, 140.0, &[("value", "Vdc")]);
    let inv = b.blk("Inverter", "Inverter", 780.0, 70.0, &[("model", "average"), ("fc", "10000")]);
    let m = b.motor("PMSM3", 1, "Motor", 900.0, 70.0, &[("J", "Jm")]);
    let gp = b.blk("Gain", "p", 900.0, 220.0, &[("k", "pp")]);
    b.flip(gp);
    let cl = b.blk("Clarke", "", 700.0, 260.0, &[]);
    b.flip(cl);
    let pk = b.blk("Park", "", 600.0, 260.0, &[]);
    b.flip(pk);
    let dm = b.blk("Demux", "i_dq", 540.0, 250.0, &[]);
    b.flip(dm);
    // The shaft: twist rate ω_m − ω_L, twist angle, torque ks·twist + cs·rate.
    let rate = b.blk("Sum", "Twist rate", 1060.0, 330.0, &[("signs", "+-")]);
    let tw = b.blk("Integrator", "Twist", 1130.0, 300.0, &[]);
    let gk = b.blk("Gain", "ks", 1210.0, 300.0, &[("k", "ks")]);
    let gc = b.blk("Gain", "cs", 1210.0, 360.0, &[("k", "cs")]);
    let ts = b.blk("Sum", "Shaft torque", 1290.0, 330.0, &[("signs", "++")]);
    // The load: J_L·dω_L/dt = T_shaft − T_load.
    let tl = b.blk("Step", "Load torque", 1290.0, 440.0, &[("time", "tload"), ("final", "TL")]);
    let net = b.blk("Sum", "", 1370.0, 400.0, &[("signs", "+-")]);
    let gj = b.blk("Gain", "1/JL", 1430.0, 400.0, &[("k", "1/JL")]);
    let wl = b.blk("Integrator", "Load speed", 1500.0, 400.0, &[]);
    let s1 = b.blk("Scope", "Speeds", 1620.0, 20.0, &[("n", "3")]);
    let s2 = b.blk("Scope", "Torques", 1620.0, 120.0, &[("n", "2")]);
    let s3 = b.blk("Scope", "Phase currents", 1620.0, 220.0, &[]);
    let s4 = b.blk("Scope", "i_d, i_q", 420.0, 260.0, &[("n", "2")]);
    b.w(wr, 0, ew, 0);
    b.w(ew, 0, pw, 0);
    b.w(pw, 0, eq, 0);
    b.w(idr, 0, ed, 0);
    b.w(eq, 0, pq, 0);
    b.w(ed, 0, pd, 0);
    b.w(pd, 0, mx, 0);
    b.w(pq, 0, mx, 1);
    b.w(mx, 0, ip, 0);
    b.w(gp, 0, ip, 1);
    b.w(ip, 0, ic, 0);
    b.w(ic, 0, gm, 0);
    b.w(gm, 0, inv, 0);
    b.w(dc, 0, inv, 1);
    b.w(inv, 0, m, 0);
    b.w(ts, 0, m, 1);
    b.w(m, 3, gp, 0);
    b.w(m, 2, cl, 0);
    b.w(cl, 0, pk, 0);
    b.w(gp, 0, pk, 1);
    b.w(pk, 0, dm, 0);
    b.w(dm, 0, ed, 1);
    b.w(dm, 1, eq, 1);
    b.w(m, 0, ew, 1);
    b.w(m, 0, rate, 0);
    b.w(wl, 0, rate, 1);
    b.w(rate, 0, tw, 0);
    b.w(tw, 0, gk, 0);
    b.w(rate, 0, gc, 0);
    b.w(gk, 0, ts, 0);
    b.w(gc, 0, ts, 1);
    b.w(ts, 0, net, 0);
    b.w(tl, 0, net, 1);
    b.w(net, 0, gj, 0);
    b.w(gj, 0, wl, 0);
    b.w(m, 0, s1, 0);
    b.w(wl, 0, s1, 1);
    b.w(wr, 0, s1, 2);
    b.w(m, 1, s2, 0);
    b.w(ts, 0, s2, 1);
    b.w(m, 2, s3, 0);
    b.w(dm, 0, s4, 0);
    b.w(dm, 1, s4, 1);
    b.done()
}

fn bldc() -> Model {
    let mut b = B::new(
        "BLDC motor speed control",
        "A 48 V, 750 W brushless DC motor (ideal six-step commutation) with a PI speed loop that sets the DC voltage, limited to 0…48 V. Speed reference 300 rad/s; a 1.5 N·m load at 0.3 s.",
        0.6,
    );
    let wr = b.blk("Step", "Speed reference", 20.0, 40.0, &[("time", "0.01"), ("final", "300")]);
    let e = b.blk("Sum", "", 120.0, 42.0, &[("signs", "+-")]);
    let c = b.blk("PID", "Speed PI", 180.0, 38.0, &[("P", "0.5"), ("I", "10"), ("upper", "48"), ("lower", "0")]);
    let tl = b.blk("Step", "Load torque", 180.0, 130.0, &[("time", "0.3"), ("final", "1.5")]);
    let m = b.motor("BLDC", 1, "Motor 750 W", 320.0, 50.0, &[]);
    let s1 = b.blk("Scope", "Speed", 500.0, 20.0, &[("n", "2")]);
    let s2 = b.blk("Scope", "Current", 500.0, 100.0, &[]);
    let s3 = b.blk("Scope", "Hall signals", 500.0, 180.0, &[]);
    b.w(wr, 0, e, 0);
    b.w(e, 0, c, 0);
    b.w(c, 0, m, 0);
    b.w(tl, 0, m, 1);
    b.w(m, 0, e, 1);
    b.w(m, 0, s1, 0);
    b.w(wr, 0, s1, 1);
    b.w(m, 1, s2, 0);
    b.w(m, 4, s3, 0);
    b.done()
}

fn sync_motor() -> Model {
    let mut b = B::new(
        "Synchronous motor on the grid (3.3 kV)",
        "A 3.3 kV, 1 MVA, 4-pole wound-field salient-pole motor (typical values) runs at synchronous speed (157 rad/s) on a stiff supply with its field excited for rated voltage. At 1 s a 3000 N·m load is applied: the rotor falls back in angle, swings, and the damper windings settle it. The field voltage is Rf·if0, referred to the stator.",
        6.0,
    );
    let src = b.blk("ThreePhase", "Supply 3.3 kV", 20.0, 40.0, &[("Vll", "3300"), ("f", "50")]);
    let pr = crate::motors::presets("SyncField").swap_remove(0).values;
    let g = |k: &str| pr.iter().find(|(a, _)| a == k).map(|x| x.1.clone()).unwrap_or_default();
    let vf = format!("{}*{}", g("Rf"), g("if0"));
    let fv = b.blk("Constant", "Field voltage", 20.0, 120.0, &[("value", &vf)]);
    let tl = b.blk("Step", "Load torque", 20.0, 200.0, &[("time", "1"), ("final", "3000")]);
    let m = b.motor("SyncField", 0, "Motor 1 MVA", 200.0, 80.0, &[("w0", "2*pi*50/2"), ("th0", "-pi/4")]);
    let s1 = b.blk("Scope", "Speed", 400.0, 20.0, &[]);
    let s2 = b.blk("Scope", "Torque", 400.0, 100.0, &[]);
    let s3 = b.blk("Scope", "Stator currents", 400.0, 180.0, &[]);
    let s4 = b.blk("Scope", "Field current", 400.0, 260.0, &[]);
    b.w(src, 0, m, 0);
    b.w(fv, 0, m, 1);
    b.w(tl, 0, m, 2);
    b.w(m, 0, s1, 0);
    b.w(m, 1, s2, 0);
    b.w(m, 2, s3, 0);
    b.w(m, 3, s4, 0);
    b.done()
}

fn dc_series() -> Model {
    let mut b = B::new(
        "DC series motor: traction start",
        "A 600 V, 300 kW series motor (typical values) starts a heavy load; the inertia J includes the vehicle referred to the motor shaft. The supply voltage is ramped up over 10 s, as a chopper would, which keeps the current near its limit. The load is a constant rolling resistance plus drag ∝ speed².",
        150.0,
    );
    let v = b.blk("Ramp", "Voltage ramp", 20.0, 40.0, &[("slope", "60")]);
    let sat = b.blk("Saturation", "Up to 600 V", 110.0, 40.0, &[("upper", "600"), ("lower", "0")]);
    let load = b.blk("Fcn", "Train resistance", 200.0, 160.0, &[("expr", "300 + 0.02*u^2")]);
    b.flip(load);
    let m = b.motor("DCSeries", 1, "Motor 300 kW", 220.0, 40.0, &[("J", "400")]);
    let s1 = b.blk("Scope", "Speed", 420.0, 20.0, &[]);
    let s2 = b.blk("Scope", "Current", 420.0, 100.0, &[]);
    let s3 = b.blk("Scope", "Torque", 420.0, 180.0, &[("n", "2")]);
    b.w(v, 0, sat, 0);
    b.w(sat, 0, m, 0);
    b.w(load, 0, m, 1);
    b.w(m, 0, load, 0);
    b.w(m, 0, s1, 0);
    b.w(m, 1, s2, 0);
    b.w(m, 2, s3, 0);
    b.w(load, 0, s3, 1);
    b.done()
}

fn stepper() -> Model {
    let mut b = B::new(
        "Stepper motor: full steps",
        "A 1.8° NEMA 17 hybrid stepper driven with two-phase-on full steps: the phase voltages are square waves a quarter period apart, at 200 steps per second (one revolution per second). Each step moves the rotor 1.8° (π/100 rad), with a small overshoot.",
        0.1,
    );
    b.var("Vs", "1.65*1.7", "V", "Phase voltage for 1.7 A");
    b.var("fs", "200", "steps/s", "Step rate");
    let c = b.blk("Clock", "", 20.0, 60.0, &[]);
    let va = b.blk("Fcn", "Phase A", 100.0, 20.0, &[("expr", "Vs*if(cos(pi/2*fs*u + pi/4) >= 0, 1, -1)")]);
    let vb = b.blk("Fcn", "Phase B", 100.0, 100.0, &[("expr", "Vs*if(sin(pi/2*fs*u + pi/4) >= 0, 1, -1)")]);
    let tl = b.blk("Constant", "Load torque", 100.0, 180.0, &[("value", "0")]);
    let m = b.motor("Stepper", 0, "Stepper NEMA 17", 260.0, 60.0, &[]);
    let s1 = b.blk("Scope", "Angle", 440.0, 20.0, &[]);
    let s2 = b.blk("Scope", "Phase currents", 440.0, 100.0, &[("n", "2")]);
    b.w(c, 0, va, 0);
    b.w(c, 0, vb, 0);
    b.w(va, 0, m, 0);
    b.w(vb, 0, m, 1);
    b.w(tl, 0, m, 2);
    b.w(m, 2, s1, 0);
    b.w(m, 3, s2, 0);
    b.w(m, 4, s2, 1);
    b.done()
}

fn pmsm_digital() -> Model {
    let mut b = B::new(
        "PMSM: digital drive with a DC link",
        "The 15 kW interior-magnet motor of the field-oriented control example, now with discrete controllers: the current loops run at 10 kHz and the speed loop at 1 kHz (see View › Sample-time colours). Goto/From tags carry the electrical angle and the phase currents without long wires. The inverter draws its current from a DC link charged by a diode rectifier: when the speed reference falls to zero at 0.3 s the motor brakes, returns energy and the link voltage rises.",
        0.5,
    );
    b.var("pp", "4", "", "Pole pairs");
    b.var("Jm", "0.03", "kg·m²", "Inertia");
    b.var("Kt", "1.5*pp*0.4", "N·m/A", "Torque constant 1.5·p·ψ");
    b.var("wc", "2000", "rad/s", "Current loop bandwidth");
    b.var("ws", "100", "rad/s", "Speed loop bandwidth");
    b.var("Tc", "1e-4", "s", "Current loop sample time (10 kHz)");
    b.var("Tw", "1e-3", "s", "Speed loop sample time (1 kHz)");
    b.var("Vdc", "600", "V", "Rated DC link voltage");
    let wr = b.blk("Step", "Speed up", 20.0, 40.0, &[("time", "0.01"), ("final", "150")]);
    let wd = b.blk("Step", "Speed down", 20.0, 110.0, &[("time", "0.3"), ("final", "-150")]);
    let wsum = b.blk("Sum", "Speed reference", 110.0, 60.0, &[("signs", "++")]);
    let ew = b.blk("Sum", "", 170.0, 62.0, &[("signs", "+-")]);
    let pw = b.blk("DiscretePID", "Speed PI 1 kHz", 230.0, 58.0, &[("P", "Jm*ws/Kt"), ("I", "Jm*ws/Kt*ws/4"), ("ts", "Tw"), ("upper", "40"), ("lower", "-40")]);
    let idr = b.blk("Constant", "i_d reference", 230.0, 150.0, &[("value", "0")]);
    let eq = b.blk("Sum", "", 360.0, 62.0, &[("signs", "+-")]);
    let ed = b.blk("Sum", "", 360.0, 152.0, &[("signs", "+-")]);
    let pq = b.blk("DiscretePID", "i_q PI 10 kHz", 420.0, 58.0, &[("P", "0.004*wc"), ("I", "0.15*wc"), ("ts", "Tc"), ("upper", "Vdc/2"), ("lower", "-Vdc/2")]);
    let pd = b.blk("DiscretePID", "i_d PI 10 kHz", 420.0, 148.0, &[("P", "0.0025*wc"), ("I", "0.15*wc"), ("ts", "Tc"), ("upper", "Vdc/2"), ("lower", "-Vdc/2")]);
    let mx = b.blk("Mux", "", 540.0, 70.0, &[]);
    let ip = b.blk("InvPark", "", 580.0, 70.0, &[]);
    let fth = b.blk("From", "", 480.0, 230.0, &[("tag", "theta_e")]);
    let ic = b.blk("InvClarke", "", 670.0, 70.0, &[]);
    let gm = b.blk("Gain", "Modulation", 750.0, 70.0, &[("k", "2/Vdc")]);
    let inv = b.blk("Inverter", "Inverter", 850.0, 80.0, &[]);
    let tl = b.blk("Step", "Load torque", 850.0, 190.0, &[("time", "0.15"), ("final", "30")]);
    let m = b.motor("PMSM3", 1, "Motor 15 kW", 970.0, 80.0, &[]);
    let gp = b.blk("Gain", "p", 1100.0, 200.0, &[("k", "pp")]);
    let gth = b.blk("Goto", "", 1180.0, 200.0, &[("tag", "theta_e")]);
    let gi = b.blk("Goto", "", 1180.0, 260.0, &[("tag", "i_abc")]);
    let fi = b.blk("From", "", 600.0, 300.0, &[("tag", "i_abc")]);
    let fth2 = b.blk("From", "", 600.0, 360.0, &[("tag", "theta_e")]);
    let cl = b.blk("Clarke", "", 700.0, 300.0, &[]);
    let pk = b.blk("Park", "", 800.0, 310.0, &[]);
    let dm = b.blk("Demux", "i_dq", 900.0, 300.0, &[]);
    let gd = b.blk("Goto", "", 940.0, 290.0, &[("tag", "i_d")]);
    let gq = b.blk("Goto", "", 940.0, 340.0, &[("tag", "i_q")]);
    let fd = b.blk("From", "", 260.0, 220.0, &[("tag", "i_d")]);
    let fq = b.blk("From", "", 260.0, 260.0, &[("tag", "i_q")]);
    let vs = b.blk("Constant", "Mains, rectified", 600.0, 440.0, &[("value", "Vdc")]);
    let link = b.blk("DCLink", "DC link", 720.0, 430.0, &[("C", "0.002"), ("Rs", "0.05"), ("V0", "Vdc"), ("source", "diode rectifier (charges only)")]);
    let fi2 = b.blk("From", "", 480.0, 500.0, &[("tag", "i_abc")]);
    let idc = b.blk("InverterDC", "Inverter DC current", 560.0, 480.0, &[]);
    let s1 = b.blk("Scope", "Speed", 1180.0, 20.0, &[("n", "2")]);
    let s2 = b.blk("Scope", "i_d, i_q", 1180.0, 100.0, &[("n", "2")]);
    let s3 = b.blk("Scope", "DC link voltage", 900.0, 440.0, &[]);
    b.w(wr, 0, wsum, 0);
    b.w(wd, 0, wsum, 1);
    b.w(wsum, 0, ew, 0);
    b.w(ew, 0, pw, 0);
    b.w(pw, 0, eq, 0);
    b.w(idr, 0, ed, 0);
    b.w(eq, 0, pq, 0);
    b.w(ed, 0, pd, 0);
    b.w(fq, 0, eq, 1);
    b.w(fd, 0, ed, 1);
    b.w(pd, 0, mx, 0);
    b.w(pq, 0, mx, 1);
    b.w(mx, 0, ip, 0);
    b.w(fth, 0, ip, 1);
    b.w(ip, 0, ic, 0);
    b.w(ic, 0, gm, 0);
    b.w(gm, 0, inv, 0);
    b.w(link, 0, inv, 1);
    b.w(inv, 0, m, 0);
    b.w(tl, 0, m, 1);
    b.w(m, 3, gp, 0);
    b.w(gp, 0, gth, 0);
    b.w(m, 2, gi, 0);
    b.w(fi, 0, cl, 0);
    b.w(cl, 0, pk, 0);
    b.w(fth2, 0, pk, 1);
    b.w(pk, 0, dm, 0);
    b.w(dm, 0, gd, 0);
    b.w(dm, 1, gq, 0);
    b.w(m, 0, ew, 1);
    b.w(vs, 0, link, 0);
    b.w(gm, 0, idc, 0);
    b.w(fi2, 0, idc, 1);
    b.w(idc, 0, link, 1);
    b.w(m, 0, s1, 0);
    b.w(wsum, 0, s1, 1);
    b.w(dm, 0, s2, 0);
    b.w(dm, 1, s2, 1);
    b.w(link, 0, s3, 0);
    b.done()
}

fn dc_digital() -> Model {
    let mut b = B::new(
        "DC motor: digital and continuous PID",
        "Two copies of the DC motor speed loop. The upper one has the continuous PID of the DC motor example; the lower one a discrete PID sampled every 5 ms with the same gains. The digital loop follows closely but its voltage is a staircase, and a slower sample time (try Ts = 20 ms) makes it ring.",
        5.0,
    );
    motor_vars(&mut b);
    b.var("Ts", "0.005", "s", "Controller sample time");
    let r = b.blk("Step", "Speed reference", 20.0, 120.0, &[("time", "0"), ("final", "1")]);
    let tl = b.blk("Step", "Load torque", 20.0, 260.0, &[("time", "3"), ("final", "0.05")]);
    let mut speeds = vec![];
    let mut volts = vec![];
    for (k, digital) in [false, true].iter().enumerate() {
        let y = 40.0 + 160.0 * k as f64;
        let e = b.blk("Sum", "", 140.0, y + 2.0, &[("signs", "+-")]);
        let c = if *digital {
            b.blk("DiscretePID", "Discrete PID", 200.0, y, &[("P", "100"), ("I", "200"), ("D", "10"), ("ts", "Ts"), ("upper", "24"), ("lower", "-24")])
        } else {
            b.blk("PID", "Continuous PID", 200.0, y, &[("P", "100"), ("I", "200"), ("D", "10"), ("upper", "24"), ("lower", "-24")])
        };
        let m = b.blk("DCMotor", if *digital { "Motor (digital)" } else { "Motor (continuous)" }, 340.0, y, &[("R", "R"), ("L", "L"), ("Ke", "Ke"), ("Kt", "Kt"), ("J", "J"), ("b", "b")]);
        b.w(r, 0, e, 0);
        b.w(e, 0, c, 0);
        b.w(c, 0, m, 0);
        b.w(tl, 0, m, 1);
        b.w(m, 0, e, 1);
        speeds.push(m);
        volts.push(c);
    }
    let s1 = b.blk("Scope", "Speed", 520.0, 40.0, &[("n", "3")]);
    let s2 = b.blk("Scope", "Voltage", 520.0, 180.0, &[("n", "2")]);
    b.w(speeds[0], 0, s1, 0);
    b.w(speeds[1], 0, s1, 1);
    b.w(r, 0, s1, 2);
    b.w(volts[0], 0, s2, 0);
    b.w(volts[1], 0, s2, 1);
    b.done()
}

fn srm() -> Model {
    let mut b = B::new(
        "Switched reluctance motor speed control",
        "A 400 V, 4 kW 6/4 switched reluctance motor (typical values) on a 540 V asymmetric bridge. Each phase is switched on while its inductance rises (electrical angle Nr·θ − k·120° between θon and θoff) at a voltage set by the speed PI, and off (−540 V, the diodes return the energy) for the rest of the turn. Speed reference 150 rad/s; a 10 N·m load at 0.6 s.",
        1.5,
    );
    b.var("Vdc", "540", "V", "DC link voltage");
    b.var("thon", "0.15*pi", "rad", "Turn-on angle (electrical)");
    b.var("thoff", "0.75*pi", "rad", "Turn-off angle (electrical)");
    let wr = b.blk("Step", "Speed reference", 20.0, 40.0, &[("time", "0"), ("final", "150")]);
    let e = b.blk("Sum", "", 120.0, 42.0, &[("signs", "+-")]);
    let c = b.blk("PID", "Speed PI", 180.0, 38.0, &[("P", "10"), ("I", "60"), ("upper", "Vdc"), ("lower", "0")]);
    let m = b.motor("SRM", 0, "SRM 4 kW 6/4", 620.0, 60.0, &[]);
    let mut ph = vec![];
    for k in 0..3 {
        let a = format!("mod(4*u1 - {k}*2*pi/3, 2*pi)");
        let expr = format!("if({a} >= thon, if({a} < thoff, u2, -Vdc), -Vdc)");
        let f = b.blk("Fcn", &format!("Phase {}", ["a", "b", "c"][k]), 380.0, 20.0 + 70.0 * k as f64, &[("expr", &expr), ("n", "2")]);
        ph.push(f);
    }
    let mx = b.blk("Mux", "", 540.0, 50.0, &[("n", "3")]);
    let tl = b.blk("Step", "Load torque", 540.0, 200.0, &[("time", "0.6"), ("final", "10")]);
    let gth = b.blk("Goto", "", 800.0, 160.0, &[("tag", "theta")]);
    let fth = b.blk("From", "", 260.0, 160.0, &[("tag", "theta")]);
    let s1 = b.blk("Scope", "Speed", 800.0, 20.0, &[("n", "2")]);
    let s2 = b.blk("Scope", "Torque", 800.0, 240.0, &[]);
    let s3 = b.blk("Scope", "Phase currents", 800.0, 320.0, &[]);
    b.w(wr, 0, e, 0);
    b.w(e, 0, c, 0);
    for (k, f) in ph.iter().enumerate() {
        b.w(fth, 0, *f, 0);
        b.w(c, 0, *f, 1);
        b.w(*f, 0, mx, k);
    }
    b.w(mx, 0, m, 0);
    b.w(tl, 0, m, 1);
    b.w(m, 0, e, 1);
    b.w(m, 3, gth, 0);
    b.w(m, 0, s1, 0);
    b.w(wr, 0, s1, 1);
    b.w(m, 1, s2, 0);
    b.w(m, 2, s3, 0);
    b.done()
}

/// The DC motor's mask: its parameters (the names the blocks inside use) and two ratings.
fn motor_mask() -> Mask {
    let p = |key: &str, label: &str, def: &str, unit: &str| MaskParam { key: key.into(), label: label.into(), def: def.into(), unit: unit.into(), ..Default::default() };
    let rating = |name: &str, v: &[(&str, &str)]| MaskPreset { name: name.into(), values: v.iter().map(|(k, x)| (k.to_string(), x.to_string())).collect() };
    Mask {
        params: vec![p("R", "Armature resistance R", "1", "Ω"), p("L", "Armature inductance L", "0.5", "H"), p("Ke", "Back-EMF constant Ke", "0.01", "V·s/rad"),
                     p("Kt", "Torque constant Kt", "0.01", "N·m/A"), p("J", "Rotor inertia J", "0.01", "kg·m²"), p("b", "Viscous friction b", "0.1", "N·m·s/rad")],
        icon: "DC motor".into(),
        help: "A permanent-magnet DC motor built from blocks (look under the mask to see them). Inputs: voltage V and load torque T_L. Outputs: speed ω and current i.".into(),
        presets: vec![
            rating("12 V hobby motor", &[("R", "2"), ("L", "0.0005"), ("Ke", "0.01"), ("Kt", "0.01"), ("J", "1e-5"), ("b", "1e-6")]),
            rating("48 V 750 W", &[("R", "0.2"), ("L", "0.0003"), ("Ke", "0.12"), ("Kt", "0.12"), ("J", "0.0005"), ("b", "5e-5")]),
        ],
    }
}

fn masked() -> Model {
    let mut b = B::new(
        "A masked motor block, used twice",
        "The DC motor subsystem of the DC motor example, with a mask: it is now a block with its own parameters (select it to see them in the Inspector) and typical ratings. The two copies share the blocks inside but each has its own values: a 12 V hobby motor and a 48 V 750 W motor, both started by a 12 V step. Look under the mask (right-click) to see the blocks; save it to My blocks to use it in other models.",
        1.5,
    );
    let v = b.blk("Step", "12 V step", 20.0, 80.0, &[("time", "0.02"), ("final", "12")]);
    let tl = b.blk("Constant", "No load", 20.0, 200.0, &[("value", "0")]);
    let mut motors = vec![];
    for (k, (name, preset)) in [("Small motor", 0usize), ("Large motor", 1usize)].iter().enumerate() {
        let id = motor_sub(&mut b, 220.0, 40.0 + 140.0 * k as f64);
        let mk = motor_mask();
        let values = mk.presets[*preset].values.clone();
        if let Some(blk) = b.d().blocks.iter_mut().find(|x| x.id == id) {
            blk.name = (*name).into();
            blk.params = values.into_iter().collect();
            blk.mask = Some(mk);
        }
        motors.push(id);
    }
    let s1 = b.blk("Scope", "Speeds", 440.0, 60.0, &[("n", "2")]);
    let s2 = b.blk("Scope", "Currents", 440.0, 200.0, &[("n", "2")]);
    for (k, m) in motors.iter().enumerate() {
        b.w(v, 0, *m, 0);
        b.w(tl, 0, *m, 1);
        b.w(*m, 0, s1, k);
        b.w(*m, 1, s2, k);
    }
    b.done()
}
