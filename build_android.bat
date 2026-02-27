@echo off
echo Building watermark library for Android...

echo.
echo Building for ARM64 (aarch64)...
cargo build --release --target aarch64-linux-android --features jni

echo.
echo Building for ARMv7 (32-bit)...
cargo build --release --target armv7-linux-androideabi --features jni

echo.
echo Building for x86_64...
cargo build --release --target x86_64-linux-android --features jni

echo.
echo Building for x86 (32-bit)...
cargo build --release --target i686-linux-android --features jni

echo.
echo Build completed! Libraries are in:
echo - target\aarch64-linux-android\release\libwatermark.so
echo - target\armv7-linux-androideabi\release\libwatermark.so
echo - target\x86_64-linux-android\release\libwatermark.so
echo - target\i686-linux-android\release\libwatermark.so

echo.
echo Copying libraries to jniLibs structure...
if not exist "android\app\src\main\jniLibs\arm64-v8a" mkdir "android\app\src\main\jniLibs\arm64-v8a"
if not exist "android\app\src\main\jniLibs\armeabi-v7a" mkdir "android\app\src\main\jniLibs\armeabi-v7a"
if not exist "android\app\src\main\jniLibs\x86_64" mkdir "android\app\src\main\jniLibs\x86_64"
if not exist "android\app\src\main\jniLibs\x86" mkdir "android\app\src\main\jniLibs\x86"

copy "target\aarch64-linux-android\release\libwatermark.so" "android\app\src\main\jniLibs\arm64-v8a\"
copy "target\armv7-linux-androideabi\release\libwatermark.so" "android\app\src\main\jniLibs\armeabi-v7a\"
copy "target\x86_64-linux-android\release\libwatermark.so" "android\app\src\main\jniLibs\x86_64\"
copy "target\i686-linux-android\release\libwatermark.so" "android\app\src\main\jniLibs\x86\"

echo.
echo Android build complete!