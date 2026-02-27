# 水印库构建指南

本文档介绍如何将Rust水印项目构建为多语言库，支持Java和Swift调用。

## 项目结构

```
watermark/
├── src/
│   ├── lib.rs              # 库入口
│   ├── main.rs             # CLI工具入口
│   ├── ffi.rs              # C FFI接口
│   ├── jni.rs              # JNI接口 (可选)
│   ├── watermark.rs        # 核心水印功能
│   ├── bwm_core.rs         # 水印算法核心
│   └── ...                 # 其他模块
├── java/
│   └── BlindWatermark.java # Java接口类
├── swift/
│   └── BlindWatermark.swift # Swift接口类
├── include/
│   └── watermark.h         # C头文件
├── Cargo.toml              # Rust配置
└── build_library.md        # 本文档
```

## 构建步骤

### 1. 生成C头文件

```bash
# 使用cbindgen生成C头文件（需要先安装cbindgen）
cargo install cbindgen
cbindgen --config cbindgen.toml --crate watermark --output include/watermark.h
```

### 2. 构建C动态库

```bash
# 构建release版本的动态库
cargo build --release

# 生成的库文件位置：
# Windows: target/release/watermark.dll
# macOS: target/release/libwatermark.dylib
# Linux: target/release/libwatermark.so
```

### 3. 构建Java JNI库

```bash
# 启用JNI特性构建
cargo build --release --features jni

# 重命名库文件为Java识别的格式
# Windows: 复制watermark.dll为watermark_jni.dll
# macOS: 复制libwatermark.dylib为libwatermark_jni.dylib
# Linux: 复制libwatermark.so为libwatermark_jni.so
```

### 4. 构建Swift库

Swift可以直接使用C动态库，无需额外构建步骤。

### 5. 跨平台构建

```bash
# 安装目标平台工具链
rustup target add x86_64-pc-windows-msvc
rustup target add x86_64-apple-darwin
rustup target add aarch64-apple-darwin
rustup target add x86_64-unknown-linux-gnu
rustup target add aarch64-linux-android
rustup target add aarch64-apple-ios

# 构建特定平台
cargo build --release --target x86_64-pc-windows-msvc
cargo build --release --target x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-unknown-linux-gnu

# Android (需要NDK)
cargo build --release --target aarch64-linux-android

# iOS
cargo build --release --target aarch64-apple-ios
```

## 使用示例

### C/C++

```c
#include "watermark.h"

int main() {
    // 创建水印实例
    BWMHandle* handle = bwm_create(1, 1, 0);

    // 读取图像
    bwm_read_image_file(handle, "input.jpg");

    // 设置文本水印
    bwm_set_watermark_string(handle, "Hello World");

    // 嵌入水印
    bwm_embed_to_file(handle, "output.jpg");

    // 清理
    bwm_destroy(handle);

    return 0;
}
```

### Java

```java
import com.blindwatermark.BlindWatermark;

public class Example {
    public static void main(String[] args) {
        try (BlindWatermark watermark = new BlindWatermark()) {
            // 读取图像
            watermark.readImageFromFile("input.jpg");

            // 设置文本水印
            watermark.setWatermarkText("Hello World");

            // 嵌入水印
            watermark.embedToFile("output.jpg");

            // 提取水印
            BlindWatermark.ExtractResult result = watermark.extractFromFile(
                "output.jpg", 1, 88, BlindWatermark.ExtractMode.STRING);

            System.out.println("提取的水印: " + result.getStringResult());
        } catch (Exception e) {
            e.printStackTrace();
        }
    }
}
```

### Swift

```swift
import Foundation

do {
    // 创建水印实例
    let watermark = try BlindWatermark()
    defer { watermark.close() }

    // 读取图像
    try watermark.readImage(from: "input.jpg")

    // 设置文本水印
    try watermark.setWatermark(text: "Hello World")

    // 嵌入水印
    try watermark.embedToFile("output.jpg")

    // 提取水印
    let result = try watermark.extractFromFile(
        "output.jpg",
        width: 1,
        height: 88,
        mode: .string
    )

    switch result {
    case .string(let text):
        print("提取的水印: \(text)")
    default:
        print("提取失败")
    }
} catch {
    print("错误: \(error)")
}
```

## API 功能特性

### 核心功能
- ✅ 文本水印嵌入/提取
- ✅ 图像水印嵌入/提取
- ✅ 比特数组水印嵌入/提取
- ✅ 容量检查和验证
- ✅ 多种图像格式支持

### 攻击测试
- ✅ 裁剪攻击测试
- ✅ 缩放攻击测试
- ✅ 亮度调整测试
- ✅ 噪声攻击测试
- ✅ 旋转攻击测试
- ✅ JPEG压缩测试
- ✅ 模糊攻击测试

### 平台支持
- ✅ Windows (x64)
- ✅ macOS (x64/ARM64)
- ✅ Linux (x64)
- ✅ Android (ARM64)
- ✅ iOS (ARM64)

## 性能优化

### 快速模式
启用快速模式可以提高处理速度，但可能降低鲁棒性：

```rust
let watermark = WaterMark::new(password_wm, password_img, true); // 启用快速模式
```

### 内存管理
- 所有API都提供了适当的内存管理
- C API需要手动调用释放函数
- Java/Swift API自动管理内存

### 批处理
对于大量图像处理，建议：
1. 重用水印实例
2. 使用内存API而非文件API
3. 并行处理多个图像

## 错误处理

### 错误码
- `0`: 成功
- `-1`: 无效参数
- `-2`: 容量不足
- `-3`: 文件I/O错误
- `-4`: 内存错误
- `-5`: 图像格式错误

### 最佳实践
1. 始终检查返回值/异常
2. 确保图像容量足够
3. 使用适当的水印大小
4. 选择合适的密码参数

## 部署指南

### Java部署
1. 将生成的`.jar`文件和本地库文件放在同一目录
2. 确保JVM能找到本地库文件
3. 设置`java.library.path`系统属性

### Swift部署
1. 将动态库文件嵌入到应用bundle中
2. 在Xcode中设置库搜索路径
3. 确保库文件签名正确

### 移动端特殊注意事项
- Android: 需要NDK和特定的构建配置
- iOS: 需要静态库和正确的架构支持

## 许可证

本项目采用MIT许可证。详见LICENSE文件。