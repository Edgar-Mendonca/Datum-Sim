# datum-sim for Python

Open, change, run and sweep Datum Sim models from Python and get the results as NumPy arrays.

```bash
pip install "git+https://github.com/Edgar-Mendonca/Datum-Sim#subdirectory=py"
```

```python
import datum_sim as ds
m = ds.open("motor.dsim")          # or ds.example("dcmotor")
m.set(Kp=120)                       # model variables
m.set_param("PID", "D", 5)          # a block parameter, by name or path ("Motor/Gain")
r = m.run(stop=5)                   # results
print(r.names, r.final(r.names[0]))
for value, r in m.sweep("Kp", [50, 100, 150]):
    print(value, r.final(r.names[0]))
```

Run a study file (0.8.1): its cases, each with its own overrides, stop time and start, exactly as `datum-sim-cli study` runs them:

```python
st = ds.Study("motor.dstudy").run()       # or .run(case="load step")
st.cases                                    # names in file order
st["load step"]["Speed"]                    # a case's Results
st.notes["load step"], st.errors            # where it started; cases that could not run
st.passed, st.failures                      # every check passed? the ones that did not (0.8.2)
ds.Study("motor.dstudy").run(save_baseline=True)   # save these runs as the baseline (0.8.3)
ds.Study("motor.dstudy").run(bundle="motor.dbundle") # one file another engineer can rerun (0.8.4)
ds.Study("motor.dbundle").run().rerun["same"]        # the recorded verdict again?
ds.Study("motor.dstudy").run(report="report.html")   # the report page (0.8.6)
ds.Study("example:pmsm-shaft").run().passed          # a built-in example study
```

Build a model from code (0.6.4), then save it and open it in the app:

```python
m = ds.new()
m.add("Step", "F", time=0, final=1)
m.add("TransferFcn", "Plant", num=[1], den=[1, 2, 1])   # lists become vectors
m.add("Scope")
m.connect("F", "Plant").connect("Plant", "Scope")       # first output → first free input
m.connect("Plant", "Sum:2")                             # ports by number from 1, or by label ("Motor:ω")
m.link("Inertia", "Spring:a")                           # physical ports (rotational, electrical …)
m.kinds("pid")                                          # block types and their parameters
m.save("built.dsim")
```

In the app's Python console (Model › Python Console), `model` is the open model and has the same methods: what you build appears on the diagram, and Undo takes it back.

It uses the `datum-sim-cli` program installed with the app (found through DATUM_SIM_CLI, the PATH or the app's folder).
