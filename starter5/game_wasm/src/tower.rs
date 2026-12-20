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
    // skalar NaN atau tak hingga membuat hasil false
    if scalars.iter().any(|k| !k.is_finite()) {
        return false;
    }
    // 1. vektor nol harus anggota
    if !in_set([0.0, 0.0, 0.0]) {
        return false;
    }
    // hanya sampel anggota yang diperiksa
    let members: Vec<Vec3> = samples.iter().copied().filter(|&s| in_set(s)).collect();
    // 2. tertutup terhadap penjumlahan (semua pasangan, termasuk dengan dirinya sendiri)
    for i in 0..members.len() {
        for j in i..members.len() {
            let (u, v) = (members[i], members[j]);
            if !in_set([u[0] + v[0], u[1] + v[1], u[2] + v[2]]) {
                return false;
            }
        }
    }
    // 3. tertutup terhadap perkalian skalar
    for &u in &members {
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
    fn norm(a: Vec3) -> f64 {
        dot(a, a).sqrt()
    }
    if v1.iter().chain(&v2).chain(&v3).any(|x| !x.is_finite()) {
        return None;
    }
    // e1 sejajar v1
    let n1 = norm(v1);
    if n1 <= EPS {
        return None;
    }
    let e1 = [v1[0] / n1, v1[1] / n1, v1[2] / n1];
    // e2: kurangi proyeksi v2 pada e1, lalu normalisasi
    let p = dot(v2, e1);
    let w2 = [v2[0] - p * e1[0], v2[1] - p * e1[1], v2[2] - p * e1[2]];
    let n2 = norm(w2);
    if n2 <= EPS {
        return None;
    }
    let e2 = [w2[0] / n2, w2[1] / n2, w2[2] / n2];
    // e3: kurangi proyeksi v3 pada e1 dan e2, lalu normalisasi
    let (p1, p2) = (dot(v3, e1), dot(v3, e2));
    let w3 = [
        v3[0] - p1 * e1[0] - p2 * e2[0],
        v3[1] - p1 * e1[1] - p2 * e2[1],
        v3[2] - p1 * e1[2] - p2 * e2[2],
    ];
    let n3 = norm(w3);
    if n3 <= EPS {
        return None;
    }
    let e3 = [w3[0] / n3, w3[1] / n3, w3[2] / n3];
    Some([e1, e2, e3])
}

/// PROGRAM 11 (Minggu 13): Transformasi linear pada vektor, T(v) = A v.
///
/// `col0` dan `col1` adalah kolom pertama dan kedua dari A.
pub fn apply_linear_transform(col0: [f64; 2], col1: [f64; 2], v: [f64; 2]) -> [f64; 2] {
    [
        col0[0] * v[0] + col1[0] * v[1],
        col0[1] * v[0] + col1[1] * v[1],
    ]
}

/// Transformasi linear pada ruang matriks 2 x 2, T(M) = A M B.
///
/// `a`, `m`, `b` disimpan baris per baris: `a[0]` adalah baris pertama A.
/// Perkalian dari kiri (A) dan dari kanan (B) keduanya diterapkan.
pub fn apply_matrix_operator(a: Mat2, m: Mat2, b: Mat2) -> Mat2 {
    fn mul(x: Mat2, y: Mat2) -> Mat2 {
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
    mul(mul(a, m), b)
}

/// MINGGU 14: Nilai eigen matriks 2 x 2 dari persamaan karakteristik.
///
/// `det(A - lambda I) = lambda^2 - tr(A) lambda + det(A) = 0`.
/// Kembalikan `Some((kecil, besar))` terurut menaik. Diskriminan dalam toleransi
/// EPS dianggap nol. Kembalikan `None` jika nilai eigen kompleks atau masukan tak hingga.
pub fn eigenvalues_2x2(a: Mat2) -> Option<(f64, f64)> {
    if a.iter().flatten().any(|x| !x.is_finite()) {
        return None;
    }
    let trace = a[0][0] + a[1][1];
    let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    // lambda^2 - trace * lambda + det = 0
    let mut disc = trace * trace - 4.0 * det;
    if !disc.is_finite() {
        return None;
    }
    if disc.abs() <= EPS {
        disc = 0.0; // akar kembar
    } else if disc < 0.0 {
        return None; // nilai eigen kompleks
    }
    let root = disc.sqrt();
    let small = (trace - root) / 2.0;
    let large = (trace + root) / 2.0;
    Some((small, large))
}

/// MINGGU 14: Satu vektor basis ruang eigen untuk `lambda`, yaitu penyelesaian
/// tak nol dari `(A - lambda I) x = 0`.
///
/// Kembalikan `None` jika `lambda` bukan nilai eigen dari A.
/// Kelipatan skalar tak nol dari vektor eigen juga merupakan jawaban yang benar.
pub fn eigenspace_basis_2x2(a: Mat2, lambda: f64) -> Option<[f64; 2]> {
    if !lambda.is_finite() || a.iter().flatten().any(|x| !x.is_finite()) {
        return None;
    }
    // B = A - lambda I
    let b = [
        [a[0][0] - lambda, a[0][1]],
        [a[1][0], a[1][1] - lambda],
    ];
    let det = b[0][0] * b[1][1] - b[0][1] * b[1][0];
    let size: f64 = b.iter().flatten().map(|x| x.abs()).sum();
    if det.abs() > EPS * (1.0 + size) {
        return None; // lambda bukan nilai eigen
    }
    // pilih baris yang paling besar, vektor tegak lurusnya menyelesaikan B x = 0
    let row_size = |r: [f64; 2]| r[0].abs() + r[1].abs();
    let row = if row_size(b[0]) >= row_size(b[1]) { b[0] } else { b[1] };
    let norm = row[0].hypot(row[1]);
    if norm <= EPS {
        return Some([1.0, 0.0]); // B = 0: seluruh R^2 adalah ruang eigen
    }
    Some([-row[1] / norm, row[0] / norm])
}

/// MINGGU 14: Periksa apakah `v` bukan nol adalah vektor eigen untuk `lambda`.
///
/// Syaratnya `||v|| > EPS` dan `||A v - lambda v|| <= tol * ||v||`.
/// Di atas ambang norma tersebut, toleransi residu bersifat relatif terhadap
/// skala vektor. Kembalikan `false` jika ada masukan yang tidak berhingga
/// atau jika `tol < 0`.
pub fn verify_eigenvector(a: Mat2, lambda: f64, v: [f64; 2], tol: f64) -> bool {
    if a.iter().flatten().any(|x| !x.is_finite())
        || !lambda.is_finite()
        || !v.iter().all(|x| x.is_finite())
        || !tol.is_finite()
        || tol < 0.0
    {
        return false;
    }
    if v[0].hypot(v[1]) <= EPS {
        return false; // vektor nol atau terlalu kecil
    }
    // skala v agar tidak overflow; kondisi ini invarian terhadap skala
    let scale = v[0].abs().max(v[1].abs());
    let u = [v[0] / scale, v[1] / scale];
    let au = [
        a[0][0] * u[0] + a[0][1] * u[1],
        a[1][0] * u[0] + a[1][1] * u[1],
    ];
    let residual = (au[0] - lambda * u[0]).hypot(au[1] - lambda * u[1]);
    residual <= tol * u[0].hypot(u[1])
}

#[cfg(test)]
mod tests;
