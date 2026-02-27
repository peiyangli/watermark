use ndarray::{Array2, Array3, s};
use crate::transforms::{dct_2d, idct_2d, dwt2_haar, idwt2_haar, svd};
use crate::utils::{rgb_to_yuv, yuv_to_rgb, add_border_if_needed, random_shuffle_strategy, one_dim_kmeans};

pub struct WaterMarkCore {
    pub block_shape: (usize, usize),
    pub password_img: u64,
    pub d1: f32,
    pub d2: f32,
    
    pub img: Option<Array3<f32>>,
    pub img_yuv: Option<Array3<f32>>,
    pub img_shape: (usize, usize),
    pub ca_shape: (usize, usize),
    pub ca_block_shape: (usize, usize, usize, usize),
    pub part_shape: (usize, usize),
    
    pub ca: Vec<Array2<f32>>,
    pub hvd: Vec<(Array2<f32>, Array2<f32>, Array2<f32>)>,
    pub ca_block: Vec<Vec<Array2<f32>>>,
    
    pub wm_bit: Vec<bool>,
    pub wm_size: usize,
    pub block_num: usize,
    pub block_index: Vec<(usize, usize)>,
    pub idx_shuffle: Vec<Vec<usize>>,
    
    pub alpha: Option<Array2<u8>>,
    pub fast_mode: bool,
}

impl WaterMarkCore {
    pub fn new(password_img: u64, fast_mode: bool) -> Self {
        WaterMarkCore {
            block_shape: (4, 4),
            password_img,
            d1: 36.0,
            d2: 20.0,
            
            img: None,
            img_yuv: None,
            img_shape: (0, 0),
            ca_shape: (0, 0),
            ca_block_shape: (0, 0, 0, 0),
            part_shape: (0, 0),
            
            ca: vec![Array2::zeros((0, 0)); 3],
            hvd: vec![(Array2::zeros((0, 0)), Array2::zeros((0, 0)), Array2::zeros((0, 0))); 3],
            ca_block: vec![Vec::new(); 3],
            
            wm_bit: Vec::new(),
            wm_size: 0,
            block_num: 0,
            block_index: Vec::new(),
            idx_shuffle: Vec::new(),
            
            alpha: None,
            fast_mode,
        }
    }
    
    pub fn init_block_index(&mut self) {
        self.block_num = self.ca_block_shape.0 * self.ca_block_shape.1;
        if self.wm_size > self.block_num {
            panic!("Watermark size {} exceeds maximum capacity {}. \
                   Try using a larger image (current: {}x{}) or shorter watermark content. \
                   Maximum bits for current image: {} (approx {} characters)", 
                   self.wm_size, self.block_num, 
                   self.img_shape.0, self.img_shape.1,
                   self.block_num, self.block_num / 8);
        }
        
        self.part_shape = (self.ca_block_shape.0 * self.block_shape.0,
                          self.ca_block_shape.1 * self.block_shape.1);
        
        self.block_index.clear();
        for i in 0..self.ca_block_shape.0 {
            for j in 0..self.ca_block_shape.1 {
                self.block_index.push((i, j));
            }
        }
    }
    
    pub fn read_img_arr(&mut self, img: Array3<f32>, alpha: Option<Array2<u8>>) {
        self.alpha = alpha;
        self.img = Some(img.clone());
        self.img_shape = (img.shape()[0], img.shape()[1]);
        
        // Convert to YUV and add border if needed
        let img_yuv = rgb_to_yuv(&img);
        self.img_yuv = Some(add_border_if_needed(&img_yuv));
        
        let yuv_shape = self.img_yuv.as_ref().unwrap().shape();
        self.ca_shape = ((yuv_shape[0] + 1) / 2, (yuv_shape[1] + 1) / 2);
        
        self.ca_block_shape = (
            self.ca_shape.0 / self.block_shape.0,
            self.ca_shape.1 / self.block_shape.1,
            self.block_shape.0,
            self.block_shape.1,
        );
        
        // Perform DWT on each channel
        self.ca.clear();
        self.hvd.clear();
        self.ca_block.clear();
        
        for channel in 0..3 {
            let channel_data = self.img_yuv.as_ref().unwrap().slice(s![.., .., channel]).to_owned();
            let (ca, hvd) = dwt2_haar(&channel_data);
            
            self.ca.push(ca.clone());
            self.hvd.push(hvd);
            
            // Create blocks for this channel
            let mut blocks = Vec::new();
            for i in 0..self.ca_block_shape.0 {
                for j in 0..self.ca_block_shape.1 {
                    let block = ca.slice(s![
                        i * self.block_shape.0..(i + 1) * self.block_shape.0,
                        j * self.block_shape.1..(j + 1) * self.block_shape.1
                    ]).to_owned();
                    blocks.push(block);
                }
            }
            self.ca_block.push(blocks);
        }
    }
    
    pub fn read_wm(&mut self, wm_bit: Vec<bool>) {
        self.wm_size = wm_bit.len();
        self.wm_bit = wm_bit;
    }
    
    pub fn get_capacity(&self) -> usize {
        self.ca_block_shape.0 * self.ca_block_shape.1
    }
    
    pub fn can_embed(&self) -> bool {
        self.wm_size <= self.get_capacity()
    }
    
    fn block_add_wm_slow(&self, block: &Array2<f32>, shuffler: &[usize], i: usize) -> Array2<f32> {
        let wm_1 = if self.wm_bit[i % self.wm_size] { 1.0 } else { 0.0 };
        let block_dct = dct_2d(block);
        
        // Flatten and shuffle
        let block_dct_flat: Vec<f32> = block_dct.iter().cloned().collect();
        let mut block_dct_shuffled = vec![0.0; block_dct_flat.len()];
        for (idx, &shuffle_idx) in shuffler.iter().enumerate() {
            block_dct_shuffled[idx] = block_dct_flat[shuffle_idx];
        }
        
        // Reshape to block
        let mut block_dct_shuffled_2d = Array2::zeros(self.block_shape);
        for i in 0..self.block_shape.0 {
            for j in 0..self.block_shape.1 {
                block_dct_shuffled_2d[[i, j]] = block_dct_shuffled[i * self.block_shape.1 + j];
            }
        }
        
        // SVD
        let (u, mut s, v) = svd(&block_dct_shuffled_2d);
        
        // Modify singular values
        s[0] = (s[0] / self.d1).floor() * self.d1 + self.d1 * (0.25 + 0.5 * wm_1);
        if self.d2 > 0.0 && s.len() > 1 {
            s[1] = (s[1] / self.d2).floor() * self.d2 + self.d2 * (0.25 + 0.5 * wm_1);
        }
        
        // Reconstruct
        let mut s_matrix = Array2::zeros((u.shape()[0], v.shape()[0]));
        for i in 0..s.len().min(s_matrix.shape()[0]).min(s_matrix.shape()[1]) {
            s_matrix[[i, i]] = s[i];
        }
        
        let reconstructed = u.dot(&s_matrix).dot(&v);
        
        // Unshuffle
        let reconstructed_flat: Vec<f32> = reconstructed.iter().cloned().collect();
        let mut block_dct_unshuffled = vec![0.0; reconstructed_flat.len()];
        for (idx, &shuffle_idx) in shuffler.iter().enumerate() {
            block_dct_unshuffled[shuffle_idx] = reconstructed_flat[idx];
        }
        
        // Reshape and IDCT
        let mut block_dct_unshuffled_2d = Array2::zeros(self.block_shape);
        for i in 0..self.block_shape.0 {
            for j in 0..self.block_shape.1 {
                block_dct_unshuffled_2d[[i, j]] = block_dct_unshuffled[i * self.block_shape.1 + j];
            }
        }
        
        idct_2d(&block_dct_unshuffled_2d)
    }
    
    fn block_add_wm_fast(&self, block: &Array2<f32>, _shuffler: &[usize], i: usize) -> Array2<f32> {
        let wm_1 = if self.wm_bit[i % self.wm_size] { 1.0 } else { 0.0 };
        let block_dct = dct_2d(block);
        
        // SVD directly
        let (u, mut s, v) = svd(&block_dct);
        
        // Modify singular values
        s[0] = (s[0] / self.d1).floor() * self.d1 + self.d1 * (0.25 + 0.5 * wm_1);
        
        // Reconstruct
        let mut s_matrix = Array2::zeros((u.shape()[0], v.shape()[0]));
        for i in 0..s.len().min(s_matrix.shape()[0]).min(s_matrix.shape()[1]) {
            s_matrix[[i, i]] = s[i];
        }
        
        let reconstructed = u.dot(&s_matrix).dot(&v);
        idct_2d(&reconstructed)
    }
    
    pub fn embed(&mut self) -> Array3<f32> {
        self.init_block_index();
        
        // Generate shuffle indices
        self.idx_shuffle = random_shuffle_strategy(
            self.password_img,
            self.block_num,
            self.block_shape.0 * self.block_shape.1
        );
        
        let mut embed_ca = self.ca.clone();
        let mut embed_yuv = vec![Array2::zeros((0, 0)); 3];
        
        for channel in 0..3 {
            // Process each block
            for i in 0..self.block_num {
                let (block_i, block_j) = self.block_index[i];
                let block_idx = block_i * self.ca_block_shape.1 + block_j;
                let block = &self.ca_block[channel][block_idx];
                
                let embedded_block = if self.fast_mode {
                    self.block_add_wm_fast(block, &self.idx_shuffle[i], i)
                } else {
                    self.block_add_wm_slow(block, &self.idx_shuffle[i], i)
                };
                
                // Put the block back
                for bi in 0..self.block_shape.0 {
                    for bj in 0..self.block_shape.1 {
                        let gi = block_i * self.block_shape.0 + bi;
                        let gj = block_j * self.block_shape.1 + bj;
                        if gi < self.part_shape.0 && gj < self.part_shape.1 {
                            embed_ca[channel][[gi, gj]] = embedded_block[[bi, bj]];
                        }
                    }
                }
            }
            
            // Inverse DWT
            embed_yuv[channel] = idwt2_haar(&embed_ca[channel], &self.hvd[channel]);
        }
        
        // Combine channels
        let yuv_shape = self.img_yuv.as_ref().unwrap().shape();
        let mut embed_img_yuv = Array3::zeros((yuv_shape[0], yuv_shape[1], 3));
        for channel in 0..3 {
            for i in 0..yuv_shape[0] {
                for j in 0..yuv_shape[1] {
                    if i < embed_yuv[channel].shape()[0] && j < embed_yuv[channel].shape()[1] {
                        embed_img_yuv[[i, j, channel]] = embed_yuv[channel][[i, j]];
                    }
                }
            }
        }
        
        // Crop to original size
        let mut cropped_yuv = Array3::zeros((self.img_shape.0, self.img_shape.1, 3));
        for i in 0..self.img_shape.0 {
            for j in 0..self.img_shape.1 {
                for k in 0..3 {
                    cropped_yuv[[i, j, k]] = embed_img_yuv[[i, j, k]];
                }
            }
        }
        
        // Convert back to RGB
        let embed_img = yuv_to_rgb(&cropped_yuv);
        
        // Clip values
        let shape = embed_img.shape();
        let mut clipped = Array3::zeros((shape[0], shape[1], shape[2]));
        for i in 0..shape[0] {
            for j in 0..shape[1] {
                for k in 0..shape[2] {
                    clipped[[i, j, k]] = embed_img[[i, j, k]].max(0.0).min(255.0);
                }
            }
        }
        
        clipped
    }
    
    fn block_get_wm_slow(&self, block: &Array2<f32>, shuffler: &[usize]) -> f32 {
        let block_dct = dct_2d(block);
        
        // Flatten and shuffle
        let block_dct_flat: Vec<f32> = block_dct.iter().cloned().collect();
        let mut block_dct_shuffled = vec![0.0; block_dct_flat.len()];
        for (idx, &shuffle_idx) in shuffler.iter().enumerate() {
            block_dct_shuffled[idx] = block_dct_flat[shuffle_idx];
        }
        
        // Reshape to block
        let mut block_dct_shuffled_2d = Array2::zeros(self.block_shape);
        for i in 0..self.block_shape.0 {
            for j in 0..self.block_shape.1 {
                block_dct_shuffled_2d[[i, j]] = block_dct_shuffled[i * self.block_shape.1 + j];
            }
        }
        
        // SVD
        let (_u, s, _v) = svd(&block_dct_shuffled_2d);
        
        // Extract watermark
        let wm = if s[0] % self.d1 > self.d1 / 2.0 { 1.0 } else { 0.0 };
        
        if self.d2 > 0.0 && s.len() > 1 {
            let tmp = if s[1] % self.d2 > self.d2 / 2.0 { 1.0 } else { 0.0 };
            (wm * 3.0 + tmp) / 4.0
        } else {
            wm
        }
    }
    
    fn block_get_wm_fast(&self, block: &Array2<f32>, _shuffler: &[usize]) -> f32 {
        let block_dct = dct_2d(block);
        let (_u, s, _v) = svd(&block_dct);
        
        if s[0] % self.d1 > self.d1 / 2.0 { 1.0 } else { 0.0 }
    }
    
    pub fn extract_raw(&mut self, img: Array3<f32>, alpha: Option<Array2<u8>>) -> Array2<f32> {
        self.read_img_arr(img, alpha);
        self.init_block_index();
        
        let mut wm_block_bit = Array2::zeros((3, self.block_num));
        
        self.idx_shuffle = random_shuffle_strategy(
            self.password_img,
            self.block_num,
            self.block_shape.0 * self.block_shape.1
        );
        
        for channel in 0..3 {
            for i in 0..self.block_num {
                let (block_i, block_j) = self.block_index[i];
                let block_idx = block_i * self.ca_block_shape.1 + block_j;
                let block = &self.ca_block[channel][block_idx];
                
                let wm = if self.fast_mode {
                    self.block_get_wm_fast(block, &self.idx_shuffle[i])
                } else {
                    self.block_get_wm_slow(block, &self.idx_shuffle[i])
                };
                
                wm_block_bit[[channel, i]] = wm;
            }
        }
        
        wm_block_bit
    }
    
    pub fn extract_avg(&self, wm_block_bit: &Array2<f32>) -> Vec<f32> {
        let mut wm_avg = vec![0.0; self.wm_size];
        
        for i in 0..self.wm_size {
            let mut sum = 0.0;
            let mut count = 0;
            
            for j in (i..self.block_num).step_by(self.wm_size) {
                for channel in 0..3 {
                    sum += wm_block_bit[[channel, j]];
                    count += 1;
                }
            }
            
            wm_avg[i] = sum / count as f32;
        }
        
        wm_avg
    }
    
    pub fn extract(&mut self, img: Array3<f32>, alpha: Option<Array2<u8>>, wm_shape: (usize, usize)) -> Vec<f32> {
        self.wm_size = wm_shape.0 * wm_shape.1;
        let wm_block_bit = self.extract_raw(img, alpha);
        self.extract_avg(&wm_block_bit)
    }
    
    pub fn extract_with_kmeans(&mut self, img: Array3<f32>, alpha: Option<Array2<u8>>, wm_shape: (usize, usize)) -> Vec<bool> {
        let wm_avg = self.extract(img, alpha, wm_shape);
        one_dim_kmeans(&wm_avg)
    }
}