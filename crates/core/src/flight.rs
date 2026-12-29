//! The flight module: a rigid body with six degrees of freedom, the standard atmosphere and gravity
//! (0.7.2); air data, aerodynamics, a propeller and control-surface actuators (0.7.3). The default
//! parameters are the Datum Trainer, an invented light plane (see `TRAINER`).
//!
//! Axes: the earth frame is north, east, down (NED), flat and not rotating; the body frame is x
//! forward, y right, z down. Attitude is a unit quaternion (q0 scalar first); the Euler angles
//! shown are roll φ, pitch θ and yaw ψ (z-y-x order).

use crate::rt::{Ctx, Pv, Rt};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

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

/// The Datum Trainer, an invented two-seat light plane (stage FL): the defaults of the flight
/// blocks and the variables of the flight examples. (name, value, unit, note)
pub const TRAINER: &[(&str, &str, &str, &str)] = &[
    ("m", "1000", "kg", "Mass"),
    ("J", "[1300 0 0; 0 1800 0; 0 0 2800]", "kg·m²", "Inertia about the centre of gravity, body axes"),
    ("S", "16", "m²", "Wing area"),
    ("b", "10.5", "m", "Wing span"),
    ("c", "1.5", "m", "Mean chord"),
    ("CL", "[0.25 4.8 3.9 0.43 0.6]", "", "Lift: CL0, CLα, CLq, CLδe, CLδf"),
    ("CD", "[0.031 0.0616 0.03]", "", "Drag: CD0, k (CD = CD0 + k·CL²), CDδf"),
    ("CY", "[-0.31 -0.037 0.21 0.187]", "", "Side force: CYβ, CYp, CYr, CYδr"),
    ("Cl", "[-0.089 -0.47 0.096 0.178 0.0147]", "", "Roll: Clβ, Clp, Clr, Clδa, Clδr"),
    ("Cm", "[0.04 -0.9 -12.4 -1.28 -0.1]", "", "Pitch: Cm0, Cmα, Cmq, Cmδe, Cmδf"),
    ("Cn", "[0.065 -0.03 -0.099 -0.0053 -0.0657]", "", "Yaw: Cnβ, Cnp, Cnr, Cnδa, Cnδr"),
    ("stall", "[0.28 50]", "", "Stall angle (rad, 0.28 = 16°) and how sharp the stall is"),
    ("Dp", "1.9", "m", "Propeller diameter"),
    ("CT", "[0.1 -0.075 0]", "", "Thrust coefficient against advance ratio J: CT0, CT1, CT2"),
    ("CP", "[0.055 -0.018 0]", "", "Power coefficient against J: CP0, CP1, CP2"),
    ("Pmax", "120000", "W", "Engine power at sea level, full throttle"),
    ("Jp", "2.5", "kg·m²", "Engine and propeller inertia"),
];

/// The Trainer's value of a variable (for the blocks' defaults and tests).
pub fn trainer(name: &str) -> &'static str {
    TRAINER.iter().find(|t| t.0 == name).map_or("", |t| t.1)
}

/// Air data: true airspeed V, angle of attack α, sideslip β, dynamic pressure q̄ and Mach from the
/// body velocity, the attitude, the wind (earth axes) and the air.
#[derive(Clone)]
struct AirData;
impl Rt for AirData {
    fn out(&self, _: &Ctx, _: &[f64], u: &[f64], y: &mut [f64]) {
        let c = dcm(quat([u[3], u[4], u[5]]));
        let w = [u[6], u[7], u[8]];
        // Wind in body axes: Cᵀ·w.
        let wb = [0, 1, 2].map(|i| c[0][i] * w[0] + c[1][i] * w[1] + c[2][i] * w[2]);
        let va = [u[0] - wb[0], u[1] - wb[1], u[2] - wb[2]];
        let v = (va[0] * va[0] + va[1] * va[1] + va[2] * va[2]).sqrt();
        y[0] = v;
        y[1] = va[2].atan2(va[0]);
        y[2] = if v > 0.0 { (va[1] / v).clamp(-1.0, 1.0).asin() } else { 0.0 };
        y[3] = 0.5 * u[9] * v * v;
        y[4] = if u[10] > 0.0 { v / u[10] } else { 0.0 };
    }
    fn clone_box(&self) -> Box<dyn Rt> {
        Box::new(self.clone())
    }
}

/// The aircraft's aerodynamic coefficients.
#[derive(Clone)]
pub struct Coef {
    pub s: f64,
    pub b: f64,
    pub c: f64,
    pub cl: [f64; 5],
    pub cd: [f64; 3],
    pub cy: [f64; 4],
    pub croll: [f64; 5],
    pub cm: [f64; 5],
    pub cn: [f64; 5],
    pub stall: [f64; 2],
}

impl Coef {
    /// How far into the stall: 0 below it, 1 well past it (a smooth blend).
    pub fn sigma(&self, a: f64) -> f64 {
        let [a0, m] = self.stall;
        let e1 = (-m * (a - a0)).min(700.0).exp();
        let e2 = (m * (a + a0)).min(700.0).exp();
        (1.0 + e1 + e2) / ((1.0 + e1) * (1.0 + e2))
    }
    /// Forces and moments (body axes, about the coefficients' reference point) for V, α, β, q̄,
    /// body rates and surfaces [δe, δa, δr, δf].
    pub fn loads(&self, v: f64, a: f64, beta: f64, qbar: f64, w: [f64; 3], d: [f64; 4]) -> ([f64; 3], [f64; 3]) {
        let (ph, qh, rh) = if v > 0.1 { (w[0] * self.b / (2.0 * v), w[1] * self.c / (2.0 * v), w[2] * self.b / (2.0 * v)) } else { (0.0, 0.0, 0.0) };
        let [de, da, dr, df] = d;
        let sg = self.sigma(a);
        let (sa, ca) = a.sin_cos();
        let lin = self.cl[0] + self.cl[1] * a;
        let cl = (1.0 - sg) * lin + sg * 2.0 * a.signum() * sa * sa * ca + self.cl[2] * qh + self.cl[3] * de + self.cl[4] * df;
        let cd = self.cd[0] + self.cd[1] * cl * cl + self.cd[2] * df + sg * 2.0 * sa * sa;
        let cy = self.cy[0] * beta + self.cy[1] * ph + self.cy[2] * rh + self.cy[3] * dr;
        let cr = self.croll[0] * beta + self.croll[1] * ph + self.croll[2] * rh + self.croll[3] * da + self.croll[4] * dr;
        let cm = self.cm[0] + self.cm[1] * a + self.cm[2] * qh + self.cm[3] * de + self.cm[4] * df;
        let cn = self.cn[0] * beta + self.cn[1] * ph + self.cn[2] * rh + self.cn[3] * da + self.cn[4] * dr;
        let qs = qbar * self.s;
        (
            [qs * (-cd * ca + cl * sa), qs * cy, qs * (-cd * sa - cl * ca)],
            [qs * self.b * cr, qs * self.c * cm, qs * self.b * cn],
        )
    }
}

/// Aerodynamic forces and moments about the centre of gravity.
#[derive(Clone)]
struct Aero {
    k: Coef,
    r: [f64; 3],
}
impl Rt for Aero {
    fn out(&self, _: &Ctx, _: &[f64], u: &[f64], y: &mut [f64]) {
        let (f, m) = self.k.loads(u[0], u[1], u[2], u[3], [u[4], u[5], u[6]], [u[7], u[8], u[9], u[10]]);
        // Moved from the reference point to the centre of gravity: M + r × F.
        let rf = cross(self.r, f);
        y[0..3].copy_from_slice(&f);
        for i in 0..3 {
            y[3 + i] = m[i] + rf[i];
        }
    }
    fn clone_box(&self) -> Box<dyn Rt> {
        Box::new(self.clone())
    }
}

/// A fixed-pitch propeller on a piston engine. State: shaft speed ω (rad/s).
#[derive(Clone)]
struct Prop {
    d: f64,
    ct: [f64; 3],
    cp: [f64; 3],
    pmax: f64,
    jp: f64,
    w0: f64,
}
impl Prop {
    /// Thrust and torque of the propeller at shaft speed ω, airspeed V and density ρ.
    fn loads(&self, w: f64, v: f64, rho: f64) -> (f64, f64) {
        let n = (w / (2.0 * PI)).max(1.0);
        let j = v.max(0.0) / (n * self.d);
        let ct = self.ct[0] + self.ct[1] * j + self.ct[2] * j * j;
        let cp = self.cp[0] + self.cp[1] * j + self.cp[2] * j * j;
        (ct * rho * n * n * self.d.powi(4), cp * rho * n * n * self.d.powi(5) / (2.0 * PI))
    }
    /// The engine's power: throttle times full power, falling with density (Gagg–Ferrar).
    pub fn power(&self, throttle: f64, rho: f64) -> f64 {
        let s = rho / 1.225;
        throttle.clamp(0.0, 1.0) * self.pmax * (s - (1.0 - s) / 7.55).max(0.0)
    }
}
impl Rt for Prop {
    fn nx(&self) -> usize {
        1
    }
    fn init(&mut self, x: &mut [f64]) {
        x[0] = self.w0;
    }
    fn out(&self, _: &Ctx, x: &[f64], u: &[f64], y: &mut [f64]) {
        let (t, q) = self.loads(x[0], u[1], u[2]);
        y[0] = t;
        y[1] = q;
        y[2] = x[0] * 60.0 / (2.0 * PI);
    }
    fn deriv(&self, _: &Ctx, x: &[f64], u: &[f64], dx: &mut [f64]) {
        let (_, q) = self.loads(x[0], u[1], u[2]);
        let qe = self.power(u[0], u[2]) / x[0].max(20.0);
        dx[0] = (qe - q) / self.jp;
    }
    fn clone_box(&self) -> Box<dyn Rt> {
        Box::new(self.clone())
    }
}

/// Control-surface actuators: second order, with rate and position limits, one per element.
/// States: deflection and its rate, for each element.
#[derive(Clone)]
struct Actuator {
    wn: Vec<f64>,
    z: Vec<f64>,
    rate: Vec<f64>,
    lo: Vec<f64>,
    hi: Vec<f64>,
    x0: Vec<f64>,
}
impl Rt for Actuator {
    fn nx(&self) -> usize {
        2 * self.wn.len()
    }
    fn init(&mut self, x: &mut [f64]) {
        let n = self.wn.len();
        x[..n].copy_from_slice(&self.x0);
        x[n..].fill(0.0);
    }
    fn feed(&self) -> bool {
        false
    }
    fn out(&self, _: &Ctx, x: &[f64], _: &[f64], y: &mut [f64]) {
        for (i, y) in y.iter_mut().enumerate() {
            *y = x[i].clamp(self.lo[i], self.hi[i]);
        }
    }
    fn deriv(&self, _: &Ctx, x: &[f64], u: &[f64], dx: &mut [f64]) {
        let n = self.wn.len();
        for i in 0..n {
            let v = x[n + i];
            dx[i] = v.clamp(-self.rate[i], self.rate[i]);
            let cmd = u[i].clamp(self.lo[i], self.hi[i]);
            dx[n + i] = self.wn[i] * self.wn[i] * (cmd - x[i]) - 2.0 * self.z[i] * self.wn[i] * v;
        }
    }
    fn clone_box(&self) -> Box<dyn Rt> {
        Box::new(self.clone())
    }
}

/// Wind in earth axes: steady wind, a (1 − cos) gust that rises then holds, and Dryden
/// turbulence: white noise (the Band-limited noise block, PSD 1) through the Dryden filters.
/// H_u = σ_u·√(2L_u/πV)/(1 + (L_u/V)s); H_v, H_w = σ·√(L/πV)·(1 + √3(L/V)s)/(1 + (L/V)s)².
#[derive(Clone)]
struct Wind {
    steady: [f64; 3],
    sigma: [f64; 3],
    len: [f64; 3],
    gust: [f64; 3],
    tg: f64,
    dg: f64,
}
impl Wind {
    fn gust(&self, t: f64) -> f64 {
        if t <= self.tg {
            0.0
        } else if t >= self.tg + self.dg {
            1.0
        } else {
            0.5 * (1.0 - (PI * (t - self.tg) / self.dg).cos())
        }
    }
}
impl Rt for Wind {
    fn nx(&self) -> usize {
        5
    }
    fn feed(&self) -> bool {
        false
    }
    fn out(&self, c: &Ctx, x: &[f64], _: &[f64], y: &mut [f64]) {
        let g = self.gust(c.t);
        let turb = [x[0], x[1], x[3]];
        for i in 0..3 {
            y[i] = self.steady[i] + g * self.gust[i] + turb[i];
        }
    }
    fn deriv(&self, _: &Ctx, x: &[f64], u: &[f64], dx: &mut [f64]) {
        // The noise has PSD 1 (two-sided intensity 1); √π makes each output's variance σ².
        let v = u[0].abs().max(1.0);
        let sp = PI.sqrt();
        let tu = self.len[0] / v;
        let ku = self.sigma[0] * (2.0 * self.len[0] / (PI * v)).sqrt() * sp;
        dx[0] = (-x[0] + ku * u[1]) / tu;
        for (k, i) in [(1usize, 1usize), (3, 2)] {
            let t = self.len[i] / v;
            let kk = self.sigma[i] * (self.len[i] / (PI * v)).sqrt() * sp;
            let n = u[1 + i];
            dx[k] = -2.0 / t * x[k] + x[k + 1] + kk * 3f64.sqrt() / t * n;
            dx[k + 1] = -x[k] / (t * t) + kk / (t * t) * n;
        }
    }
    fn next_hit(&self, t: f64) -> f64 {
        [self.tg, self.tg + self.dg].into_iter().find(|h| *h > t + 1e-12).unwrap_or(f64::INFINITY)
    }
    fn clone_box(&self) -> Box<dyn Rt> {
        Box::new(self.clone())
    }
}

/// A sampled sensor: each element is scale·true + bias + noise, taken every ts and passed on
/// `delay` samples later.
#[derive(Clone)]
struct Sensor {
    ts: f64,
    delay: usize,
    scale: Vec<f64>,
    bias: Vec<f64>,
    gens: Vec<crate::rt::Noise>,
    nz: Vec<f64>,
    q: std::collections::VecDeque<Vec<f64>>,
    held: Vec<f64>,
}
impl Sensor {
    fn sample(&self, u: &[f64]) -> Vec<f64> {
        (0..u.len()).map(|i| self.scale[i] * u[i] + self.bias[i] + self.nz[i]).collect()
    }
}
impl Rt for Sensor {
    fn save(&self) -> Vec<f64> {
        let mut p = self.gens.iter().fold(crate::rt::Pack::default(), |p, g| p.u(g.state).f(g.val)).v(&self.nz).v(&self.held).f(self.q.len() as f64);
        for v in &self.q {
            p = p.v(v);
        }
        p.0
    }
    fn load(&mut self, s: &[f64]) -> bool {
        crate::rt::unpack(s, |r| {
            for g in self.gens.iter_mut() {
                g.state = r.u()?;
                g.val = r.f()?;
            }
            self.nz = r.v()?;
            self.held = r.v()?;
            let n = r.f()? as usize;
            let mut q = std::collections::VecDeque::with_capacity(n);
            for _ in 0..n {
                q.push_back(r.v()?);
            }
            self.q = q;
            Some(())
        })
    }
    fn rate(&self) -> crate::rt::Rate {
        crate::rt::Rate::Discrete(self.ts)
    }
    fn init(&mut self, _: &mut [f64]) {
        for (g, n) in self.gens.iter_mut().zip(self.nz.iter_mut()) {
            g.state = g.seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
            *n = g.next();
        }
        self.q.clear();
        self.held.fill(0.0);
    }
    fn feed(&self) -> bool {
        self.delay == 0
    }
    fn out(&self, c: &Ctx, _: &[f64], u: &[f64], y: &mut [f64]) {
        if c.major && crate::rt::is_hit(c.t, self.ts) {
            // Before the first sample the queue is empty: the first reading fills the delay.
            match self.q.front() {
                Some(s) if self.delay > 0 => y.copy_from_slice(s),
                _ => y.copy_from_slice(&self.sample(u)),
            }
        } else {
            y.copy_from_slice(&self.held);
        }
    }
    fn update(&mut self, c: &Ctx, _: &mut [f64], u: &[f64]) {
        if !crate::rt::is_hit(c.t, self.ts) {
            return;
        }
        let s = self.sample(u);
        if self.q.is_empty() {
            for _ in 0..self.delay {
                self.q.push_back(s.clone());
            }
        }
        self.q.push_back(s);
        self.held = self.q.pop_front().unwrap_or_default();
        for (g, n) in self.gens.iter_mut().zip(self.nz.iter_mut()) {
            *n = g.next();
        }
    }
    fn next_hit(&self, t: f64) -> f64 {
        crate::rt::next_sample(t, self.ts)
    }
    fn clone_box(&self) -> Box<dyn Rt> {
        Box::new(self.clone())
    }
}

/// A sensor's noise or bias: one value per group (e.g. rates, attitude, acceleration) or one per
/// element.
fn groups(v: Vec<f64>, w: &[usize], what: &str) -> Result<Vec<f64>, String> {
    let n: usize = w.iter().sum();
    if v.len() == n {
        return Ok(v);
    }
    if v.len() == w.len() {
        return Ok(w.iter().zip(&v).flat_map(|(k, x)| std::iter::repeat_n(*x, *k)).collect());
    }
    Err(format!("{what} takes {} values (one per input) or {n} (one per element), not {}", w.len(), v.len()))
}

fn sensor(p: &Pv, w: &[usize], scale: Vec<f64>) -> Result<Sensor, String> {
    let ts = p.pos("ts")?;
    let d = p.s("delay")?;
    if d < 0.0 || d.fract() != 0.0 || d > 1000.0 {
        return Err("the delay is a whole number of samples, 0 to 1000".into());
    }
    let sd = groups(p.v("sd")?, w, "the noise")?;
    if sd.iter().any(|x| *x < 0.0) {
        return Err("the noise (standard deviation) cannot be negative".into());
    }
    let bias = groups(p.v("bias")?, w, "the bias")?;
    let seed = p.s("seed")?.abs() as u64;
    let n = sd.len();
    let gens = sd.iter().enumerate().map(|(k, s)| crate::rt::Noise::new(*s, seed.wrapping_add(7919 * k as u64))).collect();
    Ok(Sensor { ts, delay: d as usize, scale, bias, gens, nz: vec![0.0; n], q: Default::default(), held: vec![0.0; n] })
}

/// Waypoint guidance (0.7.6): flies to each waypoint in turn. The heading asked for points from
/// the aircraft to the active waypoint; within the capture radius (horizontally) the next one
/// becomes active, at a major step.
#[derive(Clone)]
struct Waypoints {
    /// Rows [north east height speed].
    wp: Vec<[f64; 4]>,
    radius: f64,
    repeat: bool,
    k: usize,
    done: bool,
    /// The heading of the last leg, held when the route is over.
    last: f64,
}
impl Waypoints {
    fn bearing(&self, k: usize, u: &[f64]) -> f64 {
        (self.wp[k][1] - u[1]).atan2(self.wp[k][0] - u[0])
    }
}
impl Rt for Waypoints {
    fn save(&self) -> Vec<f64> {
        crate::rt::Pack::default().f(self.k as f64).b(self.done).f(self.last).0
    }
    fn load(&mut self, s: &[f64]) -> bool {
        crate::rt::unpack(s, |r| {
            let k = r.f()? as usize;
            (k < self.wp.len()).then_some(())?;
            self.k = k;
            self.done = r.b()?;
            self.last = r.f()?;
            Some(())
        })
    }
    fn init(&mut self, _: &mut [f64]) {
        self.k = 0;
        self.done = false;
        self.last = 0.0;
    }
    fn out(&self, _: &Ctx, _: &[f64], u: &[f64], y: &mut [f64]) {
        let w = self.wp[self.k];
        let psi = if self.done { self.last } else { self.bearing(self.k, u) };
        y[0] = w[2];
        y[1] = psi;
        y[2] = w[3];
        y[3] = (self.k + 1) as f64;
        y[4] = if self.done { 0.0 } else { (w[0] - u[0]).hypot(w[1] - u[1]) };
    }
    fn update(&mut self, _: &Ctx, _: &mut [f64], u: &[f64]) {
        if self.done {
            return;
        }
        let w = self.wp[self.k];
        if (w[0] - u[0]).hypot(w[1] - u[1]) < self.radius {
            if self.k + 1 < self.wp.len() {
                self.k += 1;
            } else if self.repeat {
                self.k = 0;
            } else {
                self.last = self.bearing(self.k, u);
                self.done = true;
            }
        }
    }
    fn clone_box(&self) -> Box<dyn Rt> {
        Box::new(self.clone())
    }
}

fn arr<const N: usize>(p: &Pv, k: &str, what: &str) -> Result<[f64; N], String> {
    let v = p.v(k)?;
    v.try_into().map_err(|v: Vec<f64>| format!("{k} takes {N} values ({what}), not {}", v.len()))
}

fn per(v: Vec<f64>, n: usize, what: &str) -> Result<Vec<f64>, String> {
    match v.len() {
        1 => Ok(vec![v[0]; n]),
        k if k == n => Ok(v),
        k => Err(format!("{what} takes one value or {n} (one per input element), not {k}")),
    }
}

/// The coefficients of an Aerodynamics block.
pub fn coef(p: &Pv) -> Result<Coef, String> {
    let k = Coef {
        s: p.s("S")?,
        b: p.s("b")?,
        c: p.s("c")?,
        cl: arr(p, "CL", "CL0, CLα, CLq, CLδe, CLδf")?,
        cd: arr(p, "CD", "CD0, k, CDδf")?,
        cy: arr(p, "CY", "CYβ, CYp, CYr, CYδr")?,
        croll: arr(p, "Cl", "Clβ, Clp, Clr, Clδa, Clδr")?,
        cm: arr(p, "Cm", "Cm0, Cmα, Cmq, Cmδe, Cmδf")?,
        cn: arr(p, "Cn", "Cnβ, Cnp, Cnr, Cnδa, Cnδr")?,
        stall: arr(p, "stall", "stall angle and sharpness")?,
    };
    if k.s <= 0.0 || k.b <= 0.0 || k.c <= 0.0 {
        return Err("the wing area, span and chord must be positive".into());
    }
    Ok(k)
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
        "AirData" => Some(vec![1; 5]),
        "Aerodynamics" => Some(vec![3, 3]),
        "Propeller" => Some(vec![1; 3]),
        "Wind" => Some(vec![3]),
        "IMU" => Some(vec![3, 3, 3]),
        "GPS" => Some(vec![3, 3]),
        "AirDataSensor" => Some(vec![1, 1]),
        "Waypoints" => Some(vec![3, 1, 1]),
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
            "AirData" => {
                if iw != [3, 3, 3, 1, 1] {
                    return Err("its inputs must be the body velocity v_b, the Euler angles, the wind in earth axes (width 3 each), the density ρ and the speed of sound a (width 1 each)".into());
                }
                Ok((Box::new(AirData), vec![1; 5]))
            }
            "Aerodynamics" => {
                if iw != [1, 1, 1, 1, 3, 4] {
                    return Err("its inputs must be V, α, β, q̄ (width 1 each), the body rates ω (width 3) and the surfaces δe, δa, δr, δf (width 4)".into());
                }
                Ok((Box::new(Aero { k: coef(p)?, r: v3(p, "ref")? }), vec![3, 3]))
            }
            "Propeller" => {
                if iw != [1, 1, 1] {
                    return Err("its inputs must be the throttle (0 to 1), the airspeed V and the density ρ (width 1 each)".into());
                }
                let pr = Prop { d: p.s("D")?, ct: arr(p, "CT", "CT0, CT1, CT2")?, cp: arr(p, "CP", "CP0, CP1, CP2")?, pmax: p.s("Pmax")?, jp: p.s("Jp")?, w0: p.s("rpm0")? * 2.0 * PI / 60.0 };
                if pr.d <= 0.0 || pr.jp <= 0.0 || pr.pmax < 0.0 {
                    return Err("the diameter and inertia must be positive, and the power not negative".into());
                }
                if pr.w0 <= 0.0 {
                    return Err("the starting speed must be positive (the engine is running)".into());
                }
                Ok((Box::new(pr), vec![1; 3]))
            }
            "Actuator" => {
                let n = iw.first().cloned().unwrap_or(1);
                if iw.len() != 1 {
                    return Err("it takes one input, the commands".into());
                }
                let a = Actuator { wn: per(p.v("wn")?, n, "wn")?, z: per(p.v("zeta")?, n, "ζ")?, rate: per(p.v("rate")?, n, "the rate limit")?, lo: per(p.v("lo")?, n, "the lower limit")?, hi: per(p.v("hi")?, n, "the upper limit")?, x0: per(p.v("x0")?, n, "the initial deflection")? };
                if a.wn.iter().chain(&a.rate).any(|v| *v <= 0.0) || a.z.iter().any(|v| *v < 0.0) {
                    return Err("the natural frequency and rate limit must be positive, and the damping not negative".into());
                }
                if a.lo.iter().zip(&a.hi).any(|(l, h)| l > h) {
                    return Err("the lower limit is above the upper one".into());
                }
                Ok((Box::new(a), vec![n]))
            }
            "Wind" => {
                if iw != [1, 3] {
                    return Err("its inputs must be the airspeed V (width 1) and white noise (width 3, from a Band-limited noise block with PSD 1)".into());
                }
                let wd = Wind { steady: v3(p, "steady")?, sigma: v3(p, "sigma")?, len: v3(p, "L")?, gust: v3(p, "gust")?, tg: p.s("tg")?, dg: p.pos("dg")? };
                if wd.sigma.iter().any(|x| *x < 0.0) || wd.len.iter().any(|x| *x <= 0.0) {
                    return Err("the turbulence intensities cannot be negative and the scale lengths must be positive".into());
                }
                Ok((Box::new(wd), vec![3]))
            }
            "IMU" => {
                if iw != [3, 3, 3] {
                    return Err("its inputs must be the body rates ω, the Euler angles and the force F without gravity (width 3 each)".into());
                }
                let m = p.s("m")?;
                if m <= 0.0 {
                    return Err("the mass must be positive".into());
                }
                let mut k = vec![1.0; 9];
                k[6..].fill(1.0 / m);
                Ok((Box::new(sensor(p, iw, k)?), vec![3, 3, 3]))
            }
            "GPS" => {
                if iw != [3, 3] {
                    return Err("its inputs must be the position x_e and velocity v_e (width 3 each)".into());
                }
                Ok((Box::new(sensor(p, iw, vec![1.0; 6])?), vec![3, 3]))
            }
            "AirDataSensor" => {
                if iw != [1, 1] {
                    return Err("its inputs must be the airspeed V and the height h (width 1 each)".into());
                }
                Ok((Box::new(sensor(p, iw, vec![1.0; 2])?), vec![1, 1]))
            }
            "Waypoints" => {
                if iw != [3] {
                    return Err("its input is the position x_e (north, east, down; width 3)".into());
                }
                let w = p.mat("wp")?;
                if w.c != 3 && w.c != 4 {
                    return Err("the waypoints are rows [north east height] or [north east height speed]".into());
                }
                let v = p.s("V")?;
                let wp: Vec<[f64; 4]> = (0..w.r).map(|i| [w.d[i * w.c], w.d[i * w.c + 1], w.d[i * w.c + 2], if w.c == 4 { w.d[i * w.c + 3] } else { v }]).collect();
                let radius = p.pos("R")?;
                let repeat = p.t.get("after").map(|s| s.as_str()) != Some("hold the last heading");
                Ok((Box::new(Waypoints { wp, radius, repeat, k: 0, done: false, last: 0.0 }), vec![3, 1, 1]))
            }
            _ => unreachable!(),
        }
    };
    matches!(kind, "RigidBody6DOF" | "Atmosphere" | "Gravity" | "AirData" | "Aerodynamics" | "Propeller" | "Actuator" | "Wind" | "IMU" | "GPS" | "AirDataSensor" | "Waypoints").then(r)
}

// ---------------------------------------------------------------- the aircraft 3D view (0.7.7)

/// The aircraft 3D view's frames: time, position (north, east, down) and the attitude as the
/// body-to-earth rotation matrix, row by row, for each drawn frame.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Frames {
    pub t: Vec<f64>,
    pub pos: Vec<[f64; 3]>,
    pub rot: Vec<[f64; 9]>,
}

/// The frames for the AircraftView block `view` from a run's results, at most about `max`.
pub fn frames(view: u32, r: &crate::compile::Results, max: usize) -> Result<Frames, String> {
    let col = |port: usize| -> Vec<usize> { (0..r.chans.len()).filter(|i| r.chans[*i].sink == view && !r.chans[*i].probe && r.chans[*i].port == port).collect() };
    let (p, a) = (col(0), col(1));
    if p.len() != 3 || a.len() != 3 {
        return Err("Run the model first, with the view fed the position x_e and the Euler angles φθψ (width 3 each) of a Rigid body or an Aircraft block.".into());
    }
    let len = r.t.len();
    let step = len.div_ceil(max.max(2)).max(1);
    let mut idx: Vec<usize> = (0..len).step_by(step).collect();
    if idx.last() != Some(&(len.saturating_sub(1))) && len > 0 {
        idx.push(len - 1);
    }
    let mut f = Frames::default();
    for i in idx {
        f.t.push(r.t[i]);
        f.pos.push([r.y[p[0]][i], r.y[p[1]][i], r.y[p[2]][i]]);
        let c = dcm(quat([r.y[a[0]][i], r.y[a[1]][i], r.y[a[2]][i]]));
        f.rot.push([c[0][0], c[0][1], c[0][2], c[1][0], c[1][1], c[1][2], c[2][0], c[2][1], c[2][2]]);
    }
    Ok(f)
}

// ---------------------------------------------------------------- trim and flight modes (0.7.4)

/// What an aircraft trim holds: airspeed, height, climb angle and turn rate, in still air; the
/// model variables it may change (throttle and surfaces).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct TrimSpec {
    /// True airspeed, m/s.
    pub v: f64,
    /// Height, m.
    pub h: f64,
    /// Climb angle, rad (negative = descending).
    pub gamma: f64,
    /// Turn rate, rad/s (positive = to the right).
    pub turn: f64,
    pub free: Vec<String>,
}

/// One flight mode: an eigenvalue of the linearised motion, named by its shape.
#[derive(Clone, Debug, Serialize)]
pub struct Mode {
    pub name: String,
    pub re: f64,
    pub im: f64,
    /// Natural frequency (rad/s) and damping ratio.
    pub wn: f64,
    pub zeta: f64,
    /// Period of the oscillation, s (0 when it does not oscillate).
    pub period: f64,
    /// Time to half amplitude, s (to double when `grows`).
    pub t2: f64,
    pub grows: bool,
}

/// A parameter of a block to set so a run starts at the trim: (block id, key, value).
pub type SetParam = (u32, String, String);

#[derive(Clone, Debug, Serialize)]
pub struct Trimmed {
    pub op: crate::model::OpPoint,
    pub met: bool,
    /// The largest residual (accelerations, rates, climb-rate and sideslip misses).
    pub resid: f64,
    pub iters: usize,
    pub unmet: Vec<String>,
    /// Angle of attack, sideslip, roll and pitch, rad.
    pub alpha: f64,
    pub beta: f64,
    pub phi: f64,
    pub theta: f64,
    pub vars: Vec<(String, f64)>,
    /// The parameters that make a run start here (the body, propellers and actuators).
    pub apply: Vec<SetParam>,
    pub modes: Vec<Mode>,
}

fn issues(e: Vec<crate::compile::Issue>) -> String {
    e.into_iter().filter(|i| !i.warn).map(|i| i.msg).collect::<Vec<_>>().join("\n")
}

/// The one rigid body of a compiled model: (node index, state offset).
fn body_of(sim: &crate::compile::Sim) -> Result<(usize, usize), String> {
    let b: Vec<usize> = (0..sim.nodes.len()).filter(|i| sim.nodes[*i].kind == "RigidBody6DOF").collect();
    match b[..] {
        [i] => Ok((i, sim.states(i).0)),
        [] => Err("Aircraft trim needs a Rigid body (six degrees of freedom) block in the model.".into()),
        _ => Err("Aircraft trim needs exactly one Rigid body block; the model has more.".into()),
    }
}

fn fmt(v: f64) -> String {
    let s = format!("{:.9}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

/// Trim an aircraft: find the angle of attack, sideslip, roll and pitch, the other states and the
/// free variables where it flies steadily at the airspeed, height, climb angle and turn rate
/// asked, with no sideslip (a coordinated turn). Levenberg–Marquardt on the compiled model.
pub fn trim(m: &crate::model::Model, base: Option<&std::path::Path>, s: &TrimSpec) -> Result<Trimmed, String> {
    use crate::compile;
    use std::collections::BTreeMap;
    if s.v <= 0.0 {
        return Err("The airspeed must be positive.".into());
    }
    let vals = compile::var_values(m).map_err(issues)?;
    let mut v0 = vec![];
    for f in &s.free {
        v0.push(*vals.get(f).ok_or_else(|| format!("No model variable '{f}'."))?);
    }
    let build = |v: &[f64]| -> Result<compile::Sim, String> {
        let over: BTreeMap<String, f64> = s.free.iter().cloned().zip(v.iter().cloned()).collect();
        compile::compile(m, base, &over).map_err(issues)
    };
    let sim0 = build(&v0)?;
    let (_, xo) = body_of(&sim0)?;
    let n = sim0.nx();
    let others: Vec<usize> = (0..n).filter(|k| *k < xo || *k >= xo + 13).collect();
    let no = others.len();
    let x0 = sim0.x0.clone();
    let (v, om, t) = (s.v, s.turn, m.sim.start);
    let full = |z: &[f64]| -> Vec<f64> {
        let (a, b, ph, th) = (z[0], z[1], z[2], z[3]);
        let mut x = x0.clone();
        x[xo + 2] = -s.h;
        x[xo + 3] = v * a.cos() * b.cos();
        x[xo + 4] = v * b.sin();
        x[xo + 5] = v * a.sin() * b.cos();
        x[xo + 6..xo + 10].copy_from_slice(&quat([ph, th, 0.0]));
        x[xo + 10] = -om * th.sin();
        x[xo + 11] = om * ph.sin() * th.cos();
        x[xo + 12] = om * ph.cos() * th.cos();
        for (k, i) in others.iter().enumerate() {
            x[*i] = z[4 + k];
        }
        x
    };
    // Compiled models by variable values: the current one and the last perturbed one.
    let mut cache: Vec<(Vec<f64>, compile::Sim)> = vec![(v0.clone(), sim0)];
    let mut res = |z: &[f64]| -> Result<Vec<f64>, String> {
        let vars = z[4 + no..].to_vec();
        let k = match cache.iter().position(|c| c.0 == vars) {
            Some(k) => k,
            None => {
                let sim = build(&vars)?;
                if cache.len() > 1 {
                    cache.remove(0);
                }
                cache.push((vars, sim));
                cache.len() - 1
            }
        };
        let sim = &mut cache[k].1;
        let x = full(z);
        let mut dx = vec![0.0; n];
        sim.eval(t, &x, &mut dx);
        let mut r: Vec<f64> = dx[xo + 3..xo + 6].iter().chain(&dx[xo + 10..xo + 13]).cloned().collect();
        r.push(dx[xo + 2] + v * s.gamma.sin());
        r.push(z[1]);
        r.extend(others.iter().map(|i| dx[*i]));
        Ok(r)
    };
    let phi0 = (v * om / G0).atan();
    let mut z = vec![0.05, 0.0, phi0, 0.05 + s.gamma];
    z.extend(others.iter().map(|i| x0[*i]));
    z.extend(&v0);
    let (z, r, iters) = crate::linalg::lm(z, 400, &mut res)?;
    let resid = r.iter().fold(0.0f64, |a, v| a.max(v.abs()));
    let met = resid < 1e-8;
    let mut unmet = vec![];
    if !met {
        unmet.push(format!(
            "No steady flight found exactly (a residual is still {resid:.2e}). The aircraft may not be able to fly like this: too slow (stalled), too steep a climb for its power, or too tight a turn; or let trim change more variables (throttle, elevator, aileron, rudder)."
        ));
    }
    let x = full(&z);
    let vars: Vec<(String, f64)> = s.free.iter().cloned().zip(z[4 + no..].iter().cloned()).collect();
    let deg = |r: f64| r.to_degrees();
    let op = crate::model::OpPoint {
        name: String::new(),
        t,
        x: x.clone(),
        vars: vars.clone(),
        note: format!("V = {} m/s, h = {} m, climb {}°, turn {}°/s", fmt(v), fmt(s.h), fmt(deg(s.gamma)), fmt(deg(om))),
    };
    // What to set so a run starts here.
    let sim = &cache.last().unwrap().1;
    let mut apply = vec![];
    for (i, nd) in sim.nodes.iter().enumerate() {
        let (o, k) = sim.states(i);
        let v3 = |a: f64, b: f64, c: f64| format!("[{} {} {}]", fmt(a), fmt(b), fmt(c));
        match nd.kind.as_str() {
            "RigidBody6DOF" => {
                apply.push((nd.id, "x0".into(), v3(x[o], x[o + 1], x[o + 2])));
                apply.push((nd.id, "v0".into(), v3(x[o + 3], x[o + 4], x[o + 5])));
                apply.push((nd.id, "e0".into(), v3(z[2], z[3], 0.0)));
                apply.push((nd.id, "w0".into(), v3(x[o + 10], x[o + 11], x[o + 12])));
            }
            "Propeller" => apply.push((nd.id, "rpm0".into(), fmt(x[o] * 60.0 / (2.0 * PI)))),
            "Actuator" => apply.push((nd.id, "x0".into(), format!("[{}]", x[o..o + k / 2].iter().map(|v| fmt(*v)).collect::<Vec<_>>().join(" ")))),
            _ => {}
        }
    }
    let modes = if met { modes(m, base, &op).unwrap_or_default() } else { vec![] };
    Ok(Trimmed { op, met, resid, iters, unmet, alpha: z[0], beta: z[1], phi: z[2], theta: z[3], vars, apply, modes })
}

/// The derivatives of the body in flight coordinates r = [u v w p q r φ θ ψ h], at the model's
/// state `x` with the body's part replaced by r (the other states held).
fn flight_deriv(sim: &mut crate::compile::Sim, t: f64, x: &[f64], xo: usize, r: &[f64]) -> Vec<f64> {
    let mut x = x.to_vec();
    x[xo + 3..xo + 6].copy_from_slice(&r[0..3]);
    x[xo + 10..xo + 13].copy_from_slice(&r[3..6]);
    x[xo + 6..xo + 10].copy_from_slice(&quat([r[6], r[7], r[8]]));
    x[xo + 2] = -r[9];
    let mut dx = vec![0.0; x.len()];
    sim.eval(t, &x, &mut dx);
    let (p, q, rr, ph, th) = (r[3], r[4], r[5], r[6], r[7]);
    let (sp, cp) = ph.sin_cos();
    vec![
        dx[xo + 3],
        dx[xo + 4],
        dx[xo + 5],
        dx[xo + 10],
        dx[xo + 11],
        dx[xo + 12],
        p + (q * sp + rr * cp) * th.tan(),
        q * cp - rr * sp,
        (q * sp + rr * cp) / th.cos(),
        -dx[xo + 2],
    ]
}

fn mode(name: &str, l: &crate::lti::Cx) -> Mode {
    let wn = (l.re * l.re + l.im * l.im).sqrt();
    let grows = l.re > 0.0;
    Mode {
        name: name.into(),
        re: l.re,
        im: l.im.abs(),
        wn,
        zeta: if wn > 0.0 { -l.re / wn } else { 0.0 },
        period: if l.im.abs() > 1e-9 { 2.0 * PI / l.im.abs() } else { 0.0 },
        t2: if l.re.abs() > 1e-12 { 2f64.ln() / l.re.abs() } else { f64::INFINITY },
        grows,
    }
}

/// Name the modes of one axis: complex pairs once each (by their upper half), real roots alone.
fn axis_modes(l: Vec<crate::lti::Cx>, lon: bool) -> Vec<Mode> {
    let mut l: Vec<crate::lti::Cx> = l.into_iter().filter(|c| c.im >= -1e-12).collect();
    l.sort_by(|a, b| (b.re.hypot(b.im)).total_cmp(&a.re.hypot(a.im)));
    let pairs: Vec<&crate::lti::Cx> = l.iter().filter(|c| c.im > 1e-9).collect();
    let reals: Vec<&crate::lti::Cx> = l.iter().filter(|c| c.im <= 1e-9).collect();
    let mut out = vec![];
    if lon {
        // Fastest first: the short period, then the phugoid.
        let names = ["Short period", "Phugoid"];
        match pairs.len() {
            2 => out.extend(pairs.iter().zip(names).map(|(c, n)| mode(n, c))),
            1 => {
                let fast = reals.iter().all(|r| r.re.hypot(r.im) < pairs[0].re.hypot(pairs[0].im));
                out.push(mode(if fast { "Short period" } else { "Phugoid" }, pairs[0]));
                let other = if fast { "Phugoid (not oscillating)" } else { "Short period (not oscillating)" };
                out.extend(reals.iter().map(|c| mode(other, c)));
            }
            _ => out.extend(reals.iter().enumerate().map(|(i, c)| mode(if i < 2 { "Short period (not oscillating)" } else { "Phugoid (not oscillating)" }, c))),
        }
    } else {
        // A pair is the Dutch roll; of the real roots the faster is the roll, the slower the spiral.
        out.extend(pairs.iter().take(1).map(|c| mode("Dutch roll", c)));
        let n = reals.len();
        out.extend(reals.iter().enumerate().map(|(i, c)| {
            mode(
                match (i, n) {
                    (0, _) => "Roll",
                    (i, n) if i == n - 1 => "Spiral",
                    _ => "Dutch roll (not oscillating)",
                },
                c,
            )
        }));
    }
    out
}

/// The flight modes at an operating point: the motion linearised in flight coordinates, split into
/// the longitudinal (u, w, q, θ) and lateral (v, p, r, φ) axes. Engine, actuator and other states
/// are held at their trim values.
pub fn modes(m: &crate::model::Model, base: Option<&std::path::Path>, op: &crate::model::OpPoint) -> Result<Vec<Mode>, String> {
    let over = op.vars.iter().cloned().collect();
    let mut sim = crate::compile::compile(m, base, &over).map_err(issues)?;
    let (_, xo) = body_of(&sim)?;
    if op.x.len() != sim.nx() {
        return Err(format!("The operating point has {} states; the model now has {}. Trim again.", op.x.len(), sim.nx()));
    }
    let x = &op.x;
    let q = [x[xo + 6], x[xo + 7], x[xo + 8], x[xo + 9]];
    let e = euler(q);
    let r0 = [x[xo + 3], x[xo + 4], x[xo + 5], x[xo + 10], x[xo + 11], x[xo + 12], e[0], e[1], e[2], -x[xo + 2]];
    let mut a = vec![vec![0.0; 10]; 10];
    for j in 0..10 {
        let h = 1e-6 * r0[j].abs().max(1.0);
        let (mut rp, mut rm) = (r0, r0);
        rp[j] += h;
        rm[j] -= h;
        let fp = flight_deriv(&mut sim, op.t, x, xo, &rp);
        let fm = flight_deriv(&mut sim, op.t, x, xo, &rm);
        for i in 0..10 {
            a[i][j] = (fp[i] - fm[i]) / (2.0 * h);
        }
    }
    let sub = |ix: [usize; 4]| -> crate::lti::M { ix.iter().map(|i| ix.iter().map(|j| a[*i][*j]).collect()).collect() };
    let mut out = axis_modes(crate::lti::eig(&sub([0, 2, 4, 7])), true);
    out.extend(axis_modes(crate::lti::eig(&sub([1, 3, 5, 6])), false));
    Ok(out)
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

    /// The flight blocks' defaults are the Datum Trainer's data (one owner: `TRAINER`).
    #[test]
    fn defaults_are_the_trainer() {
        let lib = crate::blocks::library();
        let def = |kind: &str, key: &str| lib.iter().find(|d| d.kind == kind).and_then(|d| d.params.iter().find(|p| p.key == key)).map(|p| p.def).unwrap_or_else(|| panic!("{kind}.{key}"));
        for k in ["S", "b", "c", "CL", "CD", "CY", "Cl", "Cm", "Cn", "stall"] {
            assert_eq!(def("Aerodynamics", k), trainer(k), "Aerodynamics.{k}");
        }
        for (k, t) in [("D", "Dp"), ("CT", "CT"), ("CP", "CP"), ("Pmax", "Pmax"), ("Jp", "Jp")] {
            assert_eq!(def("Propeller", k), trainer(t), "Propeller.{k}");
        }
        for k in ["m", "J"] {
            assert_eq!(def("RigidBody6DOF", k), trainer(k), "RigidBody6DOF.{k}");
        }
        assert_eq!(def("Gravity", "m"), trainer("m"));
    }
}
