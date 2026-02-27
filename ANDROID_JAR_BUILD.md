# Android JAR Build Guide

This document explains how to build the Android JAR package for the blind watermark library.

## Prerequisites

### 1. Android NDK
- Download and install Android NDK (version 21 or later recommended)
- Set the `ANDROID_NDK_ROOT` environment variable:
  ```bash
  set ANDROID_NDK_ROOT=C:\Users\pei\AppData\Local\Android\Sdk\ndk\26.1.10909125
  ```

### 2. Java Development Kit
- Install Java JDK 8 or later
- Ensure `java` and `javac` are in your PATH

### 3. Rust with Android Targets
Make sure you have the Android targets installed:
```bash
rustup target add aarch64-linux-android
rustup target add armv7-linux-androideabi
rustup target add x86_64-linux-android
rustup target add i686-linux-android
```

### 4. CMake
- Install CMake 3.18.1 or later
- Ensure `cmake` is in your PATH

## Build Process

### Option 1: One-Click Build (Recommended)
Run the comprehensive build script:
```bash
build_android_jar.bat
```

This script will:
1. Build Rust static libraries for all Android architectures
2. Configure and build native JNI libraries using CMake
3. Create JAR packages using Gradle

### Option 2: Step-by-Step Build

#### Step 1: Build Rust Static Libraries
```bash
build_android_static.bat
```

#### Step 2: Build Native JNI Libraries
```bash
cd android
mkdir build
cd build

# For each architecture (arm64-v8a, armeabi-v7a, x86_64, x86)
mkdir arm64-v8a
cd arm64-v8a

cmake -DCMAKE_TOOLCHAIN_FILE="%ANDROID_NDK_ROOT%\build\cmake\android.toolchain.cmake" ^
      -DANDROID_ABI=arm64-v8a ^
      -DANDROID_PLATFORM=android-21 ^
      -DCMAKE_BUILD_TYPE=Release ^
      ..\..\

cmake --build . --config Release
cd ..

# Repeat for other architectures...
```

#### Step 3: Create JAR Package
```bash
cd android
gradlew clean build
```

## Build Output

After successful build, you'll find the following artifacts in `build_output/`:

### JAR Files
- `watermark-android-1.0.0.jar` - Main library JAR containing Java classes
- `watermark-android-natives-1.0.0.jar` - Native libraries JAR containing .so files
- `watermark-android-1.0.0-sources.jar` - Source code JAR

### Native Libraries
In `android/libs/`:
- `arm64-v8a/libwatermark_jni.so` - ARM64 native library
- `armeabi-v7a/libwatermark_jni.so` - ARMv7 native library
- `x86_64/libwatermark_jni.so` - x86_64 native library
- `x86/libwatermark_jni.so` - x86 native library

## Usage in Android Projects

### 1. Copy JAR Files
Copy the JAR files to your Android project's `libs` directory:
```
app/libs/
├── watermark-android-1.0.0.jar
└── watermark-android-natives-1.0.0.jar
```

### 2. Update build.gradle
Add to your app's `build.gradle`:
```gradle
android {
    compileOptions {
        sourceCompatibility JavaVersion.VERSION_1_8
        targetCompatibility JavaVersion.VERSION_1_8
    }
}

dependencies {
    implementation files('libs/watermark-android-1.0.0.jar')
    implementation files('libs/watermark-android-natives-1.0.0.jar')
}
```

### 3. Load Native Library
The library will automatically load the native library when the BlindWatermark class is first used.

### 4. Example Usage
```java
import com.blindwatermark.BlindWatermark;

// Create watermark instance
BlindWatermark watermark = new BlindWatermark();

try {
    // Read image
    watermark.readImageFromFile("/path/to/image.jpg");

    // Set watermark text
    watermark.setWatermarkText("Hidden message");

    // Check if embedding is possible
    if (watermark.canEmbed()) {
        // Embed watermark
        watermark.embedToFile("/path/to/output.jpg");
        System.out.println("Watermark embedded successfully!");
    }

    // Extract watermark
    BlindWatermark.ExtractResult result = watermark.extractFromFile(
        "/path/to/output.jpg",
        100, 100,
        BlindWatermark.ExtractMode.STRING
    );

    System.out.println("Extracted: " + result.getStringResult());

} catch (BlindWatermark.BlindWatermarkException e) {
    System.err.println("Error: " + e.getMessage());
} finally {
    // Clean up
    watermark.close();
}
```

## Troubleshooting

### CMake Configuration Issues
- Ensure ANDROID_NDK_ROOT is correctly set
- Verify CMake version is 3.18.1 or later
- Check that Android NDK version is compatible

### Gradle Build Issues
- Ensure Java JDK is properly installed
- Try cleaning build directory: `gradlew clean`
- Check internet connection for Gradle dependency downloads

### Runtime Issues
- Verify all native libraries are included in APK
- Check Android device architecture matches included libraries
- Ensure proper permissions for file access

## Library Architecture

The Android JAR package consists of:

1. **Java Layer** (`BlindWatermark.java`)
   - High-level Java API
   - Native method declarations
   - Type conversions and error handling

2. **JNI Layer** (`jni_wrapper.cpp`)
   - C++ JNI wrapper functions
   - Bridges Java calls to Rust library
   - Memory management and type conversions

3. **Rust Layer** (`libwatermark.a`)
   - Core watermark algorithms
   - Image processing functions
   - Compiled as static library for each architecture

## File Structure
```
android/
├── build.gradle                 # Gradle build configuration
├── CMakeLists.txt              # CMake build configuration
├── jni_wrapper.cpp             # JNI C++ wrapper
├── gradle/
│   └── wrapper/
│       ├── gradle-wrapper.jar  # Gradle wrapper
│       └── gradle-wrapper.properties
├── build/                      # Build output (generated)
└── libs/                       # Native libraries (generated)
    ├── arm64-v8a/
    ├── armeabi-v7a/
    ├── x86_64/
    └── x86/
```