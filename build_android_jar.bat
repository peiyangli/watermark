@echo off
echo Building Android JAR package with static libraries...

echo.
echo Step 1: Building Rust static libraries for all Android architectures...
call build_android_static.bat
if %ERRORLEVEL% neq 0 (
    echo Failed to build Rust static libraries!
    exit /b 1
)

echo.
echo Step 2: Setting up Android NDK build environment...

REM 检查环境变量
if not defined ANDROID_NDK_ROOT (
    echo Error: ANDROID_NDK_ROOT environment variable is not set!
    echo Please set ANDROID_NDK_ROOT to your Android NDK installation path.
    echo Example: set ANDROID_NDK_ROOT=C:\Users\YourName\AppData\Local\Android\Sdk\ndk\25.1.8937393
    exit /b 1
)

if not exist "%ANDROID_NDK_ROOT%\build\cmake\android.toolchain.cmake" (
    echo Error: Android NDK not found at %ANDROID_NDK_ROOT%
    echo Please verify your ANDROID_NDK_ROOT path.
    exit /b 1
)

echo Android NDK found at: %ANDROID_NDK_ROOT%

REM 创建构建目录
if not exist "android\build" mkdir "android\build"
cd android\build

echo.
echo Step 3: Building native libraries with CMake...

REM 构建不同架构的本地库
set ABIS=arm64-v8a armeabi-v7a x86_64 x86

for %%a in (%ABIS%) do (
    echo.
    echo Building for %%a...

    if not exist "%%a" mkdir "%%a"
    cd "%%a"

    cmake -DCMAKE_TOOLCHAIN_FILE="%ANDROID_NDK_ROOT%\build\cmake\android.toolchain.cmake" ^
          -DANDROID_ABI=%%a ^
          -DANDROID_PLATFORM=android-21 ^
          -DCMAKE_BUILD_TYPE=Release ^
          -DCMAKE_ANDROID_ARCH_ABI=%%a ^
          ..\..\

    if %ERRORLEVEL% neq 0 (
        echo Failed to configure CMake for %%a!
        cd ..\..
        exit /b 1
    )

    cmake --build . --config Release

    if %ERRORLEVEL% neq 0 (
        echo Failed to build native library for %%a!
        cd ..\..
        exit /b 1
    )

    cd ..
)

cd ..

echo.
echo Step 4: Copying native libraries to libs directory...

REM 创建libs目录结构
if not exist "libs" mkdir "libs"
for %%a in (%ABIS%) do (
    if not exist "libs\%%a" mkdir "libs\%%a"
    if exist "build\%%a\libwatermark_jni.so" (
        copy "build\%%a\libwatermark_jni.so" "libs\%%a\"
        echo Copied libwatermark_jni.so for %%a
    ) else (
        echo Warning: libwatermark_jni.so not found for %%a
    )
)

echo.
echo Step 5: Building JAR package with Gradle...

REM 检查Java环境
where java >nul 2>nul
if %ERRORLEVEL% neq 0 (
    echo Error: Java is not installed or not in PATH!
    echo Please install Java JDK 8 or later and add it to your PATH.
    exit /b 1
)

REM 检查是否有Gradle Wrapper
if not exist "gradlew.bat" (
    echo Creating Gradle Wrapper...
    gradle wrapper --gradle-version 7.6
)

REM 构建JAR
echo Building JAR package...
call gradlew.bat clean build

if %ERRORLEVEL% neq 0 (
    echo Failed to build JAR package!
    exit /b 1
)

echo.
echo Step 6: Collecting build artifacts...

if not exist "..\build_output" mkdir "..\build_output"

REM 复制构建产物
if exist "build\libs\watermark-android-1.0.0.jar" (
    copy "build\libs\watermark-android-1.0.0.jar" "..\build_output\"
    echo Copied main JAR to build_output\
)

if exist "build\libs\watermark-android-natives-1.0.0.jar" (
    copy "build\libs\watermark-android-natives-1.0.0.jar" "..\build_output\"
    echo Copied natives JAR to build_output\
)

if exist "build\libs\watermark-android-1.0.0-sources.jar" (
    copy "build\libs\watermark-android-1.0.0-sources.jar" "..\build_output\"
    echo Copied sources JAR to build_output\
)

cd ..

echo.
echo ====================================================================
echo Android JAR build completed successfully!
echo.
echo Build artifacts are available in build_output\:
echo - watermark-android-1.0.0.jar (Main library)
echo - watermark-android-natives-1.0.0.jar (Native libraries)
echo - watermark-android-1.0.0-sources.jar (Source code)
echo.
echo Native libraries are also available in android\libs\:
for %%a in (%ABIS%) do (
    if exist "android\libs\%%a\libwatermark_jni.so" (
        echo - %%a\libwatermark_jni.so
    )
)
echo ====================================================================