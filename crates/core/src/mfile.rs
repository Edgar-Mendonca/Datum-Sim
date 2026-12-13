//! Parameter files (.m) read into model variables (0.6.9, made exact in 0.6.10). The file is read,
//! never run: only plain assignments become variables (`J = 0.01;`, `wn = 2*pi*50;`,
//! `A = [0 1; -k/m -c/m];`, `motor.R = 1.2;` as `motor_R`). Each is evaluated in file order, as the
//! file would run, and the model keeps the **value** (`wn = 314.159…`), so reordering or later
//! assignments cannot change what a variable means. Operators mean what they mean in the file
//! (0.7.9): `.*` `./` `.^` element by element, `*` `/` `^` as matrix operations, `'` a transpose,
//! `a:b` and `a:s:b` ranges. Octave's `#` comments and `endif`-style closers are understood.
//! A `%` or `#` comment on the line becomes the variable's note, and a unit in square brackets at the start
//! of that comment (`% [kg·m²] rotor inertia`) its unit. Anything else (control flow and every line
//! inside it, function calls the engine does not have, text, commands) is listed with its line
//! number and why, and nothing from it is imported.

use crate::expr::{self, Mat};
use crate::model::Var;
use serde::Serialize;
use std::collections::BTreeMap;

/// One variable read: the line it was set on, the variable (its value as `expr`) and the formula
/// the file wrote.
#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub line: usize,
    pub var: Var,
    pub formula: String,
}

/// What a parameter file gave.
#[derive(Debug, Default, Serialize)]
pub struct Read {
    /// The variables, in file order (a name assigned twice keeps its last value and line).
    pub items: Vec<Item>,
    /// Lines not read: (line number, the text, why).
    pub skipped: Vec<(usize, String, String)>,
}

/// One statement: its first line, its text without comments, and the comment on it.
struct Stmt {
    line: usize,
    code: String,
    comment: String,
}

/// Words that open a block closed by `end`: nothing inside such a block is read.
const OPENERS: &[&str] = &["if", "for", "parfor", "while", "switch", "function", "try", "spmd", "do", "unwind_protect"];
/// Words that close such a block: `end`, and Octave's own closers (0.7.9).
const CLOSERS: &[&str] = &["end", "endif", "endfor", "endparfor", "endwhile", "endswitch", "endfunction", "end_try_catch", "endspmd", "until", "end_unwind_protect"];
/// Other control words, skipped where they stand.
const KEYWORDS: &[&str] = &["elseif", "else", "end", "endif", "endfor", "endwhile", "endswitch", "endfunction", "until", "unwind_protect_cleanup", "case", "otherwise", "return", "break", "continue", "catch", "global", "persistent"];

/// Split the text into statements: `%` comments removed (outside text in quotes), `...` joins
/// lines, `;` and `,` end a statement only outside brackets.
fn statements(text: &str) -> Vec<Stmt> {
    let mut out: Vec<Stmt> = vec![];
    let (mut code, mut comment, mut depth, mut start) = (String::new(), String::new(), 0i32, 1usize);
    fn push(out: &mut Vec<Stmt>, code: &mut String, comment: &mut String, line: usize) {
        if !code.trim().is_empty() {
            // Runs of spaces become one (lines joined by ... or inside brackets).
            let c = code.split_whitespace().collect::<Vec<_>>().join(" ");
            out.push(Stmt { line, code: c, comment: comment.trim().to_string() });
        }
        code.clear();
        comment.clear();
    }
    let mut in_block = false;
    for (i, raw) in text.lines().enumerate() {
        let n = i + 1;
        let t = raw.trim();
        // Block comments %{ … %} are skipped whole.
        if t == "%{" {
            in_block = true;
            continue;
        }
        if in_block {
            if t == "%}" {
                in_block = false;
            }
            continue;
        }
        if code.trim().is_empty() {
            start = n;
        }
        let mut cont = false;
        let mut quote: Option<char> = None;
        let chars: Vec<char> = raw.chars().collect();
        let mut k = 0;
        while k < chars.len() {
            let c = chars[k];
            if let Some(q) = quote {
                code.push(c);
                if c == q {
                    quote = None;
                }
            } else if c == '%' || c == '#' {
                let rest: String = chars[k + 1..].iter().collect();
                if !comment.is_empty() {
                    comment.push(' ');
                }
                comment.push_str(rest.trim());
                break;
            } else if c == '.' && chars.get(k + 1) == Some(&'.') && chars.get(k + 2) == Some(&'.') {
                cont = true;
                break;
            } else if c == '"' || (c == '\'' && !code.trim_end().ends_with(|p: char| p.is_alphanumeric() || p == ')' || p == ']' || p == '.' || p == '_')) {
                // A quote opens text unless it follows a value (then it is a transpose).
                quote = Some(c);
                code.push(c);
            } else {
                match c {
                    '[' | '(' | '{' => depth += 1,
                    ']' | ')' | '}' => depth -= 1,
                    _ => {}
                }
                if (c == ';' || c == ',') && depth <= 0 {
                    push(&mut out, &mut code, &mut comment, start);
                    start = n;
                    // A comment after `x = 1; % note` belongs to x: keep it for the statement just pushed.
                    let rest: String = chars[k + 1..].iter().collect();
                    if let Some(p) = rest.find(['%', '#']) {
                        if rest[..p].trim().is_empty() {
                            if let Some(last) = out.last_mut() {
                                if last.comment.is_empty() {
                                    last.comment = rest[p + 1..].trim().to_string();
                                }
                            }
                            break;
                        }
                    }
                } else {
                    code.push(c);
                }
            }
            k += 1;
        }
        if cont || depth > 0 {
            // `...` or an open bracket: the statement goes on, rows of a matrix end with `;`.
            if depth > 0 && !cont {
                code.push_str("; ");
            } else {
                code.push(' ');
            }
            continue;
        }
        push(&mut out, &mut code, &mut comment, start);
    }
    push(&mut out, &mut code, &mut comment, start);
    out
}

/// The expression ready for `expr::eval_m` (which reads `^`, `/`, `'` and `:` as the file means
/// them): struct fields become names. Text in quotes is refused; a quote after a value is a transpose.
fn translate(e: &str) -> Result<String, String> {
    let cs: Vec<char> = e.chars().collect();
    let text = cs.iter().enumerate().any(|(i, &c)| c == '"' || (c == '\'' && !(i > 0 && (cs[i - 1].is_alphanumeric() || matches!(cs[i - 1], ')' | ']' | '.' | '_' | '\'')))));
    if text {
        return Err("text, not a number".into());
    }
    if e.contains('{') || e.contains('@') {
        return Err("a cell array or a function handle".into());
    }
    let s = e;
    // Struct fields read as name_field (motor.R → motor_R); a dot between letters only.
    let mut out = String::new();
    let cs: Vec<char> = s.chars().collect();
    for (i, &c) in cs.iter().enumerate() {
        let prev = i.checked_sub(1).map(|j| cs[j]);
        let next = cs.get(i + 1).copied();
        if c == '.' && prev.is_some_and(|p| p.is_alphanumeric() || p == '_') && next.is_some_and(|n| n.is_alphabetic() || n == '_')
            && !prev.is_some_and(|p| p.is_ascii_digit() && !out.chars().rev().take_while(|c: &char| c.is_alphanumeric() || *c == '_').any(|c| c.is_alphabetic()))
        {
            out.push('_');
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

fn is_name(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') && s.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// A unit in square brackets at the start of the comment: ("kg·m²", "rotor inertia").
fn unit_of(comment: &str) -> (String, String) {
    let c = comment.trim();
    if let Some(rest) = c.strip_prefix('[') {
        if let Some(p) = rest.find(']') {
            return (rest[..p].trim().to_string(), rest[p + 1..].trim().trim_start_matches(['-', ':', ',']).trim().to_string());
        }
    }
    (String::new(), c.to_string())
}

/// A value as the engine writes it back: the shortest text that reads as the same number.
pub fn literal(m: &Mat) -> String {
    let num = |x: f64| {
        let a = x.abs();
        if a != 0.0 && !(1e-4..1e15).contains(&a) { format!("{x:e}") } else { format!("{x}") }
    };
    if m.is_scalar() {
        return num(m.d[0]);
    }
    let rows: Vec<String> = (0..m.r).map(|i| (0..m.c).map(|j| num(m.at(i, j))).collect::<Vec<_>>().join(" ")).collect();
    format!("[{}]", rows.join("; "))
}

/// Read a parameter file. `known` holds the model's own variables, so lines may use them.
pub fn read(text: &str, known: &BTreeMap<String, Mat>) -> Read {
    let mut r = Read::default();
    let mut env = known.clone();
    // Open blocks: (the word that opened it, its line).
    let mut open: Vec<(String, usize)> = vec![];
    for s in statements(text) {
        let skip = |r: &mut Read, why: &str| r.skipped.push((s.line, s.code.clone(), why.to_string()));
        let first = s.code.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or("");
        if OPENERS.contains(&first) {
            skip(&mut r, &match open.last() {
                Some((w, l)) => format!("inside the {w} block from line {l}: not read"),
                None => format!("the {first} block is not read (the file is never run); nothing inside it is imported"),
            });
            open.push((first.to_string(), s.line));
            continue;
        }
        if CLOSERS.contains(&first) && !open.is_empty() {
            let (w, l) = open.pop().unwrap();
            skip(&mut r, &format!("end of the {w} block from line {l}"));
            continue;
        }
        if let Some((w, l)) = open.last() {
            skip(&mut r, &format!("inside the {w} block from line {l}: not read"));
            continue;
        }
        if KEYWORDS.contains(&first) {
            skip(&mut r, "control flow is not read (the file is never run)");
            continue;
        }
        let Some(eq) = s.code.find('=').filter(|&p| !s.code[p + 1..].starts_with('=') && !matches!(s.code[..p].chars().last(), Some('<' | '>' | '~' | '='))) else {
            skip(&mut r, "not an assignment");
            continue;
        };
        let lhs = s.code[..eq].trim();
        let rhs = s.code[eq + 1..].trim();
        let name = lhs.replace('.', "_");
        if !is_name(&name) || lhs.contains("..") {
            skip(&mut r, if lhs.starts_with('[') { "several outputs come from a function call" } else { "only a plain name can be assigned" });
            continue;
        }
        if rhs.is_empty() {
            skip(&mut r, "no value");
            continue;
        }
        let e = match translate(rhs) {
            Ok(e) => e,
            Err(why) => {
                skip(&mut r, &why);
                continue;
            }
        };
        match expr::eval_m(&e, &|n| env.get(n).cloned()) {
            Ok(v) if v.d.iter().any(|x| !x.is_finite()) => skip(&mut r, "the value is not a finite number"),
            Ok(v) => {
                let (unit, note) = unit_of(&s.comment);
                let value = literal(&v);
                env.insert(name.clone(), v);
                r.items.retain(|x| x.var.name != name);
                r.items.push(Item { line: s.line, var: Var { name, expr: value, unit, note, ..Default::default() }, formula: e });
            }
            Err(why) => skip(&mut r, &format!("cannot be read: {why}")),
        }
    }
    r
}

/// What an import does to one variable.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Change {
    Added,
    Changed,
    Same,
}

/// The model's variables after an import: a name already in the model takes the file's value
/// (and its unit and note when the file gives them); new names are added at the end. Also says,
/// for each variable read, what it was before (None if new) and whether its value, unit or note
/// changed.
pub fn merge(old: &[Var], new: &[Var]) -> (Vec<Var>, Vec<(Option<Var>, Change)>) {
    let mut vars = old.to_vec();
    let mut what = vec![];
    for n in new {
        match vars.iter_mut().find(|v| v.name == n.name) {
            Some(v) => {
                let before = v.clone();
                v.expr = n.expr.clone();
                if !n.unit.is_empty() {
                    v.unit = n.unit.clone();
                }
                if !n.note.is_empty() {
                    v.note = n.note.clone();
                }
                let c = if (&v.expr, &v.unit, &v.note) != (&before.expr, &before.unit, &before.note) { Change::Changed } else { Change::Same };
                what.push((Some(before), c));
            }
            None => {
                vars.push(n.clone());
                what.push((None, Change::Added));
            }
        }
    }
    (vars, what)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get<'a>(r: &'a Read, n: &str) -> &'a Item {
        r.items.iter().find(|v| v.var.name == n).unwrap_or_else(|| panic!("{n}: {:?}", r.items.iter().map(|v| &v.var.name).collect::<Vec<_>>()))
    }
    fn why(r: &Read, line: usize) -> String {
        r.skipped.iter().find(|s| s.0 == line).map(|s| s.2.clone()).unwrap_or_else(|| panic!("line {line} not reported: {:?}", r.skipped))
    }
    fn num(r: &Read, n: &str) -> Mat {
        expr::eval(&get(r, n).var.expr, &|_| None).unwrap()
    }

    /// Every supported form, and the unsupported lines reported with their line numbers.
    #[test]
    fn reads_plain_assignments() {
        let text = "% Motor parameters\n\
            clear; clc\n\
            J = 0.01;            % [kg*m^2] rotor inertia\n\
            b = 1e-4             % viscous friction\n\
            wn = 2*pi*50;\n\
            Kp = 2; Ki = 10;\n\
            A = [0 1; ...\n\
                 -wn^2 -2*0.7*wn];\n\
            B = [0\n\
                 1];\n\
            motor.R = 1.2;  % armature\n\
            P = motor.R .* 2 .^ 2;\n\
            name = 'motor 1';\n\
            if Kp > 1\n\
              Kp = 3;\n\
            end\n\
            K = place(A, B, [-1 -2]);\n\
            Kp = 4;\n\
            %{\n\
            x = 99;\n\
            %}\n\
            g = Kmissing * 2;\n\
            tiny = 1e-20; big = 2.5e20;\n";
        let mut known = BTreeMap::new();
        known.insert("m".to_string(), Mat::scalar(1.0));
        let r = read(text, &known);
        assert_eq!(get(&r, "J").var.expr, "0.01");
        assert_eq!((get(&r, "J").var.unit.as_str(), get(&r, "J").var.note.as_str()), ("kg*m^2", "rotor inertia"));
        assert_eq!(get(&r, "b").var.note, "viscous friction");
        // The value is kept, the formula reported.
        assert_eq!(get(&r, "wn").formula, "2*pi*50");
        assert!((num(&r, "wn").d[0] - 100.0 * std::f64::consts::PI).abs() < 1e-12);
        assert_eq!((get(&r, "Kp").var.expr.as_str(), get(&r, "Kp").line), ("4", 18), "the last assignment wins (the one inside if is not read)");
        let a = num(&r, "A");
        assert_eq!((a.r, a.c), (2, 2));
        assert!((a.d[2] + (100.0 * std::f64::consts::PI).powi(2)).abs() < 1e-6);
        assert_eq!(get(&r, "B").var.expr, "[0; 1]");
        assert_eq!((get(&r, "motor_R").var.expr.as_str(), get(&r, "motor_R").var.note.as_str()), ("1.2", "armature"));
        assert!((num(&r, "P").d[0] - 4.8).abs() < 1e-12);
        assert_eq!((get(&r, "tiny").var.expr.as_str(), get(&r, "big").var.expr.as_str()), ("1e-20", "2.5e20"));
        assert!(!r.items.iter().any(|v| ["x", "name", "K", "g"].contains(&v.var.name.as_str())));
        assert_eq!(why(&r, 2), "not an assignment"); // clear; clc
        assert!(why(&r, 13).contains("text"));
        assert!(why(&r, 14).contains("if block"));
        assert!(why(&r, 15).contains("inside the if block from line 14"));
        assert!(why(&r, 17).contains("unknown function"), "{}", why(&r, 17));
        assert!(why(&r, 22).contains("Kmissing"), "{}", why(&r, 22));
        assert_eq!(r.skipped.iter().filter(|s| s.0 == 2).count(), 2, "clear and clc are two statements");
    }

    /// The depth study of 0.7.7: bare `^` and `/` on matrices mean the matrix power and right
    /// division; Octave's closers end a block; `#` comments keep their unit; transposes and ranges.
    #[test]
    fn matrix_meanings_and_octave() {
        let r = read("A = [1 2; 3 4]; B = [5 6; 7 8];\nC = A.*B;\nP = A^2;\nE = A/B;\nM = A*B;\nQ = A.^2;\nD = A./B;\nI = A^-1;\nH = 2^3^2;\nN = -2^2;\n", &BTreeMap::new());
        assert!(r.skipped.is_empty(), "{:?}", r.skipped);
        let v = |n: &str| num(&r, n).d;
        assert_eq!(v("C"), [5.0, 12.0, 21.0, 32.0]);
        assert_eq!(v("P"), [7.0, 10.0, 15.0, 22.0]);
        assert_eq!(v("M"), [19.0, 22.0, 43.0, 50.0]);
        assert_eq!(v("Q"), [1.0, 4.0, 9.0, 16.0]);
        assert_eq!(v("D"), [0.2, 2.0 / 6.0, 3.0 / 7.0, 0.5]);
        for (x, y) in v("E").iter().zip([3.0, -2.0, 2.0, -1.0]) {
            assert!((x - y).abs() < 1e-12, "A/B: {:?}", v("E"));
        }
        for (x, y) in v("I").iter().zip([-2.0, 1.0, 1.5, -0.5]) {
            assert!((x - y).abs() < 1e-12, "A^-1: {:?}", v("I"));
        }
        assert_eq!((v("H"), v("N")), (vec![64.0], vec![-4.0]), "powers go left to right and bind tighter than a sign");
        // Refused with the line and why, never a wrong value.
        let r = read("A = [1 2; 3 4];\nS = [1 2; 2 4];\nX = A^0.5;\nY = A/S;\nZ = [1 2 3]^2;\nW = A/[1 2 3];\n", &BTreeMap::new());
        assert_eq!(r.items.len(), 2);
        assert_eq!(why(&r, 3), "cannot be read: a matrix to a power that is not a whole number is not supported");
        assert_eq!(why(&r, 4), "cannot be read: the matrix divided by is singular or badly conditioned");
        assert!(why(&r, 5).contains("only square") && why(&r, 6).contains("only square"));
        // Octave: closers, # comments with units, ** and !=; transposes and ranges.
        let r = read("# Octave style\nif true\n  x = 1;\nendif\nk = 40; # [N/m] spring\ny = 2**3;\nz = 1:0.5:3;\nv = [1, 2, 3]';\nu = [1 2; 3 4].';\nd = 5:-2:0;\ns = 'text';\ndo\n  q = 1;\nuntil q > 0\nlast = k;\n", &BTreeMap::new());
        let names: Vec<&str> = r.items.iter().map(|i| i.var.name.as_str()).collect();
        assert_eq!(names, ["k", "y", "z", "v", "u", "d", "last"]);
        assert_eq!((get(&r, "k").var.unit.as_str(), get(&r, "k").var.note.as_str()), ("N/m", "spring"));
        assert_eq!(num(&r, "z").d, [1.0, 1.5, 2.0, 2.5, 3.0]);
        assert_eq!((num(&r, "v").r, num(&r, "v").c), (3, 1));
        assert_eq!(num(&r, "u").d, [1.0, 3.0, 2.0, 4.0]);
        assert_eq!(num(&r, "d").d, [5.0, 3.0, 1.0]);
        assert_eq!(why(&r, 11), "text, not a number");
        assert!(why(&r, 13).starts_with("inside the do block"));
    }

    /// The four cases of the 0.6.9 technical study: each gives what the file means, or a skip.
    #[test]
    fn study_cases() {
        let none = BTreeMap::new();
        // 1. Element-wise multiply stays element-wise.
        let r = read("A=[1 2;3 4]; B=[5 6;7 8]; C=A.*B; D=A*B; E=A./B; F=A.^2;", &none);
        assert_eq!(get(&r, "C").var.expr, "[5 12; 21 32]");
        assert_eq!(get(&r, "D").var.expr, "[19 22; 43 50]", "* is still the matrix product");
        assert_eq!(get(&r, "E").var.expr, format!("[0.2 {}; {} 0.5]", 2.0 / 6.0, 3.0 / 7.0));
        assert_eq!(get(&r, "F").var.expr, "[1 4; 9 16]");
        // 2. Nothing inside a false branch (or any block) gets in, however deep.
        let r = read("if false\nx=37;\nend\nfor i = 1:3\n  while 1\n    y = 2;\n  end\n  z = 3;\nend\nw = 1;\n", &none);
        assert_eq!(r.items.iter().map(|v| v.var.name.as_str()).collect::<Vec<_>>(), ["w"]);
        assert_eq!(r.skipped.iter().map(|s| s.0).collect::<Vec<_>>(), [1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert!(why(&r, 8).contains("for block from line 4"));
        // A function file: nothing after `function` is read.
        let r = read("function p = params()\np.k = 2;\n", &none);
        assert!(r.items.is_empty());
        // 3. Sequential meaning: b keeps the value a had when b was set.
        let r = read("a=2; b=a; a=3;", &none);
        assert_eq!((get(&r, "a").var.expr.as_str(), get(&r, "b").var.expr.as_str()), ("3", "2"));
        // 4. A change of unit or note alone is a change.
        let old = vec![Var { name: "J".into(), expr: "1".into(), unit: "kg".into(), note: "old".into(), ..Default::default() }];
        let r = read("J=1; % [kg*m^2] new", &none);
        let new: Vec<Var> = r.items.iter().map(|i| i.var.clone()).collect();
        let (v, what) = merge(&old, &new);
        assert_eq!(what[0].1, Change::Changed);
        assert_eq!((v[0].unit.as_str(), v[0].note.as_str()), ("kg*m^2", "new"));
        let (_, what) = merge(&v, &new);
        assert_eq!(what[0].1, Change::Same, "importing the same file again changes nothing");
    }

    #[test]
    fn merge_updates_and_adds() {
        let old = vec![Var { name: "J".into(), expr: "1".into(), unit: "kg".into(), ..Default::default() }];
        let new = vec![Var { name: "J".into(), expr: "2".into(), ..Default::default() }, Var { name: "b".into(), expr: "3".into(), ..Default::default() }];
        let (v, what) = merge(&old, &new);
        assert_eq!(what.iter().map(|w| w.1).collect::<Vec<_>>(), [Change::Changed, Change::Added]);
        assert_eq!(what[0].0.as_ref().unwrap().expr, "1");
        assert_eq!((v[0].expr.as_str(), v[0].unit.as_str(), v[1].name.as_str()), ("2", "kg", "b"));
    }
}
