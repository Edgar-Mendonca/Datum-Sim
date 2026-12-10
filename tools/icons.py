"""Datum Sim's coloured icons, in the family style: line drawings in the ink colour with one or
two colours from the family palette (as Datum Mesh, Flow and Plot). Writes icons.svg (a sprite of
<symbol id="i-…">) into ui/index.html, the one place the window takes its icons from.
Edit an icon here, then run: python tools/icons.py
With --sheet it also writes icons.html (a contact sheet, light and dark) into the current folder."""
import os, re

import sys
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.getcwd()
INK = "currentColor"
B, BF = "#2F6FD6", "#CFE0FA"      # blue
I, IF = "#3D55C9", "#C9D0F2"      # indigo
T, TF = "#0E8C7F", "#BFE6E0"      # teal
G, GF = "#2E9D57", "#CFEBD8"      # green
R, RF = "#D64545", "#F6CACA"      # red
A, AF = "#E0A21A", "#FCE7B2"      # amber
O, OF = "#E06A1F", "#FCDCC6"      # orange (Sim's accent)
P, PF = "#8A4FC8", "#E4D5F5"      # purple

def s(d, c=INK, w=1.8, f="none", extra=""):
    return f'<path d="{d}" fill="{f}" stroke="{c}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"{extra}/>'
def fl(d, c):
    return f'<path d="{d}" fill="{c}"/>'
def circ(x, y, r, c=INK, f="none", w=1.8):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{f}" stroke="{c}" stroke-width="{w}"/>'
def dot(x, y, r, c):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{c}"/>'
def rect(x, y, w, h, c=INK, f="none", sw=1.8, rx=1.5):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="{f}" stroke="{c}" stroke-width="{sw}"/>'

ICONS = {
    # ---- file and quick access
    "save": rect(4, 3, 16, 18, B, BF) + s("M8 3v5h8V3", B) + rect(7, 13, 10, 8, INK, "#fff", 1.6, 0.5),
    "undo": s("M9 7H4V2M4 7a9 9 0 1 1 3 10", I, 2.1),
    "redo": s("M15 7h5V2M20 7a9 9 0 1 0-3 10", I, 2.1),
    "home": s("M3 11l9-7 9 7", O, 2) + s("M5 10v10h14V10", INK, 1.8, OF) + rect(10, 14, 4, 6, INK, "#fff", 1.4, 0.3),
    "new": s("M6 3h8l4 4v14H6z", INK, 1.7, "#fff") + s("M14 3v4h4", INK, 1.5) + circ(17, 17, 4.2, G, GF, 1.6) + s("M17 15v4M15 17h4", G, 1.6),
    "open": s("M3 6h6l2 2h10v11H3z", A, 1.8, AF) + s("M3 11h18", A, 1.4),
    "folder": s("M3 6h6l2 2h10v11H3z", A, 1.8, AF),
    "upd": s("M12 3v11M7 9l5 5 5-5", G, 2) + s("M4 17v3h16v-3", INK, 1.8),
    "print": rect(4, 9, 16, 8, I, IF) + s("M7 9V3h10v6", INK, 1.6) + rect(7, 14, 10, 7, INK, "#fff", 1.6, 0.5),
    "search": circ(10, 10, 6, I, BF, 2) + s("M15 15l6 6", I, 2.4),
    "copy": rect(8, 8, 12, 13, INK, "#fff", 1.6) + s("M5 16V4h11", B, 1.8),
    "paste": rect(5, 4, 14, 17, A, AF, 1.7) + rect(9, 2.5, 6, 3.5, INK, "#fff", 1.4, 1) + s("M9 11h6M9 15h6", INK, 1.4),
    "cut": circ(6, 18, 3, R, RF, 1.7) + circ(18, 18, 3, R, RF, 1.7) + s("M8 16L18 3M16 16L6 3", INK, 1.7),
    "opts": circ(12, 12, 3.2, T, TF, 1.7) + s("M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M4.9 19.1L7 17M17 7l2.1-2.1", T, 1.8) + circ(12, 12, 7, INK, "none", 1.5),
    "github": '<path d="M12 2a10 10 0 0 0-3.2 19.5c.5.1.7-.2.7-.5v-1.7c-2.8.6-3.4-1.3-3.4-1.3-.5-1.1-1.1-1.4-1.1-1.4-.9-.6.1-.6.1-.6 1 .1 1.5 1 1.5 1 .9 1.5 2.3 1.1 2.9.8.1-.6.3-1.1.6-1.3-2.2-.3-4.6-1.1-4.6-5a3.9 3.9 0 0 1 1-2.7 3.6 3.6 0 0 1 .1-2.7s.8-.3 2.7 1a9.4 9.4 0 0 1 5 0c1.9-1.3 2.7-1 2.7-1 .5 1.4.2 2.4.1 2.7a3.9 3.9 0 0 1 1 2.7c0 3.9-2.4 4.7-4.6 5 .4.3.7.9.7 1.9v2.8c0 .3.2.6.7.5A10 10 0 0 0 12 2z" fill="currentColor"/>',
    "export": s("M4 14v6h16v-6", INK, 1.8) + s("M12 15V3M7 8l5-5 5 5", G, 2),
    "import": s("M4 14v6h16v-6", INK, 1.8) + s("M12 3v12M7 10l5 5 5-5", B, 2),
    "table": rect(3, 4, 18, 16, INK, "#fff", 1.6, 1) + fl("M3.8 4.8h16.4v4.2H3.8z", BF) + s("M3 9h18M3 14h18M9 4v16M15 4v16", B, 1.3),
    "grid": "".join(dot(x, y, 1.3, T) for x in (5, 12, 19) for y in (5, 12, 19)) + s("M5 5h14v14H5z", T, 1, "none", ' stroke-dasharray="2 2"'),
    "rename": s("M4 20h16", INK, 1.6) + s("M14 4l4 4-9 9H5v-4z", A, 1.8, AF),
    "chev": s("M8 10l4 4 4-4", INK, 2),
    "al": s("M4 3v18", INK, 2) + rect(6, 6, 12, 4, B, BF, 1.6, 0.8) + rect(6, 14, 8, 4, B, BF, 1.6, 0.8),
    "ac": s("M12 3v18", INK, 1.6, "none", ' stroke-dasharray="2 2"') + rect(5, 6, 14, 4, B, BF, 1.6, 0.8) + rect(7, 14, 10, 4, B, BF, 1.6, 0.8),
    "ar": s("M20 3v18", INK, 2) + rect(6, 6, 12, 4, B, BF, 1.6, 0.8) + rect(10, 14, 8, 4, B, BF, 1.6, 0.8),
    "align": s("M4 3v18", INK, 2) + rect(6, 6, 12, 4, B, BF, 1.6, 0.8) + rect(6, 14, 8, 4, B, BF, 1.6, 0.8),
    "clear": s("M14 4l6 6-9 9H6l-3-3z", R, 1.7, RF) + s("M9 9l6 6M12 21h9", INK, 1.6),
    "report": s("M6 3h9l4 4v14H6z", INK, 1.7, "#fff") + rect(8.5, 14, 2, 4, I, IF, 1.2, 0.2) + rect(11.5, 11, 2, 7, I, IF, 1.2, 0.2) + rect(14.5, 9, 2, 9, O, OF, 1.2, 0.2),
    # ---- run
    "run": s("M7 4l13 8-13 8z", G, 1.9, GF),
    "stop": rect(6, 6, 12, 12, R, RF, 1.8, 1.5),
    "pause": rect(6, 5, 4, 14, A, AF, 1.7, 1) + rect(14, 5, 4, 14, A, AF, 1.7, 1),
    "step": s("M6 5l9 7-9 7z", B, 1.8, BF) + s("M18 5v14", B, 2.2),
    "check": s("M5 12l4 4 10-10", G, 2.2),
    "pace": circ(12, 13, 8, I, BF, 1.8) + s("M12 13l4-4M12 3v2", I, 2),
    "live": s("M3 12h4l2-6 4 12 2-6h6", R, 1.9),
    "sweep": s("M4 4v16h16", INK, 1.6) + s("M6 17c3-1 5-9 13-11M6 17c3-2 6-7 13-7M6 17c3-3 7-4 13-3", I, 1.5),
    # ---- model
    "block": rect(4, 6, 16, 12, O, OF, 1.9, 2) + s("M1 12h3M20 12h3", INK, 1.8),
    "lib": rect(3, 4, 4, 16, B, BF, 1.6, 0.6) + rect(8.5, 4, 4, 16, T, TF, 1.6, 0.6) + s("M14.5 5.5l3.8-1.2 4.2 14.6-3.8 1.1z", O, 1.6, OF),
    "wire": rect(2, 9, 5, 6, O, OF, 1.6, 1) + rect(17, 9, 5, 6, O, OF, 1.6, 1) + s("M7 12h4v-5h3v10h3", INK, 1.7) ,
    "sub": rect(3, 3, 18, 18, I, "none", 1.8, 2.5) + rect(6, 7, 5, 4, I, IF, 1.4, 0.8) + rect(13, 13, 5, 4, I, IF, 1.4, 0.8) + s("M11 9h2v6", INK, 1.3),
    "ungroup": rect(3, 3, 18, 18, INK, "none", 1.4, 2.5).replace('stroke-width="1.4"', 'stroke-width="1.4" stroke-dasharray="2.5 2"') + rect(6, 7, 5, 4, O, OF, 1.4, 0.8) + rect(13, 13, 5, 4, O, OF, 1.4, 0.8),
    "flip": s("M12 3v18", INK, 1.4, "none", ' stroke-dasharray="2 2"') + s("M9 6L3 12l6 6z", B, 1.7, BF) + s("M15 6l6 6-6 6z", O, 1.7, OF),
    "var": s("M3 7l7 10M10 7L3 17", I, 2) + s("M13 10h8M13 14h8", T, 2.2),
    "mask": rect(3, 4, 18, 16, P, PF, 1.7, 2.5) + s("M7 10h10M7 14h6", P, 1.6),
    "note": s("M5 3h10l4 4v14H5z", A, 1.7, AF) + s("M8 10h8M8 14h8M8 18h5", INK, 1.3),
    "examples": s("M3 6h6l2 2h10v11H3z", A, 1.8, AF) + s("M12 10.5l1.2 2.4 2.6.4-1.9 1.8.5 2.6-2.4-1.3-2.4 1.3.5-2.6-1.9-1.8 2.6-.4z", O, 1, OF),
    "find": circ(10, 10, 6, I, "none", 2) + s("M15 15l6 6", I, 2.4) + s("M7.5 10h5", O, 1.8),
    # ---- analyse
    "bode": s("M3 3v18h18", INK, 1.5) + s("M5 7h6c3 0 4 3 9 8", I, 1.9) + s("M5 12h5c4 0 5 4 10 6", O, 1.7, "none", ' stroke-dasharray="3 2"'),
    "specs": s("M3 3v18h18", INK, 1.5) + s("M4 17c3-12 6-12 9-9s4 2 7 2", B, 1.9) + s("M4 10h17", A, 1.2, "none", ' stroke-dasharray="2 2"'),
    "spectrum": s("M3 3v18h18", INK, 1.5) + rect(5, 9, 2.4, 11, T, TF, 1.3, 0.3) + rect(9.5, 14, 2.4, 6, T, TF, 1.3, 0.3) + rect(14, 6, 2.4, 14, O, OF, 1.3, 0.3) + rect(18.4, 16, 2.4, 4, T, TF, 1.3, 0.3),
    "solver": circ(12, 12, 9, T, TF, 1.6) + s("M7 15c2-6 3-7 5-4s3 2 5-4", T, 1.9),
    "points": s("M2 14h20", INK, 1.6) + s("M12 3a4 4 0 0 1 4 4c0 3-4 7-4 7s-4-4-4-7a4 4 0 0 1 4-4z", R, 1.6, RF) + dot(12, 7, 1.4, R),
    "loop": s("M5 12a7 7 0 0 1 12-5l2 2M19 12a7 7 0 0 1-12 5l-2-2", I, 1.9) + s("M19 4v5h-5M5 20v-5h5", O, 1.9),
    "nyquist": s("M12 3v18M3 12h18", INK, 1, "none", ' stroke-opacity=".5"') + s("M18 12c0-5-6-7-9-4s1 7 6 3", I, 1.9) + dot(9.4, 12, 1.6, R),
    "rlocus": s("M12 3v18M3 12h18", INK, 1, "none", ' stroke-opacity=".5"') + s("M6 12c0-4 3-7 6-8M6 12c0 4 3 7 6 8", B, 1.9) + s("M5 10.5l2 3M7 10.5l-2 3", R, 1.6) + circ(18, 12, 1.8, G, GF, 1.5),
    "trim": s("M12 4v16M6 20h12", INK, 1.7) + s("M4 8h16", T, 1.9) + s("M4 8l-2 6h4zM20 8l-2 6h4z", T, 1.5, TF),
    "pidtune": s("M5 4v16M12 4v16M19 4v16", INK, 1.4) + rect(3, 13, 4, 3, O, OF, 1.4, 0.8) + rect(10, 7, 4, 3, B, BF, 1.4, 0.8) + rect(17, 15, 4, 3, G, GF, 1.4, 0.8),
    "motor": circ(10, 12, 7, B, BF, 1.8) + s("M17 12h5", INK, 2.4) + s("M6.5 12h7M10 8.5v7", B, 1.6) + rect(7, 2, 6, 3, INK, "#fff", 1.3, 0.5),
    # ---- results
    "scope": rect(2.5, 4, 19, 14, INK, "#EEF3FB", 1.7, 2) + s("M5 14c2 0 2-6 4-6s2 5 4 5 2-3 4-3 2 1 2 1", O, 1.8) + s("M8 21h8", INK, 1.8),
    "results": rect(3, 3, 18, 18, INK, "#fff", 1.6, 1) + fl("M3.8 3.8h16.4v4H3.8z", GF) + s("M3 8h18M3 13h18M10 8v13", G, 1.3) + s("M13 16.5h5", INK, 1.4),
    "csv": s("M6 3h9l4 4v14H6z", INK, 1.7, "#fff") + s("M8.5 11h8M8.5 14h8M8.5 17h8M12.5 11v6", G, 1.4),
    "plot": s("M3 3v18h18", INK, 1.5) + s("M5 17l4-6 4 3 6-9", B, 1.9) + dot(9, 11, 1.6, A) + dot(13, 14, 1.6, A) + dot(19, 5, 1.6, A),
    "issues": s("M12 3l10 18H2z", A, 1.8, AF) + s("M12 9v6", INK, 2) + dot(12, 18, 1.2, INK),
    "messages": s("M4 4h16v12H9l-5 4z", I, 1.7, BF) + s("M8 9h8M8 12h5", INK, 1.4),
    "verify": s("M12 2l8 3v6c0 5-3.5 9-8 11-4.5-2-8-6-8-11V5z", G, 1.7, GF) + s("M8.5 12l2.5 2.5 4.5-5", G, 2),
    # ---- scripting
    "py": rect(2.5, 4, 19, 16, INK, "#1E2A3A", 1.6, 2) + s("M6 10l3 2.5L6 15", "#7EE0C8", 1.8) + s("M11 15.5h6", "#F2B233", 1.8),
    "script": s("M6 3h9l4 4v14H6z", INK, 1.7, "#fff") + s("M10.5 11l-2 2.5 2 2.5M13.5 11l2 2.5-2 2.5", P, 1.7),
    "fx": s("M14 4c-3 0-3 2-4 8s-1 8-4 8M7 10h7", P, 1.9) + s("M15 13l4 5M19 13l-4 5", I, 1.7),
    "setup": s("M6 3h9l4 4v14H6z", INK, 1.7, "#fff") + s("M9 17l2-2 2 1 3-5", G, 1.6) + circ(16.5, 8.5, 2, O, OF, 1.3),
    # ---- modules and domains
    "modules": s("M4 4h7v4a2 2 0 1 0 0 3v2H4zM13 4h7v9h-3a2 2 0 1 1-3 0h-1z", I, 1.6, BF) + s("M4 15h7v5H4zM13 15h7v5h-7z", O, 1.6, OF),
    "robot": s("M4 20h8", INK, 2) + s("M8 20V13l6-5 5 3", B, 2.2) + circ(8, 13, 1.8, O, OF, 1.4) + circ(14, 8, 1.8, O, OF, 1.4) + s("M19 11l2 2M19 11l1-3", INK, 1.6),
    "rot": circ(12, 12, 8, "#64748B", "#E2E8F0", 1.8) + circ(12, 12, 2.4, INK, "#fff", 1.4) + s("M12 4v3M20 12h-3M12 20v-3M4 12h3", "#64748B", 1.8),
    "trans": rect(9, 7, 10, 10, G, GF, 1.8, 1) + s("M2 12h5M5 9l2 3-2 3", INK, 1.6) + s("M2 20h20", INK, 1.2, "none", ' stroke-dasharray="2 2"'),
    "elec": s("M2 12h4l1.5-4 3 8 3-8 3 8 1.5-4h4", B, 1.9),
    "therm": s("M10 4a2 2 0 0 1 4 0v10a4 4 0 1 1-4 0z", R, 1.7, RF) + s("M12 9v8", R, 2) + dot(12, 17.5, 2.2, R),
    "hyd": s("M12 3c3 5 6 8 6 12a6 6 0 0 1-12 0c0-4 3-7 6-12z", T, 1.8, TF) + s("M9 15a3 3 0 0 0 3 3", "#fff", 1.6),
    "drive": rect(3, 5, 18, 14, I, IF, 1.7, 2) + s("M6 15l3-6 3 6 3-6 3 6", I, 1.6) + s("M3 12h-1M22 12h-1", INK, 1.6),
    "gear": circ(12, 12, 4, "#64748B", "#E2E8F0", 1.7) + s("M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M5.6 18.4l2.1-2.1M16.3 7.7l2.1-2.1", "#64748B", 2.2),
    # ---- view and help
    "model": s("M4 20V8l8-4 8 4v12M4 8l8 4 8-4M12 12v8", I, 1.8, "none"),
    "diagram": rect(2, 5, 6, 5, O, OF, 1.5, 1) + rect(16, 5, 6, 5, B, BF, 1.5, 1) + rect(9, 15, 6, 5, T, TF, 1.5, 1) + s("M8 7.5h8M19 10v7h-4M12 15V7.5", INK, 1.4),
    "zin": circ(10, 10, 6, I, "none", 2) + s("M15 15l6 6", I, 2.4) + s("M7.5 10h5M10 7.5v5", G, 1.8),
    "zout": circ(10, 10, 6, I, "none", 2) + s("M15 15l6 6", I, 2.4) + s("M7.5 10h5", R, 1.8),
    "fit": s("M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5", I, 2) + rect(8, 8, 8, 8, O, OF, 1.4, 1),
    "help": circ(12, 12, 9, I, BF, 1.7) + s("M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.8.4-1 .9-1 1.7", I, 1.9) + dot(12, 17, 1.2, I),
    "info": circ(12, 12, 9, B, BF, 1.7) + s("M12 11v6", B, 2.2) + dot(12, 7.5, 1.3, B),
    "keys": rect(2, 6, 20, 12, INK, "#fff", 1.6, 2) + "".join(rect(x, 9, 2, 2, T, TF, 1, 0.3) for x in (5, 9, 13, 17)) + rect(7, 13.5, 10, 2, T, TF, 1, 0.3),
    "where": s("M12 21s7-6 7-11a7 7 0 0 0-14 0c0 5 7 11 7 11z", R, 1.8, RF) + circ(12, 10, 2.6, R, "#fff", 1.6),
    "glossary": s("M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3z", I, 1.7, BF) + s("M5 17a3 3 0 0 1 3-3h11", I, 1.5) + s("M9 7h6", INK, 1.5),
    "tag": s("M3 12V4h8l10 10-8 8z", O, 1.7, OF) + circ(7.5, 8, 1.6, O, "#fff", 1.4),
    "bug": '<ellipse cx="12" cy="14" rx="5" ry="6.5" fill="' + RF + '" stroke="' + R + '" stroke-width="1.7"/>' + s("M12 8v12M7 13H3M21 13h-4M7.5 18l-3 2M16.5 18l3 2M8 9L5 6M16 9l3-3", R, 1.5),
    "list": s("M9 6h12M9 12h12M9 18h12", INK, 1.8) + dot(4.5, 6, 1.6, O) + dot(4.5, 12, 1.6, B) + dot(4.5, 18, 1.6, G),
    "del": s("M5 7h14M9 7V4h6v3M7 7l1 14h8l1-14", R, 2),
    "up": s("M12 19V5M6 11l6-6 6 6", G, 2),
    "down": s("M12 5v14M6 13l6 6 6-6", B, 2),
    "theme": circ(12, 12, 8, I, "none", 1.8) + fl("M12 4a8 8 0 0 1 0 16z", I),
    "planned": circ(12, 12, 8, "#94A3B8", "none", 1.7) + s("M12 7v5l3 3", "#94A3B8", 1.8),
    "roadmap": s("M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2z", T, 1.6, TF) + s("M9 4v14M15 6v14", T, 1.4),
}

# The File page's sidebar (white on the accent): the family's plain line icons, as in Datum Plot.
SIDEBAR = {
    "home": '<path d="M3 11 12 3l9 8v10h-6v-6H9v6H3z" fill="none" stroke="currentColor" stroke-width="2"/>',
    "new": '<path d="M6 2h8l5 5v15H6zM14 2v5h5" fill="none" stroke="currentColor" stroke-width="2"/>',
    "open": '<path d="M3 5h6l2 2h9v3H7l-4 10zM7 10h15l-4 10H3" fill="none" stroke="currentColor" stroke-width="2"/>',
    "save": '<path d="M4 3h13l3 3v15H4z" fill="none" stroke="currentColor" stroke-width="2"/><path d="M8 3v6h8V3M7 14h10v7H7z" fill="currentColor"/>',
    "export": '<path d="M4 15v5h16v-5M12 15V3m-5 5 5-5 5 5" fill="none" stroke="currentColor" stroke-width="2"/>',
    "print": '<path d="M6 9V3h12v6M6 18H3v-8h18v8h-3M7 14h10v7H7z" fill="none" stroke="currentColor" stroke-width="2"/>',
    "list": '<path d="M8 6h13M8 12h13M8 18h13M3 6h1M3 12h1M3 18h1" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>',
    "opts": '<circle cx="12" cy="12" r="3.5" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 2v3m0 14v3M2 12h3m14 0h3M4.9 4.9l2.1 2.1m10 10 2.1 2.1M4.9 19.1 7 17m10-10 2.1-2.1" stroke="currentColor" stroke-width="2"/>',
    "upd": '<path d="M12 3v12m-5-5 5 5 5-5M4 20h16" fill="none" stroke="currentColor" stroke-width="2.2"/>',
}


def sprite():
    out = []
    for k, v in ICONS.items():
        out.append(f'<symbol id="i-{k}" viewBox="0 0 24 24">{v}</symbol>')
    for k, v in SIDEBAR.items():
        out.append(f'<symbol id="i-bs-{k}" viewBox="0 0 24 24">{v}</symbol>')
    return "\n".join(out)

if __name__ == "__main__":
    sp = sprite()
    p = os.path.join(ROOT, "ui", "index.html")
    page = open(p, encoding="utf-8").read()
    i = page.index('<svg width="0"'); j = page.index("</svg>", i) + 6
    page = page[:i] + '<svg width="0" height="0" style="position:absolute">\n' + sp + "\n</svg>" + page[j:]
    open(p, "w", encoding="utf-8", newline="\n").write(page)
    if "--sheet" not in sys.argv:
        print(len(ICONS), "icons written to ui/index.html")
        sys.exit()
    cells = "".join(f'<div class="c"><svg><use href="#i-{k}"/></svg><span>{k}</span></div>' for k in ICONS)
    html = f'''<!doctype html><html><head><meta charset="utf-8"><style>
    @font-face {{ font-family: Plex; src: url({ROOT}/node_modules/@fontsource/ibm-plex-sans/files/ibm-plex-sans-latin-400-normal.woff2); }}
    body {{ margin: 0; padding: 28px 32px; background: #F2F3EF; color: #0C1A2B; font: 13px Plex, sans-serif; }}
    h1 {{ font: 600 20px Plex, sans-serif; margin: 0 0 4px; }} p {{ margin: 0 0 18px; color: #3B4859; }}
    .g {{ display: grid; grid-template-columns: repeat(12, 1fr); gap: 8px; }}
    .c {{ background: #fff; border: 1px solid #E6E8E5; border-radius: 6px; padding: 12px 4px 8px; display: flex; flex-direction: column; align-items: center; gap: 6px; }}
    .c svg {{ width: 32px; height: 32px; color: #24313F; }} .c span {{ font-size: 10.5px; color: #5B6878; font-family: monospace; }}
    .dark {{ background: #101823; margin-top: 18px; padding: 14px; border-radius: 8px; }} .dark .c {{ background: #16212E; border-color: #223041; }} .dark .c svg {{ color: #E6EDF5; }} .dark .c span {{ color: #8D9AAB; }}
    </style></head><body>{sp.join(["<svg style='display:none'>", "</svg>"]) if False else "<svg style='display:none'>" + sp + "</svg>"}
    <h1>Datum Sim icons</h1><p>{len(ICONS)} icons in the family style: ink lines with one or two colours from the family palette. Light theme, then dark.</p>
    <div class="g">{cells}</div><div class="dark"><div class="g">{cells}</div></div></body></html>'''
    open(os.path.join(OUT, "icons.html"), "w").write(html)
    print(len(ICONS), "icons")
