pub const EPS: f64 = 1e-6;

pub type Mat2 = [[f64; 2]; 2];
pub type Vec3 = [f64; 3];

/// PROGRAM 8 (Minggu 10): Periksa syarat subruang pada sampel.
///
/// `in_set` adalah aturan keanggotaan himpunan bagian dari R^3.
/// Kembalikan `true` hanya jika ketiga syarat terpenuhi pada sampel:
/// 1. vektor nol anggota himpunan,
/// 2. untuk setiap pasangan sampel yang anggota, u + v juga anggota,
/// 3. untuk setiap skalar dan sampel yang anggota, k * u juga anggota.
///
/// Sampel yang bukan anggota diabaikan. Skalar `NaN` atau ±∞ membuat hasil `false`.
/// Hasil `true` hanya berlaku untuk sampel yang diperiksa.
pub fn is_subspace_under_samples(
    in_set: impl Fn(Vec3) -> bool,
    samples: &[Vec3],
    scalars: &[f64],
) -> bool {
    if scalars.iter().any(|k| !k.is_finite()) {
        return false;
    }
    if !in_set([0.0, 0.0, 0.0]) {
        return false;
    }
    let members: Vec<Vec3> = samples.iter().copied().filter(|&u| in_set(u)).collect();
    for &u in &members {
        for &v in &members {
            if !in_set([u[0] + v[0], u[1] + v[1], u[2] + v[2]]) {
                return false;
            }
        }
        for &k in scalars {
            if !in_set([k * u[0], k * u[1], k * u[2]]) {
                return false;
            }
        }
    }
    true
}


/// PROGRAM 10 (Minggu 12): Ortogonalisasi dan normalisasi Gram-Schmidt di R^3.
///
/// Kembalikan `[e1, e2, e3]` yang ortonormal dan menjangkau ruang yang sama
/// dengan vektor input, dengan `e1` sejajar `v1` dan `span(e1, e2) = span(v1, v2)`.
/// Tanda tiap vektor basis bebas.
/// Kembalikan `None` jika ada residual yang normanya <= EPS atau ada masukan
/// yang tidak berhingga.
pub fn gram_schmidt_3d(v1: Vec3, v2: Vec3, v3: Vec3) -> Option<[Vec3; 3]> {
    fn dot(a: Vec3, b: Vec3) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }
    // Kurangi proyeksi pada setiap basis yang sudah ada, lalu normalisasi sisanya.
    // Residu bernorma <= EPS berarti vektor bergantung linear pada vektor sebelumnya.
    fn orthonormalize(v: Vec3, basis: &[Vec3]) -> Option<Vec3> {
        let mut u = v;
        for &e in basis {
            let k = dot(u, e); // proyeksi dihitung dari sisa terbaru (Gram-Schmidt termodifikasi)
            for i in 0..3 {
                u[i] -= k * e[i];
            }
        }
        let norm = dot(u, u).sqrt();
        if !norm.is_finite() || norm <= EPS {
            return None;
        }
        Some([u[0] / norm, u[1] / norm, u[2] / norm])
    }
    if ![v1, v2, v3].iter().flatten().all(|x| x.is_finite()) {
        return None;
    }
    let e1 = orthonormalize(v1, &[])?;
    let e2 = orthonormalize(v2, &[e1])?;
    let e3 = orthonormalize(v3, &[e1, e2])?;
    Some([e1, e2, e3])
}

/// PROGRAM 11 (Minggu 13): Transformasi linear pada vektor, T(v) = A v.
///
/// `col0` dan `col1` adalah kolom pertama dan kedua dari A.
pub fn apply_linear_transform(col0: [f64; 2], col1: [f64; 2], v: [f64; 2]) -> [f64; 2] {
    // A v = v[0] * (kolom pertama) + v[1] * (kolom kedua).
    [
        col0[0] * v[0] + col1[0] * v[1],
        col0[1] * v[0] + col1[1] * v[1],
    ]
}

fn multiply_2x2(x: Mat2, y: Mat2) -> Mat2 {
    let mut out = [[0.0; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            for k in 0..2 {
                out[i][j] += x[i][k] * y[k][j];
            }
        }
    }
    out
}

/// Transformasi linear pada ruang matriks 2 x 2, T(M) = A M B.
///
/// `a`, `m`, `b` disimpan baris per baris: `a[0]` adalah baris pertama A.
/// Perkalian dari kiri (A) dan dari kanan (B) keduanya diterapkan.
pub fn apply_matrix_operator(a: Mat2, m: Mat2, b: Mat2) -> Mat2 {
    // T(M) = A M B: urutan perkalian penting, A di kiri dan B di kanan.
    multiply_2x2(multiply_2x2(a, m), b)
}

/// MINGGU 14: Nilai eigen matriks 2 x 2 dari persamaan karakteristik.
///
/// `det(A - lambda I) = lambda^2 - tr(A) lambda + det(A) = 0`.
/// Kembalikan `Some((kecil, besar))` terurut menaik. Diskriminan dalam toleransi
/// EPS dianggap nol. Kembalikan `None` jika nilai eigen kompleks atau masukan tak hingga.
pub fn eigenvalues_2x2(a: Mat2) -> Option<(f64, f64)> {
    if !a.iter().flatten().all(|x| x.is_finite()) {
        return None;
    }
    let trace = a[0][0] + a[1][1];
    let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    let disc = trace * trace - 4.0 * det;
    if !disc.is_finite() {
        return None; // overflow pada masukan yang sangat besar
    }
    if disc.abs() <= EPS {
        // Diskriminan dalam toleransi dianggap nol: akar kembar.
        return Some((trace / 2.0, trace / 2.0));
    }
    if disc < 0.0 {
        return None; // nilai eigen kompleks
    }
    let root = disc.sqrt();
    Some(((trace - root) / 2.0, (trace + root) / 2.0))
}

/// MINGGU 14: Satu vektor basis ruang eigen untuk `lambda`, yaitu penyelesaian
/// tak nol dari `(A - lambda I) x = 0`.
///
/// Kembalikan `None` jika `lambda` bukan nilai eigen dari A.
/// Kelipatan skalar tak nol dari vektor eigen juga merupakan jawaban yang benar.
pub fn eigenspace_basis_2x2(a: Mat2, lambda: f64) -> Option<[f64; 2]> {
    if !lambda.is_finite() || !a.iter().flatten().all(|x| x.is_finite()) {
        return None;
    }

    // B = A - lambda I = [[p, q], [r, s]]
    let (p, q, r, s) = (a[0][0] - lambda, a[0][1], a[1][0], a[1][1] - lambda);
    // Vektor (-q, p) tegak lurus baris 1 dan (-s, r) tegak lurus baris 2,
    // sehingga masing-masing menyelesaikan satu persamaan. Pilih yang lebih panjang
    // agar pembagian saat normalisasi stabil.
    let (c1, c2) = ([-q, p], [-s, r]);
    let (n1, n2) = (q.hypot(p), s.hypot(r));
    let (c, n) = if n1 >= n2 { (c1, n1) } else { (c2, n2) };
    if !n.is_finite() {
        return None;
    }
    if n <= EPS {
        return Some([1.0, 0.0]); // A - lambda I = 0: seluruh R^2 adalah ruang eigen
    }
    let x = [c[0] / n, c[1] / n];
    // Jika lambda bukan nilai eigen, B tak singular dan persamaan lainnya tidak terpenuhi.
    let scale = a.iter().flatten().fold(lambda.abs().max(1.0), |m, v| m.max(v.abs()));
    let residual = (p * x[0] + q * x[1]).hypot(r * x[0] + s * x[1]);
    if residual > EPS * scale {
        return None;
    }
    Some(x)
}

/// MINGGU 14: Periksa apakah `v` bukan nol adalah vektor eigen untuk `lambda`.
///
/// Syaratnya `||v|| > EPS` dan `||A v - lambda v|| <= tol * ||v||`.
/// Di atas ambang norma tersebut, toleransi residu bersifat relatif terhadap
/// skala vektor. Kembalikan `false` jika ada masukan yang tidak berhingga
/// atau jika `tol < 0`.
pub fn verify_eigenvector(a: Mat2, lambda: f64, v: [f64; 2], tol: f64) -> bool {
    let finite = a.iter().flatten().all(|x| x.is_finite())
        && lambda.is_finite()
        && v.iter().all(|x| x.is_finite())
        && tol.is_finite();
    if !finite || tol < 0.0 {
        return false;
    }
    if v[0].hypot(v[1]) <= EPS {
        return false;
    }
    let s = v[0].abs().max(v[1].abs());
    let u = [v[0] / s, v[1] / s];
    let r0 = a[0][0] * u[0] + a[0][1] * u[1] - lambda * u[0];
    let r1 = a[1][0] * u[0] + a[1][1] * u[1] - lambda * u[1];
    let residual = r0.hypot(r1);
    residual.is_finite() && residual <= tol * u[0].hypot(u[1])
}

#[cfg(test)]
mod tests;
