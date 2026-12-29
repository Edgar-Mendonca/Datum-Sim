//! Units of model variables (0.9.11): read a unit such as "N·m/A" or "kg·m²" as SI dimensions,
//! work out the dimension of each variable's expression from the variables it uses, and report a
//! clash: an expression whose dimension differs from its variable's unit, or a sum of unlike
//! quantities. A unit the reader does not know, or an expression of a plain number with a unit
//! (a value written as a number), is not checked: only certain clashes are reported.

use crate::expr::{parse, Node};
use crate::model::Model;
use std::collections::BTreeMap;

/// Exponents of m, kg, s, A, K (angles are plain numbers).
pub type Dim = [f64; 5];
const ONE: Dim = [0.0; 5];

fn base(sym: &str) -> Option<Dim> {
    Some(match sym {
        "m" => [1.0, 0.0, 0.0, 0.0, 0.0],
        "g" => [0.0, 1.0, 0.0, 0.0, 0.0],
        "s" | "min" | "h" => [0.0, 0.0, 1.0, 0.0, 0.0],
        "A" => [0.0, 0.0, 0.0, 1.0, 0.0],
        "K" | "°C" | "degC" => [0.0, 0.0, 0.0, 0.0, 1.0],
        "rad" | "deg" | "°" | "rev" | "rpm" | "1" | "%" | "" | "steps" | "step" | "pu" => ONE,
        "N" => [1.0, 1.0, -2.0, 0.0, 0.0],
        "J" => [2.0, 1.0, -2.0, 0.0, 0.0],
        "W" => [2.0, 1.0, -3.0, 0.0, 0.0],
        "V" => [2.0, 1.0, -3.0, -1.0, 0.0],
        "Ω" | "ohm" => [2.0, 1.0, -3.0, -2.0, 0.0],
        "H" => [2.0, 1.0, -2.0, -2.0, 0.0],
        "F" => [-2.0, -1.0, 4.0, 2.0, 0.0],
        "Wb" => [2.0, 1.0, -2.0, -1.0, 0.0],
        "T" => [0.0, 1.0, -2.0, -1.0, 0.0],
        "Pa" | "bar" => [-1.0, 1.0, -2.0, 0.0, 0.0],
        "Hz" => [0.0, 0.0, -1.0, 0.0, 0.0],
        "C" => [0.0, 0.0, 1.0, 1.0, 0.0],
        "L" | "l" => [3.0, 0.0, 0.0, 0.0, 0.0],
        _ => return None,
    })
}

/// One symbol with an optional SI prefix ("mm", "kV", "µF"; "kg" is a kilogram).
fn symbol(s: &str) -> Option<Dim> {
    if let Some(d) = base(s) {
        return Some(d);
    }
    let mut cs = s.chars();
    let p = cs.next()?;
    let rest: String = cs.collect();
    if "kMGmµunpc".contains(p) && !rest.is_empty() {
        return base(&rest);
    }
    None
}

fn sup(c: char) -> Option<char> {
    Some(match c {
        '⁰' => '0', '¹' => '1', '²' => '2', '³' => '3', '⁴' => '4', '⁵' => '5', '⁻' => '-', '½' => 'h',
        _ => return None,
    })
}

/// A unit's dimension, or None if any part of it is not known.
pub fn dim(unit: &str) -> Option<Dim> {
    let u = unit.trim();
    if u.is_empty() {
        return None;
    }
    let mut d = ONE;
    let mut sign = 1.0;
    // Split into factors: '·', '*', ' ' multiply; '/' divides what follows.
    let mut tok = String::new();
    let mut parts: Vec<(f64, String)> = vec![];
    for c in u.chars() {
        match c {
            '·' | '*' | ' ' | '/' => {
                if !tok.is_empty() {
                    parts.push((sign, std::mem::take(&mut tok)));
                }
                if c == '/' {
                    sign = -1.0;
                }
            }
            _ => tok.push(c),
        }
    }
    if !tok.is_empty() {
        parts.push((sign, tok));
    }
    for (sg, p) in parts {
        // An exponent: "m^2.5", "m²", "s⁻¹".
        let (sym, e) = if let Some((a, b)) = p.split_once('^') {
            (a.to_string(), b.trim_matches(|c| c == '(' || c == ')').parse::<f64>().ok()?)
        } else {
            let k = p.find(|c: char| sup(c).is_some()).unwrap_or(p.len());
            let (a, b) = p.split_at(k);
            let e = if b.is_empty() {
                1.0
            } else {
                let t: String = b.chars().filter_map(sup).collect();
                if t == "h" { 0.5 } else { t.parse::<f64>().ok()? }
            };
            (a.to_string(), e)
        };
        if sym == "1" {
            continue;
        }
        let s = symbol(&sym)?;
        for i in 0..5 {
            d[i] += sg * e * s[i];
        }
    }
    Some(d)
}

/// A dimension in words, from SI base units: "kg·m²·s⁻²".
pub fn words(d: &Dim) -> String {
    let names = ["m", "kg", "s", "A", "K"];
    let parts: Vec<String> = (0..5).filter(|i| d[*i].abs() > 1e-9).map(|i| if (d[i] - 1.0).abs() < 1e-9 { names[i].to_string() } else { format!("{}^{}", names[i], crate::checks::num(d[i])) }).collect();
    if parts.is_empty() { "a plain number".into() } else { parts.join("·") }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Q {
    /// A known dimension.
    D(Dim),
    /// A plain number written in the expression (it may stand for a value with a unit).
    Lit,
    /// Unknown (a variable without a unit, an unknown function).
    Any,
}

fn same(a: &Dim, b: &Dim) -> bool {
    (0..5).all(|i| (a[i] - b[i]).abs() < 1e-9)
}

/// The dimension of an expression from its variables' dimensions, with the first sum of unlike
/// quantities found (as text).
fn infer(n: &Node, vars: &BTreeMap<String, Dim>, clash: &mut Option<String>) -> Q {
    match n {
        Node::Num(_) => Q::Lit,
        Node::Var(v) => vars.get(v).map(|d| Q::D(*d)).unwrap_or(Q::Any),
        Node::Slot(_) | Node::Matrix(_) | Node::Cmp(..) => Q::Any,
        Node::Neg(a) => infer(a, vars, clash),
        Node::Bin(op, a, b) => {
            let (x, y) = (infer(a, vars, clash), infer(b, vars, clash));
            match op {
                '+' | '-' => match (x, y) {
                    (Q::D(p), Q::D(q)) => {
                        if !same(&p, &q) && clash.is_none() {
                            *clash = Some(format!("it adds {} to {}", words(&p), words(&q)));
                        }
                        Q::D(p)
                    }
                    (Q::D(p), Q::Lit) | (Q::Lit, Q::D(p)) => Q::D(p),
                    (Q::Lit, Q::Lit) => Q::Lit,
                    _ => Q::Any,
                },
                '*' | '/' => match (x, y) {
                    (Q::D(p), Q::D(q)) => Q::D(std::array::from_fn(|i| if *op == '*' { p[i] + q[i] } else { p[i] - q[i] })),
                    (Q::D(p), Q::Lit) => Q::D(p),
                    (Q::Lit, Q::D(q)) => Q::D(if *op == '*' { q } else { q.map(|v| -v) }),
                    (Q::Lit, Q::Lit) => Q::Lit,
                    _ => Q::Any,
                },
                '^' => match (x, &**b) {
                    (Q::D(p), Node::Num(e)) => Q::D(p.map(|v| v * e)),
                    (Q::Lit, _) => Q::Lit,
                    (Q::D(p), _) if same(&p, &ONE) => Q::D(ONE),
                    _ => Q::Any,
                },
                _ => Q::Any,
            }
        }
        Node::Call(f, args) => {
            let a: Vec<Q> = args.iter().map(|x| infer(x, vars, clash)).collect();
            match (f.as_str(), a.first()) {
                ("sqrt", Some(Q::D(p))) => Q::D(p.map(|v| v / 2.0)),
                ("abs" | "min" | "max", Some(q)) => *q,
                ("sin" | "cos" | "tan" | "exp" | "log" | "ln" | "log10" | "atan" | "asin" | "acos" | "tanh" | "atan2", _) => Q::D(ONE),
                (_, Some(Q::Lit)) => Q::Lit,
                _ => Q::Any,
            }
        }
    }
}

/// Unit clashes among a model's variables: (variable, message). Only certain ones (see the top).
pub fn clashes(m: &Model) -> Vec<(String, String)> {
    let mut known: BTreeMap<String, Dim> = BTreeMap::new();
    for v in &m.vars {
        if let Some(d) = dim(&v.unit) {
            known.insert(v.name.clone(), d);
        }
    }
    let mut out = vec![];
    for v in &m.vars {
        let Ok(n) = parse(&v.expr) else { continue };
        let mut clash = None;
        let q = infer(&n, &known, &mut clash);
        if let Some(c) = clash {
            out.push((v.name.clone(), format!("{} = {}: {c}", v.name, v.expr)));
            continue;
        }
        if let (Q::D(got), Some(want)) = (q, known.get(&v.name)) {
            if !same(&got, want) && !same(&got, &ONE) {
                out.push((v.name.clone(), format!("{} = {} gives {}, but {}'s unit {} is {}", v.name, v.expr, words(&got), v.name, v.unit, words(want))));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_are_read() {
        assert!(same(&dim("N·m/A").unwrap(), &dim("Wb").unwrap()));
        assert!(same(&dim("N·s/m").unwrap(), &dim("kg/s").unwrap()));
        assert!(same(&dim("kg·m²").unwrap(), &dim("kg*m^2").unwrap()));
        assert!(same(&dim("V·s/rad").unwrap(), &dim("Wb").unwrap()));
        assert!(same(&dim("1/s").unwrap(), &dim("Hz").unwrap()));
        assert!(same(&dim("mH").unwrap(), &dim("H").unwrap()) && same(&dim("µF").unwrap(), &dim("F").unwrap()) && same(&dim("kg").unwrap(), &[0.0, 1.0, 0.0, 0.0, 0.0]));
        assert!(same(&dim("m^2.5/s").unwrap(), &[2.5, 0.0, -1.0, 0.0, 0.0]));
        assert!(dim("furlong").is_none() && dim("").is_none());
    }

    /// A model whose formulas agree with their units has no clash; one that adds a speed to a
    /// current, or gives a damping in the wrong unit, has; a value written as a number with a
    /// unit (Kt = 0.6, Vpk = 400*sqrt(2/3)) is not taken for a clash. No example has a clash.
    #[test]
    fn clashes_are_found_and_only_those() {
        let mut m = crate::examples::get("msd").unwrap();
        assert!(clashes(&m).is_empty(), "{:?}", clashes(&m));
        let v = |n: &str, e: &str, u: &str| crate::model::Var { name: n.into(), expr: e.into(), unit: u.into(), ..Default::default() };
        m.vars.push(v("w", "3", "rad/s"));
        m.vars.push(v("i", "2", "A"));
        m.vars.push(v("bad", "w + i", ""));
        m.vars.push(v("cc", "k*m", "N·s/m"));
        m.vars.push(v("ok", "sqrt(k/m)", "rad/s"));
        m.vars.push(v("Kt", "1.5*4*0.4", "N·m/A"));
        let c = clashes(&m);
        assert_eq!(c.len(), 2, "{c:?}");
        assert!(c[0].1.contains("adds") && c[1].1.contains("cc = k*m gives") && c[1].1.contains("but cc's unit N·s/m"), "{c:?}");
        for e in crate::examples::list() {
            let m = crate::examples::get(e.id).unwrap();
            assert!(clashes(&m).is_empty(), "{}: {:?}", e.id, clashes(&m));
        }
    }
}
