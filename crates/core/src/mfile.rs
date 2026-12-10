//! Parameter files (.m) read into model variables (0.6.9). The file is read, never run: only plain
//! assignments become variables (`J = 0.01;`, `wn = 2*pi*50;`, `A = [0 1; -k/m -c/m];`,
//! `motor.R = 1.2;` as `motor_R`). A `%` comment on the line becomes the variable's note, and a unit
//! in square brackets at the start of that comment (`% [kg·m²] rotor inertia`) its unit. Anything
//! else (control flow, function calls the engine does not have, text, commands) is listed with its
//! line number and why, and nothing from it is imported.

use crate::expr::{self, Mat};
use crate::model::Var;
use serde::Serialize;
use std::collections::BTreeMap;

/// What a parameter file gave.
#[derive(Debug, Default, Serialize)]
pub struct Read {
    /// The variables, in file order (a name assigned twice keeps the last value).
    pub vars: Vec<Var>,
    /// Lines not read: (line number, the text, why).
    pub skipped: Vec<(usize, String, String)>,
}

/// One statement: its first line, its text without comments, and the comment on it.
struct Stmt {
    line: usize,
    code: String,
    comment: String,
}

const KEYWORDS: &[&str] = &["if", "elseif", "else", "end", "for", "while", "switch", "case", "otherwise", "function", "return", "break", "continue", "try", "catch", "global", "persistent"];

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
                    if let Some(p) = rest.find('%') {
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

/// The engine's spelling of an expression: element-wise operators become the plain ones (the
/// engine's operators are element-wise already). Text in quotes and transposes are refused.
fn translate(e: &str) -> Result<String, String> {
    if e.contains('"') || e.contains('\'') {
        return Err("text or a transpose, not a number".into());
    }
    if e.contains('{') || e.contains('@') {
        return Err("a cell array or a function handle".into());
    }
    let s = e.replace(".*", "*").replace("./", "/").replace(".^", "^").replace("**", "^");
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

/// Read a parameter file. `known` holds the model's own variables, so lines may use them.
pub fn read(text: &str, known: &BTreeMap<String, Mat>) -> Read {
    let mut r = Read::default();
    let mut env = known.clone();
    for s in statements(text) {
        let skip = |r: &mut Read, why: &str| r.skipped.push((s.line, s.code.clone(), why.to_string()));
        let first = s.code.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or("");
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
        match expr::eval(&e, &|n| env.get(n).cloned()) {
            Ok(v) => {
                env.insert(name.clone(), v);
                let (unit, note) = unit_of(&s.comment);
                r.vars.retain(|x| x.name != name);
                r.vars.push(Var { name, expr: e, unit, note, ..Default::default() });
            }
            Err(why) => skip(&mut r, &format!("cannot be read: {why}")),
        }
    }
    r
}

/// The model's variables after an import: a name already in the model takes the file's value
/// (and its unit and note when the file gives them); new names are added at the end. Also says
/// how many were added and how many changed.
pub fn merge(old: &[Var], new: &[Var]) -> (Vec<Var>, usize, usize) {
    let mut vars = old.to_vec();
    let (mut added, mut changed) = (0, 0);
    for n in new {
        match vars.iter_mut().find(|v| v.name == n.name) {
            Some(v) => {
                if v.expr != n.expr {
                    changed += 1;
                }
                v.expr = n.expr.clone();
                if !n.unit.is_empty() {
                    v.unit = n.unit.clone();
                }
                if !n.note.is_empty() {
                    v.note = n.note.clone();
                }
            }
            None => {
                vars.push(n.clone());
                added += 1;
            }
        }
    }
    (vars, added, changed)
}

#[cfg(test)]
mod tests {
    use super::*;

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
            g = Kmissing * 2;\n";
        let mut known = BTreeMap::new();
        known.insert("m".to_string(), Mat::scalar(1.0));
        let r = read(text, &known);
        let get = |n: &str| r.vars.iter().find(|v| v.name == n).unwrap_or_else(|| panic!("{n}: {:?}", r.vars.iter().map(|v| &v.name).collect::<Vec<_>>()));
        assert_eq!(get("J").expr, "0.01");
        assert_eq!(get("J").unit, "kg*m^2");
        assert_eq!(get("J").note, "rotor inertia");
        assert_eq!(get("b").note, "viscous friction");
        assert_eq!(get("wn").expr, "2*pi*50");
        assert_eq!(get("Ki").expr, "10");
        assert_eq!(get("Kp").expr, "4", "the last assignment wins (the one inside if is not read)");
        assert_eq!(get("A").expr, "[0 1; -wn^2 -2*0.7*wn]");
        assert_eq!(get("B").expr, "[0; 1]");
        assert_eq!(get("motor_R").expr, "1.2");
        assert_eq!(get("motor_R").note, "armature");
        assert_eq!(get("P").expr, "motor_R * 2 ^ 2");
        // Each value evaluates in the engine to what the file means.
        let mut env = known.clone();
        for v in &r.vars {
            env.insert(v.name.clone(), expr::eval(&v.expr, &|n| env.get(n).cloned()).unwrap());
        }
        assert!((env["P"].d[0] - 4.8).abs() < 1e-12);
        let a = &env["A"];
        assert_eq!((a.r, a.c), (2, 2));
        assert!((a.d[2] + (100.0 * std::f64::consts::PI).powi(2)).abs() < 1e-6);
        assert!(!r.vars.iter().any(|v| v.name == "x" || v.name == "name" || v.name == "K" || v.name == "g"));
        let why = |line: usize| r.skipped.iter().find(|s| s.0 == line).map(|s| s.2.as_str()).unwrap_or_else(|| panic!("line {line} not reported: {:?}", r.skipped));
        assert_eq!(why(2), "not an assignment"); // clear; clc
        assert!(why(13).contains("text"));
        assert!(why(14).contains("control flow"));
        assert!(why(17).contains("unknown function"), "{}", why(17));
        assert!(why(22).contains("Kmissing"), "{}", why(22));
        assert_eq!(r.skipped.iter().filter(|s| s.0 == 2).count(), 2, "clear and clc are two statements");
    }

    #[test]
    fn merge_updates_and_adds() {
        let old = vec![Var { name: "J".into(), expr: "1".into(), unit: "kg".into(), ..Default::default() }];
        let new = vec![Var { name: "J".into(), expr: "2".into(), ..Default::default() }, Var { name: "b".into(), expr: "3".into(), ..Default::default() }];
        let (v, added, changed) = merge(&old, &new);
        assert_eq!((added, changed), (1, 1));
        assert_eq!((v[0].expr.as_str(), v[0].unit.as_str(), v[1].name.as_str()), ("2", "kg", "b"));
    }
}
