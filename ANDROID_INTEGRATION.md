# Android 静态库集成指南

## 编译步骤

### 1. 编译所有架构的静态库
```bash
# 编译所有 Android 架构
.\build_android_static.bat

# 或者单独编译
cargo build --release --target aarch64-linux-android      # ARM64
cargo build --release --target armv7-linux-androideabi    # ARMv7
cargo build --release --target x86_64-linux-android       # x86_64
cargo build --release --target i686-linux-android         # x86
```

### 2. 生成的文件
静态库文件位置：
- `target/aarch64-linux-android/release/libwatermark.a` (ARM64)
- `target/armv7-linux-androideabi/release/libwatermark.a` (ARMv7)
- `target/x86_64-linux-android/release/libwatermark.a` (x86_64)
- `target/i686-linux-android/release/libwatermark.a` (x86)

C 头文件：
- `include/watermark.h`

## Android Studio 集成

### 1. 项目结构
```
app/
├── src/main/
│   ├── cpp/
│   │   ├── CMakeLists.txt
│   │   ├── watermark_jni.cpp  # JNI 包装代码
│   │   └── lib/
│   │       ├── arm64-v8a/libwatermark.a
│   │       ├── armeabi-v7a/libwatermark.a
│   │       ├── x86_64/libwatermark.a
│   │       └── x86/libwatermark.a
│   └── java/
└── build.gradle
```

### 2. build.gradle 配置
```gradle
android {
    defaultConfig {
        externalNativeBuild {
            cmake {
                cppFlags "-std=c++14"
                abiFilters 'arm64-v8a', 'armeabi-v7a', 'x86_64', 'x86'
            }
        }
    }

    externalNativeBuild {
        cmake {
            path "src/main/cpp/CMakeLists.txt"
            version "3.18.1"
        }
    }
}
```

### 3. CMakeLists.txt 配置
使用提供的 `android/CMakeLists.txt` 作为模板。

### 4. JNI 包装代码示例
```cpp
// watermark_jni.cpp
#include <jni.h>
#include <android/log.h>
#include "watermark.h"

#define LOG_TAG "WatermarkJNI"
#define LOGI(...) __android_log_print(ANDROID_LOG_INFO, LOG_TAG, __VA_ARGS__)
#define LOGE(...) __android_log_print(ANDROID_LOG_ERROR, LOG_TAG, __VA_ARGS__)

extern "C" JNIEXPORT jlong JNICALL
Java_com_yourpackage_Watermark_nativeCreate(JNIEnv *env, jobject thiz,
                                           jlong password_wm, jlong password_img,
                                           jboolean fast_mode) {
    BWMHandle* handle = bwm_create(password_wm, password_img, fast_mode ? 1 : 0);
    return (jlong)handle;
}

extern "C" JNIEXPORT void JNICALL
Java_com_yourpackage_Watermark_nativeDestroy(JNIEnv *env, jobject thiz, jlong handle) {
    if (handle != 0) {
        bwm_destroy((BWMHandle*)handle);
    }
}

// 添加更多 JNI 函数...
```

### 5. Java 类示例
```java
public class Watermark {
    static {
        System.loadLibrary("watermark_jni");
    }

    private long nativeHandle;

    public native long nativeCreate(long passwordWm, long passwordImg, boolean fastMode);
    public native void nativeDestroy(long handle);
    public native int nativeReadImageFile(long handle, String filename);

    public Watermark(long passwordWm, long passwordImg, boolean fastMode) {
        nativeHandle = nativeCreate(passwordWm, passwordImg, fastMode);
    }

    @Override
    protected void finalize() throws Throwable {
        if (nativeHandle != 0) {
            nativeDestroy(nativeHandle);
            nativeHandle = 0;
        }
        super.finalize();
    }
}
```

## C API 使用示例

```c
#include "watermark.h"

// 创建实例
BWMHandle* handle = bwm_create(12345, 67890, 1);
if (!handle) {
    // 错误处理
    return -1;
}

// 读取图像文件
int result = bwm_read_image_file(handle, "/path/to/image.jpg");
if (result != BWM_SUCCESS) {
    const char* error_msg = bwm_get_error_message(result);
    // 处理错误
}

// 设置水印
result = bwm_set_watermark_string(handle, "Hello Watermark");

// 检查容量
unsigned int capacity = bwm_get_capacity(handle);
if (bwm_can_embed(handle)) {
    // 嵌入水印
    result = bwm_embed_to_file(handle, "/path/to/output.jpg");
}

// 清理
bwm_destroy(handle);
```

## 错误代码

- `BWM_SUCCESS (0)`: 成功
- `BWM_ERROR_INVALID_PARAMS (-1)`: 无效参数
- `BWM_ERROR_INSUFFICIENT_CAPACITY (-2)`: 容量不足
- `BWM_ERROR_FILE_IO (-3)`: 文件IO错误
- `BWM_ERROR_MEMORY (-4)`: 内存错误
- `BWM_ERROR_IMAGE_FORMAT (-5)`: 图像格式错误

## 注意事项

1. 确保所有架构的静态库都已编译
2. 在 JNI 代码中正确处理内存管理
3. 使用 `bwm_free_*` 函数释放返回的结果
4. 在多线程环境中确保线程安全
5. 适当的错误处理和日志记录