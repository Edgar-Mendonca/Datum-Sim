// The register of planned features (0.2.2, the pattern of Datum Mesh): every feature not built yet,
// on the ribbon tab it will live on, with the release that brings it and the dialog it will have.
// When a feature is built, its entry leaves this list and its real button takes the place.
// Keep it in step with docs/ROADMAP.md.

export type PField =
  | { k: "num"; l: string; v?: string; u?: string }
  | { k: "choice"; l: string; o: string[] }
  | { k: "check"; l: string; on?: boolean }
  | { k: "text"; l: string; v?: string }
  | { k: "pick"; l: string; what: string }
  | { k: "table"; l: string; cols: string[]; rows?: string[][] };

export interface Feat { id: string; label: string; icon: string; tab: string; group: string; v: string; what: string; fields: PField[] }

const f = (id: string, tab: string, group: string, v: string, label: string, icon: string, what: string, fields: PField[] = []): Feat => ({ id, label, icon, tab, group, v, what, fields });

export const FEATS: Feat[] = [
  // ---- Stage A: control design (0.2.x → 0.3.0)

  // ---- Stage B: drives and modules (0.3.x → 0.4.0)

  // ---- Stage R: robotics (0.4.x → 0.5.0), before physical components

  // ---- Stage C: physical components (0.4.x → 0.5.0)

  // ---- Stage S: scripting, the Datum way (0.6.x → 0.7.0)

  // ---- Stage FL: flight (0.7.x → 0.8.0), then Drive Study (0.8.x → 0.9.0), then stage U: easy to find your way (0.9.x → 0.10.0). The road to 1.0: docs/PLAN-roadmap.md

  // ---- Stage K: core blocks complete (0.10.x → 0.11.0)
  f("logic", "model", "Signals", "0.10.1", "Logic Blocks", "sub", "AND, OR, NOT, comparisons, bit operations, edge detection and counters."),
  f("condsub", "model", "Signals", "0.10.2", "Enabled and Triggered", "sub", "Subsystems that run only when enabled or triggered, with held or reset outputs."),
  f("sigedit", "model", "Signals", "0.10.5", "Signal Editor", "plot", "Draw a test signal by hand and use it as a source."),
  f("dash", "simulate", "Dashboard", "0.10.6", "Dashboard Controls", "run", "Knobs, sliders, switches, lamps and gauges on the diagram, live while the model runs."),

  // ---- Stage L: logic (0.11.x → 0.12.0)
  f("chart", "model", "Logic", "0.11.1", "State Machine", "sub", "States, transitions and actions drawn as a chart."),
  f("ttable", "model", "Logic", "0.11.3", "Truth Table", "sub", "Decisions written as a table of conditions and actions."),

  // ---- Stage V: diagnostics and reference cases (0.12.x → 0.13.0)
  f("mcheck", "simulate", "Check", "0.12.2", "Model Check", "specs", "Find unconnected ports, unit clashes, rate problems and loops before a run, with a click to each."),

  // ---- Stage SP: signal processing (0.13.x → 0.14.0)
  f("spec", "analyze", "Signal Processing", "0.13.1", "Spectrum Analyser", "plot", "The spectrum of a signal while the model runs: FFT and power spectra with windows."),
  f("filt", "analyze", "Signal Processing", "0.13.2", "Filter Designer", "specs", "Design FIR and IIR filters and place them as blocks."),

  // ---- Stage CE: control and estimation (0.14.x → 0.15.0)
  f("fre", "analyze", "Estimation", "0.14.1", "Frequency Response from Simulation", "plot", "Measure a Bode plot by exciting the running model, for models that cannot be linearised."),
  f("kalman", "analyze", "Estimation", "0.14.2", "Kalman Filters", "specs", "Linear, extended and unscented Kalman filters and observers as blocks."),
  f("mpc", "analyze", "Estimation", "0.14.4", "Model Predictive Control", "specs", "A controller that plans ahead with a model, within limits."),
  f("sysid", "analyze", "Estimation", "0.14.5", "System Identification", "plot", "Fit transfer functions and state-space models to measured data."),

  // ---- Stage D: exchange (0.15.x → 0.16.0)
  f("fmuimp", "model", "Exchange", "0.15.1", "FMU Import", "import", "Run another tool's FMU as a block."),
  f("fmuexp", "results", "Exchange", "0.15.2", "FMU Export", "export", "Export the model as an FMU (co-simulation) to run inside other tools."),
  f("hdf5", "results", "Export", "0.15.3", "MAT and HDF5", "export", "Save results as MAT or HDF5 files."),
  f("ssp", "model", "Exchange", "0.15.4", "SSP", "import", "Systems of FMUs and their parameters, in and out (system structure and parameterisation)."),
  f("modelica", "model", "Exchange", "0.15.5", "Modelica", "import", "Modelica models through an external compiler."),

  // ---- Modules: power and energy (0.16.x), vehicle (0.17.x), multibody (0.18.x), fluids and thermal (0.19.x)
  f("battery", "modules", "Power", "0.16.1", "Batteries", "motor", "Cells and packs: equivalent circuits, state of charge, heat and ageing."),
  f("grid", "modules", "Power", "0.16.3", "Power Grids", "motor", "Three-phase sources, lines, transformers, loads, breakers and faults; grid-tied inverters, PV and wind."),
  f("vehicle", "modules", "Vehicle", "0.17.1", "Vehicle", "motor", "Vehicles on drive cycles: drivelines, tyres, a driver model, electric and hybrid reference vehicles."),
  f("multibody", "modules", "Mechanics", "0.18.1", "Multibody", "solver", "3-D bodies and joints for any mechanism, with contact and a 3D view."),
  f("drone", "modules", "Mechanics", "0.18.4", "Drone", "solver", "A quadrotor drone with its controller."),
  f("r-arc", "modules", "Robotics", "0.18.5", "Arc Tool Paths", "solver", "Tool paths along arcs and with orientation changes."),
  f("fluids", "modules", "Fluids", "0.19.2", "Fluids and Thermal", "motor", "Cooling loops, gases, pneumatics, moist air and heat exchangers."),

  // ---- Stage E: studies (0.20.x → 0.21.0)
  f("mc", "simulate", "Studies", "0.20.1", "Monte Carlo", "sweep", "Run many times with parameters drawn from distributions; spread of the results."),
  f("sensi", "simulate", "Studies", "0.20.1", "Sensitivity", "specs", "Which parameters change a result most."),
  f("optim", "simulate", "Studies", "0.20.2", "Optimise and Fit", "plot", "Find parameters that meet goals, or that make the model match measured data."),
  f("report", "results", "Export", "0.20.4", "Report", "report", "The model, its runs and its plots in one printable report."),

  // ---- Stage F: speed and scale (0.21.x → 0.22.0)
  f("fast", "simulate", "Solver", "0.21.1", "Fast Mode", "run", "A compiled run mode for big models."),
  f("modelref", "model", "Signals", "0.21.2", "Model References", "sub", "Use another model file as a block, and libraries linked to their source."),
  f("variants", "model", "Signals", "0.21.3", "Variants", "sub", "Switchable subsystems, and a comparison of two model files."),

  // ---- Stage X: open up (0.22.x → 0.23.0), then later
  f("eqn", "model", "Blocks", "0.22.1", "Custom Parts", "sub", "Write a new physical part as equations."),
  f("os", "view", "Reach", "0.22.3", "Linux and macOS", "info", "Installers for Linux and macOS."),
  f("bench", "modules", "Hardware", "later", "Hardware Bench", "run", "Connect the model to real controllers and sensors, with the planned Datum bench app."),
];

/** The planned features for a ribbon tab. */
export const planned = (_a: unknown, q: { tab?: string }) => FEATS.filter(x => !q.tab || x.tab === q.tab);
