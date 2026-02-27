use ndarray::Array2;
use nalgebra::{DMatrix, SVD};
use std::f32::consts::PI;

pub fn dct_2d(input: &Array2<f32>) -> Array2<f32> {
    let (rows, cols) = input.dim();
    let mut output = Array2::zeros((rows, cols));
    
    for u in 0..rows {
        for v in 0..cols {
            let mut sum = 0.0;
            for i in 0..rows {
                for j in 0..cols {
                    let cos_u = ((2 * i + 1) as f32 * u as f32 * PI / (2.0 * rows as f32)).cos();
                    let cos_v = ((2 * j + 1) as f32 * v as f32 * PI / (2.0 * cols as f32)).cos();
                    sum += input[[i, j]] * cos_u * cos_v;
                }
            }
            
            let cu = if u == 0 { 1.0 / (rows as f32).sqrt() } else { (2.0 / rows as f32).sqrt() };
            let cv = if v == 0 { 1.0 / (cols as f32).sqrt() } else { (2.0 / cols as f32).sqrt() };
            
            output[[u, v]] = cu * cv * sum;
        }
    }
    
    output
}

pub fn idct_2d(input: &Array2<f32>) -> Array2<f32> {
    let (rows, cols) = input.dim();
    let mut output = Array2::zeros((rows, cols));
    
    for i in 0..rows {
        for j in 0..cols {
            let mut sum = 0.0;
            for u in 0..rows {
                for v in 0..cols {
                    let cu = if u == 0 { 1.0 / (rows as f32).sqrt() } else { (2.0 / rows as f32).sqrt() };
                    let cv = if v == 0 { 1.0 / (cols as f32).sqrt() } else { (2.0 / cols as f32).sqrt() };
                    let cos_u = ((2 * i + 1) as f32 * u as f32 * PI / (2.0 * rows as f32)).cos();
                    let cos_v = ((2 * j + 1) as f32 * v as f32 * PI / (2.0 * cols as f32)).cos();
                    sum += cu * cv * input[[u, v]] * cos_u * cos_v;
                }
            }
            output[[i, j]] = sum;
        }
    }
    
    output
}

pub fn dwt2_haar(input: &Array2<f32>) -> (Array2<f32>, (Array2<f32>, Array2<f32>, Array2<f32>)) {
    let (rows, cols) = input.dim();
    let half_rows = rows / 2;
    let half_cols = cols / 2;
    
    // First apply 1D transform on rows
    let mut temp = Array2::zeros((rows, cols));
    for i in 0..rows {
        for j in 0..half_cols {
            let a = input[[i, 2 * j]];
            let b = input[[i, 2 * j + 1]];
            temp[[i, j]] = (a + b) / 2.0_f32.sqrt();  // Low pass
            temp[[i, j + half_cols]] = (a - b) / 2.0_f32.sqrt();  // High pass
        }
    }
    
    // Then apply 1D transform on columns
    let mut ca = Array2::zeros((half_rows, half_cols));
    let mut ch = Array2::zeros((half_rows, half_cols));
    let mut cv = Array2::zeros((half_rows, half_cols));
    let mut cd = Array2::zeros((half_rows, half_cols));
    
    for j in 0..half_cols {
        for i in 0..half_rows {
            let a = temp[[2 * i, j]];
            let b = temp[[2 * i + 1, j]];
            ca[[i, j]] = (a + b) / 2.0_f32.sqrt();  // LL (approximation)
            cv[[i, j]] = (a - b) / 2.0_f32.sqrt();  // LH (vertical detail)
        }
    }
    
    for j in half_cols..cols {
        for i in 0..half_rows {
            let a = temp[[2 * i, j]];
            let b = temp[[2 * i + 1, j]];
            ch[[i, j - half_cols]] = (a + b) / 2.0_f32.sqrt();  // HL (horizontal detail)
            cd[[i, j - half_cols]] = (a - b) / 2.0_f32.sqrt();  // HH (diagonal detail)
        }
    }
    
    (ca, (ch, cv, cd))
}

pub fn idwt2_haar(ca: &Array2<f32>, hvd: &(Array2<f32>, Array2<f32>, Array2<f32>)) -> Array2<f32> {
    let (half_rows, half_cols) = ca.dim();
    let rows = half_rows * 2;
    let cols = half_cols * 2;
    
    let (ch, cv, cd) = hvd;
    
    // First reconstruct columns
    let mut temp = Array2::zeros((rows, cols));
    
    for j in 0..half_cols {
        for i in 0..half_rows {
            let ll = ca[[i, j]];
            let lh = cv[[i, j]];
            temp[[2 * i, j]] = (ll + lh) / 2.0_f32.sqrt();
            temp[[2 * i + 1, j]] = (ll - lh) / 2.0_f32.sqrt();
        }
    }
    
    for j in 0..half_cols {
        for i in 0..half_rows {
            let hl = ch[[i, j]];
            let hh = cd[[i, j]];
            temp[[2 * i, j + half_cols]] = (hl + hh) / 2.0_f32.sqrt();
            temp[[2 * i + 1, j + half_cols]] = (hl - hh) / 2.0_f32.sqrt();
        }
    }
    
    // Then reconstruct rows
    let mut output = Array2::zeros((rows, cols));
    for i in 0..rows {
        for j in 0..half_cols {
            let l = temp[[i, j]];
            let h = temp[[i, j + half_cols]];
            output[[i, 2 * j]] = (l + h) / 2.0_f32.sqrt();
            output[[i, 2 * j + 1]] = (l - h) / 2.0_f32.sqrt();
        }
    }
    
    output
}

pub fn svd(input: &Array2<f32>) -> (Array2<f32>, Vec<f32>, Array2<f32>) {
    let (rows, cols) = input.dim();
    let mut dmatrix = DMatrix::zeros(rows, cols);
    
    for i in 0..rows {
        for j in 0..cols {
            dmatrix[(i, j)] = input[[i, j]];
        }
    }
    
    let svd = SVD::new(dmatrix, true, true);
    let u = svd.u.unwrap();
    let s = svd.singular_values;
    let v_t = svd.v_t.unwrap();
    
    let mut u_array = Array2::zeros((rows, rows));
    let mut v_array = Array2::zeros((cols, cols));
    let mut s_vec = Vec::new();
    
    for i in 0..rows {
        for j in 0..rows {
            u_array[[i, j]] = u[(i, j)];
        }
    }
    
    for i in 0..cols {
        for j in 0..cols {
            v_array[[i, j]] = v_t[(i, j)];
        }
    }
    
    for i in 0..s.len() {
        s_vec.push(s[i]);
    }
    
    (u_array, s_vec, v_array)
}