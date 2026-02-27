/* 盲水印库 C 接口
 * 版本: 0.1.0
 * 许可证: MIT
 */

#ifndef WATERMARK_H
#define WATERMARK_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>
#include <stdbool.h>


#ifndef WATERMARK_H
#define WATERMARK_H

/* 此文件自动生成，请勿手动修改 */

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

#define BWM_SUCCESS 0

#define BWM_ERROR_INVALID_PARAMS -1

#define BWM_ERROR_INSUFFICIENT_CAPACITY -2

#define BWM_ERROR_FILE_IO -3

#define BWM_ERROR_MEMORY -4

#define BWM_ERROR_IMAGE_FORMAT -5

typedef enum BWMExtractMode {
  BWM_EXTRACT_MODE_STRING = 0,
  BWM_EXTRACT_MODE_IMAGE_GRAYSCALE = 1,
  BWM_EXTRACT_MODE_BITS = 2,
} BWMExtractMode;

typedef struct WaterMark WaterMark;

typedef struct BWMHandle {
  struct WaterMark *WATERMARK;
} BWMHandle;

typedef struct BWMImageData {
  uint8_t *DATA;
  unsigned int WIDTH;
  unsigned int HEIGHT;
  unsigned int CHANNELS;
  unsigned int DATA_LEN;
} BWMImageData;

typedef struct BWMStringResult {
  char *DATA;
  unsigned int LENGTH;
} BWMStringResult;

typedef struct BWMBitsResult {
  uint8_t *DATA;
  unsigned int LENGTH;
} BWMBitsResult;

/**
 * 创建水印实例
 */
struct BWMHandle *bwm_create(uint64_t password_wm, uint64_t password_img, int fast_mode);

/**
 * 销毁水印实例
 */
void bwm_destroy(struct BWMHandle *handle);

/**
 * 从文件读取图像
 */
int bwm_read_image_file(struct BWMHandle *handle, const char *filename);

/**
 * 从内存读取图像数据
 */
int bwm_read_image_data(struct BWMHandle *handle, const struct BWMImageData *image_data);

/**
 * 设置字符串水印
 */
int bwm_set_watermark_string(struct BWMHandle *handle, const char *watermark_text);

/**
 * 设置图像水印
 */
int bwm_set_watermark_image(struct BWMHandle *handle, const struct BWMImageData *image_data);

/**
 * 设置比特数组水印
 */
int bwm_set_watermark_bits(struct BWMHandle *handle, const uint8_t *bits, unsigned int length);

/**
 * 获取图像容量
 */
unsigned int bwm_get_capacity(struct BWMHandle *handle);

/**
 * 检查是否可以嵌入水印
 */
int bwm_can_embed(struct BWMHandle *handle);

/**
 * 嵌入水印并保存到文件
 */
int bwm_embed_to_file(struct BWMHandle *handle, const char *output_filename);

/**
 * 嵌入水印并返回图像数据
 */
int bwm_embed_to_data(struct BWMHandle *handle, struct BWMImageData *result);

/**
 * 从文件提取水印
 */
int bwm_extract_from_file(struct BWMHandle *handle,
                          const char *input_filename,
                          unsigned int width,
                          unsigned int height,
                          enum BWMExtractMode extract_mode,
                          struct BWMStringResult *result_string,
                          struct BWMImageData *result_image,
                          struct BWMBitsResult *result_bits);

/**
 * 释放字符串结果内存
 */
void bwm_free_string_result(struct BWMStringResult *result);

/**
 * 释放图像数据内存
 */
void bwm_free_image_data(struct BWMImageData *image_data);

/**
 * 释放比特数组结果内存
 */
void bwm_free_bits_result(struct BWMBitsResult *result);

/**
 * 获取错误信息
 */
const char *bwm_get_error_message(int error_code);

#endif  /* WATERMARK_H */

#ifdef __cplusplus
}
#endif

#endif /* WATERMARK_H */
