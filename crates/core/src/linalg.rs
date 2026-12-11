//! Small dense linear algebra: LU with partial pivoting (for the stiff solver).

pub struct Lu {
    a: Vec<f64>,
    p: Vec<usize>,
    n: usize,
}

impl Lu {
    /// Factorise an n×n row-major matrix; None if it is singular.
    pub fn new(mut a: Vec<f64>, n: usize) -> Option<Lu> {
        let mut p: Vec<usize> = (0..n).collect();
        for k in 0..n {
            let (mut piv, mut big) = (k, a[k * n + k].abs());
            for i in k + 1..n {
                let v = a[i * n + k].abs();
                if v > big {
                    big = v;
                    piv = i;
                }
            }
            if big == 0.0 || !big.is_finite() {
                return None;
            }
            if piv != k {
                for j in 0..n {
                    a.swap(k * n + j, piv * n + j);
                }
                p.swap(k, piv);
            }
            let d = a[k * n + k];
            for i in k + 1..n {
                let f = a[i * n + k] / d;
                a[i * n + k] = f;
                if f != 0.0 {
                    for j in k + 1..n {
                        a[i * n + j] -= f * a[k * n + j];
                    }
                }
            }
        }
        Some(Lu { a, p, n })
    }

    /// Solve A x = b in place.
    pub fn solve(&self, b: &mut [f64]) {
        let n = self.n;
        let mut y: Vec<f64> = self.p.iter().map(|&i| b[i]).collect();
        for i in 0..n {
            for j in 0..i {
                y[i] -= self.a[i * n + j] * y[j];
            }
        }
        for i in (0..n).rev() {
            for j in i + 1..n {
                y[i] -= self.a[i * n + j] * y[j];
            }
            y[i] /= self.a[i * n + i];
        }
        b.copy_from_slice(&y);
    }
}

/// Levenberg–Marquardt: the z that makes the residuals f(z) smallest (least squares), from z0.
/// The Jacobian is by forward differences. Returns (z, f(z), iterations).
pub fn lm(mut z: Vec<f64>, max_iter: usize, f: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>) -> Result<(Vec<f64>, Vec<f64>, usize), String> {
    let nz = z.len();
    let norm = |r: &[f64]| r.iter().map(|v| v * v).sum::<f64>();
    let mut r = f(&z)?;
    let (mut lam, mut iters) = (1e-3, 0);
    while iters < max_iter && norm(&r) > 1e-24 {
        iters += 1;
        let mut j = vec![vec![0.0; nz]; r.len()];
        for c in 0..nz {
            let h = 1e-7 * z[c].abs().max(1.0);
            let mut zp = z.clone();
            zp[c] += h;
            let rp = f(&zp)?;
            for i in 0..r.len() {
                j[i][c] = (rp[i] - r[i]) / h;
            }
        }
        let jtj: Vec<f64> = (0..nz).flat_map(|a| (0..nz).map(move |b| (a, b))).map(|(a, b)| (0..r.len()).map(|i| j[i][a] * j[i][b]).sum()).collect();
        let jtr: Vec<f64> = (0..nz).map(|a| -(0..r.len()).map(|i| j[i][a] * r[i]).sum::<f64>()).collect();
        let mut stepped = false;
        for _ in 0..12 {
            let mut aa = jtj.clone();
            for k in 0..nz {
                aa[k * nz + k] += lam * (jtj[k * nz + k] + 1e-9);
            }
            let Some(lu) = Lu::new(aa, nz) else {
                lam *= 10.0;
                continue;
            };
            let mut d = jtr.clone();
            lu.solve(&mut d);
            let zn: Vec<f64> = z.iter().zip(&d).map(|(a, b)| a + b).collect();
            let rn = f(&zn)?;
            if rn.iter().all(|v| v.is_finite()) && norm(&rn) < norm(&r) {
                z = zn;
                r = rn;
                lam = (lam / 3.0).max(1e-12);
                stepped = true;
                break;
            }
            lam *= 4.0;
        }
        if !stepped {
            break;
        }
    }
    Ok((z, r, iters))
}

#[cfg(test)]
mod tests {
    #[test]
    fn solves() {
        let lu = super::Lu::new(vec![0.0, 2.0, 1.0, 1.0, 1.0, 0.0, 3.0, 0.0, 1.0], 3).unwrap();
        let mut b = vec![5.0, 3.0, 6.0]; // x = [1, 2, 1]... check: [0+4+1, 1+2+0, 3+0+1] = [5,3,4]
        b[2] = 4.0;
        lu.solve(&mut b);
        for (v, w) in b.iter().zip([1.0, 2.0, 1.0]) {
            assert!((v - w).abs() < 1e-12);
        }
        assert!(super::Lu::new(vec![1.0, 2.0, 2.0, 4.0], 2).is_none());
    }
}
