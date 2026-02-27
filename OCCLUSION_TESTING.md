# 遮挡攻击测试 (Occlusion Attack Testing)

本文档介绍如何使用新增的遮挡攻击测试功能，用于评估不同数量和大小的遮挡块对水印还原的影响。

## 功能概述

新增的遮挡攻击测试提供了以下功能：

1. **多种遮挡块数量测试** - 测试从1个到30个遮挡块对水印恢复的影响
2. **多种遮挡块大小测试** - 测试从1%到15%不同大小的遮挡块效果
3. **覆盖率分析** - 计算和分析总体遮挡覆盖率对水印的影响
4. **水印恢复测试** - 测试遮挡后的图像修复和水印恢复能力
5. **详细统计报告** - 生成成功率和相似度统计
6. **CSV结果导出** - 将测试结果保存为CSV格式便于分析

## 使用方法

### 基本命令

```bash
# 全面测试（推荐，涵盖所有参数组合）
cargo run -- test-occlusion --input ./assets/1.jpg --watermark "MyWatermark"

# 专注于遮挡块数量的影响（固定块大小5%）
cargo run -- test-occlusion --input ./assets/1.jpg --watermark "MyWatermark" --test-type count-focused

# 专注于遮挡块大小的影响（固定5个块）
cargo run -- test-occlusion --input ./assets/1.jpg --watermark "MyWatermark" --test-type size-focused

# 保存结果到CSV文件
cargo run -- test-occlusion --input ./assets/1.jpg --watermark "MyWatermark" --save-csv occlusion_results.csv
```

### 测试类型说明

#### 1. 全面测试 (Comprehensive Test)
- **用途**: 深入分析遮挡攻击的影响
- **测试内容**: 所有块数量 × 所有块大小的组合
- **测试数量**: 80个测试（10种块数量 × 8种块大小）
- **适用场景**: 需要详细分析遮挡攻击的鲁棒性

```bash
cargo run -- test-occlusion -i ./assets/1.jpg -w "Test Watermark" -t comprehensive
```

#### 2. 块数量重点测试 (Count-Focused Test)
- **用途**: 专门研究遮挡块数量的影响
- **测试内容**: 固定块大小（5%），变化块数量（1-30个）
- **测试数量**: 10个测试
- **适用场景**: 确定最大可承受的遮挡块数量

```bash
cargo run -- test-occlusion -i ./assets/1.jpg -w "Test Watermark" -t count-focused
```

#### 3. 块大小重点测试 (Size-Focused Test)
- **用途**: 专门研究遮挡块大小的影响
- **测试内容**: 固定块数量（5个），变化块大小（1%-15%）
- **测试数量**: 8个测试
- **适用场景**: 确定最大可承受的遮挡块大小

```bash
cargo run -- test-occlusion -i ./assets/1.jpg -w "Test Watermark" -t size-focused
```

## 测试参数配置

### 遮挡块数量 (Block Counts)
默认测试数量：`[1, 2, 3, 5, 8, 10, 15, 20, 25, 30]`
- `1` = 单个遮挡块
- `5` = 中等密度遮挡
- `30` = 高密度遮挡

### 遮挡块大小 (Block Sizes)
默认测试大小（占图像尺寸百分比）：`[1%, 2%, 3%, 5%, 8%, 10%, 12%, 15%]`
- `1%` = 小型遮挡块
- `5%` = 中等大小遮挡块
- `15%` = 大型遮挡块

### 覆盖率计算
- **覆盖率** = 块数量 × 单块面积比例
- **注意**: 由于块可能重叠，实际覆盖率可能小于计算值
- **上限**: 覆盖率计算时限制在100%以内

## 测试结果解析

### 控制台输出示例

```
Starting occlusion parameter testing...
Input: ./assets/1.jpg
Watermark: 'Test Watermark'
Test type: comprehensive
Embedding watermark into original image...
Starting comprehensive occlusion tests (80 total tests)...

Test 1/80: 1 blocks, size 1.0%... ✓ Direct (Coverage: 1.0%, Sim: 100.0%/100.0%)
Test 2/80: 1 blocks, size 2.0%... ✓ Direct (Coverage: 2.0%, Sim: 100.0%/100.0%)
Test 3/80: 1 blocks, size 3.0%... ✓ Direct (Coverage: 3.0%, Sim: 95.2%/100.0%)
...
Test 40/80: 15 blocks, size 8.0%... ✓ Recovery (Coverage: 100.0%, Sim: 23.1%/88.5%)
Test 41/80: 15 blocks, size 10.0%... ✗ Failed (Coverage: 100.0%, Sim: 7.7%/15.4%)
...

=== Occlusion Test Report ===
Total tests: 80
Direct success: 32 (40.0%)
Recovery success: 48 (60.0%)
Overall success: 48 (60.0%)

--- Success Rate by Coverage Range ---
Low (0-10%): Direct 10/10 (100.0%), Overall 10/10 (100.0%)
Medium (10-25%): Direct 15/20 (75.0%), Overall 18/20 (90.0%)
High (25-50%): Direct 7/30 (23.3%), Overall 20/30 (66.7%)
Very High (50%+): Direct 0/20 (0.0%), Overall 0/20 (0.0%)

--- Success Rate by Block Count ---
1 blocks: Direct 8/8 (100.0%), Overall 8/8 (100.0%)
2 blocks: Direct 7/8 (87.5%), Overall 8/8 (100.0%)
3 blocks: Direct 6/8 (75.0%), Overall 8/8 (100.0%)
5 blocks: Direct 5/8 (62.5%), Overall 7/8 (87.5%)
8 blocks: Direct 3/8 (37.5%), Overall 6/8 (75.0%)
10 blocks: Direct 2/8 (25.0%), Overall 5/8 (62.5%)
15 blocks: Direct 1/8 (12.5%), Overall 4/8 (50.0%)
20 blocks: Direct 0/8 (0.0%), Overall 2/8 (25.0%)
25 blocks: Direct 0/8 (0.0%), Overall 0/8 (0.0%)
30 blocks: Direct 0/8 (0.0%), Overall 0/8 (0.0%)

--- Success Rate by Block Size ---
1.0% size: Direct 9/10 (90.0%), Overall 10/10 (100.0%)
2.0% size: Direct 8/10 (80.0%), Overall 10/10 (100.0%)
3.0% size: Direct 6/10 (60.0%), Overall 9/10 (90.0%)
5.0% size: Direct 4/10 (40.0%), Overall 8/10 (80.0%)
8.0% size: Direct 3/10 (30.0%), Overall 6/10 (60.0%)
10.0% size: Direct 2/10 (20.0%), Overall 4/10 (40.0%)
12.0% size: Direct 0/10 (0.0%), Overall 1/10 (10.0%)
15.0% size: Direct 0/10 (0.0%), Overall 0/10 (0.0%)

--- Critical Occlusion Points ---
Maximum working coverage: 45.0%
Minimum failing coverage: 50.0%

Average similarity: 45.2% (direct), 67.8% (with recovery)
```

### 结果说明

- **✓ Direct**: 直接从遮挡图像中成功提取水印
- **✓ Recovery**: 通过恢复算法成功提取水印
- **✗ Failed**: 无法提取水印
- **Coverage**: 遮挡块的总覆盖率百分比
- **Similarity**: 提取水印与原始水印的相似度（格式：直接提取/恢复后提取）

### CSV输出格式

```csv
block_count,block_size,coverage_ratio,success,success_with_recovery,similarity,similarity_with_recovery,extracted,extracted_with_recovery
1,0.010,0.010000,true,true,1.000000,1.000000,"Test Watermark","Test Watermark"
1,0.020,0.020000,true,true,1.000000,1.000000,"Test Watermark","Test Watermark"
2,0.030,0.060000,true,true,0.952381,1.000000,"Test Watermar","Test Watermark"
...
```

字段说明：
- `block_count`: 遮挡块数量
- `block_size`: 单个遮挡块大小比例
- `coverage_ratio`: 总覆盖率
- `success`: 直接提取是否成功
- `success_with_recovery`: 恢复后提取是否成功
- `similarity`: 直接提取的相似度
- `similarity_with_recovery`: 恢复后提取的相似度
- `extracted`: 直接提取的文本
- `extracted_with_recovery`: 恢复后提取的文本

## 实际使用示例

### 示例1: 快速评估遮挡鲁棒性

```bash
# 使用块数量重点测试快速了解
cargo run -- test-occlusion --input ./assets/1.jpg --watermark "Copyright 2024" --test-type count-focused

# 查看关键信息：最多能承受多少个遮挡块
```

### 示例2: 深度分析遮挡攻击

```bash
# 全面测试并保存结果
cargo run -- test-occlusion --input ./assets/1.jpg --watermark "Secret Data" --test-type comprehensive --save-csv detailed_occlusion_analysis.csv

# 在Excel或其他工具中分析CSV文件
```

### 示例3: 比较不同遮挡策略

```bash
# 测试块数量策略
cargo run -- test-occlusion --input ./assets/1.jpg --watermark "TestWM" --test-type count-focused --save-csv count_strategy.csv

# 测试块大小策略
cargo run -- test-occlusion --input ./assets/1.jpg --watermark "TestWM" --test-type size-focused --save-csv size_strategy.csv

# 比较两种策略的效果
```

## 分析建议

### 关键指标

1. **临界覆盖率**: 水印开始失败的遮挡覆盖率阈值
2. **最大可承受块数**: 在固定块大小下能承受的最大块数
3. **最大可承受块大小**: 在固定块数下能承受的最大块大小
4. **恢复效果**: 恢复算法能提高多少成功率

### 优化建议

1. 如果大多数测试在低覆盖率（<25%）就失败，考虑：
   - 增加水印嵌入强度
   - 改进水印分布策略，避免集中在某个区域
   - 使用更短的水印文本

2. 如果块数量敏感性很高，建议：
   - 实现多区域冗余嵌入
   - 优化水印在图像中的空间分布
   - 考虑使用纠错编码

3. 如果块大小敏感性很高，建议：
   - 增强水印信号强度
   - 实现更精细的频域嵌入
   - 优化嵌入位置选择

4. 如果恢复算法显著提高成功率，建议：
   - 在实际应用中集成图像修复功能
   - 针对不同遮挡模式优化恢复算法
   - 开发自适应的遮挡检测和修复

## 技术细节

### 实现特点

- **灵活参数配置**: 支持自定义遮挡块数量和大小范围
- **恢复集成**: 自动测试简单的图像修复算法效果
- **覆盖率计算**: 准确计算遮挡的总体覆盖率
- **详细统计**: 提供多维度的统计分析
- **结果导出**: 支持CSV格式便于后续分析
- **进度显示**: 实时显示测试进度和结果

### 性能考虑

- 全面测试通常需要2-5分钟（80个参数组合）
- 重点测试只需要20-30秒（8-10个测试）
- 内存使用量与图像尺寸成正比
- CPU密集型操作，建议在性能较好的机器上运行

### 遮挡攻击算法

使用随机位置的白色方块模拟遮挡：
```rust
// 随机位置生成遮挡块
for _ in 0..block_count {
    let start_x = random() * (1.0 - block_size) * width;
    let start_y = random() * (1.0 - block_size) * height;
    // 绘制白色方块
}
```

### 恢复算法

采用简单的邻域像素平均填充：
1. 检测纯白色像素（可能的遮挡）
2. 计算周围非白色邻域像素的平均值
3. 用平均值替换遮挡像素

## 扩展功能

可以通过修改`OcclusionTestConfig`来自定义测试参数：

```rust
// 自定义遮挡块数量
block_counts: vec![1, 2, 4, 6, 8, 12, 16, 20, 25, 35, 40, 50],

// 自定义遮挡块大小（更细粒度）
block_sizes: vec![0.005, 0.01, 0.015, 0.02, 0.025, 0.03, 0.04, 0.05, 0.06, 0.08, 0.10, 0.12, 0.15, 0.20],

// 关闭恢复测试以加快速度
test_recovery: false,
```

### 高级分析

结合CSV数据可以进行更深入的分析：

1. **绘制覆盖率-成功率曲线**: 找到临界遮挡阈值
2. **块数量vs块大小的影响对比**: 确定哪个因素更关键
3. **恢复算法效果量化**: 评估修复算法的改善程度
4. **遮挡模式分析**: 研究不同遮挡分布的影响

这些分析有助于：
- 优化水印嵌入策略
- 改进图像修复算法
- 设计更鲁棒的遮挡检测
- 制定遮挡攻击防护方案