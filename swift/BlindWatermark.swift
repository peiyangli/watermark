import Foundation
import CoreGraphics
import ImageIO

// MARK: - C Bridge

private struct BWMHandle {
    var watermark: OpaquePointer?
}

private struct BWMImageData {
    var data: UnsafeMutablePointer<UInt8>?
    var width: UInt32
    var height: UInt32
    var channels: UInt32
    var data_len: UInt32
}

private struct BWMStringResult {
    var data: UnsafeMutablePointer<Int8>?
    var length: UInt32
}

private struct BWMBitsResult {
    var data: UnsafeMutablePointer<UInt8>?
    var length: UInt32
}

private enum BWMWatermarkType: Int32 {
    case string = 0
    case imageGrayscale = 1
    case bits = 2
}

private enum BWMExtractMode: Int32 {
    case string = 0
    case imageGrayscale = 1
    case bits = 2
}

// C函数声明
@_silgen_name("bwm_create")
private func bwm_create(_ passwordWm: UInt64, _ passwordImg: UInt64, _ fastMode: Int32) -> UnsafeMutablePointer<BWMHandle>?

@_silgen_name("bwm_destroy")
private func bwm_destroy(_ handle: UnsafeMutablePointer<BWMHandle>?)

@_silgen_name("bwm_read_image_file")
private func bwm_read_image_file(_ handle: UnsafeMutablePointer<BWMHandle>?, _ filename: UnsafePointer<Int8>?) -> Int32

@_silgen_name("bwm_read_image_data")
private func bwm_read_image_data(_ handle: UnsafeMutablePointer<BWMHandle>?, _ imageData: UnsafePointer<BWMImageData>?) -> Int32

@_silgen_name("bwm_set_watermark_string")
private func bwm_set_watermark_string(_ handle: UnsafeMutablePointer<BWMHandle>?, _ watermark: UnsafePointer<Int8>?) -> Int32

@_silgen_name("bwm_set_watermark_image")
private func bwm_set_watermark_image(_ handle: UnsafeMutablePointer<BWMHandle>?, _ imageData: UnsafePointer<BWMImageData>?) -> Int32

@_silgen_name("bwm_set_watermark_bits")
private func bwm_set_watermark_bits(_ handle: UnsafeMutablePointer<BWMHandle>?, _ bits: UnsafePointer<UInt8>?, _ length: UInt32) -> Int32

@_silgen_name("bwm_get_capacity")
private func bwm_get_capacity(_ handle: UnsafeMutablePointer<BWMHandle>?) -> UInt32

@_silgen_name("bwm_can_embed")
private func bwm_can_embed(_ handle: UnsafeMutablePointer<BWMHandle>?) -> Int32

@_silgen_name("bwm_embed_to_file")
private func bwm_embed_to_file(_ handle: UnsafeMutablePointer<BWMHandle>?, _ filename: UnsafePointer<Int8>?) -> Int32

@_silgen_name("bwm_embed_to_data")
private func bwm_embed_to_data(_ handle: UnsafeMutablePointer<BWMHandle>?, _ result: UnsafeMutablePointer<BWMImageData>?) -> Int32

@_silgen_name("bwm_extract_from_file")
private func bwm_extract_from_file(
    _ handle: UnsafeMutablePointer<BWMHandle>?,
    _ filename: UnsafePointer<Int8>?,
    _ width: UInt32,
    _ height: UInt32,
    _ extractMode: BWMExtractMode,
    _ stringResult: UnsafeMutablePointer<BWMStringResult>?,
    _ imageResult: UnsafeMutablePointer<BWMImageData>?,
    _ bitsResult: UnsafeMutablePointer<BWMBitsResult>?
) -> Int32

@_silgen_name("bwm_free_string_result")
private func bwm_free_string_result(_ result: UnsafeMutablePointer<BWMStringResult>?)

@_silgen_name("bwm_free_image_data")
private func bwm_free_image_data(_ imageData: UnsafeMutablePointer<BWMImageData>?)

@_silgen_name("bwm_free_bits_result")
private func bwm_free_bits_result(_ result: UnsafeMutablePointer<BWMBitsResult>?)

@_silgen_name("bwm_get_error_message")
private func bwm_get_error_message(_ errorCode: Int32) -> UnsafePointer<Int8>?

// MARK: - Swift API

/// 盲水印错误类型
public enum BlindWatermarkError: Error, LocalizedError {
    case invalidParameters
    case insufficientCapacity
    case fileIOError
    case memoryError
    case imageFormatError
    case unknownError(Int32)

    public var errorDescription: String? {
        switch self {
        case .invalidParameters:
            return "Invalid parameters"
        case .insufficientCapacity:
            return "Insufficient image capacity for watermark"
        case .fileIOError:
            return "File I/O error"
        case .memoryError:
            return "Memory allocation error"
        case .imageFormatError:
            return "Invalid image format"
        case .unknownError(let code):
            return "Unknown error (code: \(code))"
        }
    }

    fileprivate init(code: Int32) {
        switch code {
        case 0:
            self = .unknownError(code) // 不应该发生
        case -1:
            self = .invalidParameters
        case -2:
            self = .insufficientCapacity
        case -3:
            self = .fileIOError
        case -4:
            self = .memoryError
        case -5:
            self = .imageFormatError
        default:
            self = .unknownError(code)
        }
    }
}

/// 水印类型
public enum WatermarkType {
    case string
    case image
    case bits
}

/// 提取模式
public enum ExtractMode {
    case string
    case image
    case bits
}

/// 提取结果
public enum ExtractResult {
    case string(String)
    case image(CGImage)
    case bits([UInt8])
}

/// 盲水印主类
public class BlindWatermark {

    private var handle: UnsafeMutablePointer<BWMHandle>?
    private var isValid: Bool = false

    /// 初始化盲水印实例
    /// - Parameters:
    ///   - passwordWm: 水印加密密码
    ///   - passwordImg: 图像处理密码
    ///   - fastMode: 是否使用快速模式
    public init(passwordWm: UInt64 = 1, passwordImg: UInt64 = 1, fastMode: Bool = false) throws {
        self.handle = bwm_create(passwordWm, passwordImg, fastMode ? 1 : 0)

        guard self.handle != nil else {
            throw BlindWatermarkError.memoryError
        }

        self.isValid = true
    }

    deinit {
        close()
    }

    /// 关闭并释放资源
    public func close() {
        if isValid, let handle = self.handle {
            bwm_destroy(handle)
            self.handle = nil
            self.isValid = false
        }
    }

    /// 从文件读取图像
    /// - Parameter filePath: 图像文件路径
    public func readImage(from filePath: String) throws {
        guard isValid, let handle = self.handle else {
            throw BlindWatermarkError.invalidParameters
        }

        let result = filePath.withCString { cString in
            bwm_read_image_file(handle, cString)
        }

        if result != 0 {
            throw BlindWatermarkError(code: result)
        }
    }

    /// 从CGImage读取图像
    /// - Parameter image: CGImage对象
    public func readImage(_ image: CGImage) throws {
        guard isValid, let handle = self.handle else {
            throw BlindWatermarkError.invalidParameters
        }

        let imageData = try cgImageToImageData(image)
        let result = withUnsafePointer(to: imageData) { ptr in
            bwm_read_image_data(handle, ptr)
        }

        if result != 0 {
            throw BlindWatermarkError(code: result)
        }

        // 释放临时分配的内存
        imageData.data?.deallocate()
    }

    /// 设置文本水印
    /// - Parameter text: 水印文本
    public func setWatermark(text: String) throws {
        guard isValid, let handle = self.handle else {
            throw BlindWatermarkError.invalidParameters
        }

        let result = text.withCString { cString in
            bwm_set_watermark_string(handle, cString)
        }

        if result != 0 {
            throw BlindWatermarkError(code: result)
        }
    }

    /// 设置图像水印
    /// - Parameter image: 灰度水印图像
    public func setWatermark(image: CGImage) throws {
        guard isValid, let handle = self.handle else {
            throw BlindWatermarkError.invalidParameters
        }

        // 确保图像是灰度的
        let grayImage = try convertToGrayscale(image)
        let imageData = try cgImageToImageData(grayImage)

        guard imageData.channels == 1 else {
            imageData.data?.deallocate()
            throw BlindWatermarkError.imageFormatError
        }

        let result = withUnsafePointer(to: imageData) { ptr in
            bwm_set_watermark_image(handle, ptr)
        }

        // 释放临时分配的内存
        imageData.data?.deallocate()

        if result != 0 {
            throw BlindWatermarkError(code: result)
        }
    }

    /// 设置比特数组水印
    /// - Parameter bits: 比特数组 (0 或 1)
    public func setWatermark(bits: [UInt8]) throws {
        guard isValid, let handle = self.handle else {
            throw BlindWatermarkError.invalidParameters
        }

        let result = bits.withUnsafeBufferPointer { buffer in
            bwm_set_watermark_bits(handle, buffer.baseAddress, UInt32(buffer.count))
        }

        if result != 0 {
            throw BlindWatermarkError(code: result)
        }
    }

    /// 获取图像的水印容量
    /// - Returns: 容量大小（比特数）
    public func getCapacity() -> UInt32 {
        guard isValid, let handle = self.handle else {
            return 0
        }

        return bwm_get_capacity(handle)
    }

    /// 检查是否可以嵌入当前水印
    /// - Returns: 是否可以嵌入
    public func canEmbed() -> Bool {
        guard isValid, let handle = self.handle else {
            return false
        }

        return bwm_can_embed(handle) != 0
    }

    /// 嵌入水印并保存到文件
    /// - Parameter filePath: 输出文件路径
    public func embedToFile(_ filePath: String) throws {
        guard isValid, let handle = self.handle else {
            throw BlindWatermarkError.invalidParameters
        }

        let result = filePath.withCString { cString in
            bwm_embed_to_file(handle, cString)
        }

        if result != 0 {
            throw BlindWatermarkError(code: result)
        }
    }

    /// 嵌入水印并返回图像
    /// - Returns: 包含水印的CGImage
    public func embed() throws -> CGImage {
        guard isValid, let handle = self.handle else {
            throw BlindWatermarkError.invalidParameters
        }

        var imageData = BWMImageData(data: nil, width: 0, height: 0, channels: 0, data_len: 0)
        let result = withUnsafeMutablePointer(to: &imageData) { ptr in
            bwm_embed_to_data(handle, ptr)
        }

        if result != 0 {
            throw BlindWatermarkError(code: result)
        }

        guard let data = imageData.data else {
            throw BlindWatermarkError.memoryError
        }

        defer {
            withUnsafeMutablePointer(to: &imageData) { ptr in
                bwm_free_image_data(ptr)
            }
        }

        return try imageDataToCGImage(imageData)
    }

    /// 从文件提取水印
    /// - Parameters:
    ///   - filePath: 包含水印的图像文件路径
    ///   - width: 水印宽度
    ///   - height: 水印高度
    ///   - mode: 提取模式
    /// - Returns: 提取结果
    public func extractFromFile(_ filePath: String, width: UInt32, height: UInt32, mode: ExtractMode) throws -> ExtractResult {
        guard isValid, let handle = self.handle else {
            throw BlindWatermarkError.invalidParameters
        }

        let extractMode: BWMExtractMode
        switch mode {
        case .string:
            extractMode = .string
        case .image:
            extractMode = .imageGrayscale
        case .bits:
            extractMode = .bits
        }

        var stringResult = BWMStringResult(data: nil, length: 0)
        var imageResult = BWMImageData(data: nil, width: 0, height: 0, channels: 0, data_len: 0)
        var bitsResult = BWMBitsResult(data: nil, length: 0)

        let result = filePath.withCString { cString in
            bwm_extract_from_file(
                handle,
                cString,
                width,
                height,
                extractMode,
                &stringResult,
                &imageResult,
                &bitsResult
            )
        }

        if result != 0 {
            throw BlindWatermarkError(code: result)
        }

        switch extractMode {
        case .string:
            defer {
                bwm_free_string_result(&stringResult)
            }

            guard let data = stringResult.data else {
                throw BlindWatermarkError.memoryError
            }

            let string = String(cString: data)
            return .string(string)

        case .imageGrayscale:
            defer {
                bwm_free_image_data(&imageResult)
            }

            let cgImage = try imageDataToCGImage(imageResult)
            return .image(cgImage)

        case .bits:
            defer {
                bwm_free_bits_result(&bitsResult)
            }

            guard let data = bitsResult.data else {
                throw BlindWatermarkError.memoryError
            }

            let bits = Array(UnsafeBufferPointer(start: data, count: Int(bitsResult.length)))
            return .bits(bits)
        }
    }

    // MARK: - Private Helper Methods

    private func cgImageToImageData(_ image: CGImage) throws -> BWMImageData {
        let width = image.width
        let height = image.height
        let bytesPerPixel: Int
        let colorSpace: CGColorSpace
        let bitmapInfo: CGBitmapInfo

        // 确定颜色空间和像素格式
        if image.colorSpace?.model == .monochrome {
            bytesPerPixel = 1
            colorSpace = CGColorSpaceCreateDeviceGray()
            bitmapInfo = CGBitmapInfo(rawValue: CGImageAlphaInfo.none.rawValue)
        } else {
            bytesPerPixel = 3
            colorSpace = CGColorSpaceCreateDeviceRGB()
            bitmapInfo = CGBitmapInfo(rawValue: CGImageAlphaInfo.none.rawValue)
        }

        let bytesPerRow = width * bytesPerPixel
        let dataSize = height * bytesPerRow

        guard let data = UnsafeMutablePointer<UInt8>.allocate(capacity: dataSize) else {
            throw BlindWatermarkError.memoryError
        }

        guard let context = CGContext(
            data: data,
            width: width,
            height: height,
            bitsPerComponent: 8,
            bytesPerRow: bytesPerRow,
            space: colorSpace,
            bitmapInfo: bitmapInfo.rawValue
        ) else {
            data.deallocate()
            throw BlindWatermarkError.imageFormatError
        }

        context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))

        return BWMImageData(
            data: data,
            width: UInt32(width),
            height: UInt32(height),
            channels: UInt32(bytesPerPixel),
            data_len: UInt32(dataSize)
        )
    }

    private func imageDataToCGImage(_ imageData: BWMImageData) throws -> CGImage {
        guard let data = imageData.data else {
            throw BlindWatermarkError.invalidParameters
        }

        let width = Int(imageData.width)
        let height = Int(imageData.height)
        let channels = Int(imageData.channels)
        let dataSize = Int(imageData.data_len)

        let colorSpace: CGColorSpace
        let bitmapInfo: CGBitmapInfo

        switch channels {
        case 1:
            colorSpace = CGColorSpaceCreateDeviceGray()
            bitmapInfo = CGBitmapInfo(rawValue: CGImageAlphaInfo.none.rawValue)
        case 3:
            colorSpace = CGColorSpaceCreateDeviceRGB()
            bitmapInfo = CGBitmapInfo(rawValue: CGImageAlphaInfo.none.rawValue)
        case 4:
            colorSpace = CGColorSpaceCreateDeviceRGB()
            bitmapInfo = CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue)
        default:
            throw BlindWatermarkError.imageFormatError
        }

        let bytesPerRow = width * channels

        guard let dataProvider = CGDataProvider(
            dataInfo: nil,
            data: data,
            size: dataSize,
            releaseData: { _, _, _ in }
        ) else {
            throw BlindWatermarkError.memoryError
        }

        guard let cgImage = CGImage(
            width: width,
            height: height,
            bitsPerComponent: 8,
            bitsPerPixel: 8 * channels,
            bytesPerRow: bytesPerRow,
            space: colorSpace,
            bitmapInfo: bitmapInfo,
            provider: dataProvider,
            decode: nil,
            shouldInterpolate: false,
            intent: .defaultIntent
        ) else {
            throw BlindWatermarkError.imageFormatError
        }

        return cgImage
    }

    private func convertToGrayscale(_ image: CGImage) throws -> CGImage {
        // 如果已经是灰度图像，直接返回
        if image.colorSpace?.model == .monochrome {
            return image
        }

        let width = image.width
        let height = image.height
        let colorSpace = CGColorSpaceCreateDeviceGray()
        let bitmapInfo = CGBitmapInfo(rawValue: CGImageAlphaInfo.none.rawValue)

        guard let context = CGContext(
            data: nil,
            width: width,
            height: height,
            bitsPerComponent: 8,
            bytesPerRow: width,
            space: colorSpace,
            bitmapInfo: bitmapInfo.rawValue
        ) else {
            throw BlindWatermarkError.imageFormatError
        }

        context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))

        guard let grayImage = context.makeImage() else {
            throw BlindWatermarkError.imageFormatError
        }

        return grayImage
    }
}

// MARK: - Convenience Extensions

extension BlindWatermark {

    /// 便捷方法：嵌入文本水印到文件
    /// - Parameters:
    ///   - imagePath: 输入图像路径
    ///   - text: 水印文本
    ///   - outputPath: 输出图像路径
    ///   - passwordWm: 水印密码
    ///   - passwordImg: 图像密码
    ///   - fastMode: 快速模式
    public static func embedText(
        imagePath: String,
        text: String,
        outputPath: String,
        passwordWm: UInt64 = 1,
        passwordImg: UInt64 = 1,
        fastMode: Bool = false
    ) throws {
        let watermark = try BlindWatermark(passwordWm: passwordWm, passwordImg: passwordImg, fastMode: fastMode)
        defer { watermark.close() }

        try watermark.readImage(from: imagePath)
        try watermark.setWatermark(text: text)
        try watermark.embedToFile(outputPath)
    }

    /// 便捷方法：从文件提取文本水印
    /// - Parameters:
    ///   - imagePath: 包含水印的图像路径
    ///   - textLength: 预期文本长度（字符数）
    ///   - passwordWm: 水印密码
    ///   - passwordImg: 图像密码
    ///   - fastMode: 快速模式
    /// - Returns: 提取的文本
    public static func extractText(
        from imagePath: String,
        textLength: Int,
        passwordWm: UInt64 = 1,
        passwordImg: UInt64 = 1,
        fastMode: Bool = false
    ) throws -> String {
        let watermark = try BlindWatermark(passwordWm: passwordWm, passwordImg: passwordImg, fastMode: fastMode)
        defer { watermark.close() }

        let result = try watermark.extractFromFile(
            imagePath,
            width: 1,
            height: UInt32(textLength * 8),
            mode: .string
        )

        switch result {
        case .string(let text):
            return text
        default:
            throw BlindWatermarkError.imageFormatError
        }
    }
}