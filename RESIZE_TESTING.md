# 缩放攻击测试 (Resize Attack Testing)

本文档介绍如何使用新增的缩放攻击测试功能，用于评估不同缩放参数对水印还原的影响。

## 功能概述

新增的缩放攻击测试提供了以下功能：

1. **多种缩放比例测试** - 测试从极端缩小(0.1x)到极端放大(3.0x)的各种缩放比例
2. **多种缩放模式测试** - 测试等比缩放、宽度缩放、高度缩放、非均匀缩放
3. **双向缩放测试** - 分别测试缩小攻击和放大攻击的影响
4. **水印恢复测试** - 测试缩放后的水印恢复能力
5. **详细统计报告** - 生成按缩放方向、缩放范围分类的统计分析
6. **CSV结果导出** - 将测试结果保存为CSV格式便于分析

## 使用方法

### 基本命令

```bash
# 测试不同缩放比例（推荐用于初步评估）
cargo run -- test-resize --input ./assets/1.jpg --watermark "MyWatermark" --test-type scales

# 全面测试（所有缩放比例和模式的组合）
cargo run -- test-resize --input ./assets/1.jpg --watermark "MyWatermark" --test-type comprehensive

# 保存结果到CSV文件
cargo run -- test-resize --input ./assets/1.jpg --watermark "MyWatermark" --test-type scales --save-csv resize_results.csv
```

### 测试类型说明

#### 1. Scales Test (缩放测试)
- **用途**: 快速评估不同缩放比例的影响
- **测试内容**: 测试19个不同的缩放比例
- **缩放模式**: 仅等比缩放
- **适用场景**: 想快速了解水印在不同缩放强度下的表现

```bash
cargo run -- test-resize -i ./assets/1.jpg -w "Test Watermark" -t scales
```

#### 2. Comprehensive Test (全面测试)
- **用途**: 深入分析缩放攻击的影响  
- **测试内容**: 所有缩放比例 × 所有缩放模式的组合
- **测试数量**: 约76个测试（19比例 × 4模式）
- **适用场景**: 需要详细分析缩放攻击的鲁棒性

```bash
cargo run -- test-resize -i ./assets/1.jpg -w "Test Watermark" -t comprehensive
```

## 测试参数配置

### 缩放比例 (Scale Factors)

#### 缩小攻击 (Down-scaling)
- **极端缩小**: 0.1x (10%), 0.15x (15%), 0.2x (20%)
- **重度缩小**: 0.25x (25%), 0.3x (30%), 0.4x (40%), 0.5x (50%)
- **轻度缩小**: 0.6x (60%), 0.7x (70%), 0.8x (80%), 0.9x (90%)

#### 放大攻击 (Up-scaling)
- **轻度放大**: 1.1x (110%), 1.2x (120%), 1.3x (130%), 1.5x (150%)
- **重度放大**: 1.8x (180%), 2.0x (200%), 2.5x (250%)
- **极端放大**: 3.0x (300%)

### 缩放模式 (Resize Modes)

1. **Proportional** - 等比缩放（保持长宽比）
2. **Width(0.7)** - 宽度缩放（按宽度比例等比缩放）
3. **Height(0.7)** - 高度缩放（按高度比例等比缩放）
4. **NonUniform(0.8, 0.6)** - 非均匀缩放（宽度80%，高度60%）

## 测试结果解析

### 控制台输出示例

```
Starting resize parameter testing...
Input: ./assets/1.jpg
Watermark: 'Test Watermark'
Image: 512x512 pixels
Watermark capacity: 4096 bits (~512 characters)
Watermark size: 104 bits (13 characters)
✓ Capacity check passed

Running scale-focused resize tests...
Embedding watermark into original image...

Testing scale factor 0.90x... ✓ Direct ↓ (512x512 -> 460x460, Sim: 100.0%/100.0%)
Testing scale factor 0.80x... ✓ Direct ↓ (512x512 -> 409x409, Sim: 92.3%/100.0%)
Testing scale factor 0.70x... ✓ Recovery ↓ (512x512 -> 358x358, Sim: 30.8%/84.6%)
Testing scale factor 0.60x... ✗ Failed ↓ (512x512 -> 307x307, Sim: 15.4%/23.1%)
Testing scale factor 1.10x... ✓ Direct ↑ (512x512 -> 563x563, Sim: 100.0%/100.0%)
Testing scale factor 1.50x... ✓ Direct ↑ (512x512 -> 768x768, Sim: 100.0%/100.0%)
Testing scale factor 2.00x... ✓ Recovery ↑ (512x512 -> 1024x1024, Sim: 46.2%/76.9%)
Testing scale factor 3.00x... ✗ Failed ↑ (512x512 -> 1536x1536, Sim: 7.7%/15.4%)

=== Resize Test Report ===
Total tests: 19
Direct success: 8 (42.1%)
Recovery success: 12 (63.2%)  
Overall success: 12 (63.2%)

--- Success Rate by Scale Direction ---
Down-scaling: Direct 3/11 (27.3%), Overall 6/11 (54.5%)
Up-scaling: Direct 5/8 (62.5%), Overall 6/8 (75.0%)

--- Success Rate by Scale Factor Ranges ---
Extreme Down (≤0.2): Direct 0/3 (0.0%), Overall 1/3 (33.3%)
Heavy Down (0.2-0.5): Direct 1/4 (25.0%), Overall 2/4 (50.0%)
Light Down (0.5-0.9): Direct 2/4 (50.0%), Overall 3/4 (75.0%)
Light Up (1.1-2.0): Direct 4/6 (66.7%), Overall 5/6 (83.3%)
Heavy Up (2.0-3.0): Direct 1/2 (50.0%), Overall 1/2 (50.0%)

--- Critical Scale Factors ---
Scale factors with <50% success rate:
  0.10x (down-scaling): 0.0% success rate
  0.15x (down-scaling): 33.3% success rate
  0.20x (down-scaling): 25.0% success rate
  0.30x (down-scaling): 50.0% success rate
  3.00x (up-scaling): 25.0% success rate

Robust scale range: 0.80x to 2.00x
Most vulnerable scales: [0.1, 0.15, 0.6, 3.0]
```

### 结果说明

- **✓ Direct**: 直接从缩放图像中成功提取水印
- **✓ Recovery**: 通过恢复算法成功提取水印
- **✗ Failed**: 无法提取水印
- **↓/↑/=**: 缩放方向（缩小/放大/不变）
- **Similarity**: 提取水印与原始水印的相似度（格式：直接提取/恢复后提取）

### CSV输出格式

```csv
scale_factor,resize_mode,original_width,original_height,resized_width,resized_height,success,success_with_recovery,similarity,similarity_with_recovery,scale_direction
0.900,Proportional,512,512,460,460,true,true,1.000000,1.000000,Down
0.800,Proportional,512,512,409,409,true,true,0.923077,1.000000,Down
0.500,Proportional,512,512,256,256,false,true,0.307692,0.615385,Down
1.500,Proportional,512,512,768,768,true,true,1.000000,1.000000,Up
2.000,Proportional,512,512,1024,1024,false,true,0.461538,0.769231,Up
...
```

## 实际使用示例

### 示例1: 快速评估水印缩放鲁棒性

```bash
# 使用现有图像快速测试
cargo run -- test-resize --input ./assets/1.jpg --watermark "Copyright 2024" --test-type scales

# 查看关键信息：在什么缩放比例下开始失败
```

### 示例2: 深度分析缩放攻击

```bash
# 全面测试并保存结果
cargo run -- test-resize --input ./assets/1.jpg --watermark "Secret Data" --test-type comprehensive --save-csv detailed_resize_analysis.csv

# 在Excel或其他工具中分析CSV文件
```

### 示例3: 比较不同水印长度的鲁棒性

```bash
# 测试短水印
cargo run -- test-resize --input ./assets/1.jpg --watermark "ABC" --test-type scales --save-csv short_wm_resize.csv

# 测试长水印  
cargo run -- test-resize --input ./assets/1.jpg --watermark "This is a very long watermark text" --test-type scales --save-csv long_wm_resize.csv

# 比较两个CSV文件的结果
```

### 示例4: 测试特定缩放范围

```bash
# 可以通过修改配置文件来测试特定范围
# 例如只测试常见的缩放比例：0.5x, 0.75x, 1.0x, 1.25x, 1.5x, 2.0x
```

## 分析建议

### 关键指标

1. **鲁棒缩放范围**: 水印能够可靠恢复的缩放比例范围
2. **临界缩放点**: 开始失败的最小/最大缩放比例
3. **缩放方向敏感性**: 缩小vs放大对水印的不同影响
4. **恢复算法效果**: 恢复算法能提高多少成功率

### 常见现象分析

1. **缩小攻击更危险**: 通常缩小攻击比放大攻击更容易破坏水印
2. **极端缩放失败**: 过小(≤0.2x)或过大(≥3.0x)的缩放通常导致失败
3. **恢复算法有效**: 恢复算法通常能显著提高中等缩放攻击的成功率
4. **非均匀缩放影响**: 不同长宽比的缩放可能产生不同的鲁棒性

### 优化建议

1. 如果大多数测试在0.5x以下缩放失败，考虑：
   - 增加水印强度参数
   - 优化DWT/DCT/SVD算法参数
   - 使用更高分辨率的原始图像

2. 如果恢复算法显著提高成功率，建议：
   - 在实际应用中集成缩放检测和恢复功能
   - 针对常见缩放比例优化恢复算法

3. 如果某些缩放模式特别脆弱，考虑：
   - 在嵌入时考虑抗缩放的频域选择
   - 针对性地增强对应频段的水印强度

## 技术细节

### 缩放算法
- 使用Lanczos3插值进行高质量缩放
- 支持任意比例的缩放
- 保持图像质量以准确测试水印鲁棒性

### 恢复算法
- 自动检测原始尺寸
- 使用逆向缩放恢复
- 智能处理非整数缩放比例

### 性能考虑
- Scales测试通常需要30秒-2分钟
- Comprehensive测试可能需要5-15分钟
- 内存使用量与图像尺寸和缩放比例相关
- 大尺寸缩放（如3.0x）需要更多内存

## 扩展功能

可以通过修改`ResizeTestConfig`来自定义测试参数：

```rust
ResizeTestConfig {
    scale_factors: vec![0.25, 0.5, 0.75, 1.0, 1.5, 2.0], // 自定义缩放比例
    resize_modes: vec![
        ResizeMode::Proportional,
        ResizeMode::NonUniform(0.7, 1.2), // 自定义非均匀缩放
    ],
    test_recovery: true,
    test_both_directions: true, // 启用双向测试
}
```

这个缩放攻击测试模块为水印系统的鲁棒性评估提供了全面而精确的测试工具。