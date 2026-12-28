"""Build the reference cases' models (0.9.7). Each case is a folder with model.dsim (built here,
with the Python API) and case.dstudy (written by hand: the closed-form answers as checks with
their tolerances). Run from the repository root after building the command line:

    python docs/reference/make.py

Then run every case: python docs/reference/run.py (or datum-sim-cli study FOLDER/case.dstudy)."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "py"))
import datum_sim as ds  # noqa: E402


def build(folder, blocks, wires=(), links=(), stop=10.0, name=""):
    m = ds.new()
    for kind, n, params in blocks:
        m.add(kind, n, **params)
    for a, b in links:
        m.link(a, b)
    for a, b in wires:
        m.connect(a, b)
    m.settings(stop=stop)
    os.makedirs(os.path.join(HERE, folder), exist_ok=True)
    m.save(os.path.join(HERE, folder, "model.dsim"))
    print("built", folder)


# 1. A first-order lag 1/(τs + 1) with τ = 2 s, a unit step at 0.
build("first-order", [("Step", "Step", {"time": 0, "initial": 0, "final": 1}),
                      ("TransferFcn", "Lag", {"num": "[1]", "den": "[2 1]"}),
                      ("Scope", "Output", {})],
      wires=[("Step", "Lag"), ("Lag", "Output")], stop=20)

# 2. A discrete integrator of 1, sampled every 0.1 s (forward Euler).
build("discrete-integrator", [("Constant", "One", {"value": 1}),
                              ("DiscreteIntegrator", "Sum", {"ts": 0.1}),
                              ("Scope", "Output", {})],
      wires=[("One", "Sum"), ("Sum", "Output")], stop=1)

# 3. An RC circuit: 10 V through 1 kΩ into 1 mF (τ = 1 s).
build("rc-circuit", [("DCVoltage", "V", {"V": 10}), ("Resistor", "R", {"R": 1000}),
                     ("Capacitor", "C", {"C": 1e-3}), ("Ground", "G", {}),
                     ("VoltageSensor", "Vc", {}), ("Scope", "Output", {})],
      links=[("V:p", "R:p"), ("R:n", "C:p"), ("C:n", "G"), ("V:n", "G"), ("Vc:p", "C:p"), ("Vc:n", "G")],
      wires=[("Vc", "Output")], stop=10)

# 4. A heat capacity of 1000 J/K heated by 50 W, losing heat through 2 W/K to 20 °C (τ = 500 s).
build("thermal-rc", [("Constant", "P", {"value": 50}), ("HeatFlowSource", "Heater", {}),
                     ("HeatCapacity", "Body", {"C": 1000, "T0": 20}), ("Conduction", "Loss", {"G": 2}),
                     ("FixedTemp", "Ambient", {"T": 20}), ("TempSensor", "T", {}), ("Scope", "Output", {})],
      links=[("Heater", "Body"), ("Body", "Loss:a"), ("Loss:b", "Ambient"), ("T", "Body")],
      wires=[("P", "Heater"), ("T", "Output")], stop=5000)

# 5. An inertia of 0.5 kg·m² driven by 2 N·m against a damper of 0.1 N·m·s/rad (τ = 5 s).
build("spin-up", [("Constant", "Torque", {"value": 2}), ("TorqueSource", "Drive", {}),
                  ("RotInertia", "J", {"J": 0.5}), ("RotDamper", "D", {"d": 0.1}),
                  ("RotFixed", "Frame", {}), ("RotSensor", "W", {}), ("Scope", "Output", {})],
      links=[("Drive:a", "J"), ("Drive:b", "Frame"), ("J", "D:a"), ("D:b", "Frame"), ("W", "J")],
      wires=[("Torque", "Drive"), ("W", "Output")], stop=50)
