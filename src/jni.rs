use jni::JNIEnv;
use jni::objects::{JClass, JString, JByteArray, JObject, JValue};
use jni::sys::{jlong, jint, jboolean, jobject, jvalue};
use std::ffi::{CStr, CString};

use crate::ffi::*;

// JNI导出函数

#[no_mangle]
pub extern "system" fn Java_com_blindwatermark_BlindWatermark_nativeCreate(
    _env: JNIEnv,
    _class: JClass,
    password_wm: jlong,
    password_img: jlong,
    fast_mode: jboolean,
) -> jlong {
    let handle = bwm_create(
        password_wm as u64,
        password_img as u64,
        if fast_mode != 0 { 1 } else { 0 },
    );
    handle as jlong
}

#[no_mangle]
pub extern "system" fn Java_com_blindwatermark_BlindWatermark_nativeDestroy(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) {
    if handle != 0 {
        bwm_destroy(handle as *mut BWMHandle);
    }
}

#[no_mangle]
pub extern "system" fn Java_com_blindwatermark_BlindWatermark_nativeReadImageFile(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    filename: JString,
) -> jint {
    if handle == 0 {
        return BWM_ERROR_INVALID_PARAMS;
    }

    let filename_str = match env.get_string(&filename) {
        Ok(s) => s,
        Err(_) => return BWM_ERROR_INVALID_PARAMS,
    };

    let filename_cstr = match CString::new(filename_str.to_str().unwrap_or("")) {
        Ok(s) => s,
        Err(_) => return BWM_ERROR_INVALID_PARAMS,
    };

    bwm_read_image_file(handle as *mut BWMHandle, filename_cstr.as_ptr())
}

#[no_mangle]
pub extern "system" fn Java_com_blindwatermark_BlindWatermark_nativeReadImageData(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    data: JByteArray,
    width: jint,
    height: jint,
    channels: jint,
) -> jint {
    if handle == 0 {
        return BWM_ERROR_INVALID_PARAMS;
    }

    let data_vec = match env.convert_byte_array(data) {
        Ok(vec) => vec,
        Err(_) => return BWM_ERROR_INVALID_PARAMS,
    };

    let image_data = BWMImageData {
        data: data_vec.as_ptr() as *mut u8,
        width: width as u32,
        height: height as u32,
        channels: channels as u32,
        data_len: data_vec.len() as u32,
    };

    bwm_read_image_data(handle as *mut BWMHandle, &image_data)
}

#[no_mangle]
pub extern "system" fn Java_com_blindwatermark_BlindWatermark_nativeSetWatermarkString(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    watermark: JString,
) -> jint {
    if handle == 0 {
        return BWM_ERROR_INVALID_PARAMS;
    }

    let watermark_str = match env.get_string(&watermark) {
        Ok(s) => s,
        Err(_) => return BWM_ERROR_INVALID_PARAMS,
    };

    let watermark_cstr = match CString::new(watermark_str.to_str().unwrap_or("")) {
        Ok(s) => s,
        Err(_) => return BWM_ERROR_INVALID_PARAMS,
    };

    bwm_set_watermark_string(handle as *mut BWMHandle, watermark_cstr.as_ptr())
}

#[no_mangle]
pub extern "system" fn Java_com_blindwatermark_BlindWatermark_nativeSetWatermarkImage(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    data: JByteArray,
    width: jint,
    height: jint,
) -> jint {
    if handle == 0 {
        return BWM_ERROR_INVALID_PARAMS;
    }

    let data_vec = match env.convert_byte_array(data) {
        Ok(vec) => vec,
        Err(_) => return BWM_ERROR_INVALID_PARAMS,
    };

    let image_data = BWMImageData {
        data: data_vec.as_ptr() as *mut u8,
        width: width as u32,
        height: height as u32,
        channels: 1, // 灰度图像
        data_len: data_vec.len() as u32,
    };

    bwm_set_watermark_image(handle as *mut BWMHandle, &image_data)
}

#[no_mangle]
pub extern "system" fn Java_com_blindwatermark_BlindWatermark_nativeSetWatermarkBits(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    bits: JByteArray,
) -> jint {
    if handle == 0 {
        return BWM_ERROR_INVALID_PARAMS;
    }

    let bits_vec = match env.convert_byte_array(bits) {
        Ok(vec) => vec,
        Err(_) => return BWM_ERROR_INVALID_PARAMS,
    };

    bwm_set_watermark_bits(
        handle as *mut BWMHandle,
        bits_vec.as_ptr(),
        bits_vec.len() as u32,
    )
}

#[no_mangle]
pub extern "system" fn Java_com_blindwatermark_BlindWatermark_nativeGetCapacity(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jint {
    if handle == 0 {
        return 0;
    }

    bwm_get_capacity(handle as *mut BWMHandle) as jint
}

#[no_mangle]
pub extern "system" fn Java_com_blindwatermark_BlindWatermark_nativeCanEmbed(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jboolean {
    if handle == 0 {
        return 0;
    }

    if bwm_can_embed(handle as *mut BWMHandle) != 0 { 1 } else { 0 }
}

#[no_mangle]
pub extern "system" fn Java_com_blindwatermark_BlindWatermark_nativeEmbedToFile(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    output_filename: JString,
) -> jint {
    if handle == 0 {
        return BWM_ERROR_INVALID_PARAMS;
    }

    let filename_str = match env.get_string(&output_filename) {
        Ok(s) => s,
        Err(_) => return BWM_ERROR_INVALID_PARAMS,
    };

    let filename_cstr = match CString::new(filename_str.to_str().unwrap_or("")) {
        Ok(s) => s,
        Err(_) => return BWM_ERROR_INVALID_PARAMS,
    };

    bwm_embed_to_file(handle as *mut BWMHandle, filename_cstr.as_ptr())
}

#[no_mangle]
pub extern "system" fn Java_com_blindwatermark_BlindWatermark_nativeEmbedToData(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jobject {
    if handle == 0 {
        return std::ptr::null_mut();
    }

    let mut result = BWMImageData {
        data: std::ptr::null_mut(),
        width: 0,
        height: 0,
        channels: 0,
        data_len: 0,
    };

    let ret_code = bwm_embed_to_data(handle as *mut BWMHandle, &mut result);
    if ret_code != BWM_SUCCESS {
        return std::ptr::null_mut();
    }

    // 创建Java ImageData对象
    let image_data_class = match env.find_class("com/blindwatermark/BlindWatermark$ImageData") {
        Ok(class) => class,
        Err(_) => return std::ptr::null_mut(),
    };

    unsafe {
        // 创建Java字节数组
        let data_slice = std::slice::from_raw_parts(result.data, result.data_len as usize);
        let java_data = match env.byte_array_from_slice(data_slice) {
            Ok(arr) => arr,
            Err(_) => return std::ptr::null_mut(),
        };

        // 创建ImageData对象
        let constructor = match env.get_method_id(&image_data_class, "<init>", "([BIII)V") {
            Ok(id) => id,
            Err(_) => return std::ptr::null_mut(),
        };

        let image_data_obj = match env.new_object_unchecked(
            image_data_class,
            constructor,
            &[
                JValue::Object(&java_data.into()).as_jni(),
                JValue::Int(result.width as jint).as_jni(),
                JValue::Int(result.height as jint).as_jni(),
                JValue::Int(result.channels as jint).as_jni(),
            ],
        ) {
            Ok(obj) => obj,
            Err(_) => return std::ptr::null_mut(),
        };

        // 释放原始数据
        bwm_free_image_data(&mut result);

        image_data_obj.as_raw()
    }
}

#[no_mangle]
pub extern "system" fn Java_com_blindwatermark_BlindWatermark_nativeExtractFromFile(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    filename: JString,
    width: jint,
    height: jint,
    extract_mode: jint,
) -> jobject {
    if handle == 0 {
        return std::ptr::null_mut();
    }

    let filename_str = match env.get_string(&filename) {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };

    let filename_cstr = match CString::new(filename_str.to_str().unwrap_or("")) {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };

    let mode = match extract_mode {
        0 => BWMExtractMode::String,
        1 => BWMExtractMode::ImageGrayscale,
        2 => BWMExtractMode::Bits,
        _ => return std::ptr::null_mut(),
    };

    let mut string_result = BWMStringResult {
        data: std::ptr::null_mut(),
        length: 0,
    };
    let mut image_result = BWMImageData {
        data: std::ptr::null_mut(),
        width: 0,
        height: 0,
        channels: 0,
        data_len: 0,
    };
    let mut bits_result = BWMBitsResult {
        data: std::ptr::null_mut(),
        length: 0,
    };

    let ret_code = bwm_extract_from_file(
        handle as *mut BWMHandle,
        filename_cstr.as_ptr(),
        width as u32,
        height as u32,
        mode,
        &mut string_result,
        &mut image_result,
        &mut bits_result,
    );

    if ret_code != BWM_SUCCESS {
        return std::ptr::null_mut();
    }

    // 根据提取模式创建相应的Java对象
    match mode {
        BWMExtractMode::String => {
            if string_result.data.is_null() {
                return std::ptr::null_mut();
            }

            unsafe {
                let c_str = CStr::from_ptr(string_result.data);
                let rust_str = match c_str.to_str() {
                    Ok(s) => s,
                    Err(_) => {
                        bwm_free_string_result(&mut string_result);
                        return std::ptr::null_mut();
                    }
                };

                let java_string = match env.new_string(rust_str) {
                    Ok(s) => s,
                    Err(_) => {
                        bwm_free_string_result(&mut string_result);
                        return std::ptr::null_mut();
                    }
                };

                // 创建ExtractResult对象
                let extract_result_class = match env.find_class("com/blindwatermark/BlindWatermark$ExtractResult") {
                    Ok(class) => class,
                    Err(_) => {
                        bwm_free_string_result(&mut string_result);
                        return std::ptr::null_mut();
                    }
                };

                let constructor = match env.get_method_id(&extract_result_class, "<init>", "(Ljava/lang/String;)V") {
                    Ok(id) => id,
                    Err(_) => {
                        bwm_free_string_result(&mut string_result);
                        return std::ptr::null_mut();
                    }
                };

                let result_obj = match env.new_object_unchecked(
                    extract_result_class,
                    constructor,
                    &[JValue::Object(&java_string.into()).as_jni()],
                ) {
                    Ok(obj) => obj,
                    Err(_) => {
                        bwm_free_string_result(&mut string_result);
                        return std::ptr::null_mut();
                    }
                };

                bwm_free_string_result(&mut string_result);
                result_obj.as_raw()
            }
        },
        BWMExtractMode::ImageGrayscale => {
            if image_result.data.is_null() {
                return std::ptr::null_mut();
            }

            unsafe {
                // 创建Java ImageData对象
                let image_data_class = match env.find_class("com/blindwatermark/BlindWatermark$ImageData") {
                    Ok(class) => class,
                    Err(_) => {
                        bwm_free_image_data(&mut image_result);
                        return std::ptr::null_mut();
                    }
                };

                let data_slice = std::slice::from_raw_parts(image_result.data, image_result.data_len as usize);
                let java_data = match env.byte_array_from_slice(data_slice) {
                    Ok(arr) => arr,
                    Err(_) => {
                        bwm_free_image_data(&mut image_result);
                        return std::ptr::null_mut();
                    }
                };

                let img_constructor = match env.get_method_id(&image_data_class, "<init>", "([BIII)V") {
                    Ok(id) => id,
                    Err(_) => {
                        bwm_free_image_data(&mut image_result);
                        return std::ptr::null_mut();
                    }
                };

                let image_data_obj = match env.new_object_unchecked(
                    image_data_class,
                    img_constructor,
                    &[
                        JValue::Object(&java_data.into()).as_jni(),
                        JValue::Int(image_result.width as jint).as_jni(),
                        JValue::Int(image_result.height as jint).as_jni(),
                        JValue::Int(image_result.channels as jint).as_jni(),
                    ],
                ) {
                    Ok(obj) => obj,
                    Err(_) => {
                        bwm_free_image_data(&mut image_result);
                        return std::ptr::null_mut();
                    }
                };

                // 创建ExtractResult对象
                let extract_result_class = match env.find_class("com/blindwatermark/BlindWatermark$ExtractResult") {
                    Ok(class) => class,
                    Err(_) => {
                        bwm_free_image_data(&mut image_result);
                        return std::ptr::null_mut();
                    }
                };

                let constructor = match env.get_method_id(&extract_result_class, "<init>", "(Lcom/blindwatermark/BlindWatermark$ImageData;)V") {
                    Ok(id) => id,
                    Err(_) => {
                        bwm_free_image_data(&mut image_result);
                        return std::ptr::null_mut();
                    }
                };

                let result_obj = match env.new_object_unchecked(
                    extract_result_class,
                    constructor,
                    &[JValue::Object(&image_data_obj).as_jni()],
                ) {
                    Ok(obj) => obj,
                    Err(_) => {
                        bwm_free_image_data(&mut image_result);
                        return std::ptr::null_mut();
                    }
                };

                bwm_free_image_data(&mut image_result);
                result_obj.as_raw()
            }
        },
        BWMExtractMode::Bits => {
            if bits_result.data.is_null() {
                return std::ptr::null_mut();
            }

            unsafe {
                let data_slice = std::slice::from_raw_parts(bits_result.data, bits_result.length as usize);
                let java_data = match env.byte_array_from_slice(data_slice) {
                    Ok(arr) => arr,
                    Err(_) => {
                        bwm_free_bits_result(&mut bits_result);
                        return std::ptr::null_mut();
                    }
                };

                // 创建ExtractResult对象
                let extract_result_class = match env.find_class("com/blindwatermark/BlindWatermark$ExtractResult") {
                    Ok(class) => class,
                    Err(_) => {
                        bwm_free_bits_result(&mut bits_result);
                        return std::ptr::null_mut();
                    }
                };

                let constructor = match env.get_method_id(&extract_result_class, "<init>", "([B)V") {
                    Ok(id) => id,
                    Err(_) => {
                        bwm_free_bits_result(&mut bits_result);
                        return std::ptr::null_mut();
                    }
                };

                let result_obj = match env.new_object_unchecked(
                    extract_result_class,
                    constructor,
                    &[JValue::Object(&java_data.into()).as_jni()],
                ) {
                    Ok(obj) => obj,
                    Err(_) => {
                        bwm_free_bits_result(&mut bits_result);
                        return std::ptr::null_mut();
                    }
                };

                bwm_free_bits_result(&mut bits_result);
                result_obj.as_raw()
            }
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_blindwatermark_BlindWatermark_nativeGetErrorMessage(
    mut env: JNIEnv,
    _class: JClass,
    error_code: jint,
) -> jobject {
    let error_msg_ptr = bwm_get_error_message(error_code);
    if error_msg_ptr.is_null() {
        return std::ptr::null_mut();
    }

    unsafe {
        let c_str = CStr::from_ptr(error_msg_ptr);
        match c_str.to_str() {
            Ok(rust_str) => {
                match env.new_string(rust_str) {
                    Ok(java_string) => java_string.as_raw(),
                    Err(_) => std::ptr::null_mut(),
                }
            }
            Err(_) => std::ptr::null_mut(),
        }
    }
}