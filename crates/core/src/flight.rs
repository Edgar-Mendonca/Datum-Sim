//! The flight module (0.7.2): a rigid body with six degrees of freedom, the standard atmosphere and
//! gravity. Later releases add air data, aerodynamics, a propeller, sensors and an autopilot.
//!
//! Axes: the earth frame is north, east, down (NED), flat and not rotating; the body frame is x
//! forward, y right, z down. Attitude is a unit quaternion (q0 scalar first); the Euler angles
//! shown are roll φ, pitch θ and yaw ψ (z-y-x order).

use crate::rt::{Ctx, Pv, Rt};

/// Standard gravity, m/s².
pub const G0: f64 = 9.80665;
/// Gas constant of dry air, J/(kg·K).
pub const R_AIR: f64 = 287.05287;
/// The earth radius used to turn height into geopotential height, m.
const R_GEO: f64 = 6_356_766.0;
/// The mean earth radius for gravity that falls off with height, m.
const R_MEAN: f64 = 6_371_000.0;

/// Body-to-earth rotation matrix from a quaternion (rows of NED).
pub fn dcm(q: [f64; 4]) -> [[f64; 3]; 3] {
    let [a, b, c, d] = q;
    [
        [1.0 - 2.0 * (c * c + d * d), 2.0 * (b * c - a * d), 2.0 * (b * d + a * c)],
        [2.0 * (b * c + a * d), 1.0 - 2.0 * (b * b + d * d), 2.0 * (c * d - a * b)],
        [2.0 * (b * d - a * c), 2.0 * (c * d + a * b), 1.0 - 2.0 * (b * b + c * c)],
    ]
}

/// Roll, pitch and yaw from a quaternion.
pub fn euler(q: [f64; 4]) -> [f64; 3] {
    let [a, b, c, d] = q;
    let phi = (2.0 * (a * b + c * d)).atan2(1.0 - 2.0 * (b * b + c * c));
    let theta = (2.0 * (a * c - d * b)).clamp(-1.0, 1.0).asin();
    let psi = (2.0 * (a * d + b * c)).atan2(1.0 - 2.0 * (c * c + d * d));
    [phi, theta, psi]
}

/// The quaternion of roll, pitch and yaw.
pub fn quat(e: [f64; 3]) -> [f64; 4] {
    let (sr, cr) = (e[0] / 2.0).sin_cos();
    let (sp, cp) = (e[1] / 2.0).sin_cos();
    let (sy, cy) = (e[2] / 2.0).sin_cos();
    [cr * cp * cy + sr * sp * sy, sr * cp * cy - cr * sp * sy, cr * sp * cy + sr * cp * sy, cr * cp * sy - sr * sp * cy]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn mv(m: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2])
}

/// The standard atmosphere at a height above sea level (m): temperature (K), pressure (Pa),
/// density (kg/m³) and the speed of sound (m/s). Layers to 32 km; above that the 20–32 km layer
/// carries on, and below sea level the first layer does.
pub fn isa(z: f64, dt: f64) -> [f64; 4] {
    let h = R_GEO * z / (R_GEO + z);
    let k = G0 / R_AIR;
    let p11 = 101_325.0 * (216.65_f64 / 288.15).powf(k / 0.0065);
    let p20 = p11 * (-k * 9000.0 / 216.65).exp();
    let (t, p) = if h <= 11_000.0 {
        let t = 288.15 - 0.0065 * h;
        (t, 101_325.0 * (t / 288.15).powf(k / 0.0065))
    } else if h <= 20_000.0 {
        (216.65, p11 * (-k * (h - 11_000.0) / 216.65).exp())
    } else {
        let t = 216.65 + 0.001 * (h - 20_000.0);
        (t, p20 * (t / 216.65).powf(-k / 0.001))
    };
    let t = t + dt;
    [t, p, p / (R_AIR * t), (1.4 * R_AIR * t).sqrt()]
}

/// A rigid body with six degrees of freedom. States: position NED (3), body velocity u v w (3),
/// attitude quaternion (4), body rates p q r (3).
#[derive(Clone)]
struct Body {
    m: f64,
    j: [[f64; 3]; 3],
    ji: [[f64; 3]; 3],
    x0: [f64; 13],
}

impl Body {
    fn q(x: &[f64]) -> [f64; 4] {
        let q = [x[6], x[7], x[8], x[9]];
        let n = q.iter().map(|v| v * v).sum::<f64>().sqrt();
        if n > 0.0 { q.map(|v| v / n) } else { [1.0, 0.0, 0.0, 0.0] }
    }
}

impl Rt for Body {
    fn nx(&self) -> usize {
        13
    }
    fn init(&mut self, x: &mut [f64]) {
        x.copy_from_slice(&self.x0);
    }
    fn feed(&self) -> bool {
        false
    }
    fn out(&self, _: &Ctx, x: &[f64], _: &[f64], y: &mut [f64]) {
        let q = Body::q(x);
        let vb = [x[3], x[4], x[5]];
        let ve = mv(&dcm(q), vb);
        y[0..3].copy_from_slice(&x[0..3]);
        y[3..6].copy_from_slice(&ve);
        y[6..9].copy_from_slice(&euler(q));
        y[9..12].copy_from_slice(&vb);
        y[12..15].copy_from_slice(&x[10..13]);
        y[15] = -x[2];
    }
    fn deriv(&self, _: &Ctx, x: &[f64], u: &[f64], dx: &mut [f64]) {
        let q = [x[6], x[7], x[8], x[9]];
        let vb = [x[3], x[4], x[5]];
        let w = [x[10], x[11], x[12]];
        let f = [u[0], u[1], u[2]];
        let mo = [u[3], u[4], u[5]];
        let ve = mv(&dcm(Body::q(x)), vb);
        dx[0..3].copy_from_slice(&ve);
        let wv = cross(w, vb);
        for i in 0..3 {
            dx[3 + i] = f[i] / self.m - wv[i];
        }
        // q̇ = ½ q ⊗ (0, ω), with a pull back to unit length so the norm does not drift.
        let [a, b, c, d] = q;
        let k = 1.0 - (a * a + b * b + c * c + d * d);
        dx[6] = 0.5 * (-b * w[0] - c * w[1] - d * w[2]) + k * a;
        dx[7] = 0.5 * (a * w[0] + c * w[2] - d * w[1]) + k * b;
        dx[8] = 0.5 * (a * w[1] - b * w[2] + d * w[0]) + k * c;
        dx[9] = 0.5 * (a * w[2] + b * w[1] - c * w[0]) + k * d;
        let h = mv(&self.j, w);
        let g = cross(w, h);
        let wd = mv(&self.ji, [mo[0] - g[0], mo[1] - g[1], mo[2] - g[2]]);
        dx[10..13].copy_from_slice(&wd);
    }
    fn clone_box(&self) -> Box<dyn Rt> {
        Box::new(self.clone())
    }
}

/// The standard atmosphere at the input height.
#[derive(Clone)]
struct Atmos {
    dt: f64,
}
impl Rt for Atmos {
    fn out(&self, _: &Ctx, _: &[f64], u: &[f64], y: &mut [f64]) {
        y.copy_from_slice(&isa(u[0], self.dt));
    }
    fn clone_box(&self) -> Box<dyn Rt> {
        Box::new(self.clone())
    }
}

/// The weight of the body, in body axes, from its attitude and height.
#[derive(Clone)]
struct Gravity {
    m: f64,
    g: f64,
    fall: bool,
}
impl Rt for Gravity {
    fn out(&self, _: &Ctx, _: &[f64], u: &[f64], y: &mut [f64]) {
        let (phi, th) = (u[0], u[1]);
        let g = if self.fall { self.g * (R_MEAN / (R_MEAN + u[3])).powi(2) } else { self.g };
        let w = self.m * g;
        y[0] = -w * th.sin();
        y[1] = w * phi.sin() * th.cos();
        y[2] = w * phi.cos() * th.cos();
    }
    fn clone_box(&self) -> Box<dyn Rt> {
        Box::new(self.clone())
    }
}

fn v3(p: &Pv, k: &str) -> Result<[f64; 3], String> {
    let v = p.v(k)?;
    if v.len() != 3 {
        return Err(format!("{k} must have three values"));
    }
    Ok([v[0], v[1], v[2]])
}

fn inertia(p: &Pv) -> Result<([[f64; 3]; 3], [[f64; 3]; 3]), String> {
    let v = p.mat("J")?.d;
    let j = match v.len() {
        3 => [[v[0], 0.0, 0.0], [0.0, v[1], 0.0], [0.0, 0.0, v[2]]],
        9 => [[v[0], v[1], v[2]], [v[3], v[4], v[5]], [v[6], v[7], v[8]]],
        _ => return Err("the inertia J is a 3×3 matrix, or three values for its diagonal".into()),
    };
    for (r, c) in [(0, 1), (0, 2), (1, 2)] {
        if (j[r][c] - j[c][r]).abs() > 1e-9 * (j[r][r] + j[c][c]).abs() {
            return Err("the inertia J must be symmetric".into());
        }
    }
    // Positive definite: the leading minors are positive.
    let m1 = j[0][0];
    let m2 = j[0][0] * j[1][1] - j[0][1] * j[1][0];
    let c = |a: usize, b: usize| j[(a + 1) % 3][(b + 1) % 3] * j[(a + 2) % 3][(b + 2) % 3] - j[(a + 1) % 3][(b + 2) % 3] * j[(a + 2) % 3][(b + 1) % 3];
    let det = j[0][0] * c(0, 0) + j[0][1] * c(0, 1) + j[0][2] * c(0, 2);
    if m1 <= 0.0 || m2 <= 0.0 || det <= 0.0 {
        return Err("the inertia J must be positive definite (a real body's inertia)".into());
    }
    let mut ji = [[0.0; 3]; 3];
    for (r, row) in ji.iter_mut().enumerate() {
        for (k, e) in row.iter_mut().enumerate() {
            *e = c(k, r) / det;
        }
    }
    Ok((j, ji))
}

/// Output widths fixed by the kind alone, so a loop through a flight block (body → gravity →
/// body) settles in the compiler's width inference.
pub fn width_hint(kind: &str) -> Option<Vec<usize>> {
    match kind {
        "RigidBody6DOF" => Some(vec![3, 3, 3, 3, 3, 1]),
        "Atmosphere" => Some(vec![1; 4]),
        "Gravity" => Some(vec![3]),
        _ => None,
    }
}

pub fn build(kind: &str, p: &Pv, iw: &[usize]) -> Option<Result<(Box<dyn Rt>, Vec<usize>), String>> {
    let r = || -> Result<(Box<dyn Rt>, Vec<usize>), String> {
        match kind {
            "RigidBody6DOF" => {
                if iw != [3, 3] {
                    return Err("its inputs must be the force F and the moment M in body axes (width 3 each)".into());
                }
                let m = p.s("m")?;
                if m <= 0.0 {
                    return Err("the mass must be positive".into());
                }
                let (j, ji) = inertia(p)?;
                let mut x0 = [0.0; 13];
                x0[0..3].copy_from_slice(&v3(p, "x0")?);
                x0[3..6].copy_from_slice(&v3(p, "v0")?);
                x0[6..10].copy_from_slice(&quat(v3(p, "e0")?));
                x0[10..13].copy_from_slice(&v3(p, "w0")?);
                Ok((Box::new(Body { m, j, ji, x0 }), vec![3, 3, 3, 3, 3, 1]))
            }
            "Atmosphere" => {
                if iw != [1] {
                    return Err("its input is the height h (width 1)".into());
                }
                Ok((Box::new(Atmos { dt: p.s("dT")? }), vec![1, 1, 1, 1]))
            }
            "Gravity" => {
                if iw != [3, 1] {
                    return Err("its inputs must be the Euler angles (width 3) and the height h (width 1)".into());
                }
                let fall = p.t.get("model").map(|s| s.as_str()) == Some("falls off with height");
                let m = p.s("m")?;
                if m <= 0.0 {
                    return Err("the mass must be positive".into());
                }
                Ok((Box::new(Gravity { m, g: p.s("g")?, fall }), vec![3]))
            }
            _ => unreachable!(),
        }
    };
    matches!(kind, "RigidBody6DOF" | "Atmosphere" | "Gravity").then(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quaternion_and_euler_round_trip() {
        for e in [[0.1, -0.4, 2.5], [-1.2, 0.7, -3.0], [0.0, 0.0, 0.0]] {
            let b = euler(quat(e));
            for k in 0..3 {
                assert!((b[k] - e[k]).abs() < 1e-12, "{e:?} → {b:?}");
            }
            // The rotation matrix is orthonormal and takes body x to the heading.
            let c = dcm(quat(e));
            let x = [c[0][0], c[1][0], c[2][0]];
            assert!((x[0] - e[1].cos() * e[2].cos()).abs() < 1e-12);
            assert!((x[2] + e[1].sin()).abs() < 1e-12);
        }
    }

    /// The quaternion keeps unit length through a long tumbling run (fixed-step RK4 straight on
    /// the body's derivative, no help from the solver).
    #[test]
    fn quaternion_norm_holds() {
        let (j, ji) = ([[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 3.0]], [[1.0, 0.0, 0.0], [0.0, 0.5, 0.0], [0.0, 0.0, 1.0 / 3.0]]);
        let mut x0 = [0.0; 13];
        x0[6..10].copy_from_slice(&quat([0.2, 0.3, 0.4]));
        x0[10..13].copy_from_slice(&[0.1, 4.0, 0.1]);
        let b = Body { m: 1.0, j, ji, x0 };
        let c = Ctx { t: 0.0, tseg: 0.0, major: true };
        let u = [0.0; 6];
        let mut x = x0.to_vec();
        let h = 0.01;
        let f = |x: &[f64]| {
            let mut d = vec![0.0; 13];
            b.deriv(&c, x, &u, &mut d);
            d
        };
        for _ in 0..100_000 {
            let k1 = f(&x);
            let a: Vec<f64> = x.iter().zip(&k1).map(|(x, k)| x + h / 2.0 * k).collect();
            let k2 = f(&a);
            let a: Vec<f64> = x.iter().zip(&k2).map(|(x, k)| x + h / 2.0 * k).collect();
            let k3 = f(&a);
            let a: Vec<f64> = x.iter().zip(&k3).map(|(x, k)| x + h * k).collect();
            let k4 = f(&a);
            for i in 0..13 {
                x[i] += h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
            }
        }
        let n = x[6..10].iter().map(|v| v * v).sum::<f64>().sqrt();
        assert!((n - 1.0).abs() < 1e-9, "|q| = {n} after 1000 s");
    }
}
