use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_uint};
use std::ptr;
use std::slice;
use crate::watermark::{WaterMark, WatermarkContent, ExtractMode, ExtractedWatermark};
use crate::utils::array_to_image;
use image::DynamicImage;

// 错误码定义
pub const BWM_SUCCESS: c_int = 0;
pub const BWM_ERROR_INVALID_PARAMS: c_int = -1;
pub const BWM_ERROR_INSUFFICIENT_CAPACITY: c_int = -2;
pub const BWM_ERROR_FILE_IO: c_int = -3;
pub const BWM_ERROR_MEMORY: c_int = -4;
pub const BWM_ERROR_IMAGE_FORMAT: c_int = -5;

// 水印类型枚举
#[repr(C)]
pub enum BWMWatermarkType {
    String = 0,
    ImageGrayscale = 1,
    Bits = 2,
}

// 提取模式枚举
#[repr(C)]
#[derive(Copy, Clone)]
pub enum BWMExtractMode {
    String = 0,
    ImageGrayscale = 1,
    Bits = 2,
}

// 水印实例句柄
#[repr(C)]
pub struct BWMHandle {
    watermark: *mut WaterMark,
}

// 图像数据结构
#[repr(C)]
pub struct BWMImageData {
    pub data: *mut u8,
    pub width: c_uint,
    pub height: c_uint,
    pub channels: c_uint,
    pub data_len: c_uint,
}

// 字符串结果结构
#[repr(C)]
pub struct BWMStringResult {
    pub data: *mut c_char,
    pub length: c_uint,
}

// 比特数组结果结构
#[repr(C)]
pub struct BWMBitsResult {
    pub data: *mut u8,  // 0 或 1
    pub length: c_uint,
}

/// 创建水印实例
#[no_mangle]
pub extern "C" fn bwm_create(
    password_wm: u64,
    password_img: u64,
    fast_mode: c_int,
) -> *mut BWMHandle {
    let watermark = Box::new(WaterMark::new(
        password_wm,
        password_img,
        fast_mode != 0,
    ));

    let handle = Box::new(BWMHandle {
        watermark: Box::into_raw(watermark),
    });

    Box::into_raw(handle)
}

/// 销毁水印实例
#[no_mangle]
pub extern "C" fn bwm_destroy(handle: *mut BWMHandle) {
    if !handle.is_null() {
        unsafe {
            let handle = Box::from_raw(handle);
            if !handle.watermark.is_null() {
                let _ = Box::from_raw(handle.watermark);
            }
        }
    }
}

/// 从文件读取图像
#[no_mangle]
pub extern "C" fn bwm_read_image_file(
    handle: *mut BWMHandle,
    filename: *const c_char,
) -> c_int {
    if handle.is_null() || filename.is_null() {
        return BWM_ERROR_INVALID_PARAMS;
    }

    unsafe {
        let handle = &mut *handle;
        if handle.watermark.is_null() {
            return BWM_ERROR_INVALID_PARAMS;
        }

        let watermark = &mut *handle.watermark;
        let filename_str = match CStr::from_ptr(filename).to_str() {
            Ok(s) => s,
            Err(_) => return BWM_ERROR_INVALID_PARAMS,
        };

        match watermark.read_img_from_file(filename_str) {
            Ok(_) => BWM_SUCCESS,
            Err(_) => BWM_ERROR_FILE_IO,
        }
    }
}

/// 从内存读取图像数据
#[no_mangle]
pub extern "C" fn bwm_read_image_data(
    handle: *mut BWMHandle,
    image_data: *const BWMImageData,
) -> c_int {
    if handle.is_null() || image_data.is_null() {
        return BWM_ERROR_INVALID_PARAMS;
    }

    unsafe {
        let handle = &mut *handle;
        let image_data = &*image_data;

        if handle.watermark.is_null() || image_data.data.is_null() {
            return BWM_ERROR_INVALID_PARAMS;
        }

        let watermark = &mut *handle.watermark;

        // 将原始数据转换为DynamicImage
        let data_slice = slice::from_raw_parts(
            image_data.data,
            image_data.data_len as usize
        );

        let img = match image_data.channels {
            1 => {
                let gray_data: Vec<u8> = data_slice.to_vec();
                match image::GrayImage::from_vec(
                    image_data.width,
                    image_data.height,
                    gray_data
                ) {
                    Some(img) => DynamicImage::ImageLuma8(img),
                    None => return BWM_ERROR_IMAGE_FORMAT,
                }
            },
            3 => {
                let rgb_data: Vec<u8> = data_slice.to_vec();
                match image::RgbImage::from_vec(
                    image_data.width,
                    image_data.height,
                    rgb_data
                ) {
                    Some(img) => DynamicImage::ImageRgb8(img),
                    None => return BWM_ERROR_IMAGE_FORMAT,
                }
            },
            4 => {
                let rgba_data: Vec<u8> = data_slice.to_vec();
                match image::RgbaImage::from_vec(
                    image_data.width,
                    image_data.height,
                    rgba_data
                ) {
                    Some(img) => DynamicImage::ImageRgba8(img),
                    None => return BWM_ERROR_IMAGE_FORMAT,
                }
            },
            _ => return BWM_ERROR_IMAGE_FORMAT,
        };

        watermark.read_img(&img);
        BWM_SUCCESS
    }
}

/// 设置字符串水印
#[no_mangle]
pub extern "C" fn bwm_set_watermark_string(
    handle: *mut BWMHandle,
    watermark_text: *const c_char,
) -> c_int {
    if handle.is_null() || watermark_text.is_null() {
        return BWM_ERROR_INVALID_PARAMS;
    }

    unsafe {
        let handle = &mut *handle;
        if handle.watermark.is_null() {
            return BWM_ERROR_INVALID_PARAMS;
        }

        let watermark = &mut *handle.watermark;
        let text = match CStr::from_ptr(watermark_text).to_str() {
            Ok(s) => s,
            Err(_) => return BWM_ERROR_INVALID_PARAMS,
        };

        watermark.read_wm(WatermarkContent::String(text.to_string()));
        BWM_SUCCESS
    }
}

/// 设置图像水印
#[no_mangle]
pub extern "C" fn bwm_set_watermark_image(
    handle: *mut BWMHandle,
    image_data: *const BWMImageData,
) -> c_int {
    if handle.is_null() || image_data.is_null() {
        return BWM_ERROR_INVALID_PARAMS;
    }

    unsafe {
        let handle = &mut *handle;
        let image_data = &*image_data;

        if handle.watermark.is_null() || image_data.data.is_null() {
            return BWM_ERROR_INVALID_PARAMS;
        }

        let watermark = &mut *handle.watermark;

        // 只支持灰度图像作为水印
        if image_data.channels != 1 {
            return BWM_ERROR_INVALID_PARAMS;
        }

        let data_slice = slice::from_raw_parts(
            image_data.data,
            image_data.data_len as usize
        );

        let gray_data: Vec<u8> = data_slice.to_vec();
        match image::GrayImage::from_vec(
            image_data.width,
            image_data.height,
            gray_data
        ) {
            Some(img) => {
                watermark.read_wm(WatermarkContent::Image(img));
                BWM_SUCCESS
            },
            None => BWM_ERROR_IMAGE_FORMAT,
        }
    }
}

/// 设置比特数组水印
#[no_mangle]
pub extern "C" fn bwm_set_watermark_bits(
    handle: *mut BWMHandle,
    bits: *const u8,
    length: c_uint,
) -> c_int {
    if handle.is_null() || bits.is_null() || length == 0 {
        return BWM_ERROR_INVALID_PARAMS;
    }

    unsafe {
        let handle = &mut *handle;
        if handle.watermark.is_null() {
            return BWM_ERROR_INVALID_PARAMS;
        }

        let watermark = &mut *handle.watermark;
        let bits_slice = slice::from_raw_parts(bits, length as usize);
        let bool_bits: Vec<bool> = bits_slice.iter().map(|&b| b != 0).collect();

        watermark.read_wm(WatermarkContent::Bits(bool_bits));
        BWM_SUCCESS
    }
}

/// 获取图像容量
#[no_mangle]
pub extern "C" fn bwm_get_capacity(handle: *mut BWMHandle) -> c_uint {
    if handle.is_null() {
        return 0;
    }

    unsafe {
        let handle = &*handle;
        if handle.watermark.is_null() {
            return 0;
        }

        let watermark = &*handle.watermark;
        watermark.get_capacity() as c_uint
    }
}

/// 检查是否可以嵌入水印
#[no_mangle]
pub extern "C" fn bwm_can_embed(handle: *mut BWMHandle) -> c_int {
    if handle.is_null() {
        return 0;
    }

    unsafe {
        let handle = &*handle;
        if handle.watermark.is_null() {
            return 0;
        }

        let watermark = &*handle.watermark;
        if watermark.can_embed_watermark() { 1 } else { 0 }
    }
}

/// 嵌入水印并保存到文件
#[no_mangle]
pub extern "C" fn bwm_embed_to_file(
    handle: *mut BWMHandle,
    output_filename: *const c_char,
) -> c_int {
    if handle.is_null() || output_filename.is_null() {
        return BWM_ERROR_INVALID_PARAMS;
    }

    unsafe {
        let handle = &mut *handle;
        if handle.watermark.is_null() {
            return BWM_ERROR_INVALID_PARAMS;
        }

        let watermark = &mut *handle.watermark;
        let filename = match CStr::from_ptr(output_filename).to_str() {
            Ok(s) => s,
            Err(_) => return BWM_ERROR_INVALID_PARAMS,
        };

        match watermark.embed_to_file(filename) {
            Ok(_) => BWM_SUCCESS,
            Err(_) => BWM_ERROR_FILE_IO,
        }
    }
}

/// 嵌入水印并返回图像数据
#[no_mangle]
pub extern "C" fn bwm_embed_to_data(
    handle: *mut BWMHandle,
    result: *mut BWMImageData,
) -> c_int {
    if handle.is_null() || result.is_null() {
        return BWM_ERROR_INVALID_PARAMS;
    }

    unsafe {
        let handle = &mut *handle;
        if handle.watermark.is_null() {
            return BWM_ERROR_INVALID_PARAMS;
        }

        let watermark = &mut *handle.watermark;
        let embedded_img = watermark.embed();

        // 转换为RGB格式
        let rgb_img = embedded_img.to_rgb8();
        let (width, height) = rgb_img.dimensions();
        let data = rgb_img.into_raw();

        let boxed_data = data.into_boxed_slice();
        let data_len = boxed_data.len();
        let data_ptr = Box::into_raw(boxed_data) as *mut u8;

        (*result).data = data_ptr;
        (*result).width = width;
        (*result).height = height;
        (*result).channels = 3;
        (*result).data_len = data_len as c_uint;

        BWM_SUCCESS
    }
}

/// 从文件提取水印
#[no_mangle]
pub extern "C" fn bwm_extract_from_file(
    handle: *mut BWMHandle,
    input_filename: *const c_char,
    width: c_uint,
    height: c_uint,
    extract_mode: BWMExtractMode,
    result_string: *mut BWMStringResult,
    result_image: *mut BWMImageData,
    result_bits: *mut BWMBitsResult,
) -> c_int {
    if handle.is_null() || input_filename.is_null() {
        return BWM_ERROR_INVALID_PARAMS;
    }

    unsafe {
        let handle = &mut *handle;
        if handle.watermark.is_null() {
            return BWM_ERROR_INVALID_PARAMS;
        }

        let watermark = &mut *handle.watermark;
        let filename = match CStr::from_ptr(input_filename).to_str() {
            Ok(s) => s,
            Err(_) => return BWM_ERROR_INVALID_PARAMS,
        };

        let mode = match extract_mode {
            BWMExtractMode::String => ExtractMode::String,
            BWMExtractMode::ImageGrayscale => ExtractMode::Image,
            BWMExtractMode::Bits => ExtractMode::Bits,
        };

        let shape = (height as usize, width as usize);

        match watermark.extract_from_file(filename, shape, mode) {
            Ok(extracted) => {
                match extracted {
                    ExtractedWatermark::String(s) => {
                        if !result_string.is_null() {
                            let c_string = match CString::new(s) {
                                Ok(cs) => cs,
                                Err(_) => return BWM_ERROR_MEMORY,
                            };
                            let len = c_string.as_bytes().len();
                            (*result_string).data = c_string.into_raw();
                            (*result_string).length = len as c_uint;
                        }
                    },
                    ExtractedWatermark::Image(img) => {
                        if !result_image.is_null() {
                            let gray_img = img.to_luma8();
                            let (w, h) = gray_img.dimensions();
                            let data = gray_img.into_raw();

                            let boxed_data = data.into_boxed_slice();
                            let data_len = boxed_data.len();
                            let data_ptr = Box::into_raw(boxed_data) as *mut u8;

                            (*result_image).data = data_ptr;
                            (*result_image).width = w;
                            (*result_image).height = h;
                            (*result_image).channels = 1;
                            (*result_image).data_len = data_len as c_uint;
                        }
                    },
                    ExtractedWatermark::Bits(bits) => {
                        if !result_bits.is_null() {
                            let bit_data: Vec<u8> = bits.iter().map(|&b| if b { 1 } else { 0 }).collect();
                            let boxed_data = bit_data.into_boxed_slice();
                            let len = boxed_data.len();
                            let data_ptr = Box::into_raw(boxed_data) as *mut u8;

                            (*result_bits).data = data_ptr;
                            (*result_bits).length = len as c_uint;
                        }
                    },
                }
                BWM_SUCCESS
            },
            Err(_) => BWM_ERROR_FILE_IO,
        }
    }
}

/// 释放字符串结果内存
#[no_mangle]
pub extern "C" fn bwm_free_string_result(result: *mut BWMStringResult) {
    if !result.is_null() {
        unsafe {
            let result = &mut *result;
            if !result.data.is_null() {
                let _ = CString::from_raw(result.data);
                result.data = ptr::null_mut();
                result.length = 0;
            }
        }
    }
}

/// 释放图像数据内存
#[no_mangle]
pub extern "C" fn bwm_free_image_data(image_data: *mut BWMImageData) {
    if !image_data.is_null() {
        unsafe {
            let image_data = &mut *image_data;
            if !image_data.data.is_null() {
                let data_slice = slice::from_raw_parts_mut(
                    image_data.data,
                    image_data.data_len as usize
                );
                let _ = Box::from_raw(data_slice.as_mut_ptr());
                image_data.data = ptr::null_mut();
                image_data.data_len = 0;
            }
        }
    }
}

/// 释放比特数组结果内存
#[no_mangle]
pub extern "C" fn bwm_free_bits_result(result: *mut BWMBitsResult) {
    if !result.is_null() {
        unsafe {
            let result = &mut *result;
            if !result.data.is_null() {
                let data_slice = slice::from_raw_parts_mut(
                    result.data,
                    result.length as usize
                );
                let _ = Box::from_raw(data_slice.as_mut_ptr());
                result.data = ptr::null_mut();
                result.length = 0;
            }
        }
    }
}

/// 获取错误信息
#[no_mangle]
pub extern "C" fn bwm_get_error_message(error_code: c_int) -> *const c_char {
    match error_code {
        BWM_SUCCESS => "Success\0".as_ptr() as *const c_char,
        BWM_ERROR_INVALID_PARAMS => "Invalid parameters\0".as_ptr() as *const c_char,
        BWM_ERROR_INSUFFICIENT_CAPACITY => "Insufficient image capacity for watermark\0".as_ptr() as *const c_char,
        BWM_ERROR_FILE_IO => "File I/O error\0".as_ptr() as *const c_char,
        BWM_ERROR_MEMORY => "Memory allocation error\0".as_ptr() as *const c_char,
        BWM_ERROR_IMAGE_FORMAT => "Invalid image format\0".as_ptr() as *const c_char,
        _ => "Unknown error\0".as_ptr() as *const c_char,
    }
}