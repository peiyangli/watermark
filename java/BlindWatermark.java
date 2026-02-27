package com.blindwatermark;

import java.awt.image.BufferedImage;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import javax.imageio.ImageIO;

/**
 * 盲水印Java接口
 *
 * 支持在图像中嵌入和提取文本、图像、比特数组等类型的盲水印
 */
public class BlindWatermark {

    // 加载本地库
    static {
        try {
            System.loadLibrary("watermark_jni");
        } catch (UnsatisfiedLinkError e) {
            System.err.println("Failed to load watermark_jni library: " + e.getMessage());
            throw new RuntimeException("Cannot load native library", e);
        }
    }

    // 错误码常量
    public static final int SUCCESS = 0;
    public static final int ERROR_INVALID_PARAMS = -1;
    public static final int ERROR_INSUFFICIENT_CAPACITY = -2;
    public static final int ERROR_FILE_IO = -3;
    public static final int ERROR_MEMORY = -4;
    public static final int ERROR_IMAGE_FORMAT = -5;

    // 水印类型枚举
    public enum WatermarkType {
        STRING(0),
        IMAGE_GRAYSCALE(1),
        BITS(2);

        private final int value;
        WatermarkType(int value) { this.value = value; }
        public int getValue() { return value; }
    }

    // 提取模式枚举
    public enum ExtractMode {
        STRING(0),
        IMAGE_GRAYSCALE(1),
        BITS(2);

        private final int value;
        ExtractMode(int value) { this.value = value; }
        public int getValue() { return value; }
    }

    // 图像数据类
    public static class ImageData {
        public byte[] data;
        public int width;
        public int height;
        public int channels;

        public ImageData(byte[] data, int width, int height, int channels) {
            this.data = data;
            this.width = width;
            this.height = height;
            this.channels = channels;
        }
    }

    // 提取结果类
    public static class ExtractResult {
        private String stringResult;
        private ImageData imageResult;
        private byte[] bitsResult;
        private ExtractMode mode;

        public ExtractResult(String result) {
            this.stringResult = result;
            this.mode = ExtractMode.STRING;
        }

        public ExtractResult(ImageData result) {
            this.imageResult = result;
            this.mode = ExtractMode.IMAGE_GRAYSCALE;
        }

        public ExtractResult(byte[] result) {
            this.bitsResult = result;
            this.mode = ExtractMode.BITS;
        }

        public String getStringResult() { return stringResult; }
        public ImageData getImageResult() { return imageResult; }
        public byte[] getBitsResult() { return bitsResult; }
        public ExtractMode getMode() { return mode; }
    }

    // Native方法声明
    private native long nativeCreate(long passwordWm, long passwordImg, boolean fastMode);
    private native void nativeDestroy(long handle);
    private native int nativeReadImageFile(long handle, String filename);
    private native int nativeReadImageData(long handle, byte[] data, int width, int height, int channels);
    private native int nativeSetWatermarkString(long handle, String watermark);
    private native int nativeSetWatermarkImage(long handle, byte[] data, int width, int height);
    private native int nativeSetWatermarkBits(long handle, byte[] bits);
    private native int nativeGetCapacity(long handle);
    private native boolean nativeCanEmbed(long handle);
    private native int nativeEmbedToFile(long handle, String outputFilename);
    private native ImageData nativeEmbedToData(long handle);
    private native ExtractResult nativeExtractFromFile(long handle, String filename, int width, int height, int extractMode);
    private native String nativeGetErrorMessage(int errorCode);

    // 实例变量
    private long nativeHandle;
    private boolean closed = false;

    /**
     * 创建盲水印实例
     *
     * @param passwordWm 水印加密密码
     * @param passwordImg 图像处理密码
     * @param fastMode 是否使用快速模式
     */
    public BlindWatermark(long passwordWm, long passwordImg, boolean fastMode) {
        this.nativeHandle = nativeCreate(passwordWm, passwordImg, fastMode);
        if (this.nativeHandle == 0) {
            throw new RuntimeException("Failed to create watermark instance");
        }
    }

    /**
     * 使用默认密码创建盲水印实例
     */
    public BlindWatermark() {
        this(1, 1, false);
    }

    /**
     * 从文件读取图像
     *
     * @param filename 图像文件路径
     * @throws BlindWatermarkException 读取失败时抛出异常
     */
    public void readImageFromFile(String filename) throws BlindWatermarkException {
        checkClosed();
        int result = nativeReadImageFile(nativeHandle, filename);
        if (result != SUCCESS) {
            throw new BlindWatermarkException(result, getErrorMessage(result));
        }
    }

    /**
     * 从BufferedImage读取图像
     *
     * @param image 图像对象
     * @throws BlindWatermarkException 读取失败时抛出异常
     */
    public void readImage(BufferedImage image) throws BlindWatermarkException {
        checkClosed();
        ImageData imageData = bufferedImageToImageData(image);
        int result = nativeReadImageData(nativeHandle, imageData.data,
                                       imageData.width, imageData.height, imageData.channels);
        if (result != SUCCESS) {
            throw new BlindWatermarkException(result, getErrorMessage(result));
        }
    }

    /**
     * 设置文本水印
     *
     * @param watermark 水印文本
     * @throws BlindWatermarkException 设置失败时抛出异常
     */
    public void setWatermarkText(String watermark) throws BlindWatermarkException {
        checkClosed();
        int result = nativeSetWatermarkString(nativeHandle, watermark);
        if (result != SUCCESS) {
            throw new BlindWatermarkException(result, getErrorMessage(result));
        }
    }

    /**
     * 设置图像水印
     *
     * @param watermarkImage 灰度水印图像
     * @throws BlindWatermarkException 设置失败时抛出异常
     */
    public void setWatermarkImage(BufferedImage watermarkImage) throws BlindWatermarkException {
        checkClosed();

        // 确保是灰度图像
        BufferedImage grayImage = convertToGrayscale(watermarkImage);
        ImageData imageData = bufferedImageToImageData(grayImage);

        if (imageData.channels != 1) {
            throw new BlindWatermarkException(ERROR_INVALID_PARAMS, "Watermark image must be grayscale");
        }

        int result = nativeSetWatermarkImage(nativeHandle, imageData.data,
                                           imageData.width, imageData.height);
        if (result != SUCCESS) {
            throw new BlindWatermarkException(result, getErrorMessage(result));
        }
    }

    /**
     * 设置比特数组水印
     *
     * @param bits 比特数组 (0 或 1)
     * @throws BlindWatermarkException 设置失败时抛出异常
     */
    public void setWatermarkBits(byte[] bits) throws BlindWatermarkException {
        checkClosed();
        int result = nativeSetWatermarkBits(nativeHandle, bits);
        if (result != SUCCESS) {
            throw new BlindWatermarkException(result, getErrorMessage(result));
        }
    }

    /**
     * 获取图像的水印容量
     *
     * @return 容量大小（比特数）
     */
    public int getCapacity() {
        checkClosed();
        return nativeGetCapacity(nativeHandle);
    }

    /**
     * 检查是否可以嵌入当前水印
     *
     * @return 是否可以嵌入
     */
    public boolean canEmbed() {
        checkClosed();
        return nativeCanEmbed(nativeHandle);
    }

    /**
     * 嵌入水印并保存到文件
     *
     * @param outputFilename 输出文件路径
     * @throws BlindWatermarkException 嵌入失败时抛出异常
     */
    public void embedToFile(String outputFilename) throws BlindWatermarkException {
        checkClosed();
        int result = nativeEmbedToFile(nativeHandle, outputFilename);
        if (result != SUCCESS) {
            throw new BlindWatermarkException(result, getErrorMessage(result));
        }
    }

    /**
     * 嵌入水印并返回图像数据
     *
     * @return 包含水印的图像
     * @throws BlindWatermarkException 嵌入失败时抛出异常
     */
    public BufferedImage embed() throws BlindWatermarkException {
        checkClosed();
        ImageData result = nativeEmbedToData(nativeHandle);
        if (result == null) {
            throw new BlindWatermarkException(ERROR_MEMORY, "Failed to embed watermark");
        }
        return imageDataToBufferedImage(result);
    }

    /**
     * 从文件提取水印
     *
     * @param filename 包含水印的图像文件
     * @param width 水印宽度
     * @param height 水印高度
     * @param mode 提取模式
     * @return 提取结果
     * @throws BlindWatermarkException 提取失败时抛出异常
     */
    public ExtractResult extractFromFile(String filename, int width, int height,
                                       ExtractMode mode) throws BlindWatermarkException {
        checkClosed();
        ExtractResult result = nativeExtractFromFile(nativeHandle, filename, width, height, mode.getValue());
        if (result == null) {
            throw new BlindWatermarkException(ERROR_FILE_IO, "Failed to extract watermark");
        }
        return result;
    }

    /**
     * 关闭实例并释放资源
     */
    public void close() {
        if (!closed && nativeHandle != 0) {
            nativeDestroy(nativeHandle);
            nativeHandle = 0;
            closed = true;
        }
    }

    @Override
    protected void finalize() throws Throwable {
        close();
        super.finalize();
    }

    /**
     * 获取错误信息
     */
    public String getErrorMessage(int errorCode) {
        return nativeGetErrorMessage(errorCode);
    }

    // 私有辅助方法
    private void checkClosed() {
        if (closed) {
            throw new IllegalStateException("BlindWatermark instance has been closed");
        }
    }

    private ImageData bufferedImageToImageData(BufferedImage image) {
        int width = image.getWidth();
        int height = image.getHeight();
        int type = image.getType();

        byte[] data;
        int channels;

        switch (type) {
            case BufferedImage.TYPE_BYTE_GRAY:
                channels = 1;
                data = new byte[width * height];
                for (int y = 0; y < height; y++) {
                    for (int x = 0; x < width; x++) {
                        int gray = image.getRGB(x, y) & 0xFF;
                        data[y * width + x] = (byte) gray;
                    }
                }
                break;

            case BufferedImage.TYPE_3BYTE_BGR:
            case BufferedImage.TYPE_INT_RGB:
                channels = 3;
                data = new byte[width * height * 3];
                for (int y = 0; y < height; y++) {
                    for (int x = 0; x < width; x++) {
                        int rgb = image.getRGB(x, y);
                        int idx = (y * width + x) * 3;
                        data[idx] = (byte) ((rgb >> 16) & 0xFF);     // R
                        data[idx + 1] = (byte) ((rgb >> 8) & 0xFF);  // G
                        data[idx + 2] = (byte) (rgb & 0xFF);         // B
                    }
                }
                break;

            case BufferedImage.TYPE_4BYTE_ABGR:
            case BufferedImage.TYPE_INT_ARGB:
                channels = 4;
                data = new byte[width * height * 4];
                for (int y = 0; y < height; y++) {
                    for (int x = 0; x < width; x++) {
                        int argb = image.getRGB(x, y);
                        int idx = (y * width + x) * 4;
                        data[idx] = (byte) ((argb >> 16) & 0xFF);     // R
                        data[idx + 1] = (byte) ((argb >> 8) & 0xFF);  // G
                        data[idx + 2] = (byte) (argb & 0xFF);         // B
                        data[idx + 3] = (byte) ((argb >> 24) & 0xFF); // A
                    }
                }
                break;

            default:
                // 转换为RGB
                BufferedImage rgbImage = new BufferedImage(width, height, BufferedImage.TYPE_INT_RGB);
                rgbImage.getGraphics().drawImage(image, 0, 0, null);
                return bufferedImageToImageData(rgbImage);
        }

        return new ImageData(data, width, height, channels);
    }

    private BufferedImage imageDataToBufferedImage(ImageData imageData) {
        int width = imageData.width;
        int height = imageData.height;
        int channels = imageData.channels;
        byte[] data = imageData.data;

        BufferedImage image;

        switch (channels) {
            case 1: // 灰度
                image = new BufferedImage(width, height, BufferedImage.TYPE_BYTE_GRAY);
                for (int y = 0; y < height; y++) {
                    for (int x = 0; x < width; x++) {
                        int gray = data[y * width + x] & 0xFF;
                        int rgb = (gray << 16) | (gray << 8) | gray;
                        image.setRGB(x, y, rgb);
                    }
                }
                break;

            case 3: // RGB
                image = new BufferedImage(width, height, BufferedImage.TYPE_INT_RGB);
                for (int y = 0; y < height; y++) {
                    for (int x = 0; x < width; x++) {
                        int idx = (y * width + x) * 3;
                        int r = data[idx] & 0xFF;
                        int g = data[idx + 1] & 0xFF;
                        int b = data[idx + 2] & 0xFF;
                        int rgb = (r << 16) | (g << 8) | b;
                        image.setRGB(x, y, rgb);
                    }
                }
                break;

            case 4: // RGBA
                image = new BufferedImage(width, height, BufferedImage.TYPE_INT_ARGB);
                for (int y = 0; y < height; y++) {
                    for (int x = 0; x < width; x++) {
                        int idx = (y * width + x) * 4;
                        int r = data[idx] & 0xFF;
                        int g = data[idx + 1] & 0xFF;
                        int b = data[idx + 2] & 0xFF;
                        int a = data[idx + 3] & 0xFF;
                        int argb = (a << 24) | (r << 16) | (g << 8) | b;
                        image.setRGB(x, y, argb);
                    }
                }
                break;

            default:
                throw new IllegalArgumentException("Unsupported channel count: " + channels);
        }

        return image;
    }

    private BufferedImage convertToGrayscale(BufferedImage original) {
        if (original.getType() == BufferedImage.TYPE_BYTE_GRAY) {
            return original;
        }

        int width = original.getWidth();
        int height = original.getHeight();
        BufferedImage grayImage = new BufferedImage(width, height, BufferedImage.TYPE_BYTE_GRAY);

        for (int y = 0; y < height; y++) {
            for (int x = 0; x < width; x++) {
                int rgb = original.getRGB(x, y);
                int r = (rgb >> 16) & 0xFF;
                int g = (rgb >> 8) & 0xFF;
                int b = rgb & 0xFF;
                int gray = (int) (0.299 * r + 0.587 * g + 0.114 * b);
                int grayRgb = (gray << 16) | (gray << 8) | gray;
                grayImage.setRGB(x, y, grayRgb);
            }
        }

        return grayImage;
    }

    /**
     * 盲水印异常类
     */
    public static class BlindWatermarkException extends Exception {
        private final int errorCode;

        public BlindWatermarkException(int errorCode, String message) {
            super(message);
            this.errorCode = errorCode;
        }

        public int getErrorCode() {
            return errorCode;
        }
    }
}