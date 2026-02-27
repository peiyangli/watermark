pub mod bwm_core;
pub mod watermark;
pub mod transforms;
pub mod utils;
pub mod attacks;
pub mod recover;
pub mod attack_test;
pub mod crop_test;
pub mod resize_test;
pub mod brightness_test;
pub mod brightness_demo;
pub mod occlusion_test;

// FFI和JNI模块
pub mod ffi;

#[cfg(feature = "jni")]
pub mod jni;

// 公开API
pub use watermark::{WaterMark, WatermarkContent, ExtractMode, ExtractedWatermark};
pub use bwm_core::WaterMarkCore;

// 重新导出FFI API供C/C++使用
pub use ffi::*;