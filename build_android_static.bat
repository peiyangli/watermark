@echo off
echo Building watermark static library for Android...

echo.
echo Building for ARM64 (aarch64) - Static Library...
cargo build --release --target aarch64-linux-android

echo.
echo Building for ARMv7 (32-bit) - Static Library...
cargo build --release --target armv7-linux-androideabi

echo.
echo Building for x86_64 - Static Library...
cargo build --release --target x86_64-linux-android

echo.
echo Building for x86 (32-bit) - Static Library...
cargo build --release --target i686-linux-android

echo.
echo Build completed! Static libraries are in:
echo - target\aarch64-linux-android\release\libwatermark.a
echo - target\armv7-linux-androideabi\release\libwatermark.a
echo - target\x86_64-linux-android\release\libwatermark.a
echo - target\i686-linux-android\release\libwatermark.a

echo.
echo Copying static libraries to Android NDK structure...
if not exist "android\app\src\main\cpp\lib\arm64-v8a" mkdir "android\app\src\main\cpp\lib\arm64-v8a"
if not exist "android\app\src\main\cpp\lib\armeabi-v7a" mkdir "android\app\src\main\cpp\lib\armeabi-v7a"
if not exist "android\app\src\main\cpp\lib\x86_64" mkdir "android\app\src\main\cpp\lib\x86_64"
if not exist "android\app\src\main\cpp\lib\x86" mkdir "android\app\src\main\cpp\lib\x86"

copy "target\aarch64-linux-android\release\libwatermark.a" "android\app\src\main\cpp\lib\arm64-v8a\"
copy "target\armv7-linux-androideabi\release\libwatermark.a" "android\app\src\main\cpp\lib\armeabi-v7a\"
copy "target\x86_64-linux-android\release\libwatermark.a" "android\app\src\main\cpp\lib\x86_64\"
copy "target\i686-linux-android\release\libwatermark.a" "android\app\src\main\cpp\lib\x86\"

echo.
echo Android static library build complete!
echo.
echo To use in Android NDK CMakeLists.txt:
echo add_library(watermark STATIC IMPORTED)
echo set_target_properties(watermark PROPERTIES IMPORTED_LOCATION ${CMAKE_CURRENT_SOURCE_DIR}/lib/${ANDROID_ABI}/libwatermark.a)