# 亮度攻击测试 (Brightness Attack Testing)

本文档介绍如何使用新增的亮度攻击测试功能，用于评估不同亮度变化对水印还原的影响。

## 功能概述

新增的亮度攻击测试提供了以下功能：

1. **多种亮度级别测试** - 测试从极暗到极亮的不同亮度级别对水印恢复的影响
2. **亮度范围分析** - 分析暗部、正常、亮部三个区间的水印鲁棒性
3. **水印恢复测试** - 测试亮度调整后的水印恢复能力
4. **详细统计报告** - 生成成功率和相似度统计
5. **CSV结果导出** - 将测试结果保存为CSV格式便于分析
6. **鲁棒性分析** - 识别临界亮度点和稳定区间

## 使用方法

### 基本命令

```bash
# 测试不同亮度级别（推荐用于初步评估）
cargo run -- test-brightness --input ./assets/1.jpg --watermark "MyWatermark"

# 使用自定义水印形状
cargo run -- test-brightness --input ./assets/1.jpg --watermark "MyWatermark" --shape "4,16"

# 保存结果到CSV文件
cargo run -- test-brightness --input ./assets/1.jpg --watermark "MyWatermark" --save-csv brightness_results.csv

# 快速演示（较少测试点，更快速度）
cargo run -- brightness-demo
```

### 测试类型说明

#### 1. 标准亮度测试 (Standard Brightness Test)
- **用途**: 全面评估不同亮度级别的影响
- **测试内容**: 测试25个亮度级别，从0.1x到3.0x
- **测试数量**: 25个测试（涵盖完整亮度范围）
- **适用场景**: 详细分析水印在不同亮度条件下的表现

```bash
cargo run -- test-brightness -i ./assets/1.jpg -w "Test Watermark"
```

#### 2. 快速演示 (Quick Demo)
- **用途**: 快速了解亮度测试效果
- **测试内容**: 5个关键亮度级别测试
- **测试数量**: 5个测试（极暗、较暗、正常、较亮、极亮）
- **适用场景**: 快速预览和演示

```bash
cargo run -- brightness-demo
```

## 测试参数配置

### 亮度级别 (Brightness Factors)
默认测试级别：
- **变暗区间**: `[0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0]`
- **变亮区间**: `[1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8, 1.9, 2.0]`
- **极亮区间**: `[2.2, 2.4, 2.6, 2.8, 3.0]`

### 亮度级别说明
- `0.1x` = 极暗（10%亮度）
- `0.5x` = 中等变暗（50%亮度）
- `1.0x` = 原始亮度（100%，基准）
- `1.5x` = 中等变亮（150%亮度）
- `3.0x` = 极亮（300%亮度）

## 测试结果解析

### 控制台输出示例

```
Starting brightness parameter testing...
Input: ./assets/1.jpg
Watermark: 'Test Watermark'
Running factor-focused brightness tests...
Embedding watermark into original image...

Test 1/25: Brightness factor 0.10x... ✗ Failed (Sim: 2.3%/8.5%)
Test 2/25: Brightness factor 0.20x... ✗ Failed (Sim: 15.4%/32.1%)
Test 3/25: Brightness factor 0.30x... ✓ Recovery (Sim: 23.1%/88.5%)
Test 4/25: Brightness factor 0.40x... ✓ Recovery (Sim: 45.2%/95.3%)
Test 5/25: Brightness factor 0.50x... ✓ Direct (Sim: 92.3%/100.0%)
...
Test 10/25: Brightness factor 1.00x... ✓ Direct (Sim: 100.0%/100.0%)
...
Test 20/25: Brightness factor 2.00x... ✓ Recovery (Sim: 78.5%/94.2%)
Test 21/25: Brightness factor 2.20x... ✗ Failed (Sim: 34.6%/45.2%)
...

=== Brightness Test Report ===
Total tests: 25
Direct success: 12 (48.0%)
Recovery success: 18 (72.0%)
Overall success: 18 (72.0%)

--- Success Rate by Brightness Range ---
Dark (0.0-0.5x): Direct 1/5 (20.0%), Overall 3/5 (60.0%)
Normal (0.5-1.5x): Direct 10/10 (100.0%), Overall 10/10 (100.0%)
Bright (1.5x+): Direct 1/10 (10.0%), Overall 5/10 (50.0%)

--- Critical Brightness Factors ---
Critical point: 0.20x brightness factor has 0.0% success rate
Critical point: 2.40x brightness factor has 20.0% success rate

Robust brightness range: 0.50x - 2.00x

Average similarity: 65.2% (direct), 78.9% (with recovery)
```

### 结果说明

- **✓ Direct**: 直接从亮度调整图像中成功提取水印
- **✓ Recovery**: 通过恢复算法成功提取水印
- **✗ Failed**: 无法提取水印
- **Similarity**: 提取水印与原始水印的相似度（格式：直接提取/恢复后提取）

### CSV输出格式

```csv
brightness_factor,success,success_with_recovery,similarity,similarity_with_recovery,extracted,extracted_with_recovery
0.100,false,false,0.023077,0.084615,"","Tes"
0.200,false,false,0.153846,0.320513,"T","Test"
0.300,false,true,0.230769,0.884615,"Te","Test Watermark"
0.400,false,true,0.452381,0.953846,"Test","Test Watermark"
0.500,true,true,0.923077,1.000000,"Test Watermark","Test Watermark"
...
```

字段说明：
- `brightness_factor`: 亮度调整因子
- `success`: 直接提取是否成功
- `success_with_recovery`: 恢复后提取是否成功
- `similarity`: 直接提取的相似度
- `similarity_with_recovery`: 恢复后提取的相似度
- `extracted`: 直接提取的文本
- `extracted_with_recovery`: 恢复后提取的文本

## 实际使用示例

### 示例1: 快速评估水印亮度鲁棒性

```bash
# 使用现有图像快速测试
cargo run -- test-brightness --input ./assets/1.jpg --watermark "Copyright 2024"

# 快速演示模式
cargo run -- brightness-demo

# 查看关键信息：在什么亮度级别下开始失败
```

### 示例2: 深度分析亮度攻击

```bash
# 全面测试并保存结果
cargo run -- test-brightness --input ./assets/1.jpg --watermark "Secret Data" --save-csv detailed_brightness_analysis.csv

# 在Excel或其他工具中分析CSV文件
```

### 示例3: 比较不同水印的亮度鲁棒性

```bash
# 测试短水印
cargo run -- test-brightness --input ./assets/1.jpg --watermark "ABC" --save-csv short_wm_brightness.csv

# 测试长水印  
cargo run -- test-brightness --input ./assets/1.jpg --watermark "This is a very long watermark text" --save-csv long_wm_brightness.csv

# 比较两个CSV文件的结果
```

## 分析建议

### 关键指标

1. **稳定亮度范围**: 水印能够稳定提取的亮度范围
2. **临界亮度点**: 水印开始失败的亮度阈值（过暗/过亮）
3. **恢复效果**: 恢复算法能提高多少成功率
4. **范围敏感性**: 暗部、正常、亮部三个区间的表现差异

### 优化建议

1. 如果稳定范围太窄（如只在0.8x-1.2x内有效），考虑：
   - 增加水印嵌入强度
   - 优化嵌入算法的亮度适应性
   - 使用更短的水印文本

2. 如果暗部区域表现很差，建议：
   - 在暗部区域增强水印信号
   - 优化暗部的频域嵌入策略
   - 集成暗部图像预处理

3. 如果恢复算法显著提高成功率，建议：
   - 在实际应用中集成亮度恢复功能
   - 针对不同亮度范围优化恢复参数
   - 开发自适应亮度恢复算法

4. 如果极亮区域失败严重，考虑：
   - 实现饱和度检测和处理
   - 在高亮区域使用不同的嵌入策略
   - 添加过曝检测和补偿机制

## 技术细节

### 实现特点

- **全范围测试**: 覆盖从极暗到极亮的完整亮度范围
- **恢复集成**: 自动测试亮度恢复算法的效果
- **范围分析**: 自动识别和分析不同亮度区间的表现
- **详细统计**: 提供多维度的统计分析
- **结果导出**: 支持CSV格式便于后续分析
- **进度显示**: 实时显示测试进度和结果

### 性能考虑

- 标准测试通常需要1-2分钟（25个级别）
- 快速演示只需要10-20秒（5个级别）
- 内存使用量与图像尺寸成正比
- CPU密集型操作，建议在性能较好的机器上运行

### 亮度调整算法

采用线性亮度调整：
```rust
adjusted_pixel = original_pixel * brightness_factor
adjusted_pixel = clamp(adjusted_pixel, 0, 255)
```

- 保持颜色比例不变
- 简单高效的实现
- 模拟真实的亮度调整场景

## 扩展功能

可以通过修改`BrightnessTestConfig`来自定义测试参数：

```rust
// 自定义亮度级别
brightness_factors: vec![
    0.05, 0.1, 0.15, 0.2, 0.25, 0.3, 0.35, 0.4, 0.45, 0.5,  // 更细分的暗部
    0.6, 0.7, 0.8, 0.9, 1.0,                                  // 接近正常的区间
    1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8, 1.9, 2.0,       // 变亮区间
    2.5, 3.0, 3.5, 4.0, 5.0                                   // 极亮测试
],

// 关闭恢复测试以加快速度
test_recovery: false,
```

### 高级分析

结合CSV数据可以进行更深入的分析：

1. **绘制亮度-成功率曲线**: 可视化水印在不同亮度下的表现
2. **相似度分布分析**: 了解提取质量的分布情况
3. **恢复效果量化**: 计算恢复算法的实际改善程度
4. **临界点检测**: 自动识别水印失效的亮度阈值

这些分析有助于：
- 优化水印嵌入参数
- 改进恢复算法
- 设计更鲁棒的水印系统
- 制定使用场景指导原则