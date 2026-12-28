//! The block library: one definition per kind (name, category, parameters with units and
//! defaults, size, help card). The single owner of what a block is; `rt.rs` owns how it runs.

use crate::model::{Block, Diagram};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Pk {
    /// An expression (number, vector or matrix) that may use model variables.
    Num,
    /// Program text, edited in a code box (the Python block's code, 0.6.5).
    Code,
    /// Plain text, used as written (signs, file names, expressions of signals).
    Text,
    /// One of a list of choices.
    Choice,
}

#[derive(Clone, Debug, Serialize)]
pub struct P {
    pub key: &'static str,
    pub label: &'static str,
    pub def: &'static str,
    pub unit: &'static str,
    pub hint: &'static str,
    pub kind: Pk,
    pub choices: &'static [&'static str],
}

#[derive(Clone, Debug, Serialize)]
pub struct Def {
    pub kind: &'static str,
    pub name: &'static str,
    pub cat: &'static str,
    pub what: &'static str,
    pub how: &'static str,
    pub params: Vec<P>,
    pub w: f64,
    pub h: f64,
    /// Shown dimmed in the library with the release it arrives in.
    pub planned: &'static str,
    /// Typical parameter values for common ratings (motors).
    pub presets: Vec<crate::motors::Preset>,
}

const fn n(key: &'static str, label: &'static str, def: &'static str, unit: &'static str, hint: &'static str) -> P {
    P { key, label, def, unit, hint, kind: Pk::Num, choices: &[] }
}
const fn code(key: &'static str, label: &'static str, def: &'static str, hint: &'static str) -> P {
    P { key, label, def, unit: "", hint, kind: Pk::Code, choices: &[] }
}
const fn t(key: &'static str, label: &'static str, def: &'static str, hint: &'static str) -> P {
    P { key, label, def, unit: "", hint, kind: Pk::Text, choices: &[] }
}
const RESET: &[&str] = &["none", "rising", "falling", "either"];

const fn c(key: &'static str, label: &'static str, choices: &'static [&'static str], hint: &'static str) -> P {
    P { key, label, def: choices[0], unit: "", hint, kind: Pk::Choice, choices }
}

/// Block fill colours: (name, light tint). The dark theme darkens them in the window.
pub const COLOURS: &[(&str, &str)] = &[("red", "#FDE2E1"), ("orange", "#FDE8D7"), ("yellow", "#FEF6C7"), ("green", "#DDF3E4"), ("blue", "#DCEBFB"), ("purple", "#EDE4FB"), ("grey", "#ECEDE8")];

pub const CATS: &[&str] = &[
    "Sources", "Math", "Continuous", "Discontinuities", "Discrete", "Routing", "Lookup tables", "Sinks", "Subsystems",
    "Motors", "Drives", "Robot arm", "Flight", "Rotational", "Translational", "Electrical", "Thermal", "Hydraulic", "Annotations",
];

fn d(kind: &'static str, name: &'static str, cat: &'static str, what: &'static str, how: &'static str, params: Vec<P>) -> Def {
    let (w, h) = size(kind);
    Def { kind, name, cat, what, how, params, w, h, planned: "", presets: crate::motors::presets(kind) }
}

fn planned(kind: &'static str, name: &'static str, cat: &'static str, what: &'static str, when: &'static str) -> Def {
    Def { kind, name, cat, what, how: "", params: vec![], w: 60.0, h: 40.0, planned: when, presets: vec![] }
}

/// Default block size on the canvas.
pub fn size(kind: &str) -> (f64, f64) {
    match kind {
        "Sum" => (36.0, 36.0),
        "Product" | "Divide" => (40.0, 40.0),
        "Inport" | "Outport" => (36.0, 24.0),
        "Scope" | "XY" => (50.0, 50.0),
        "RotInertia" | "RotSpring" | "RotDamper" | "RotFriction" | "RotBacklash" | "Gear" | "TorqueSensor" => (60.0, 40.0),
        "RotFixed" | "TransFixed" => (30.0, 30.0),
        "Mass" | "TransSpring" | "TransDamper" | "TransFriction" | "ForceSensor" | "HardStop" | "RackPinion" | "LeadScrew" => (60.0, 40.0),
        "ForceSource" | "VelocitySource" | "PosSensor" => (60.0, 44.0),
        "Resistor" | "Capacitor" | "Inductor" | "DCVoltage" | "DCCurrent" | "Diode" | "CurrentSensor" => (60.0, 30.0),
        "VoltageSource" | "CurrentSource" | "IdealSwitch" | "VoltageSensor" => (60.0, 44.0),
        "Ground" => (30.0, 30.0),
        "DCMachine" => (90.0, 60.0),
        "Tank" | "FluidVolume" | "Accumulator" | "PressureSensor" => (50.0, 40.0),
        "Orifice" | "Pipe" | "ReliefValve" | "FlowSensor" => (60.0, 30.0),
        "Valve" => (60.0, 44.0),
        "Pump" => (70.0, 50.0),
        "Cylinder" => (100.0, 50.0),
        "PMSMdq" => (100.0, 80.0),
        "JointFlange" => (70.0, 44.0),
        "HeatCapacity" | "FixedTemp" | "TempSensor" => (50.0, 40.0),
        "TempSource" | "HeatFlowSource" => (60.0, 44.0),
        "Conduction" | "Convection" | "Radiation" | "HeatFlowSensor" => (60.0, 30.0),
        "Transformer" => (60.0, 60.0),
        "OpAmp" => (60.0, 50.0),
        "TorqueSource" | "SpeedSource" | "RotSensor" => (60.0, 44.0),
        "RobotArm2" | "ArmController" | "RobotArm" | "ArmControllerN" => (100.0, 90.0),
        "RigidBody6DOF" => (110.0, 120.0),
        "Atmosphere" => (80.0, 80.0),
        "Gravity" => (80.0, 50.0),
        "AirData" => (90.0, 110.0),
        "Aerodynamics" => (100.0, 110.0),
        "Propeller" => (90.0, 70.0),
        "Actuator" => (70.0, 40.0),
        "Wind" => (80.0, 60.0),
        "IMU" => (80.0, 80.0),
        "GPS" => (70.0, 60.0),
        "AirDataSensor" => (90.0, 60.0),
        "Waypoints" => (90.0, 60.0),
        "AircraftView" => (80.0, 60.0),
        "ArmGravity" | "ArmInvDyn" | "JointDrive" | "Payload" | "TaskScheduler" => (90.0, 60.0),
        "ArmTrajectory" | "ArmIK" | "ArmView" | "RobotView" | "ArmIKN" | "ToolPath" => (80.0, 60.0),
        "Display" => (80.0, 30.0),
        "Mux" | "Demux" => (12.0, 60.0),
        "BusCreator" | "BusSelector" => (14.0, 60.0),
        "Subsystem" => (100.0, 70.0),
        "DCMotor" | "PMSM" | "DCSepEx" | "DCShunt" | "DCSeries" | "DCCompound" | "InductionSC" | "InductionDC" | "PMSM3" | "SynRM" | "BLDC" | "Stepper" | "SRM" => (90.0, 80.0),
        "DCLink" | "InverterDC" | "InverterLoss" | "ThermalNetwork" => (80.0, 50.0),
        "InductionWR" | "SyncField" => (100.0, 100.0),
        "Clarke" | "InvClarke" | "Park" | "InvPark" | "Encoder" => (60.0, 44.0),
        "ThreePhase" | "Inverter" | "PWM" => (70.0, 50.0),
        "TransferFcn" | "ZPK" | "StateSpace" | "Fcn" | "PID" | "DiscreteTF" | "DiscretePID" | "DiscreteIntegrator" | "PyBlock" => (90.0, 44.0),
        "Goto" | "From" => (60.0, 30.0),
        "Note" => (180.0, 60.0),
        "Terminator" => (24.0, 24.0),
        "Lookup2D" | "Switch" => (60.0, 60.0),
        _ => (60.0, 40.0),
    }
}

pub fn library() -> Vec<Def> {
    let interp: &'static [&'static str] = &["linear", "hold"];
    vec![
        // Sources
        d("Constant", "Constant", "Sources", "A fixed value: a number, or a vector such as [1 2 3].", "Set Value. A vector gives a signal of that width.",
            vec![n("value", "Value", "1", "", "Number or vector")]),
        d("Step", "Step", "Sources", "Jumps from an initial to a final value at a set time.", "The jump is hit exactly by every solver.",
            vec![n("time", "Step time", "1", "s", ""), n("initial", "Initial value", "0", "", ""), n("final", "Final value", "1", "", "")]),
        d("Ramp", "Ramp", "Sources", "A straight line that starts rising at a set time.", "Output = initial + slope · (t − start) after the start time.",
            vec![n("slope", "Slope", "1", "1/s", ""), n("start", "Start time", "0", "s", ""), n("initial", "Initial output", "0", "", "")]),
        d("Sine", "Sine wave", "Sources", "A sine wave: amplitude · sin(2π · frequency · t + phase) + bias.", "Frequency is in hertz (cycles per second).",
            vec![n("amp", "Amplitude", "1", "", ""), n("freq", "Frequency", "1", "Hz", ""), n("phase", "Phase", "0", "rad", ""), n("bias", "Bias", "0", "", "")]),
        d("Pulse", "Pulse", "Sources", "A rectangular pulse train.", "High for width % of each period, starting after the delay. Edges are hit exactly.",
            vec![n("amp", "Amplitude", "1", "", ""), n("period", "Period", "1", "s", ""), n("width", "Pulse width", "50", "%", "Percent of the period"), n("delay", "Delay", "0", "s", "")]),
        d("Clock", "Clock", "Sources", "Outputs the simulation time t.", "Use it with a Function block to build signals of time.", vec![]),
        d("Table", "From table", "Sources", "A signal given as a table of times and values.", "Between points the value is interpolated (linear) or held (hold). Before the first time and after the last, the end values hold.",
            vec![n("times", "Times", "[0 1 2]", "s", "Increasing"), n("values", "Values", "[0 1 0]", "", "Same length as Times"), c("interp", "Between points", interp, "")]),
        d("FromFile", "From file (CSV)", "Sources", "Plays back measured data from a CSV file: the first column is time, the others are signals.", "The path may be relative to the model file. A header row is skipped. Values are interpolated linearly.",
            vec![t("file", "CSV file", "data.csv", "Path to the file")]),
        d("Square", "Square wave", "Sources", "A square wave between bias − amplitude and bias + amplitude.", "High for duty % of each period. The edges are hit exactly by every solver.",
            vec![n("amp", "Amplitude", "1", "", ""), n("freq", "Frequency", "1", "Hz", ""), n("duty", "Duty cycle", "50", "%", "Percent of the period"), n("bias", "Bias", "0", "", "")]),
        d("Triangle", "Triangle wave", "Sources", "A symmetrical triangle wave from bias − amplitude to bias + amplitude, starting at the bias and rising.", "The corners are hit exactly.",
            vec![n("amp", "Amplitude", "1", "", ""), n("freq", "Frequency", "1", "Hz", ""), n("bias", "Bias", "0", "", "")]),
        d("Chirp", "Chirp (frequency sweep)", "Sources", "A sine wave whose frequency rises linearly from f0 to f1 over a sweep time, then stays at f1.", "Use it to find resonances and the frequency response of a model from a single run.",
            vec![n("amp", "Amplitude", "1", "", ""), n("f0", "Start frequency f0", "0.1", "Hz", ""), n("f1", "End frequency f1", "10", "Hz", ""), n("T", "Sweep time", "10", "s", "")]),
        d("RepSeq", "Repeating sequence", "Sources", "A pattern of times and values repeated for ever: a sawtooth, a drive cycle, a test profile.", "Times start at 0 and increase; the last time is the period. Values are interpolated linearly and every point is hit exactly.",
            vec![n("times", "Times", "[0 1 2]", "s", "From 0; the last is the period"), n("values", "Values", "[0 1 0]", "", "One per time")]),
        d("BandNoise", "Band-limited white noise", "Sources", "White noise of a set power spectral density, held for each sample time: turbulence, sensor noise.",
            "Each sample is normal with variance PSD / sample time, so the spectrum is flat at the PSD up to half the sample rate. A vector of PSDs gives one independent signal per element. Same seed, same sequence.",
            vec![n("psd", "Noise power (PSD)", "0.1", "", "Per Hz; a vector gives one signal per element"), n("ts", "Sample time", "0.01", "s", "Faster than the dynamics it drives"), n("seed", "Seed", "1", "", "")]),
        d("Noise", "Random noise", "Sources", "Normally distributed random numbers, held for each sample time.", "Same seed, same sequence: runs are repeatable.",
            vec![n("mean", "Mean", "0", "", ""), n("sd", "Standard deviation", "1", "", ""), n("ts", "Sample time", "0.1", "s", ""), n("seed", "Seed", "1", "", "")]),
        // Math
        d("Gain", "Gain", "Math", "Multiplies the input by a gain.", "A number scales every element; a vector multiplies element by element; a matrix K gives K·u.",
            vec![n("k", "Gain", "1", "", "Number, vector or matrix")]),
        d("Sum", "Sum", "Math", "Adds and subtracts its inputs.", "Signs lists one + or − per input, e.g. +- or ++-. Inputs of width 1 are added to every element.",
            vec![t("signs", "Signs", "+-", "One + or − per input")]),
        d("Product", "Product", "Math", "Multiplies and divides its inputs element by element.", "Operations lists one * or / per input, e.g. ** or */.",
            vec![t("ops", "Operations", "**", "One * or / per input")]),
        d("Divide", "Divide", "Math", "Divides the first input by the second.", "Division by zero gives infinity; guard it with Saturation if needed.", vec![]),
        d("Abs", "Abs", "Math", "The absolute value of the input.", "", vec![]),
        d("Sign", "Sign", "Math", "1 for positive input, −1 for negative, 0 at zero.", "", vec![]),
        d("MinMax", "Min / Max", "Math", "The smallest or largest of its inputs, element by element.", "",
            vec![c("fn", "Function", &["min", "max"], ""), n("n", "Inputs", "2", "", "")]),
        d("PyBlock", "Python block", "Math", "A block whose output is a Python function of time and its input: def f(t, u): return …. For what the library does not have: a lookup from a formula, a custom controller, logic.",
            "u is the input as a NumPy array (u[0] for a scalar); return a number, or a list of 'output width' numbers. np and math are ready. Sample time 0: f is called at every solver evaluation, so it must not keep state. A sample time > 0: f is called once per sample, in order, so it may keep state in globals (a discrete controller); only inside an algebraic loop is it called again at a sample while its input settles. Each call has 10 s to answer, and Stop ends a waiting call. It runs in the app's Python, slower than built-in blocks.",
            vec![code("code", "Code", "def f(t, u):\n    return 2 * u[0]\n", "Define f(t, u)"), n("width", "Output width", "1", "", "How many numbers f returns"), n("ts", "Sample time", "0", "s", "0 = every evaluation (continuous)")]),
        d("Cross", "Cross product", "Math", "The cross product a × b of two 3-element vectors.", "Input 1 is a, input 2 is b, both of width 3 and in the same axes. Output: (a₂b₃ − a₃b₂, a₃b₁ − a₁b₃, a₁b₂ − a₂b₁).", vec![]),
        d("MatMul", "Matrix product", "Math", "The matrix product A·B of two signals.", "A signal holds a matrix row by row. Give the rows of A; A's columns are its width ÷ rows, and B must have that many rows. Example: a 3×3 rotation matrix (width 9) times a vector (width 3) gives a vector.",
            vec![n("rows", "Rows of A", "3", "", ""), n("cols", "Columns of B", "1", "", "1 for a vector")]),
        d("Fcn", "Function", "Math", "Any expression of the inputs u1, u2, … (or u) and time t.", "Example: u1*sin(t) + if(u2 > 0, 1, -1). Model variables can be used too. Functions: sin cos tan exp log sqrt abs min max sat if atan2 …",
            vec![t("expr", "Expression", "u^2", "Uses u (or u1, u2, …) and t"), n("n", "Inputs", "1", "", "")]),
        d("Saturation", "Saturation", "Math", "Limits the input between a lower and an upper bound.", "",
            vec![n("upper", "Upper limit", "1", "", ""), n("lower", "Lower limit", "-1", "", "")]),
        // Continuous
        d("Integrator", "Integrator", "Continuous", "Integrates its input over time: the output is the state x with dx/dt = u.", "Limits hold the state inside [lower, upper] (use inf for none). Integrators break algebraic loops.",
            vec![n("ic", "Initial condition", "0", "", ""), n("upper", "Upper limit", "inf", "", ""), n("lower", "Lower limit", "-inf", "", ""),
                 c("reset", "External reset", RESET, "Adds a reset input; on that edge the state goes back to the initial condition")]),
        d("Derivative", "Derivative", "Continuous", "The rate of change of the input, du/dt, from the last two accepted steps.", "Noisy and step inputs give spikes; prefer a filtered derivative (PID with N, or s/(τs+1)).", vec![]),
        d("TransferFcn", "Transfer function", "Continuous", "A linear system given by numerator and denominator coefficients in s, highest power first.", "Example: [1] and [1 2 1] is 1/(s² + 2s + 1). The numerator degree must not exceed the denominator's.",
            vec![n("num", "Numerator", "[1]", "", "Coefficients in s"), n("den", "Denominator", "[1 1]", "", "Coefficients in s")]),
        d("ZPK", "Zero-pole-gain", "Continuous", "A linear system given by its zeros, poles and gain.", "List values separated by spaces or commas; complex ones as -1+2j and -1-2j (in conjugate pairs).",
            vec![t("zeros", "Zeros", "", "e.g. -1"), t("poles", "Poles", "-1 -2", "e.g. -1+2j -1-2j"), n("k", "Gain", "1", "", "")]),
        d("StateSpace", "State space", "Continuous", "dx/dt = A x + B u, y = C x + D u.", "Matrices as [a b; c d]. D may be 0.",
            vec![n("A", "A", "[-1]", "", ""), n("B", "B", "[1]", "", ""), n("C", "C", "[1]", "", ""), n("D", "D", "0", "", ""), n("x0", "Initial state", "0", "", "")]),
        d("PID", "PID controller", "Continuous", "Parallel PID: P·e + I·∫e + D·N·(e − filtered e), with output limits and anti-windup.", "N is the derivative filter (rad/s); larger N is closer to a pure derivative. When the output is limited, the integral stops winding up.",
            vec![n("P", "Proportional P", "1", "", ""), n("I", "Integral I", "0", "1/s", ""), n("D", "Derivative D", "0", "s", ""), n("N", "Filter N", "100", "rad/s", ""),
                 n("upper", "Output upper limit", "inf", "", ""), n("lower", "Output lower limit", "-inf", "", ""), n("ic", "Integral initial value", "0", "", "")]),
        d("Delay", "Transport delay", "Continuous", "Delays the input by a fixed time.", "Before the delay has passed the output is the initial value. The history is interpolated linearly.",
            vec![n("delay", "Delay", "1", "s", ""), n("initial", "Initial output", "0", "", "")]),
        // Discontinuities
        d("DeadZone", "Dead zone", "Discontinuities", "Zero output inside a band; outside it, the input minus the band edge.", "",
            vec![n("start", "Start of zone", "-0.5", "", ""), n("end", "End of zone", "0.5", "", "")]),
        d("RateLimiter", "Rate limiter", "Discontinuities", "Limits how fast the output can rise and fall.", "Falling rate is negative, e.g. −1.",
            vec![n("rising", "Rising rate", "1", "1/s", ""), n("falling", "Falling rate", "-1", "1/s", "")]),
        d("Relay", "Relay", "Discontinuities", "Switches on when the input reaches the on point and off when it falls to the off point (hysteresis).", "Switching times are located exactly by the variable-step solvers.",
            vec![n("on", "Switch on point", "0.5", "", ""), n("off", "Switch off point", "-0.5", "", ""), n("onv", "Output when on", "1", "", ""), n("offv", "Output when off", "0", "", "")]),
        d("Backlash", "Backlash", "Discontinuities", "Play between input and output, as in gears: the output follows only after the input crosses the dead band.", "",
            vec![n("width", "Dead band width", "1", "", ""), n("ic", "Initial output", "0", "", "")]),
        d("Quantizer", "Quantiser", "Discontinuities", "Rounds the input to multiples of an interval.", "",
            vec![n("q", "Interval", "0.5", "", "")]),
        // Discrete
        d("ZOH", "Zero-order hold", "Discrete", "Samples the input every sample time and holds it.", "", vec![n("ts", "Sample time", "0.1", "s", "")]),
        d("UnitDelay", "Unit delay", "Discrete", "Outputs the input from the previous sample.", "", vec![n("ts", "Sample time", "0.1", "s", ""), n("ic", "Initial output", "0", "", "")]),
        d("DiscreteTF", "Discrete transfer function", "Discrete", "A linear system in z, updated every sample time: numerator and denominator coefficients in z, highest power first.", "Example: [0.5] and [1 -0.5] is 0.5/(z − 0.5). The numerator degree must not exceed the denominator's. The output holds between samples.",
            vec![n("num", "Numerator", "[1]", "", "Coefficients in z"), n("den", "Denominator", "[1 -0.5]", "", "Coefficients in z"), n("ts", "Sample time", "0.1", "s", "")]),
        d("DiscreteSS", "Discrete state space", "Discrete", "x[k+1] = A x[k] + B u[k], y[k] = C x[k] + D u[k], every sample time.", "Matrices as [a b; c d]. D may be 0.",
            vec![n("A", "A", "[0.5]", "", ""), n("B", "B", "[1]", "", ""), n("C", "C", "[1]", "", ""), n("D", "D", "0", "", ""), n("x0", "Initial state", "0", "", ""), n("ts", "Sample time", "0.1", "s", "")]),
        d("DiscreteIntegrator", "Discrete integrator", "Discrete", "Accumulates K·Ts·u each sample: the discrete form of an integrator, with limits and an optional reset input.", "Forward Euler: y[k] = x[k] (no direct feedthrough, so it breaks loops). Backward Euler: y[k] = x[k] + K·Ts·u[k]. Trapezoidal: the average of the two.",
            vec![n("k", "Gain K", "1", "", ""), n("ts", "Sample time", "0.1", "s", ""), c("method", "Method", &["forward Euler", "backward Euler", "trapezoidal"], ""), n("ic", "Initial condition", "0", "", ""),
                 n("upper", "Upper limit", "inf", "", ""), n("lower", "Lower limit", "-inf", "", ""), c("reset", "External reset", RESET, "Adds a reset input, sampled each sample time")]),
        d("DiscretePID", "Discrete PID", "Discrete", "A parallel PID that runs at a sample time, as in a microcontroller: P·e + I·Ts·Σe + a filtered derivative, with output limits and anti-windup.", "The integral is forward Euler and the derivative filter backward Euler: d[k] = (d[k−1] + D·N·(e[k] − e[k−1]))/(1 + N·Ts). Clamping stops the integral while the output is limited; back-calculation bleeds it back with gain Kb.",
            vec![n("P", "Proportional P", "1", "", ""), n("I", "Integral I", "0", "1/s", ""), n("D", "Derivative D", "0", "s", ""), n("N", "Filter N", "100", "rad/s", ""), n("ts", "Sample time", "0.001", "s", ""),
                 n("upper", "Output upper limit", "inf", "", ""), n("lower", "Output lower limit", "-inf", "", ""), c("aw", "Anti-windup", &["clamping", "back-calculation", "none"], ""),
                 n("kb", "Back-calculation gain Kb", "1", "1/s", "Back-calculation only"), n("ic", "Integral initial value", "0", "", "")]),
        d("RateTransition", "Rate transition", "Discrete", "Passes a signal from one sample time to another.", "Hold samples the input at the new sample time (fast to slow, or continuous to discrete). Delay one sample gives a deterministic hand-over from slow to fast, as a real controller would.",
            vec![n("ts", "Output sample time", "0.1", "s", ""), c("mode", "Mode", &["hold", "delay one sample"], ""), n("ic", "Initial output", "0", "", "Delay mode only")]),
        // Routing
        d("Mux", "Mux", "Routing", "Combines its inputs into one vector signal.", "", vec![n("n", "Inputs", "2", "", "")]),
        d("Demux", "Demux", "Routing", "Splits a vector signal into its parts.", "", vec![n("n", "Outputs", "2", "", "")]),
        d("Switch", "Switch", "Routing", "Passes input 1 when the middle input meets the criterion, otherwise input 3.", "",
            vec![c("crit", "Pass input 1 when", &["u2 >= threshold", "u2 > threshold", "u2 != 0"], ""), n("th", "Threshold", "0", "", "")]),
        d("Selector", "Selector", "Routing", "Picks elements of a vector signal.", "Indices start at 1, e.g. [1 3].", vec![n("idx", "Indices", "[1]", "", "")]),
        d("Goto", "Goto", "Routing", "Sends its input to every From block with the same tag, without a wire.", "Local: only Froms in the same diagram. Global: Froms anywhere in the model, inside subsystems too.",
            vec![t("tag", "Tag", "A", "A short name"), c("scope", "Visible to", &["local", "global"], "")]),
        d("From", "From", "Routing", "Outputs the signal sent by the Goto with the same tag.", "", vec![t("tag", "Tag", "A", "The Goto's tag")]),
        d("Terminator", "Terminator", "Sinks", "Ends an output you do not need, so it is not reported as unconnected.", "", vec![]),
        d("BusCreator", "Bus Creator", "Routing", "Groups named signals into one wire (a bus). Each signal keeps its name, so a Bus Selector downstream picks it out by name.", "Names: one per input, separated by commas; leave empty to use the names of the incoming signals (wire names or block names).",
            vec![n("n", "Inputs", "2", "", ""), t("names", "Signal names", "", "e.g. speed, current; empty = the incoming signals' names")]),
        d("BusSelector", "Bus Selector", "Routing", "Picks signals out of a bus by name: one output per name.", "Names separated by commas, as the Bus Creator calls them. The bus may pass through subsystems and Goto/From tags on the way.",
            vec![t("signals", "Signals", "a, b", "Names from the bus, separated by commas")]),
        // Lookup
        d("Lookup1D", "1-D lookup table", "Lookup tables", "Interpolates y at the input from a table of x and y.", "x must increase. Outside the table: hold the end value (clip) or extend the end line (linear).",
            vec![n("x", "Breakpoints x", "[0 1 2]", "", ""), n("y", "Values y", "[0 1 4]", "", ""), c("extrap", "Outside the table", &["clip", "linear"], "")]),
        d("Lookup2D", "2-D lookup table", "Lookup tables", "Bilinear interpolation in a table: input 1 picks the row, input 2 the column.", "Table has one row per row breakpoint and one column per column breakpoint. Inputs are clipped to the table.",
            vec![n("x", "Row breakpoints", "[0 1]", "", ""), n("y", "Column breakpoints", "[0 1]", "", ""), n("table", "Table", "[0 1; 1 2]", "", "")]),
        // Sinks
        d("Scope", "Scope", "Sinks", "Plots its inputs against time while the model runs.", "Double-click to open it. Each input can be a vector; every element is a line. On the scope: two measuring cursors, step-response marks, earlier runs to compare, and pictures as PNG or SVG. Drag across the plot to zoom (sideways for time, up or down for y); double-click to see the whole run.",
            vec![n("n", "Inputs", "1", "", ""), c("layout", "Layout", &["overlaid", "stacked"], "Stacked: one plot per input"), t("ymin", "Y lower limit", "auto", "A number, or auto"), t("ymax", "Y upper limit", "auto", "A number, or auto")]),
        d("RobotArm2", "Robot arm, two links", "Robot arm", "A planar arm with two links and a motor torque at each joint. Input: joint torques τ (width 2). Outputs: joint angles q, joint speeds q̇ (width 2 each) and the tip position (x, y).",
            "M(q)·q̈ + C(q, q̇)·q̇ + G(q) + b·q̇ = τ. q1 is link 1's angle from the horizontal, q2 link 2's angle from link 1; gravity acts downwards. Links are thin rods unless you set their inertias.",
            arm_params(true)),
        d("RobotArm", "Robot arm, any joints", "Robot arm", "A robot arm with any number of joints: a 6-joint industrial arm, a 7-joint arm, your own from a URDF file, or a DH table. Input: joint torques τ (one per joint). Outputs: joint angles q, joint speeds q̇ and the tool position (x, y, z).",
            "Rigid links joined by revolute joints; recursive Newton–Euler dynamics, M(q)·q̈ + h(q, q̇) = τ, gravity along −z. DH table: one row per joint of α a d θ₀ m cx cy cz Ixx Iyy Izz (centre and inertia in that link's frame). Modified DH (Craig) puts α and a before the joint; standard DH after it.",
            vec![c("robot", "Robot", &["6-joint industrial arm", "7-joint arm", "DH table", "two-link planar", "URDF file"], "The two arms come with the app (open robot descriptions; see NOTICE)"),
                 t("file", "URDF file", "", "For Robot = URDF file; a path relative to the model's folder"), t("toollink", "Tool link", "", "URDF file only: the link the tool is on (empty = the last)"),
                 n("dh", "DH table", "[0 0 0.16 0 3.7 0 -0.02 0 0.01 0.01 0.007; 1.5708 0 0 0 8 0.21 0 0.11 0.13 0.13 0.015; 0 0.42 0 0 2.8 0.19 0 0.01 0.04 0.04 0.004; 0 0.39 0.13 0 1.4 0 0 -0.01 0.003 0.003 0.002; 1.5708 0 0.1 0 1.3 0 0 0.01 0.003 0.003 0.002; -1.5708 0 0.1 0 0.4 0 0 -0.02 0.0003 0.0003 0.0004]", "", "Rows: α a d θ₀ m cx cy cz Ixx Iyy Izz"),
                 c("conv", "DH convention", &["modified", "standard"], ""), n("tool", "Tool offset", "[0 0 0]", "m", "In the tool link's frame"),
                 n("g", "Gravity g", "9.81", "m/s²", "Along −z"), n("b", "Joint friction b", "0.1", "N·m·s/rad", "One per joint, or one for all"), n("q0", "Initial angles q0", "[0 -0.5 1 0 0 0 0]", "rad", "Extra values are ignored, missing ones are 0"),
                 n("armature", "Armature J_m·N²", "0", "kg·m²", "Motor rotor inertia seen at each joint through its gear; one per joint, or one for all"),
                 c("ext", "Tool force input", &["no", "yes"], "Yes: a second input takes a force on the tool (world frame), such as a held payload's")]),
        d("ArmControllerN", "Arm controller (any arm)", "Robot arm", "Joint control for a Robot arm (any joints). Inputs: q_ref, q̇_ref, q̈_ref, q, q̇ (one per joint each). Output: joint torques τ.",
            "Computed torque: τ = M(q)(q̈_ref + Kp·e + Kd·ė) + h(q, q̇), so each joint follows e'' + Kd·e' + Kp·e = 0 when the model matches the arm. PD + gravity: τ = Kp·e + Kd·ė + g(q). Name the Robot arm block whose model it uses.",
            vec![t("arm", "Robot arm block", "Robot arm", ""), c("law", "Control law", &["computed torque", "PD + gravity"], ""), n("Kp", "Kp", "100", "", "One per joint, or one for all"), n("Kd", "Kd", "20", "", ""), n("tmax", "Torque limit", "0", "N·m", "0 = none")]),
        d("ArmGravity", "Gravity torques", "Robot arm", "The joint torques that hold a Robot arm still against gravity at q. Input: q. Output: g(q).", "Name the Robot arm block.", vec![t("arm", "Robot arm block", "Robot arm", "")]),
        d("ArmInvDyn", "Inverse dynamics", "Robot arm", "The joint torques that give a Robot arm the accelerations q̈ at q, q̇: τ = M(q)·q̈ + h(q, q̇). Inputs: q, q̇, q̈. Output: τ.", "Name the Robot arm block.", vec![t("arm", "Robot arm block", "Robot arm", "")]),
        d("Payload", "Payload and table", "Robot arm", "An object the gripper picks up, on a table. Inputs: tool position, tool velocity (the Robot arm's tool outputs) and grip (≥ 0.5 = closed). Outputs: object position, the force on the tool, held (1/0).",
            "The table pushes the object up by spring–damper contact below its height, with sliding damping. Closing the grip with the tool within the capture distance holds the object to the tool by a stiff spring–damper until the grip opens. Feed the force on the tool back to the Robot arm (its Tool force input) so the arm feels the load.",
            vec![n("m", "Mass", "0.5", "kg", ""), n("p0", "Start position", "[0.45 0.1 0.025]", "m", "x y z of its centre"), n("table", "Table height", "0", "m", "The object's centre rests near this height"),
                 n("kt", "Table stiffness", "1e5", "N/m", ""), n("ct", "Table damping", "500", "N·s/m", ""), n("cf", "Sliding damping", "50", "N·s/m", "Horizontal, while in contact"),
                 n("kg", "Grip stiffness", "2e4", "N/m", ""), n("cg", "Grip damping", "300", "N·s/m", ""), n("cap", "Capture distance", "0.03", "m", "The tool must be this close when the grip closes"), n("g", "Gravity g", "9.81", "m/s²", "")]),
        d("TaskScheduler", "Task scheduler", "Robot arm", "Runs a task as steps in order: each row is a step's duration and its target values (a tool position, a grip …). Outputs: the values, and the step number.",
            "During a step the values glide smoothly from the last step's to this step's; the columns listed as switches (such as a grip) jump at the step's start instead. With Wait for condition, a step also needs its input ≥ 0.5 to end (for example the payload's held output). Repeat starts again after the last step.",
            vec![n("steps", "Steps (duration, values…)", "[1 0.45 0.1 0.25 0; 1.5 0.45 0.1 0.03 0; 0.5 0.45 0.1 0.03 1; 1.5 0.45 0.1 0.25 1; 2 0.3 -0.35 0.25 1; 1.5 0.3 -0.35 0.03 1; 0.5 0.3 -0.35 0.03 0; 1.5 0.3 -0.35 0.25 0]", "s, …", "One row per step"),
                 n("switches", "Switch columns", "4", "", "Value columns that jump instead of gliding (1 = the first value); 0 = none"),
                 c("wait", "Wait for condition", &["no", "yes"], "Yes: an input; a step ends only when it is ≥ 0.5"), c("repeat", "Repeat", &["no", "yes"], "")]),
        d("JointDrive", "Joint motors", "Robot arm", "DC motors driving the joints through gears. Inputs: motor voltages V and joint speeds q̇. Outputs: joint torques τ and motor currents i.",
            "Per joint: L·di/dt = V − R·i − Ke·N·q̇; τ = η·N·Kt·i. Put each rotor's inertia seen at the joint (J_m·N²) in the Robot arm's Armature. Values: one per joint, or one for all.",
            vec![n("R", "Resistance R", "0.5", "Ω", ""), n("L", "Inductance L", "0.001", "H", ""), n("Kt", "Torque constant Kt", "0.1", "N·m/A", ""), n("Ke", "Back-EMF constant Ke", "0.1", "V·s/rad", ""), n("N", "Gear ratio N", "100", "", "Motor turns per joint turn"), n("eta", "Gear efficiency η", "0.9", "", "")]),
        d("ArmTrajectory", "Joint trajectory", "Robot arm", "Smooth joint motion through way points: each segment a quintic that starts and ends at rest. Outputs: q_ref, q̇_ref, q̈_ref (width 2 each).",
            "Way points are rows of time, q1, q2 (rad), e.g. [0 0 0; 2 1 -0.5; 4 0.3 0.8]. Before the first and after the last the arm is held still.",
            vec![n("points", "Way points (t, q1, q2)", "[0 -1.2 1.6; 2 0.6 -0.4; 4 1.2 0.6; 6 -1.2 1.6]", "s, rad", "")]),
        d("ArmController", "Arm controller", "Robot arm", "Joint control for the two-link arm. Inputs: q_ref, q̇_ref, q̈_ref (from the trajectory), q, q̇ (from the arm). Output: joint torques τ.",
            "Computed torque: τ = M(q)(q̈_ref + Kp·e + Kd·ė) + C + G + b·q̇, so each joint follows e'' + Kd·e' + Kp·e = 0 when the model matches the arm. PD + gravity: τ = Kp·e + Kd·ė + G(q). Set the arm parameters as the controller believes them (they may differ from the real arm's).",
            { let mut v = vec![c("law", "Control law", &["computed torque", "PD + gravity"], ""), n("Kp", "Kp", "[100 100]", "1/s² or N·m/rad", "One per joint, or one for both"), n("Kd", "Kd", "[20 20]", "1/s or N·m·s/rad", ""), n("tmax", "Torque limit", "0", "N·m", "0 = none")]; v.extend(arm_params(false)); v }),
        d("ArmIK", "Inverse kinematics", "Robot arm", "The joint angles that put the arm's tip at (x, y). Input: tip (width 2). Output: q (width 2).",
            "Elbow down or up picks one of the two solutions. Out of reach, the arm stretches toward the point.",
            vec![n("l1", "Link 1 length l1", "0.5", "m", ""), n("l2", "Link 2 length l2", "0.4", "m", ""), c("elbow", "Elbow", &["down", "up"], "")]),
        d("ArmIKN", "Inverse kinematics (any arm)", "Robot arm", "The joint values that put a Robot arm's tool at a position, or at a position and orientation. Input: the tool pose. Output: q (one per joint).",
            "Damped least squares on the arm's Jacobian, within its joint limits; each solution starts from the last, so the arm moves smoothly. Name the Robot arm (any joints) block whose robot this is. Orientation is roll, pitch, yaw (rad) about the base's x, y, z.",
            vec![t("arm", "Robot arm block", "Robot arm", "The name of the Robot arm (any joints) block"), c("mode", "Target", &["position", "position and orientation"], ""), n("seed", "Start from", "[0 -0.5 1 0 0 0 0]", "rad", "The first solution starts here (as the arm's initial angles)")]),
        d("ToolPath", "Tool path", "Robot arm", "Straight tool moves through way points: rows of time, x, y, z. Each move starts and ends at rest. Outputs: the tool position and velocity (width 3 each).",
            "Feed the position to Inverse kinematics (any arm) to get joint references.", vec![n("points", "Way points (t, x, y, z)", "[0 0.4 0.1 0.4; 2 0.4 -0.2 0.3; 4 0.3 -0.2 0.5; 6 0.4 0.1 0.4]", "s, m", "")]),
        d("RobotView", "3D view", "Robot arm", "The robot in 3D after a run: feed it the q output of a Robot arm (any joints) block. Play the motion, drag through time, turn the camera with the mouse; the tool's path is traced.",
            "The 6-joint and 7-joint arms are drawn with their own parts; other robots as a skeleton of their joints. Open it like a scope (double-click).",
            vec![c("object", "Show an object", &["no", "yes"], "Yes: a second input takes an object's position (a Payload's p), drawn as a box"), n("size", "Object size", "0.05", "m", "")]),
        d("ArmView", "Arm view", "Robot arm", "An animated drawing of the two-link arm: feed it the joint angles q. After a run, play the motion or drag through time; the tip's path is traced.",
            "Open it like a scope (double-click). Set the link lengths as in the arm.",
            vec![n("l1", "Link 1 length l1", "0.5", "m", ""), n("l2", "Link 2 length l2", "0.4", "m", "")]),
        // Flight (0.7.2)
        d("RigidBody6DOF", "Rigid body, six degrees of freedom", "Flight", "An aircraft's (or any rigid body's) motion. Inputs: the total force F and moment M about the centre of gravity, in body axes (width 3 each). Outputs: position x_e (north, east, down), velocity v_e in those axes, Euler angles (roll φ, pitch θ, yaw ψ), body velocity v_b (u, v, w), body rates ω (p, q, r) and height h.",
            "m·(v̇_b + ω × v_b) = F and J·ω̇ + ω × J·ω = M, with the attitude as a unit quaternion. Body axes: x forward, y right, z down; the earth is flat and does not turn. Add the weight with a Gravity block.",
            vec![n("m", "Mass m", "1000", "kg", ""), n("J", "Inertia J", "[1300 0 0; 0 1800 0; 0 0 2800]", "kg·m²", "About the centre of gravity, in body axes; three values for a diagonal"),
                 n("x0", "Initial position", "[0 0 -1500]", "m", "North, east, down (down = −height)"), n("v0", "Initial body velocity", "[55 0 0]", "m/s", "u, v, w"),
                 n("e0", "Initial attitude", "[0 0 0]", "rad", "Roll, pitch, yaw"), n("w0", "Initial body rates", "[0 0 0]", "rad/s", "p, q, r")]),
        d("Atmosphere", "Standard atmosphere", "Flight", "The air at a height: temperature T, pressure p, density ρ and the speed of sound a. Input: height h above sea level (m).",
            "The standard atmosphere (layers at 11 and 20 km, to 32 km); height is turned into geopotential height first. A temperature offset makes a hot or cold day at the same pressure.",
            vec![n("dT", "Temperature offset", "0", "K", "Added to the standard temperature")]),
        d("Gravity", "Gravity", "Flight", "The body's weight in body axes, for a Rigid body's force input. Inputs: Euler angles (roll, pitch, yaw) and height h. Output: F_g (width 3).",
            "F_g = m·g·(−sin θ, sin φ cos θ, cos φ cos θ). Falling off with height: g·(R / (R + h))², R = 6371 km.",
            vec![n("m", "Mass m", "1000", "kg", "The same as the Rigid body's"), n("g", "Gravity g", "9.80665", "m/s²", "At sea level"), c("model", "Gravity", &["constant", "falls off with height"], "")]),
        // Flight (0.7.3). Defaults: the Datum Trainer, an invented light plane (flight::TRAINER).
        d("AirData", "Air data", "Flight", "How the aircraft meets the air. Inputs: body velocity v_b, Euler angles, wind in earth axes (north, east, down; width 3 each), density ρ and speed of sound a. Outputs: true airspeed V, angle of attack α, sideslip β, dynamic pressure q̄ and Mach number.",
            "The air-relative velocity is v_b minus the wind turned into body axes. α = atan(w/u), β = asin(v/V), q̄ = ½ρV². Feed ρ and a from a Standard atmosphere; a Constant [0 0 0] for still air.",
            vec![]),
        d("Aerodynamics", "Aerodynamics", "Flight", "The aerodynamic forces and moments on the aircraft, in body axes about the centre of gravity. Inputs: V, α, β, q̄ (from Air data), body rates ω and the surfaces [elevator, aileron, rudder, flap] in rad. Outputs: force F_a and moment M_a.",
            "Stability derivatives: CL = CL0 + CLα·α + CLq·q̂ + CLδe·δe + CLδf·δf, blended into a flat plate past the stall; CD = CD0 + k·CL² + CDδf·δf; side force, roll, pitch and yaw likewise, with p̂ = pb/2V, q̂ = qc/2V, r̂ = rb/2V. Positive elevator pitches the nose down, positive aileron rolls right, positive rudder yaws left. The defaults are the Datum Trainer, an invented light plane.",
            vec![n("S", "Wing area S", "16", "m²", ""), n("b", "Span b", "10.5", "m", ""), n("c", "Mean chord c", "1.5", "m", ""),
                 n("CL", "Lift", "[0.25 4.8 3.9 0.43 0.6]", "", "CL0, CLα, CLq, CLδe, CLδf"), n("CD", "Drag", "[0.031 0.0616 0.03]", "", "CD0, k, CDδf"),
                 n("CY", "Side force", "[-0.31 -0.037 0.21 0.187]", "", "CYβ, CYp, CYr, CYδr"), n("Cl", "Roll moment", "[-0.089 -0.47 0.096 0.178 0.0147]", "", "Clβ, Clp, Clr, Clδa, Clδr"),
                 n("Cm", "Pitch moment", "[0.04 -0.9 -12.4 -1.28 -0.1]", "", "Cm0, Cmα, Cmq, Cmδe, Cmδf"), n("Cn", "Yaw moment", "[0.065 -0.03 -0.099 -0.0053 -0.0657]", "", "Cnβ, Cnp, Cnr, Cnδa, Cnδr"),
                 n("stall", "Stall", "[0.28 50]", "", "Stall angle (rad) and sharpness"), n("ref", "Reference point", "[0 0 0]", "m", "Where the moment coefficients are taken, from the centre of gravity (body axes)")]),
        d("Propeller", "Propeller and engine", "Flight", "A fixed-pitch propeller on a piston engine. Inputs: throttle (0 to 1), airspeed V and density ρ. Outputs: thrust T (along body x), propeller torque Q and shaft speed in rpm.",
            "T = CT(J)·ρn²D⁴ and Q = CP(J)·ρn²D⁵/2π, with advance ratio J = V/nD and CT, CP quadratics in J. The engine gives throttle × full power, less in thin air; the shaft speed settles where the engine's torque meets the propeller's. The defaults are the Datum Trainer's.",
            vec![n("D", "Diameter D", "1.9", "m", ""), n("CT", "Thrust coefficient", "[0.1 -0.075 0]", "", "CT0, CT1, CT2 (against J)"), n("CP", "Power coefficient", "[0.055 -0.018 0]", "", "CP0, CP1, CP2"),
                 n("Pmax", "Full power", "120000", "W", "At sea level"), n("Jp", "Engine and propeller inertia", "2.5", "kg·m²", ""), n("rpm0", "Starting speed", "2400", "rpm", "")]),
        d("Actuator", "Actuator", "Flight", "Moves control surfaces to their commands: a second-order servo with rate and travel limits, for each element of the input (e.g. [elevator, aileron, rudder, flap]).",
            "x'' = ωn²·(command − x) − 2ζωn·x', with x' held to the rate limit and the command and output held to the travel limits. Limits take one value for all elements or one each.",
            vec![n("wn", "Natural frequency ωn", "40", "rad/s", ""), n("zeta", "Damping ζ", "0.7", "", ""), n("rate", "Rate limit", "1.0", "rad/s", "60°/s ≈ 1.05"),
                 n("lo", "Lower limit", "[-0.44 -0.35 -0.44 0]", "rad", "One for all, or one per element"), n("hi", "Upper limit", "[0.44 0.35 0.44 0.52]", "rad", "One for all, or one per element"), n("x0", "Initial deflection", "0", "rad", "")]),
        d("Wind", "Wind and turbulence", "Flight", "The wind in earth axes (north, east, down), for the wind input of Air data: a steady wind, a (1 − cos) gust and Dryden turbulence. Inputs: the airspeed V and white noise (a Band-limited noise block with PSD [1 1 1]).",
            "The gust rises smoothly over the rise time from its start and then holds. The turbulence is the noise through the Dryden filters for the airspeed (first order for the along component, second order for the other two), each with standard deviation σ and scale length L, added in earth axes. Light turbulence near the ground: σ ≈ 1 m/s; moderate: 2 to 3 m/s.",
            vec![n("steady", "Steady wind", "[0 0 0]", "m/s", "North, east, down: the air moving towards"), n("sigma", "Turbulence σ", "[1 1 1]", "m/s", "Along, across, vertical; [0 0 0] for none"),
                 n("L", "Scale lengths L", "[533 267 267]", "m", "Dryden scale lengths at medium height"), n("gust", "Gust", "[0 0 0]", "m/s", "North, east, down"), n("tg", "Gust start", "10", "s", ""), n("dg", "Gust rise time", "2", "s", "")]),
        d("IMU", "IMU and attitude", "Flight", "An inertial unit: measured body rates, attitude (Euler angles) and acceleration, sampled. Inputs: the body rates ω, the Euler angles and the force F without gravity (aerodynamics and thrust), width 3 each.",
            "The accelerometer reads F/m, the specific force (it cannot feel gravity). Each reading is true value + bias + normal noise, held for each sample time and passed on after the delay. Noise and bias take one value per output (rates, attitude, acceleration) or one per element.",
            vec![n("m", "Mass", "1000", "kg", ""), n("ts", "Sample time", "0.01", "s", ""), n("sd", "Noise (standard deviation)", "[0.002 0.003 0.05]", "", "Rates (rad/s), attitude (rad), acceleration (m/s²)"),
                 n("bias", "Bias", "[0 0 0]", "", "Same layout as the noise"), n("delay", "Delay", "0", "samples", ""), n("seed", "Seed", "11", "", "")]),
        d("GPS", "GPS", "Flight", "Satellite navigation: measured position and velocity in earth axes (north, east, down), sampled and late. Inputs: x_e and v_e from the rigid body.",
            "Each reading is true value + bias + normal noise, held for each sample time and passed on after the delay. Noise and bias take one value per output (position, velocity) or one per element.",
            vec![n("ts", "Sample time", "0.2", "s", "5 Hz"), n("sd", "Noise (standard deviation)", "[1.5 0.1]", "", "Position (m), velocity (m/s)"), n("bias", "Bias", "[0 0]", "", "Same layout as the noise"),
                 n("delay", "Delay", "1", "samples", ""), n("seed", "Seed", "21", "", "")]),
        d("AirDataSensor", "Air data sensor", "Flight", "Pitot and static pressure: measured airspeed and height, sampled. Inputs: the airspeed V and height h.",
            "Each reading is true value + bias + normal noise, held for each sample time and passed on after the delay.",
            vec![n("ts", "Sample time", "0.05", "s", "20 Hz"), n("sd", "Noise (standard deviation)", "[0.3 0.5]", "", "Airspeed (m/s), height (m)"), n("bias", "Bias", "[0 0]", "", "Airspeed, height"),
                 n("delay", "Delay", "0", "samples", ""), n("seed", "Seed", "31", "", "")]),
        d("Waypoints", "Waypoint guidance", "Flight", "Flies a route: the targets [height, heading, airspeed] for an autopilot, towards each waypoint in turn. Input: the position x_e (north, east, down), e.g. from a GPS. Outputs: the targets, the number of the active waypoint and the distance to it.",
            "The heading points straight from the aircraft to the active waypoint. When the aircraft comes within the capture radius of it (measured over the ground), the next waypoint becomes active. Make the radius at least the turn radius, V²/(g·tan φ): about 650 m at 55 m/s and 25° of bank. After the last waypoint the route starts again, or the aircraft holds its heading.",
            vec![n("wp", "Waypoints", "[3000 0 1500 55; 3000 3000 1500 55; 0 0 1500 55]", "m, m/s", "One row each: [north east height] or [north east height speed]"), n("V", "Airspeed", "55", "m/s", "When the rows have no speed"),
                 n("R", "Capture radius", "400", "m", ""), c("after", "After the last waypoint", &["start again", "hold the last heading"], "")]),
        d("AircraftView", "Aircraft 3D view", "Flight", "The aircraft in 3D after a run, flying its path: feed it the position x_e and the Euler angles φθψ of a Rigid body (or an Aircraft block). Play the flight, drag through time, turn the camera with the mouse.",
            "The path is drawn in the air with its track on the ground below, over a grid. The aircraft is drawn larger than life so that it shows over a path kilometres long. Open it like a scope (double-click).",
            vec![n("scale", "Aircraft drawn", "60", "× life size", "1 for true size"), n("speed", "Play speed", "10", "× real time", "")]),
        d("XY", "XY graph", "Sinks", "Plots input 2 against input 1 (a phase plane or a trajectory).", "", vec![]),
        d("Display", "Display", "Sinks", "Shows the latest value of its input on the block.", "", vec![]),
        d("ToFile", "To file (CSV)", "Sinks", "Writes its inputs and time to a CSV file at the end of the run.", "The path may be relative to the model file.",
            vec![t("file", "CSV file", "results.csv", ""), n("n", "Inputs", "1", "", "")]),
        d("ToPlot", "To Datum Plot", "Sinks", "Sends its inputs to Datum Plot for analysis and publication graphs.", "After a run, use Results › Send to Datum Plot.", vec![n("n", "Inputs", "1", "", "")]),
        // Subsystems
        d("Subsystem", "Subsystem", "Subsystems", "A group of blocks shown as one block. Double-click to open it.", "Inside, In and Out blocks become the subsystem's ports, ordered by their number. Select blocks and use Model › Create subsystem to group them.", vec![]),
        d("Inport", "In", "Subsystems", "An input port of the subsystem it sits in.", "The number sets the port order.", vec![n("port", "Port number", "1", "", "")]),
        d("Outport", "Out", "Subsystems", "An output port of the subsystem it sits in.", "The number sets the port order.", vec![n("port", "Port number", "1", "", "")]),
        // Motors
        d("DCMotor", "DC motor", "Motors", "A permanent-magnet DC motor. Inputs: armature voltage V and load torque T_L. Outputs: speed ω, current i, angle θ.",
            "L·di/dt = V − R·i − Ke·ω;  J·dω/dt = Kt·i − b·ω − T_L;  dθ/dt = ω. In SI units Ke = Kt.",
            vec![n("R", "Armature resistance R", "1", "Ω", ""), n("L", "Armature inductance L", "0.5", "H", ""), n("Ke", "Back-EMF constant Ke", "0.01", "V·s/rad", ""),
                 n("Kt", "Torque constant Kt", "0.01", "N·m/A", ""), n("J", "Rotor inertia J", "0.01", "kg·m²", ""), n("b", "Viscous friction b", "0.1", "N·m·s/rad", ""),
                 n("w0", "Initial speed", "0", "rad/s", "")]),
        d("PMSM", "PMSM (d–q)", "Motors", "A permanent-magnet synchronous motor in the rotor (d–q) frame. Inputs: v_d, v_q, load torque T_L. Outputs: speed ω (mechanical), i_d, i_q, torque T_e, angle θ.",
            "Ld·di_d/dt = v_d − Rs·i_d + p·ω·Lq·i_q;  Lq·di_q/dt = v_q − Rs·i_q − p·ω·(Ld·i_d + ψ);  T_e = 1.5·p·(ψ·i_q + (Ld − Lq)·i_d·i_q);  J·dω/dt = T_e − b·ω − T_L.",
            vec![n("Rs", "Stator resistance Rs", "0.5", "Ω", ""), n("Ld", "d-axis inductance Ld", "0.001", "H", ""), n("Lq", "q-axis inductance Lq", "0.001", "H", ""),
                 n("psi", "Magnet flux ψ", "0.05", "Wb", ""), n("p", "Pole pairs p", "4", "", ""), n("J", "Inertia J", "0.0005", "kg·m²", ""), n("b", "Viscous friction b", "0.0001", "N·m·s/rad", "")]),
        d("DCSepEx", "DC motor, separately excited", "Motors", "A wound-field DC machine with its own field supply. Inputs: armature voltage V_a, field voltage V_f, load torque T_L. Outputs: speed ω, armature current i_a, field current i_f, torque T_e, angle θ.",
            "La·di_a/dt = V_a − Ra·i_a − Laf·i_f·ω;  Lf·di_f/dt = V_f − Rf·i_f;  T_e = Laf·i_f·i_a;  J·dω/dt = T_e − b·ω − T_L. Typical ratings set every value at once; replace them with nameplate data.",
            dc_params(false)),
        d("DCShunt", "DC motor, shunt", "Motors", "A DC machine whose field is fed from the same supply as the armature. Inputs: supply voltage V, load torque T_L. Outputs: speed ω, armature current i_a, field current i_f, torque T_e, angle θ.",
            "As the separately excited motor with V_f = V. The supply current is i_a + i_f.",
            dc_params(false)),
        d("DCSeries", "DC motor, series", "Motors", "A DC machine with its field in series with the armature: high starting torque, speed falls with load (traction, hoists). Inputs: V, T_L. Outputs: ω, current i, T_e, θ.",
            "(La + Lf)·di/dt = V − (Ra + Rf)·i − Laf·i·ω;  T_e = Laf·i². Never run it without load: the no-load speed is very high.",
            vec![n("Ra", "Armature resistance Ra", "0.4", "Ω", ""), n("La", "Armature inductance La", "0.01", "H", ""), n("Rf", "Series field resistance Rf", "0.2", "Ω", ""),
                 n("Lf", "Series field inductance Lf", "0.01", "H", ""), n("Laf", "Mutual inductance Laf", "0.052", "H", "Torque = Laf·i²"), n("J", "Inertia J", "0.15", "kg·m²", ""),
                 n("b", "Viscous friction b", "0.01", "N·m·s/rad", ""), n("w0", "Initial speed", "0", "rad/s", "")]),
        d("DCCompound", "DC motor, compound", "Motors", "A DC machine with a shunt field and a series field (cumulative when Lafse > 0, differential when < 0). Inputs: V, T_L. Outputs: ω, i_a, shunt field current i_f, T_e, θ.",
            "(La + Lse)·di_a/dt = V − (Ra + Rse)·i_a − (Laf·i_f + Lafse·i_a)·ω;  Lf·di_f/dt = V − Rf·i_f;  T_e = (Laf·i_f + Lafse·i_a)·i_a.",
            vec![n("Ra", "Armature resistance Ra", "0.5", "Ω", ""), n("La", "Armature inductance La", "0.01", "H", ""), n("Rse", "Series field resistance Rse", "0.1", "Ω", ""),
                 n("Lse", "Series field inductance Lse", "0.002", "H", ""), n("Lafse", "Series mutual inductance Lafse", "0.005", "H", ""), n("Rf", "Shunt field resistance Rf", "220", "Ω", ""),
                 n("Lf", "Shunt field inductance Lf", "50", "H", ""), n("Laf", "Shunt mutual inductance Laf", "1.25", "H", ""), n("J", "Inertia J", "0.15", "kg·m²", ""),
                 n("b", "Viscous friction b", "0.01", "N·m·s/rad", ""), n("w0", "Initial speed", "0", "rad/s", "")]),
        d("InductionSC", "Induction motor, squirrel-cage", "Motors", "A three-phase asynchronous motor. Inputs: stator phase voltages v_abc (width 3) and load torque T_L. Outputs: speed ω, torque T_e, stator currents i_abc (width 3), angle θ.",
            "Fifth-order model in the stationary frame, the equivalent circuit Rs, Lls, Lm, Llr, Rr (rotor values referred to the stator). Feed it from a Three-phase source or an Inverter. Typical ratings cover low, medium and high voltage machines.",
            im_params(false)),
        d("InductionDC", "Induction motor, double-cage", "Motors", "A squirrel-cage motor with two rotor cages: a high-resistance outer cage for starting torque and a low-resistance inner cage for running. Inputs: v_abc, T_L. Outputs: ω, T_e, i_abc, θ.",
            "Cage 1 (Rr, Llr) is the outer, starting cage; cage 2 (Rr2, Llr2) the inner, running cage. Both share the magnetising inductance Lm.",
            im_params(true)),
        d("InductionWR", "Induction motor, wound-rotor", "Motors", "An induction motor with its rotor windings brought out (slip rings), for rotor resistance starting or a rotor-side drive. Inputs: v_abc, rotor voltages vr_abc (in the rotor frame, referred to the stator), T_L. Outputs: ω, T_e, i_abc, θ, rotor currents ir_abc.",
            "With the rotor short-circuited (vr_abc = 0) it behaves as the squirrel-cage motor. For a starting resistor, feed vr_abc = −R_ext·ir_abc through a Gain.",
            im_params(false)),
        d("PMSM3", "PMSM, three-phase", "Motors", "A permanent-magnet synchronous motor fed with three-phase voltages (surface or interior magnets, Ld ≠ Lq). Inputs: v_abc, T_L. Outputs: speed ω, torque T_e, phase currents i_abc, angle θ.",
            "The same d–q model as the PMSM (d–q) block, with the Park transform inside at the electrical angle p·θ. θ = 0 puts the magnet on phase a.",
            vec![n("Rs", "Stator resistance Rs", "0.15", "Ω", ""), n("Ld", "d-axis inductance Ld", "0.0025", "H", ""), n("Lq", "q-axis inductance Lq", "0.004", "H", ""),
                 n("psi", "Magnet flux ψ", "0.4", "Wb", "Peak flux linkage per phase"), n("p", "Pole pairs p", "4", "", ""), n("J", "Inertia J", "0.03", "kg·m²", ""),
                 n("b", "Viscous friction b", "0.001", "N·m·s/rad", ""), n("w0", "Initial speed", "0", "rad/s", "")]),
        d("SynRM", "Synchronous reluctance motor", "Motors", "A synchronous motor with no magnets or field: torque comes from the difference of Ld and Lq. Inputs: v_abc, T_L. Outputs: ω, T_e, i_abc, θ.",
            "T_e = 1.5·p·(Ld − Lq)·i_d·i_q. It needs a drive that knows the rotor angle; it does not start from the mains.",
            vec![n("Rs", "Stator resistance Rs", "0.8", "Ω", ""), n("Ld", "d-axis inductance Ld", "0.12", "H", ""), n("Lq", "q-axis inductance Lq", "0.02", "H", ""),
                 n("p", "Pole pairs p", "2", "", ""), n("J", "Inertia J", "0.02", "kg·m²", ""), n("b", "Viscous friction b", "0.001", "N·m·s/rad", ""), n("w0", "Initial speed", "0", "rad/s", "")]),
        d("SyncField", "Synchronous motor, wound field", "Motors", "A salient-pole synchronous machine with a DC field winding and damper windings, as used for large medium and high voltage drives. Inputs: v_abc, field voltage v_f (referred to the stator), T_L. Outputs: ω, T_e, i_abc, field current i_f, θ.",
            "Seventh-order model in the rotor d–q frame. The dampers let it start as an induction motor and damp hunting. Start it at synchronous speed (w0 = 2πf/p) with if0 and v_f = Rf·if0 to run on the grid; θ0 sets the rotor's starting angle.",
            vec![n("Rs", "Stator resistance Rs", "0.1", "Ω", ""), n("Ll", "Stator leakage Ll", "0.004", "H", ""), n("Lmd", "d-axis magnetising Lmd", "0.035", "H", ""),
                 n("Lmq", "q-axis magnetising Lmq", "0.02", "H", ""), n("Rf", "Field resistance Rf", "0.03", "Ω", "Referred to the stator"), n("Llf", "Field leakage Llf", "0.006", "H", ""),
                 n("Rkd", "d damper resistance Rkd", "0.5", "Ω", ""), n("Llkd", "d damper leakage Llkd", "0.004", "H", ""), n("Rkq", "q damper resistance Rkq", "0.7", "Ω", ""),
                 n("Llkq", "q damper leakage Llkq", "0.007", "H", ""), n("p", "Pole pairs p", "2", "", ""), n("J", "Inertia J", "20", "kg·m²", ""),
                 n("b", "Viscous friction b", "0", "N·m·s/rad", ""), n("if0", "Initial field current", "0", "A", "Referred to the stator"), n("w0", "Initial speed", "0", "rad/s", ""),
                 n("th0", "Initial rotor angle", "0", "rad", "Mechanical")]),
        d("BLDC", "BLDC motor", "Motors", "A brushless DC motor with ideal six-step commutation. Inputs: DC voltage V, load torque T_L. Outputs: speed ω, current i, torque T_e, angle θ, Hall signals (width 3).",
            "Two phases conduct at a time with flat back-EMF:  2L·di/dt = V − 2R·i − 2Ke·ω;  T_e = 2Ke·i. R, L and Ke are per phase. Commutation ripple is not modelled.",
            vec![n("R", "Phase resistance R", "0.05", "Ω", ""), n("L", "Phase inductance L", "0.0001", "H", ""), n("Ke", "Phase back-EMF constant Ke", "0.045", "V·s/rad", ""),
                 n("p", "Pole pairs p", "4", "", "For the Hall signals"), n("J", "Inertia J", "0.0003", "kg·m²", ""), n("b", "Viscous friction b", "0.00001", "N·m·s/rad", "")]),
        d("Stepper", "Stepper motor, hybrid", "Motors", "A two-phase hybrid stepper motor. Inputs: phase voltages v_A, v_B and load torque T_L. Outputs: ω, T_e, θ, phase currents i_A, i_B.",
            "T_e = −Km·i_A·sin(Nr·θ) + Km·i_B·cos(Nr·θ) − Td·sin(4·Nr·θ). One full step turns the rotor π/(2·Nr): 1.8° with Nr = 50 teeth. Drive it with Pulse or Table sources.",
            vec![n("R", "Phase resistance R", "1.65", "Ω", ""), n("L", "Phase inductance L", "0.0028", "H", ""), n("Km", "Torque constant Km", "0.25", "N·m/A", ""),
                 n("Nr", "Rotor teeth Nr", "50", "", ""), n("Td", "Detent torque Td", "0.01", "N·m", ""), n("J", "Inertia J", "0.0000054", "kg·m²", ""),
                 n("b", "Viscous friction b", "0.00001", "N·m·s/rad", "")]),
        d("SRM", "Switched reluctance motor", "Motors", "A three-phase switched reluctance motor (6/4, 12/8 …): no magnets or windings on the rotor; torque from the change of phase inductance with angle. Inputs: phase voltages v_abc, T_L. Outputs: ω, T_e, i_abc, θ.",
            "L_k(θ) = L0 − L1·cos(Nr·θ − k·120°) between the unaligned Lmin and aligned Lmax; T_e = Σ ½·i_k²·dL_k/dθ. Phase a is unaligned at θ = 0. With an asymmetric bridge (the default) phase currents cannot reverse. No saturation.",
            vec![n("R", "Phase resistance R", "1.3", "Ω", ""), n("Lmax", "Aligned inductance Lmax", "0.06", "H", ""), n("Lmin", "Unaligned inductance Lmin", "0.008", "H", ""),
                 n("Nr", "Rotor poles Nr", "4", "", "4 for a 6/4 motor, 8 for 12/8"), n("J", "Inertia J", "0.008", "kg·m²", ""), n("b", "Viscous friction b", "0.001", "N·m·s/rad", ""),
                 n("w0", "Initial speed", "0", "rad/s", ""), n("th0", "Initial angle", "0", "rad", ""), c("currents", "Phase currents", &["one way (asymmetric bridge)", "both ways"], "")]),
        // Drives
        d("ThreePhase", "Three-phase source", "Drives", "A balanced three-phase voltage: v_abc (width 3).", "Line-to-line RMS voltage V_LL; each phase peak is V_LL·√2/√3. Phase a is a cosine; b and c lag by 120° and 240°.",
            vec![n("Vll", "Line voltage (RMS)", "400", "V", ""), n("f", "Frequency", "50", "Hz", ""), n("phase", "Phase of a", "0", "rad", "")]),
        d("Inverter", "Inverter, three-phase", "Drives", "A two-level voltage-source inverter. Inputs: modulation m_abc (−1…1, width 3), DC link voltage V_dc. Output: phase voltages v_abc.",
            "Average model: v_k = V_dc/2·(m_k − mean of m). Switched: each leg compares m_k with a triangle carrier at the switching frequency; the switching instants are located exactly. The average model runs much faster. Space-vector modulation adds the common-mode offset −(max + min)/2 to the references, so the linear range reaches 2/√3 ≈ 1.155. A dead time adds a third input, the phase currents i_abc: each leg loses V_dc·t_d·f_s against its current (the average effect of the dead time).",
            vec![c("model", "Model", &["average", "switched (PWM)"], ""), n("fc", "Switching frequency", "5000", "Hz", "The carrier of the switched model; also sets the dead-time loss"), c("mod", "Modulation", &["sine", "space vector"], "Space vector: the common-mode offset −(max + min)/2 extends the linear range by 15 %"), n("td", "Dead time", "0", "s", "0 = none; above 0 the block takes the phase currents as a third input"), n("iband", "Current band", "0.1", "A", "Below this current the dead-time error fades smoothly (tanh)")]),
        d("PWM", "PWM", "Drives", "Sine-triangle pulse width modulation: compares each reference (−1…1) with a triangle carrier.", "Output +1 / −1 (or 1 / 0) per element. Switching instants are located exactly by the variable-step solvers. Space vector (three references): the common-mode offset −(max + min)/2 is added first.",
            vec![n("fc", "Carrier frequency", "1000", "Hz", ""), c("levels", "Output levels", &["−1 / +1", "0 / 1"], ""), c("mod", "Modulation", &["sine", "space vector"], "Space vector needs three references")]),
        d("InverterLoss", "Inverter losses", "Drives", "Conduction and switching losses of a two-level inverter from data-sheet values. Inputs: phase currents i_abc, DC link voltage V_dc. Outputs: conduction loss, switching loss, total loss (W).",
            "Per phase: conduction V₀·|i| + r·i² (one switch or diode always carries the phase current); switching f_s·E_sw·(|i|/I_ref)·(V_dc/V_ref), with E_sw = E_on + E_off + E_rr measured at I_ref and V_ref. Instantaneous values: average them over a cycle (a Mean block or the scope cursors). Feed the total to a Thermal network for the junction temperature.",
            vec![n("V0", "On-state voltage V₀", "1.1", "V", "IGBT and diode, averaged"), n("r", "On-state resistance r", "0.01", "Ω", ""), n("Esw", "Switching energy E_sw", "0.002", "J", "E_on + E_off + E_rr per switching at I_ref, V_ref"),
                 n("Iref", "Reference current I_ref", "100", "A", ""), n("Vref", "Reference voltage V_ref", "300", "V", ""), n("fs", "Switching frequency", "10000", "Hz", "")]),
        d("ThermalNetwork", "Thermal network", "Drives", "Temperature from heat: a Foster network of R–C stages from junction to ambient (a heat sink, a winding). Input: heat P (W). Output: temperature T (°C).",
            "T = T_amb + Σ Zᵢ, with τᵢ·dZᵢ/dt = Rᵢ·P − Zᵢ. Take Rᵢ and τᵢ from the data sheet's transient thermal impedance (junction–case), and add stages for the case–sink and the sink–ambient. One stage is a simple thermal mass: τ = R·C.",
            vec![n("R", "Thermal resistances Rᵢ", "[0.1 0.2 0.3]", "K/W", "One per stage"), n("tau", "Time constants τᵢ", "[0.001 0.01 1]", "s", "One per stage"), n("Tamb", "Ambient temperature", "40", "°C", ""), n("T0", "Initial temperature", "40", "°C", "")]),
        d("DCLink", "DC link", "Drives", "The DC link capacitor of a drive, charged from a source through a resistance. Inputs: source voltage V_s, load current i_load. Outputs: link voltage V_dc, source current i_s.",
            "C·dV_dc/dt = i_s − i_load, i_s = (V_s − V_dc)/R_s. A diode rectifier only charges the link (i_s ≥ 0), so braking energy raises V_dc. Feed i_load from Inverter DC current.",
            vec![n("C", "Capacitance C", "0.002", "F", ""), n("Rs", "Source resistance R_s", "0.1", "Ω", ""), n("V0", "Initial voltage", "600", "V", ""),
                 c("source", "Source", &["two-way", "diode rectifier (charges only)"], "")]),
        d("InverterDC", "Inverter DC current", "Drives", "The current an average-model inverter draws from its DC link, from the modulation and the phase currents (power balance). Inputs: m_abc, i_abc. Output: i_dc.",
            "i_dc = ½·(Σ m_k·i_k − mean(m)·Σ i_k), so V_dc·i_dc equals the power into the motor.", vec![]),
        d("Sensor", "Current sensor", "Drives", "A measurement: gain, offset, bandwidth and noise. Works for any signal and width.", "Bandwidth 0 means an ideal, instant sensor. The noise is normally distributed, held for each sample time and repeatable with the same seed.",
            vec![n("k", "Gain", "1", "", ""), n("offset", "Offset", "0", "", ""), n("bw", "Bandwidth", "0", "Hz", "0 = ideal"), n("sd", "Noise (standard deviation)", "0", "", ""),
                 n("ts", "Noise sample time", "0.0001", "s", ""), n("seed", "Seed", "1", "", "")]),
        d("Clarke", "abc → αβ", "Drives", "Clarke transform: three-phase abc (width 3) to the stationary αβ frame (width 2).", "Amplitude-invariant: a balanced set of peak A gives α, β of amplitude A.", vec![]),
        d("InvClarke", "αβ → abc", "Drives", "Inverse Clarke transform: αβ (width 2) to three-phase abc (width 3).", "", vec![]),
        d("Park", "αβ → dq", "Drives", "Park transform: αβ (width 2) to the rotating dq frame at angle θ.", "θ is the electrical angle: pole pairs × the motor's angle θ. d = α·cos θ + β·sin θ; q = −α·sin θ + β·cos θ.", vec![]),
        d("InvPark", "dq → αβ", "Drives", "Inverse Park transform: dq (width 2) at angle θ to αβ (width 2).", "θ is the electrical angle: pole pairs × the motor's angle θ.", vec![]),
        d("Encoder", "Encoder", "Drives", "An incremental encoder: the measured angle in steps of 2π/(4·PPR) and a speed estimate from the count change over each sample time.", "Input: the motor angle θ. Outputs: measured angle, estimated speed.",
            vec![n("ppr", "Pulses per revolution", "1024", "", "Four counts per pulse"), n("ts", "Speed sample time", "0.001", "s", "")]),
        // Annotations
        d("Note", "Note", "Annotations", "A text note on the diagram, for explanations, reviews and teaching. It takes no part in the run.", "Type the text in the Inspector; a blank line starts a new paragraph. Drag the corner to resize it.",
            vec![t("text", "Text", "A note", "")]),
        // Physical (planned)
        // Rotational parts (0.5.1): physical ports; the app writes the equations.
        d("RotInertia", "Inertia", "Rotational", "A rotating mass on a shaft. Port: its flange. Inertias joined rigidly (directly or through a gear) move as one.", "J·ω̇ = sum of the torques at its flange. Connect physical ports by dragging between the squares; a connection carries the speed and the torque.",
            vec![n("J", "Inertia J", "0.01", "kg·m²", ""), n("w0", "Initial speed", "0", "rad/s", "")]),
        d("RotSpring", "Torsion spring", "Rotational", "A torsional spring between two flanges (an unconnected second flange is held by the frame).", "τ = k·(φa − φb + initial twist); it passes τ from one flange to the other.",
            vec![n("k", "Stiffness k", "100", "N·m/rad", ""), n("phi0", "Initial twist", "0", "rad", "")]),
        d("RotDamper", "Rotational damper", "Rotational", "Viscous damping between two flanges (or to the frame).", "τ = d·(ωa − ωb).", vec![n("d", "Damping d", "0.1", "N·m·s/rad", "")]),
        d("RotFriction", "Rotational friction", "Rotational", "Friction between two flanges (or to the frame), with a break-away torque above the sliding torque and viscous friction.",
            "τ = (Tc + (Ts − Tc)·e^(−(Δω/ωs)²))·tanh(10·Δω/ωs) + d·Δω: smooth stick–slip. A smaller ωs is closer to true sticking (and stiffer to solve).",
            vec![n("Tc", "Sliding torque Tc", "0.1", "N·m", ""), n("Ts", "Break-away torque Ts", "0.15", "N·m", ""), n("ws", "Stribeck speed ωs", "0.05", "rad/s", ""), n("d", "Viscous d", "0.01", "N·m·s/rad", "")]),
        d("RotBacklash", "Rotational backlash", "Rotational", "Play between two flanges: no torque inside the gap, a stiff contact at its ends.", "τ = k·(φ − gap/2) + d·Δω beyond the gap, 0 inside.",
            vec![n("gap", "Total gap", "0.02", "rad", ""), n("k", "Contact stiffness", "1e4", "N·m/rad", ""), n("d", "Contact damping", "10", "N·m·s/rad", "")]),
        d("Gear", "Gear", "Rotational", "An ideal gear between an input and an output flange: ω_in = N·ω_out, the output torque N·η times the input's.", "N is the ratio (input turns per output turn). The efficiency η applies to power flowing from input to output. Inertias on both sides move as one, with the output's inertia seen at the input divided by N².",
            vec![n("N", "Ratio N", "10", "", "Input turns per output turn; negative reverses"), n("eta", "Efficiency η", "1", "", "0 < η ≤ 1")]),
        d("RotFixed", "Fixed flange", "Rotational", "Holds a flange still (speed 0): the frame.", "", vec![]),
        d("TorqueSource", "Torque source", "Rotational", "Applies a torque from a signal between two flanges (an unconnected second flange is the frame). Signal input: τ.", "", vec![]),
        d("SpeedSource", "Speed source", "Rotational", "Drives a flange at a speed from a signal (relative to the second flange, or the frame). Signal input: ω.", "Do not drive an inertia directly with it: put a spring or damper between them.", vec![]),
        d("RotSensor", "Speed and angle sensor", "Rotational", "Measures a flange's speed and angle. Signal outputs: ω, φ.", "", vec![n("phi0", "Initial angle", "0", "rad", "")]),
        d("TorqueSensor", "Torque sensor", "Rotational", "Measures the torque passed through it, between two flanges. Signal output: τ.", "", vec![]),
        // Translational parts (0.5.2): velocity v and force F.
        d("Mass", "Mass", "Translational", "A sliding mass. Port: its flange. Masses joined rigidly (directly, or through a rack and pinion to an inertia) move as one.", "m·v̇ = sum of the forces at its flange. The connections carry the velocity and the force.",
            vec![n("m", "Mass m", "1", "kg", ""), n("v0", "Initial velocity", "0", "m/s", "")]),
        d("TransSpring", "Spring", "Translational", "A linear spring between two flanges (an unconnected second flange is held by the frame).", "F = k·(xa − xb + initial stretch).",
            vec![n("k", "Stiffness k", "100", "N/m", ""), n("x0", "Initial stretch", "0", "m", "")]),
        d("TransDamper", "Damper", "Translational", "Viscous damping between two flanges (or to the frame).", "F = d·(va − vb).", vec![n("d", "Damping d", "1", "N·s/m", "")]),
        d("TransFriction", "Friction", "Translational", "Friction between two flanges (or to the frame), with a break-away force above the sliding force and viscous friction.",
            "F = (Fc + (Fs − Fc)·e^(−(Δv/vs)²))·tanh(10·Δv/vs) + d·Δv: smooth stick–slip.",
            vec![n("Fc", "Sliding force Fc", "1", "N", ""), n("Fs", "Break-away force Fs", "1.5", "N", ""), n("vs", "Stribeck velocity vs", "0.01", "m/s", ""), n("d", "Viscous d", "0.1", "N·s/m", "")]),
        d("HardStop", "Hard stop", "Translational", "End stops for a mass: free between the lower and upper ends, a stiff spring and damper beyond them. Port: the moving flange.",
            "Beyond an end: F = k·(overlap) + d·v while pressing in (no damping while it leaves, so it never pulls). With d = 0 the rebound is elastic.",
            vec![n("lo", "Lower end", "-0.1", "m", ""), n("hi", "Upper end", "0.1", "m", ""), n("k", "Contact stiffness", "1e6", "N/m", ""), n("d", "Contact damping", "100", "N·s/m", ""), n("x0", "Initial position", "0", "m", "")]),
        d("TransFixed", "Fixed point", "Translational", "Holds a flange still (velocity 0): the frame.", "", vec![]),
        d("ForceSource", "Force source", "Translational", "Applies a force from a signal between two flanges (an unconnected second flange is the frame). Signal input: F.", "", vec![]),
        d("VelocitySource", "Velocity source", "Translational", "Drives a flange at a velocity from a signal (relative to the second flange, or the frame). Signal input: v.", "Do not drive a mass directly with it: put a spring or damper between them.", vec![]),
        d("PosSensor", "Velocity and position sensor", "Translational", "Measures a flange's velocity and position. Signal outputs: v, x.", "", vec![n("x0", "Initial position", "0", "m", "")]),
        d("ForceSensor", "Force sensor", "Translational", "Measures the force passed through it, between two flanges. Signal output: F.", "", vec![]),
        d("RackPinion", "Rack and pinion", "Translational", "Turns rotation into translation: v = r·ω, F = τ·η/r (power from the pinion to the rack).", "The pinion's inertia and the rack's mass move as one, the mass seen at the pinion as m·r².",
            vec![n("r", "Pinion radius r", "0.02", "m", ""), n("eta", "Efficiency η", "1", "", "0 < η ≤ 1")]),
        d("LeadScrew", "Lead screw", "Translational", "Turns a screw's rotation into the nut's travel: v = lead·ω/2π.", "The lead is the travel per turn. The efficiency applies to power from the screw to the nut.",
            vec![n("lead", "Lead", "0.005", "m/rev", ""), n("eta", "Efficiency η", "0.9", "", "0 < η ≤ 1")]),
        // Electrical parts (0.5.3): voltage V and current i.
        d("Resistor", "Resistor", "Electrical", "A resistor between p and n. Its heat port (red) passes its loss R·i² to a thermal network; left free, the heat goes nowhere.", "v = R·i.", vec![n("R", "Resistance R", "1", "Ω", "")]),
        d("Capacitor", "Capacitor", "Electrical", "A capacitor between p and n.", "i = C·dv/dt. A capacitor straight across a voltage source cannot be solved: put a small resistance in series.",
            vec![n("C", "Capacitance C", "1e-6", "F", ""), n("v0", "Initial voltage", "0", "V", "")]),
        d("Inductor", "Inductor", "Electrical", "An inductor between p and n.", "v = L·di/dt. Current flows from p to n; it cannot be broken by a switch alone: give it a path (a diode or a resistance).",
            vec![n("L", "Inductance L", "1e-3", "H", ""), n("i0", "Initial current", "0", "A", "")]),
        d("Ground", "Ground", "Electrical", "The 0 V reference. Every circuit needs one.", "", vec![]),
        d("DCVoltage", "DC voltage source", "Electrical", "A constant voltage: v(p) − v(n) = V.", "", vec![n("V", "Voltage V", "12", "V", "")]),
        d("VoltageSource", "Voltage source", "Electrical", "A voltage from a signal: v(p) − v(n) = u. Signal input: v.", "", vec![]),
        d("DCCurrent", "DC current source", "Electrical", "A constant current I, driven out of p (into the circuit) and back in at n.", "", vec![n("I", "Current I", "1", "A", "")]),
        d("CurrentSource", "Current source", "Electrical", "A current from a signal, driven out of p and back in at n. Signal input: i.", "", vec![]),
        d("IdealSwitch", "Switch", "Electrical", "A switch between p and n, closed while its signal is at least 0.5. Signal input: on.", "Closed: v = Ron·i; open: i = Goff·v. It switches at the instant its signal steps, so drive it from a pulse or PWM block. Its heat port passes its conduction loss to a thermal network.",
            vec![n("Ron", "On resistance", "1e-3", "Ω", ""), n("Goff", "Off conductance", "1e-6", "S", "")]),
        d("Diode", "Diode", "Electrical", "A diode from anode to cathode. Ideal (default): on while current flows forward, off while the voltage is below Vf; the solver finds the exact switching instants. Smooth: one continuous curve, no switching events.",
            "Ideal: on, v = Vf + Ron·i; off, i = Goff·v. Smooth: i = (s/Ron)·ln(1 + e^((v − Vf)/s)) + Goff·v, where s sets how sharp the knee is. Its heat port passes its loss v·i to a thermal network.",
            vec![c("model", "Model", &["ideal", "smooth"], ""), n("Vf", "Forward voltage Vf", "0.7", "V", ""), n("Ron", "On resistance", "1e-3", "Ω", ""), n("Goff", "Off conductance", "1e-8", "S", ""), n("s", "Knee width (smooth)", "0.02", "V", "")]),
        d("Transformer", "Ideal transformer", "Electrical", "Two windings: v1 = n·v2 and i2 = n·i1, with no losses. Ports: p1, n1 (primary) and p2, n2 (secondary).", "n is the turns ratio, primary to secondary. Give each winding its own ground (or one shared one).",
            vec![n("n", "Turns ratio n", "10", "", "")]),
        d("OpAmp", "Op-amp", "Electrical", "An operational amplifier: no current into its inputs, an output voltage (to ground) of A·(v+ − v−), limited to ±Vsat.", "out = Vsat·tanh(A·(v+ − v−)/Vsat). With feedback it holds v+ = v−; without it, it is a comparator.",
            vec![n("A", "Open-loop gain A", "1e5", "", ""), n("Vsat", "Output limit Vsat", "15", "V", "")]),
        d("VoltageSensor", "Voltage sensor", "Electrical", "Measures v(p) − v(n). Signal output: v. It draws no current.", "", vec![]),
        d("CurrentSensor", "Current sensor", "Electrical", "Measures the current flowing through it, from p to n. Put it in series. Signal output: i.", "", vec![]),
        // Machines on ports (0.5.5).
        d("DCMachine", "DC motor (physical)", "Motors", "A permanent-magnet DC motor with physical ports: its winding (p, n), its shaft (flange) and case, and a heat port for its copper loss. Connect a circuit to its winding and mechanics to its shaft.",
            "v = R·i + L·di/dt + K·ω; τ = K·i on the shaft; J·dω/dt = τ − b·ω − (load torques). The same motor as the DC motor block, with ports instead of signals. The case, left free, is the frame.",
            vec![n("R", "Armature resistance R", "1", "Ω", ""), n("L", "Armature inductance L", "0.5", "H", ""), n("K", "Motor constant K (Ke = Kt)", "0.01", "V·s/rad", ""),
                 n("J", "Rotor inertia J", "0.01", "kg·m²", ""), n("b", "Viscous friction b", "0.1", "N·m·s/rad", ""), n("w0", "Initial speed", "0", "rad/s", ""), n("i0", "Initial current", "0", "A", "")]),
        d("PMSMdq", "PMSM d–q (physical)", "Motors", "A permanent-magnet synchronous motor in the rotor (d–q) frame with physical ports: the d and q windings, the shaft (flange) and case, and a heat port. Signal outputs: i_d, i_q.",
            "The same equations as the PMSM (d–q) block. The winding ports carry the axis voltages and 1.5·i, so that power is v·i on each port. The d− and q− ports, and the case, are the reference when left free.",
            vec![n("Rs", "Stator resistance Rs", "0.5", "Ω", ""), n("Ld", "d-axis inductance Ld", "0.001", "H", ""), n("Lq", "q-axis inductance Lq", "0.001", "H", ""),
                 n("psi", "Magnet flux ψ", "0.05", "Wb", ""), n("p", "Pole pairs p", "4", "", ""), n("J", "Inertia J", "0.0005", "kg·m²", ""), n("b", "Viscous friction b", "0.0001", "N·m·s/rad", ""), n("w0", "Initial speed", "0", "rad/s", "")]),
        d("JointFlange", "Joint flange", "Robot arm", "Turns a robot arm's joint into a rotational port, so its motor, gear and friction can be drawn as physical parts. Signal input: the joint's speed q̇ (from the arm); output: the torque to give the joint (into the arm's τ).",
            "A stiff, damped coupling (k, d) joins the joint to the flange, as a real output shaft does; it keeps the arm and the drive's inertias apart. Pick one joint's speed with a Selector.",
            vec![n("k", "Coupling stiffness k", "1e4", "N·m/rad", ""), n("d", "Coupling damping d", "10", "N·m·s/rad", "")]),
        // Thermal parts (0.5.4): temperature T (°C) and heat flow Q (W).
        d("HeatCapacity", "Heat capacity", "Thermal", "A body that stores heat: its temperature rises with the heat flowing in.", "C·dT/dt = sum of the heat flows into its port. C = mass × specific heat (steel about 460 J/(kg·K), aluminium 900, water 4186).",
            vec![n("C", "Heat capacity C", "100", "J/K", ""), n("T0", "Initial temperature", "20", "°C", "")]),
        d("Conduction", "Conduction", "Thermal", "Heat conducted between two ports: Q = G·(Ta − Tb).", "G = k·A/L for a slab (k the conductivity, A the area, L the thickness), or 1/R for a thermal resistance R in K/W.",
            vec![n("G", "Thermal conductance G", "1", "W/K", "")]),
        d("Convection", "Convection", "Thermal", "Heat carried away by a fluid: Q = h·A·(T_solid − T_fluid). Ports: the solid, then the fluid.", "h is the film coefficient: still air 5–25 W/(m²·K), moving air 10–200, water 500–10 000.",
            vec![n("h", "Film coefficient h", "10", "W/(m²·K)", ""), n("A", "Area A", "0.01", "m²", "")]),
        d("Radiation", "Radiation", "Thermal", "Heat radiated between two surfaces: Q = ε·σ·A·(Ta⁴ − Tb⁴), with the temperatures in kelvin.", "σ = 5.670 374 419 × 10⁻⁸ W/(m²·K⁴).",
            vec![n("eps", "Emissivity ε", "0.9", "", "0 < ε ≤ 1"), n("A", "Area A", "0.01", "m²", "")]),
        d("FixedTemp", "Ambient", "Thermal", "A fixed temperature: the surroundings, a large heat sink or a coolant.", "", vec![n("T", "Temperature", "20", "°C", "")]),
        d("TempSource", "Temperature source", "Thermal", "Holds its port at a temperature from a signal. Signal input: T (°C).", "", vec![]),
        d("HeatFlowSource", "Heat flow source", "Thermal", "Injects a heat flow from a signal into its port (a heater, a loss). Signal input: Q (W).", "", vec![]),
        d("TempSensor", "Thermometer", "Thermal", "Measures its port's temperature. Signal output: T (°C).", "", vec![]),
        d("HeatFlowSensor", "Heat flow sensor", "Thermal", "Measures the heat flow through it, from a to b. Put it in series. Signal output: Q (W).", "", vec![]),
        // Hydraulic parts (0.5.6): gauge pressure p (Pa) and volume flow q (m³/s). 1 bar = 10⁵ Pa.
        d("Tank", "Tank", "Hydraulic", "A reservoir at a fixed pressure (0: open to the air). Every hydraulic circuit needs one.", "", vec![n("p", "Pressure", "0", "Pa", "Gauge; 1 bar = 1e5 Pa")]),
        d("Pump", "Pump", "Hydraulic", "A fixed-displacement pump: its shaft turning at ω pushes q = D·ω/2π from in to out, and needs a torque D·Δp/2π. Ports: in, out, shaft, case.",
            "Drive the shaft with a motor or a speed source. Leakage flows back from out to in in proportion to the pressure rise.",
            vec![n("D", "Displacement D", "1e-5", "m³/rev", "10 cm³/rev = 1e-5"), n("leak", "Leakage conductance", "0", "m³/(s·Pa)", "")]),
        d("Orifice", "Orifice", "Hydraulic", "A fixed restriction: q = Cd·A·√(2·Δp/ρ), turbulent.", "Below the transition pressure the flow goes smoothly to zero (no infinite slope at Δp = 0).",
            vec![n("A", "Area A", "1e-5", "m²", ""), n("Cd", "Discharge coefficient Cd", "0.7", "", ""), n("rho", "Oil density ρ", "870", "kg/m³", ""), n("pcr", "Transition pressure", "1000", "Pa", "")]),
        d("Valve", "Valve", "Hydraulic", "A variable orifice opened by a signal from 0 (closed) to 1 (fully open). Signal input: opening.", "q = opening·Cd·Amax·√(2·Δp/ρ).",
            vec![n("Amax", "Fully open area", "1e-5", "m²", ""), n("Cd", "Discharge coefficient Cd", "0.7", "", ""), n("rho", "Oil density ρ", "870", "kg/m³", ""), n("pcr", "Transition pressure", "1000", "Pa", "")]),
        d("Pipe", "Pipe", "Hydraulic", "A round pipe with laminar flow: q = Δp·π·d⁴/(128·μ·L).", "Oil's dynamic viscosity is about 0.03 Pa·s (ISO VG 32 at 40 °C). Put a fluid volume at its ends for the oil's compliance.",
            vec![n("L", "Length L", "1", "m", ""), n("d", "Inner diameter d", "0.01", "m", ""), n("mu", "Viscosity μ", "0.03", "Pa·s", "")]),
        d("FluidVolume", "Fluid volume", "Hydraulic", "A volume of oil (a hose, a manifold) that compresses slightly: C·dp/dt = sum of the flows in, with C = V/β.", "β is the bulk modulus: about 1.5e9 Pa for mineral oil (less with air in it).",
            vec![n("V", "Volume V", "1e-4", "m³", ""), n("beta", "Bulk modulus β", "1.5e9", "Pa", ""), n("p0", "Initial pressure", "0", "Pa", "")]),
        d("Accumulator", "Accumulator", "Hydraulic", "A gas-charged accumulator, linearised about its precharge pressure (isothermal): C = V/p0.", "A good model near the precharge pressure; far from it the gas stiffens.",
            vec![n("V", "Gas volume V", "1e-3", "m³", ""), n("p0", "Precharge pressure", "5e6", "Pa", "")]),
        d("Cylinder", "Cylinder", "Hydraulic", "A double-acting cylinder: pressure in chamber A pushes the rod out (area Aa), in chamber B pulls it in (area Ab). Ports: A, B, rod, case. Signal output: the rod's position x.",
            "F = pA·Aa − pB·Ab on the rod; each chamber's flow is its area times the rod's speed, plus its dead volume compressing; each port has a small restriction (Δp = q/g). End stops at 0 and the stroke. Use the stiff solver.",
            vec![n("Aa", "Piston area Aa", "1e-3", "m²", ""), n("Ab", "Annulus area Ab", "5e-4", "m²", ""), n("stroke", "Stroke", "0.5", "m", ""), n("x0", "Initial position", "0.1", "m", ""),
                 n("V0", "Dead volume per chamber", "1e-5", "m³", ""), n("beta", "Bulk modulus β", "1.5e9", "Pa", ""), n("gport", "Port conductance", "1e-7", "m³/(s·Pa)", "Each port's small restriction"), n("kstop", "End-stop stiffness", "1e8", "N/m", ""), n("dstop", "End-stop damping", "1e5", "N·s/m", "")]),
        d("ReliefValve", "Relief valve", "Hydraulic", "Opens from a to b when the pressure difference exceeds its set pressure: q = g·(Δp − p_set), closed below.", "A larger g holds the set pressure more tightly (and is stiffer to solve).",
            vec![n("pset", "Set pressure", "1e7", "Pa", "100 bar = 1e7"), n("g", "Opening conductance g", "1e-9", "m³/(s·Pa)", "")]),
        d("PressureSensor", "Pressure sensor", "Hydraulic", "Measures its port's gauge pressure. Signal output: p (Pa).", "", vec![]),
        d("FlowSensor", "Flow sensor", "Hydraulic", "Measures the flow through it, from a to b. Put it in series. Signal output: q (m³/s).", "", vec![]),
        planned("FMU", "FMU", "Subsystems", "Run a model exported by another tool (FMI standard).", "0.10.1"),
    ]
}

fn dc_params(_series: bool) -> Vec<P> {
    vec![n("Ra", "Armature resistance Ra", "0.6", "Ω", ""), n("La", "Armature inductance La", "0.012", "H", ""), n("Rf", "Field resistance Rf", "220", "Ω", ""),
         n("Lf", "Field inductance Lf", "50", "H", ""), n("Laf", "Mutual inductance Laf", "1.3", "H", "e = Laf·i_f·ω"), n("J", "Inertia J", "0.15", "kg·m²", ""),
         n("b", "Viscous friction b", "0.01", "N·m·s/rad", ""), n("w0", "Initial speed", "0", "rad/s", "")]
}

fn im_params(double: bool) -> Vec<P> {
    let mut v = vec![n("Rs", "Stator resistance Rs", "0.37", "Ω", ""), n("Lls", "Stator leakage Lls", "0.0039", "H", ""), n("Lm", "Magnetising inductance Lm", "0.117", "H", ""),
                     n("Rr", "Rotor resistance Rr", "0.31", "Ω", "Referred to the stator"), n("Llr", "Rotor leakage Llr", "0.0039", "H", "")];
    if double {
        v[3] = n("Rr", "Outer cage resistance Rr", "0.93", "Ω", "Starting cage");
        v[4] = n("Llr", "Outer cage leakage Llr", "0.0012", "H", "");
        v.push(n("Rr2", "Inner cage resistance Rr2", "0.15", "Ω", "Running cage"));
        v.push(n("Llr2", "Inner cage leakage Llr2", "0.0058", "H", ""));
    }
    v.extend([n("p", "Pole pairs p", "2", "", ""), n("J", "Inertia J", "0.07", "kg·m²", ""), n("b", "Viscous friction b", "0", "N·m·s/rad", ""), n("w0", "Initial speed", "0", "rad/s", ""),
              n("psat", "Saturation flux ψ_sat", "0", "Wb", "0 = no saturation. The magnetising current is ψ/Lm·(1 + (ψ/ψ_sat)^k), so Lm halves at ψ_sat"),
              n("ksat", "Saturation sharpness k", "6", "", "Larger = a sharper knee"),
              n("Rfe", "Iron-loss resistance R_fe", "0", "Ω", "0 = none; above 0 the block adds an output: the iron loss P_fe (W)")]);
    v
}

/// The two-link arm's parameters (the arm block, and the controller's model of it).
fn arm_params(with_q0: bool) -> Vec<P> {
    let mut v = vec![n("m1", "Link 1 mass m1", "1", "kg", ""), n("m2", "Link 2 mass m2", "0.8", "kg", "With what it carries"), n("l1", "Link 1 length l1", "0.5", "m", ""), n("l2", "Link 2 length l2", "0.4", "m", ""),
        n("lc1", "Link 1 centre of mass lc1", "0.25", "m", "From joint 1"), n("lc2", "Link 2 centre of mass lc2", "0.2", "m", "From joint 2"),
        n("I1", "Link 1 inertia I1", "0.0208", "kg·m²", "About its centre of mass (a rod: m·l²/12)"), n("I2", "Link 2 inertia I2", "0.0107", "kg·m²", ""), n("g", "Gravity g", "9.81", "m/s²", "0 for an arm lying flat"), n("b", "Joint friction b", "0.05", "N·m·s/rad", "")];
    if with_q0 {
        v.push(n("q0", "Initial angles q0", "[-1.2 1.6]", "rad", ""));
    }
    v
}

fn has_rfe(b: &Block) -> bool {
    param(b, "Rfe").trim().parse::<f64>().is_ok_and(|v| v > 0.0)
}

pub fn def(kind: &str) -> Option<Def> {
    library().into_iter().find(|d| d.kind == kind && d.planned.is_empty())
}

/// The text of a parameter: the block's own, else the default.
pub fn param(b: &Block, key: &str) -> String {
    if let Some(v) = b.params.get(key) {
        return v.clone();
    }
    if let Some(p) = b.mask.as_ref().and_then(|m| m.params.iter().find(|p| p.key == key)) {
        return p.def.clone();
    }
    def(&b.kind).and_then(|d| d.params.into_iter().find(|p| p.key == key)).map(|p| p.def.to_string()).unwrap_or_default()
}

fn count(b: &Block, key: &str) -> usize {
    param(b, key).trim().parse::<f64>().ok().filter(|v| v.is_finite()).map_or(1, |v| (v.round() as i64).clamp(1, 32) as usize)
}

/// The subsystem's ports: (In blocks, Out blocks) ordered by their port number, then position.
pub fn sub_ports(d: &Diagram) -> (Vec<u32>, Vec<u32>) {
    let order = |kind: &str| {
        let mut v: Vec<(f64, f64, u32)> = d.blocks.iter().filter(|b| b.kind == kind)
            .map(|b| (param(b, "port").trim().parse::<f64>().unwrap_or(1e9), b.y, b.id)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        v.into_iter().map(|x| x.2).collect::<Vec<_>>()
    };
    (order("Inport"), order("Outport"))
}

/// Number of (input, output) ports.
pub fn ports(b: &Block) -> (usize, usize) {
    if crate::physical::is_part(&b.kind) {
        return crate::physical::signals_of(&b.kind);
    }
    match b.kind.as_str() {
        "Constant" | "Step" | "Ramp" | "Sine" | "Pulse" | "Clock" | "Table" | "FromFile" | "Noise" | "BandNoise" | "Inport" => (0, 1),
        "Sum" => (param(b, "signs").chars().filter(|c| *c == '+' || *c == '-').count().clamp(1, 32), 1),
        "Product" => (param(b, "ops").chars().filter(|c| *c == '*' || *c == '/').count().clamp(1, 32), 1),
        "Divide" | "Lookup2D" | "Cross" | "MatMul" => (2, 1),
        "Integrator" | "DiscreteIntegrator" => (if param(b, "reset") == "none" || param(b, "reset").is_empty() { 1 } else { 2 }, 1),
        "Square" | "Triangle" | "Chirp" | "RepSeq" | "From" => (0, 1),
        "Goto" | "Terminator" => (1, 0),
        "Note" => (0, 0),
        "MinMax" | "Fcn" | "Mux" | "BusCreator" => (count(b, "n"), 1),
        "BusSelector" => (1, param(b, "signals").split(',').filter(|s| !s.trim().is_empty()).count().clamp(1, 32)),
        "Demux" => (1, count(b, "n")),
        "Switch" => (3, 1),
        "Scope" | "ToFile" | "ToPlot" => (count(b, "n"), 0),
        "XY" => (2, 0),
        "ArmView" => (1, 0),
        "RobotView" => (if param(b, "object") == "yes" { 2 } else { 1 }, 0),
        "RobotArm2" => (1, 3),
        "RobotArm" => (if param(b, "ext") == "yes" { 2 } else { 1 }, 4),
        "Payload" => (3, 3),
        "RigidBody6DOF" => (2, 6),
        "Atmosphere" => (1, 4),
        "Gravity" => (2, 1),
        "AirData" => (5, 5),
        "Aerodynamics" => (6, 2),
        "Propeller" => (3, 3),
        "Wind" => (2, 1),
        "IMU" => (3, 3),
        "GPS" | "AirDataSensor" => (2, 2),
        "Waypoints" => (1, 3),
        "AircraftView" => (2, 0),
        "TaskScheduler" => (if param(b, "wait") == "yes" { 1 } else { 0 }, 2),
        "ArmTrajectory" => (0, 3),
        "ArmController" => (5, 1),
        "ArmIK" | "ArmIKN" | "ArmGravity" => (1, 1),
        "ArmControllerN" => (5, 1),
        "ArmInvDyn" => (3, 1),
        "JointDrive" => (2, 2),
        "ToolPath" => (0, 2),
        "Display" | "Outport" => (1, 0),
        "Subsystem" => b.sub.as_ref().map_or((0, 0), |s| {
            let (i, o) = sub_ports(s);
            (i.len(), o.len())
        }),
        "DCMotor" => (2, 3),
        "PMSM" => (3, 5),
        "DCSepEx" | "SyncField" => (3, 5),
        "DCShunt" | "DCCompound" => (2, 5),
        "InductionSC" | "InductionDC" => (2, if has_rfe(b) { 5 } else { 4 }),
        "DCSeries" | "PMSM3" | "SynRM" => (2, 4),
        "InductionWR" => (3, if has_rfe(b) { 6 } else { 5 }),
        "BLDC" => (2, 5),
        "Stepper" => (3, 5),
        "ThreePhase" => (0, 1),
        "Inverter" => (if param(b, "td").trim().parse::<f64>().is_ok_and(|v| v > 0.0) { 3 } else { 2 }, 1),
        "Park" | "InvPark" => (2, 1),
        "Encoder" => (1, 2),
        "SRM" => (2, 4),
        "DCLink" | "InverterDC" => (2, if b.kind == "DCLink" { 2 } else { 1 }),
        "InverterLoss" => (2, 3),
        "ThermalNetwork" => (1, 1),
        _ => (1, 1),
    }
}

/// Port labels, shown beside the ports when a block has named ones.
pub fn port_names(b: &Block) -> (Vec<String>, Vec<String>) {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    match b.kind.as_str() {
        "TorqueSource" => (s(&["τ"]), vec![]),
        "SpeedSource" => (s(&["ω"]), vec![]),
        "RotSensor" => (vec![], s(&["ω", "φ"])),
        "TorqueSensor" => (vec![], s(&["τ"])),
        "ForceSource" => (s(&["F"]), vec![]),
        "VelocitySource" => (s(&["v"]), vec![]),
        "PosSensor" => (vec![], s(&["v", "x"])),
        "ForceSensor" => (vec![], s(&["F"])),
        "VoltageSource" => (s(&["v"]), vec![]),
        "CurrentSource" => (s(&["i"]), vec![]),
        "IdealSwitch" => (s(&["on"]), vec![]),
        "VoltageSensor" => (vec![], s(&["v"])),
        "CurrentSensor" => (vec![], s(&["i"])),
        "TempSource" => (s(&["T"]), vec![]),
        "Valve" => (s(&["opening"]), vec![]),
        "PressureSensor" => (vec![], s(&["p"])),
        "FlowSensor" => (vec![], s(&["q"])),
        "Cylinder" => (vec![], s(&["x"])),
        "PMSMdq" => (vec![], s(&["i_d", "i_q"])),
        "JointFlange" => (s(&["q̇"]), s(&["τ"])),
        "HeatFlowSource" => (s(&["Q"]), vec![]),
        "TempSensor" => (vec![], s(&["T"])),
        "HeatFlowSensor" => (vec![], s(&["Q"])),
        "DCMotor" => (s(&["V", "T_L"]), s(&["ω", "i", "θ"])),
        "PMSM" => (s(&["v_d", "v_q", "T_L"]), s(&["ω", "i_d", "i_q", "T_e", "θ"])),
        "DCSepEx" => (s(&["V_a", "V_f", "T_L"]), s(&["ω", "i_a", "i_f", "T_e", "θ"])),
        "DCShunt" | "DCCompound" => (s(&["V", "T_L"]), s(&["ω", "i_a", "i_f", "T_e", "θ"])),
        "DCSeries" => (s(&["V", "T_L"]), s(&["ω", "i", "T_e", "θ"])),
        "InductionSC" | "InductionDC" | "PMSM3" | "SynRM" => (s(&["v_abc", "T_L"]), s(&["ω", "T_e", "i_abc", "θ", "P_fe"])),
        "InductionWR" => (s(&["v_abc", "vr_abc", "T_L"]), s(&["ω", "T_e", "i_abc", "θ", "ir_abc", "P_fe"])),
        "SyncField" => (s(&["v_abc", "v_f", "T_L"]), s(&["ω", "T_e", "i_abc", "i_f", "θ"])),
        "BLDC" => (s(&["V", "T_L"]), s(&["ω", "i", "T_e", "θ", "hall"])),
        "Stepper" => (s(&["v_A", "v_B", "T_L"]), s(&["ω", "T_e", "θ", "i_A", "i_B"])),
        "Inverter" => (s(&["m_abc", "V_dc", "i_abc"]), s(&["v_abc"])),
        "Park" | "InvPark" => (s(&["", "θ"]), vec![]),
        "Encoder" => (vec![], s(&["θ_m", "ω_m"])),
        "SRM" => (s(&["v_abc", "T_L"]), s(&["ω", "T_e", "i_abc", "θ"])),
        "DCLink" => (s(&["V_s", "i_load"]), s(&["V_dc", "i_s"])),
        "InverterLoss" => (s(&["i_abc", "V_dc"]), s(&["P_cond", "P_sw", "P_loss"])),
        "RobotArm2" => (s(&["τ"]), s(&["q", "q̇", "tip"])),
        "RobotArm" => (s(&["τ", "F_tool"]), s(&["q", "q̇", "tool", "v_tool"])),
        "Payload" => (s(&["tool", "v_tool", "grip"]), s(&["p", "F_tool", "held"])),
        "RigidBody6DOF" => (s(&["F", "M"]), s(&["x_e", "v_e", "φθψ", "v_b", "ω", "h"])),
        "Atmosphere" => (s(&["h"]), s(&["T", "p", "ρ", "a"])),
        "Gravity" => (s(&["φθψ", "h"]), s(&["F_g"])),
        "AirData" => (s(&["v_b", "φθψ", "wind", "ρ", "a"]), s(&["V", "α", "β", "q̄", "Mach"])),
        "Aerodynamics" => (s(&["V", "α", "β", "q̄", "ω", "δ"]), s(&["F_a", "M_a"])),
        "Propeller" => (s(&["throttle", "V", "ρ"]), s(&["T", "Q", "rpm"])),
        "Wind" => (s(&["V", "noise"]), s(&["wind"])),
        "IMU" => (s(&["ω", "φθψ", "F"]), s(&["ω_m", "φθψ_m", "a_m"])),
        "GPS" => (s(&["x_e", "v_e"]), s(&["x_m", "v_m"])),
        "AirDataSensor" => (s(&["V", "h"]), s(&["V_m", "h_m"])),
        "Waypoints" => (s(&["x_e"]), s(&["targets", "leg", "to go"])),
        "AircraftView" => (s(&["x_e", "φθψ"]), vec![]),
        "TaskScheduler" => (s(&["go"]), s(&["values", "step"])),
        "ArmTrajectory" => (vec![], s(&["q_ref", "q̇_ref", "q̈_ref"])),
        "ArmController" => (s(&["q_ref", "q̇_ref", "q̈_ref", "q", "q̇"]), s(&["τ"])),
        "ArmIK" => (s(&["tip"]), s(&["q"])),
        "ArmIKN" => (s(&["pose"]), s(&["q"])),
        "ArmControllerN" => (s(&["q_ref", "q̇_ref", "q̈_ref", "q", "q̇"]), s(&["τ"])),
        "ArmGravity" => (s(&["q"]), s(&["g(q)"])),
        "ArmInvDyn" => (s(&["q", "q̇", "q̈"]), s(&["τ"])),
        "JointDrive" => (s(&["V", "q̇"]), s(&["τ", "i"])),
        "ToolPath" => (vec![], s(&["p", "v"])),
        "ArmView" => (s(&["q"]), vec![]),
        "RobotView" => (s(&["q", "object"]), vec![]),
        "ThermalNetwork" => (s(&["P"]), s(&["T"])),
        "InverterDC" => (s(&["m_abc", "i_abc"]), vec![]),
        "Subsystem" => {
            let Some(sd) = &b.sub else { return (vec![], vec![]) };
            let (i, o) = sub_ports(sd);
            let nm = |ids: Vec<u32>| ids.iter().map(|id| sd.block(*id).map(|b| b.name.clone()).unwrap_or_default()).collect();
            (nm(i), nm(o))
        }
        "Switch" => (s(&["", "u2", ""]), vec![]),
        "BusSelector" => (vec![], param(b, "signals").split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()),
        "BusCreator" => (param(b, "names").split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(), vec![]),
        "Integrator" | "DiscreteIntegrator" if ports(b).0 == 2 => (s(&["", "reset"]), vec![]),
        _ => (vec![], vec![]),
    }
}

/// Where the ports sit on the canvas: inputs on the left (right when flipped), outputs opposite.
/// Where a part's physical ports are: on the left and right edges of a part without signal
/// ports (flipped: swapped), along the bottom edge of one with signal ports.
pub fn phys_xy(b: &Block) -> Vec<(f64, f64)> {
    let Some(spec) = crate::physical::ports_of(&b.kind) else { return vec![] };
    let n = spec.len();
    let (ni, no) = ports(b);
    if ni + no > 0 {
        return (0..n).map(|i| ((b.x + b.w * (i as f64 + 0.5) / n as f64).round(), b.y + b.h)).collect();
    }
    // Heat ports (losses to a thermal network) sit on the bottom edge; the others split between
    // the left and right sides.
    let side: Vec<usize> = (0..n).filter(|i| spec[*i].0 != "heat").collect();
    let ns = side.len();
    let (l, r) = if b.flip { (b.x + b.w, b.x) } else { (b.x, b.x + b.w) };
    let left = ns.div_ceil(2);
    let col = |k: usize, i: usize| (b.y + b.h * (i as f64 + 0.5) / k as f64).round();
    (0..n).map(|i| match side.iter().position(|s| *s == i) {
        Some(k) if k < left => (l, col(left, k)),
        Some(k) => (r, col(ns - left, k - left)),
        None => ((b.x + b.w / 2.0).round(), b.y + b.h),
    }).collect()
}

pub fn port_xy(b: &Block) -> (Vec<(f64, f64)>, Vec<(f64, f64)>) {
    let (ni, no) = ports(b);
    let col = |k: usize, x: f64| -> Vec<(f64, f64)> {
        (0..k).map(|i| (x, (b.y + b.h * (i as f64 + 0.5) / k as f64).round())).collect()
    };
    let (l, r) = (b.x, b.x + b.w);
    if b.flip {
        (col(ni, r), col(no, l))
    } else {
        (col(ni, l), col(no, r))
    }
}

/// A short text shown on the block (its key parameter).
pub fn label(b: &Block) -> String {
    let p = |k: &str| param(b, k);
    if let Some(m) = &b.mask {
        return m.icon.clone();
    }
    match b.kind.as_str() {
        "Constant" => p("value"),
        "PyBlock" => match p("ts").trim() {
            "" | "0" => "f(t, u)".into(),
            ts => format!("f(t, u) · {ts} s"),
        },
        "Gain" => p("k"),
        "Sum" => p("signs"),
        "Product" => p("ops"),
        "Cross" => "a × b".into(),
        "MatMul" => "A·B".into(),
        "Fcn" => p("expr"),
        "TransferFcn" => format!("{}\n{}", p("num"), p("den")),
        "ZPK" => format!("{}·({})\n({})", p("k"), p("zeros"), p("poles")),
        "Saturation" => format!("[{}, {}]", p("lower"), p("upper")),
        "Delay" => format!("e^(−{}s)", p("delay")),
        "Inport" | "Outport" => p("port"),
        "MinMax" => p("fn"),
        "PID" => format!("P {} · I {} · D {}", p("P"), p("I"), p("D")),
        "Integrator" => "1/s".into(),
        "Derivative" => "du/dt".into(),
        "ZOH" => format!("ZOH {}", p("ts")),
        "UnitDelay" => "1/z".into(),
        "DiscreteTF" => format!("{}\n{}", p("num"), p("den")),
        "DiscreteSS" => "x[k+1]".into(),
        "DiscreteIntegrator" => "K·Ts/(z−1)".into(),
        "DiscretePID" => format!("P {} · I {} · D {}", p("P"), p("I"), p("D")),
        "RateTransition" => format!("→ {} s", p("ts")),
        "Goto" => format!("[{}]", p("tag")),
        "From" => format!("[{}]", p("tag")),
        "Step" => format!("{} → {}", p("initial"), p("final")),
        "Table" | "Lookup1D" => "f(x)".into(),
        "FromFile" | "ToFile" => p("file"),
        "ThreePhase" => format!("{} V {} Hz", p("Vll"), p("f")),
        "PWM" => format!("{} Hz", p("fc")),
        "Clarke" => "abc→αβ".into(),
        "InvClarke" => "αβ→abc".into(),
        "Park" => "αβ→dq".into(),
        "InvPark" => "dq→αβ".into(),
        "RigidBody6DOF" => "6 DOF".into(),
        "Atmosphere" => match p("dT").trim() {
            "" | "0" => "ISA".into(),
            d => format!("ISA {}{d} K", if d.starts_with('-') { "" } else { "+" }),
        },
        "Gravity" => "m·g".into(),
        "AirData" => "air data".into(),
        "Aerodynamics" => "CL · CD · Cm".into(),
        "Propeller" => p("Pmax").trim().parse::<f64>().map_or("engine".into(), |w| format!("{} kW", w / 1000.0)),
        "Actuator" => format!("ωn {}", p("wn")),
        "Wind" => if p("sigma").trim() == "[0 0 0]" { "wind".into() } else { "Dryden".into() },
        "IMU" | "GPS" => format!("{} Hz", p("ts").trim().parse::<f64>().map_or("?".into(), |t| format!("{}", (1.0 / t * 10.0).round() / 10.0))),
        "AirDataSensor" => "pitot · static".into(),
        "Waypoints" => "waypoints".into(),
        "AircraftView" => "3D".into(),
        _ => String::new(),
    }
}
