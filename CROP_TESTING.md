# 剪裁攻击测试 (Crop Attack Testing)

本文档介绍如何使用新增的剪裁攻击测试功能，用于评估不同剪裁参数对水印还原的影响。

## 功能概述

新增的剪裁攻击测试提供了以下功能：

1. **多种剪裁比例测试** - 测试不同剪裁尺寸对水印恢复的影响
2. **多种剪裁位置测试** - 测试从不同位置剪裁图像的效果
3. **多种剪裁形状测试** - 测试正方形、横向、纵向等不同形状的剪裁
4. **水印恢复测试** - 测试剪裁后的水印恢复能力
5. **详细统计报告** - 生成成功率和相似度统计
6. **CSV结果导出** - 将测试结果保存为CSV格式便于分析

## 使用方法

### 基本命令

```bash
# 测试不同剪裁比例（推荐用于初步评估）
cargo run -- test-crop --input ./assets/1.jpg --watermark "MyWatermark" --test-type ratios

# 全面测试（所有位置、形状和比例的组合）
cargo run -- test-crop --input ./assets/1.jpg --watermark "MyWatermark" --test-type comprehensive

# 保存结果到CSV文件
cargo run -- test-crop --input ./assets/1.jpg --watermark "MyWatermark" --test-type ratios --save-csv crop_results.csv
```

### 测试类型说明

#### 1. Ratios Test (比例测试)
- **用途**: 快速评估不同剪裁比例的影响
- **测试内容**: 测试90%, 80%, 70%, 60%, 50%, 40%, 30%, 20%的剪裁比例
- **剪裁位置**: 居中
- **剪裁形状**: 正方形
- **适用场景**: 想快速了解水印在不同剪裁强度下的表现

```bash
cargo run -- test-crop -i ./assets/1.jpg -w "Test Watermark" -t ratios
```

#### 2. Comprehensive Test (全面测试)
- **用途**: 深入分析剪裁攻击的影响
- **测试内容**: 所有比例 × 所有位置 × 所有形状的组合
- **测试数量**: 约360个测试（8比例 × 9位置 × 5形状）
- **适用场景**: 需要详细分析剪裁攻击的鲁棒性

```bash
cargo run -- test-crop -i ./assets/1.jpg -w "Test Watermark" -t comprehensive
```

## 测试参数配置

### 剪裁比例 (Crop Ratios)
默认测试比例：`[0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2]`
- 0.9 = 剪裁到原图的90%
- 0.5 = 剪裁到原图的50%
- 0.2 = 剪裁到原图的20%

### 剪裁位置 (Crop Positions)
- `Center` - 居中剪裁
- `TopLeft` - 左上角剪裁
- `TopRight` - 右上角剪裁
- `BottomLeft` - 左下角剪裁
- `BottomRight` - 右下角剪裁
- `Top` - 顶部居中剪裁
- `Bottom` - 底部居中剪裁
- `Left` - 左侧居中剪裁
- `Right` - 右侧居中剪裁

### 剪裁形状 (Crop Shapes)
- `Square` - 正方形剪裁
- `Landscape(16:9)` - 16:9横向剪裁
- `Landscape(4:3)` - 4:3横向剪裁
- `Portrait(9:16)` - 9:16纵向剪裁
- `Portrait(3:4)` - 3:4纵向剪裁

## 测试结果解析

### 控制台输出示例

```
Starting crop parameter testing...
Input: ./assets/1.jpg
Watermark: 'Test Watermark'
Running ratio-focused crop tests...
Embedding watermark into original image...

Test 1/8: Crop ratio 90.0%, Center position, Square shape... ✓ Direct (Sim: 100.0%/100.0%)
Test 2/8: Crop ratio 80.0%, Center position, Square shape... ✓ Direct (Sim: 95.2%/100.0%)
Test 3/8: Crop ratio 70.0%, Center position, Square shape... ✓ Recovery (Sim: 23.1%/88.5%)
Test 4/8: Crop ratio 60.0%, Center position, Square shape... ✗ Failed (Sim: 7.7%/15.4%)
...

=== Crop Test Report ===
Total tests: 8
Direct success: 3 (37.5%)
Recovery success: 5 (62.5%)
Overall success: 5 (62.5%)

--- Success Rate by Crop Ratio ---
90.0%: Direct 1/1 (100.0%), Overall 1/1 (100.0%)
80.0%: Direct 1/1 (100.0%), Overall 1/1 (100.0%)
70.0%: Direct 0/1 (0.0%), Overall 1/1 (100.0%)
...

--- Critical Crop Ratios ---
Critical point: 60.0% crop ratio has 0.0% success rate
```

### 结果说明

- **✓ Direct**: 直接从剪裁图像中成功提取水印
- **✓ Recovery**: 通过恢复算法成功提取水印
- **✗ Failed**: 无法提取水印
- **Similarity**: 提取水印与原始水印的相似度（格式：直接提取/恢复后提取）

### CSV输出格式

```csv
crop_ratio,crop_position,crop_shape,success,success_with_recovery,similarity,similarity_with_recovery,x1,y1,x2,y2
0.900,Center,Square,true,true,1.000000,1.000000,51,38,461,448
0.800,Center,Square,true,true,0.952381,1.000000,102,77,410,387
...
```

字段说明：
- `crop_ratio`: 剪裁比例
- `crop_position`: 剪裁位置
- `crop_shape`: 剪裁形状
- `success`: 直接提取是否成功
- `success_with_recovery`: 恢复后提取是否成功
- `similarity`: 直接提取的相似度
- `similarity_with_recovery`: 恢复后提取的相似度
- `x1,y1,x2,y2`: 剪裁区域坐标

## 实际使用示例

### 示例1: 快速评估水印鲁棒性

```bash
# 使用现有图像快速测试
cargo run -- test-crop --input ./assets/1.jpg --watermark "Copyright 2024" --test-type ratios

# 查看关键信息：在什么剪裁比例下开始失败
```

### 示例2: 深度分析剪裁攻击

```bash
# 全面测试并保存结果
cargo run -- test-crop --input ./assets/1.jpg --watermark "Secret Data" --test-type comprehensive --save-csv detailed_crop_analysis.csv

# 在Excel或其他工具中分析CSV文件
```

### 示例3: 比较不同水印的鲁棒性

```bash
# 测试短水印
cargo run -- test-crop --input ./assets/1.jpg --watermark "ABC" --test-type ratios --save-csv short_wm.csv

# 测试长水印
cargo run -- test-crop --input ./assets/1.jpg --watermark "This is a very long watermark text" --test-type ratios --save-csv long_wm.csv

# 比较两个CSV文件的结果
```

## 分析建议

### 关键指标

1. **临界剪裁比例**: 水印开始失败的最大剪裁比例
2. **恢复效果**: 恢复算法能提高多少成功率
3. **位置敏感性**: 不同剪裁位置对水印的影响
4. **形状影响**: 不同剪裁形状的鲁棒性差异

### 优化建议

1. 如果大多数测试在50%以上剪裁比例失败，考虑：
   - 增加水印强度参数
   - 使用更短的水印文本
   - 选择更大的原始图像

2. 如果恢复算法显著提高成功率，建议：
   - 在实际应用中集成恢复功能
   - 针对特定攻击类型优化恢复算法

3. 如果某些位置或形状特别脆弱，考虑：
   - 调整嵌入算法的空间分布
   - 在关键区域增强水印强度

## 技术细节

### 实现特点

- **批量测试**: 支持大量参数组合的自动化测试
- **恢复集成**: 自动测试剪裁恢复算法的效果
- **详细统计**: 提供多维度的统计分析
- **结果导出**: 支持CSV格式便于后续分析
- **进度显示**: 实时显示测试进度和结果

### 性能考虑

- Ratios测试通常需要几秒钟
- Comprehensive测试可能需要几分钟（取决于图像大小）
- 内存使用量与图像尺寸成正比
- CPU密集型操作，建议在性能较好的机器上运行

## 扩展功能

可以通过修改`CropTestConfig`来自定义测试参数：

```rust
// 自定义剪裁比例
crop_ratios: vec![0.95, 0.90, 0.85, 0.80, 0.75, 0.70, 0.65, 0.60],

// 添加更多剪裁形状
crop_shapes: vec![
    CropShape::Square,
    CropShape::Landscape(21.0/9.0), // 21:9 超宽屏
    CropShape::Portrait(1.0/2.0),   // 1:2 极窄
],
```