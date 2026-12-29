"""Writes the shared plant-snapshot test files (docs/exchange/dplant.md). Run from anywhere:
python docs/exchange/fixtures/make.py. Both apps test against the files it writes."""
import copy
import hashlib
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))


def canonical(v, top=True):
    if isinstance(v, dict):
        keys = sorted(k for k in v if not (top and k == "hash"))
        return "{" + ",".join(json.dumps(k, ensure_ascii=False) + ":" + canonical(v[k], False) for k in keys) + "}"
    if isinstance(v, list):
        return "[" + ",".join(canonical(x, False) for x in v) + "]"
    return json.dumps(v, ensure_ascii=False)


def seal(p):
    p["hash"] = hashlib.sha256(canonical(p).encode("utf-8")).hexdigest()
    return p


def plant(loops, rev=3):
    return {"format": "datum-plant", "version": 1, "hash": "",
            "source": {"app": "Datum Schema", "app_version": "0.12.4", "project_uid": "prj-7c1e2a90", "project_name": "Test plant",
                       "revision": rev, "written": "2026-12-29T12:00:00Z"},
            "loops": loops}


def inst(uid, tag, letters, role, rng=None):
    return {"uid": uid, "tag": tag, "letters": letters, "role": role, "range": rng}


def rng(lo, hi, unit, basis=None, frm="datasheet"):
    return {"lo": lo, "hi": hi, "unit": unit, "basis": basis, "from": frm}


flow = {"uid": "lp-101", "key": "FIC-101", "measured": "flow", "action": "reverse",
        "valve": {"fail": "closed", "position": None, "from": "drawing"},
        "instruments": [inst("ob-11", "FT-101", "FT", "transmitter", rng(0, 50, "m³/h", "volumetric")),
                        inst("ob-12", "FIC-101", "FIC", "controller"),
                        inst("ob-13", "FV-101", "FV", "final_element")]}

# Unit-prefixed tags with a leading zero, and the same number in another unit (SCH-01).
level = {"uid": "lp-730", "key": "730-L-0101", "measured": "level", "action": "direct",
         "valve": {"fail": "open", "position": "outlet", "from": "drawing"},
         "instruments": [inst("ob-21", "730-LT-0101", "LT", "transmitter", rng(0, 2.5, "m")),
                         inst("ob-22", "730-LIC-0101", "LIC", "controller"),
                         inst("ob-23", "730-LV-0101", "LV", "final_element")]}
level2 = {"uid": "lp-740", "key": "740-L-0101", "measured": "level", "action": "reverse",
          "valve": {"fail": "closed", "position": "inlet", "from": "drawing"},
          "instruments": [inst("ob-31", "740-LT-0101", "LT", "transmitter", rng(0, 100, "%")),
                          inst("ob-32", "740-LIC-0101", "LIC", "controller"),
                          inst("ob-33", "740-LV-0101", "LV", "final_element")]}

# What a drawing often leaves out: no action, no valve position, no range, no valve at all.
unknowns = {"uid": "lp-201", "key": "LIC-201", "measured": "level", "action": None, "valve": None,
            "instruments": [inst("ob-41", "LT-201", "LT", "transmitter"), inst("ob-42", "LIC-201", "LIC", "controller")]}

files = {
    "flow-loop.dplant": seal(plant([flow])),
    "level-prefixed.dplant": seal(plant([level, level2])),
    "unknowns.dplant": seal(plant([unknowns])),
}
# Revision 4 of the same plant: the same ids, with the valve moved to the inlet (reverse action),
# the controller re-tagged, the transmitter re-ranged and an indicator added (Sim 0.9.15 compares).
r4 = copy.deepcopy(level)
r4["action"] = "reverse"
r4["valve"]["position"] = "inlet"
r4["instruments"][1]["tag"] = "730-LIC-0101A"
r4["instruments"][0]["range"]["hi"] = 3
r4["instruments"].append(inst("ob-29", "730-LI-0102", "LI", "indicator"))
files["level-prefixed-r4.dplant"] = seal(plant([r4, level2], rev=4))
bad = copy.deepcopy(files["flow-loop.dplant"])
bad["loops"][0]["instruments"][0]["range"]["hi"] = 60
files["bad-hash.dplant"] = bad
f = copy.deepcopy(flow)
f["instruments"][1]["gain"] = 2
files["bad-field.dplant"] = seal(plant([f]))
f = copy.deepcopy(flow)
f["instruments"][2]["uid"] = "ob-11"
files["bad-ids.dplant"] = seal(plant([f]))
f = copy.deepcopy(flow)
f["instruments"][0]["range"] = rng(50, 0, "m³/h", "volumetric")
files["bad-range.dplant"] = seal(plant([f]))

# A proposal back to Schema (docs/exchange/dproposal.md): tuning for 730-LIC-0101, made from
# revision 3 (stale against revision 4).
lp = files["level-prefixed.dplant"]
files["tuning.dproposal"] = seal({"format": "datum-proposal", "version": 1, "hash": "",
    "source": {"app": "Datum Sim", "app_version": "0.9.16", "written": "2026-12-29T12:00:00Z", "model": "730-L-0101 (draft)"},
    "plant": {"project_uid": lp["source"]["project_uid"], "revision": lp["source"]["revision"], "hash": lp["hash"]},
    "items": [{"loop_uid": "lp-730", "key": "730-L-0101", "target_uid": "ob-22", "tag": "730-LIC-0101", "kind": "tuning",
               "values": [{"name": "Kp", "value": 1.5, "unit": ""}, {"name": "Ti", "value": 240.0, "unit": "s"}],
               "basis": "PI tuning from the Datum Sim model '730-L-0101 (draft)'. The process values Tvalve, Tmeas are still the draft's typical values, not the plant's."}]})

for name, p in files.items():
    with open(os.path.join(HERE, name), "w", encoding="utf-8", newline="\n") as fh:
        json.dump(p, fh, ensure_ascii=False, indent=2)
        fh.write("\n")
print(len(files), "files written")
