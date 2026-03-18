//! 智能排版还原模块
//!
//! 根据 OCR 检测到的文本框坐标，自动还原原始文档的排版结构，
//! 包括行聚类、段落切分和缩进检测。

use eframe::egui;

/// OCR 文本区域结果（包含坐标信息）
#[derive(Debug, Clone)]
pub struct OcrTextRegion {
    pub text: String,
    pub bbox: TextBBox, // 边界框
    pub confidence: f32,
}

/// 文本边界框
#[derive(Debug, Clone, Copy)]
pub struct TextBBox {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub x3: f32,
    pub y3: f32,
    pub x4: f32,
    pub y4: f32,
}

impl TextBBox {
    /// 从 8 坐标数组创建
    pub fn from_array(arr: [f32; 8]) -> Self {
        Self {
            x1: arr[0], y1: arr[1],
            x2: arr[2], y2: arr[3],
            x3: arr[4], y3: arr[5],
            x4: arr[6], y4: arr[7],
        }
    }

    /// 获取中心点
    pub fn center(&self) -> egui::Pos2 {
        let cx = (self.x1 + self.x2 + self.x3 + self.x4) / 4.0;
        let cy = (self.y1 + self.y2 + self.y3 + self.y4) / 4.0;
        egui::pos2(cx, cy)
    }

    /// 获取顶部 Y 坐标（平均值）
    pub fn top(&self) -> f32 {
        (self.y1 + self.y2) / 2.0
    }

    /// 获取底部 Y 坐标（平均值）
    pub fn bottom(&self) -> f32 {
        (self.y3 + self.y4) / 2.0
    }

    /// 获取左侧 X 坐标（平均值）
    pub fn left(&self) -> f32 {
        (self.x1 + self.x4) / 2.0
    }

    /// 获取右侧 X 坐标（平均值）
    pub fn right(&self) -> f32 {
        (self.x2 + self.x3) / 2.0
    }

    /// 获取高度
    pub fn height(&self) -> f32 {
        self.bottom() - self.top()
    }

    /// 获取宽度
    pub fn width(&self) -> f32 {
        self.right() - self.left()
    }

    /// 转换为 egui::Rect
    pub fn to_rect(&self) -> egui::Rect {
        egui::Rect::from_min_max(
            egui::pos2(self.left(), self.top()),
            egui::pos2(self.right(), self.bottom()),
        )
    }
}

/// 行聚类结果
#[derive(Debug, Clone)]
pub struct TextLine {
    pub regions: Vec<OcrTextRegion>,
    pub avg_y: f32,
    pub height: f32,
}

/// 段落检测结果
#[derive(Debug, Clone)]
pub struct Paragraph {
    pub lines: Vec<TextLine>,
    pub is_indented: bool, // 是否有首行缩进
    pub indent_level: f32, // 缩进级别
}

/// 智能排版还原器
pub struct LayoutRestorer;

impl LayoutRestorer {
    /// 执行智能排版还原
    /// 
    /// 将 OCR 结果按照原始文档的排版结构进行重组
    pub fn restore_layout(regions: Vec<OcrTextRegion>) -> String {
        if regions.is_empty() {
            return String::new();
        }

        // 1. 行聚类：将 Y 坐标接近的文本块归为同一行
        let lines = Self::cluster_lines(regions);

        // 2. 段落检测：根据行间距和缩进判断段落边界
        let paragraphs = Self::detect_paragraphs(&lines);

        // 3. 生成格式化文本
        Self::format_text(&paragraphs)
    }

    /// 行聚类：将 Y 坐标接近的文本块归为同一行
    fn cluster_lines(regions: Vec<OcrTextRegion>) -> Vec<TextLine> {
        if regions.is_empty() {
            return Vec::new();
        }

        // 计算平均高度用于阈值
        let avg_height: f32 = regions.iter()
            .map(|r| r.bbox.height())
            .sum::<f32>() / regions.len() as f32;
        
        // 阈值：使用平均高度的一半
        let threshold = (avg_height * 0.5).max(10.0);

        // 按中心 Y 坐标排序
        let mut sorted_regions = regions;
        sorted_regions.sort_by(|a, b| {
            let y_cmp = a.bbox.center().y.partial_cmp(&b.bbox.center().y).unwrap();
            if y_cmp == std::cmp::Ordering::Equal {
                a.bbox.center().x.partial_cmp(&b.bbox.center().x).unwrap()
            } else {
                y_cmp
            }
        });

        // 聚类成行
        let mut lines: Vec<TextLine> = Vec::new();
        let mut current_line: Vec<OcrTextRegion> = vec![sorted_regions[0].clone()];
        let mut current_y = sorted_regions[0].bbox.center().y;
        let mut current_height = sorted_regions[0].bbox.height();

        for region in sorted_regions.into_iter().skip(1) {
            let region_y = region.bbox.center().y;
            
            // 如果 Y 坐标差小于阈值，归为同一行
            if (region_y - current_y).abs() < threshold {
                current_y = (current_y * current_line.len() as f32 + region_y) / (current_line.len() as f32 + 1.0);
                current_height = current_height.max(region.bbox.height());
                current_line.push(region);
            } else {
                // 完成当前行，开始新行
                let avg_y = current_line.iter()
                    .map(|r| r.bbox.center().y)
                    .sum::<f32>() / current_line.len() as f32;
                
                lines.push(TextLine {
                    regions: current_line.clone(),
                    avg_y,
                    height: current_height,
                });
                
                current_y = region_y;
                current_height = region.bbox.height();
                current_line = vec![region];
            }
        }

        // 处理最后一行
        if !current_line.is_empty() {
            let avg_y = current_line.iter()
                .map(|r| r.bbox.center().y)
                .sum::<f32>() / current_line.len() as f32;
            
            lines.push(TextLine {
                regions: current_line,
                avg_y,
                height: current_height,
            });
        }

        // 对每行内部的区域按 X 坐标排序（从左到右）
        for line in &mut lines {
            line.regions.sort_by(|a, b| {
                a.bbox.center().x.partial_cmp(&b.bbox.center().x).unwrap()
            });
        }

        // 按 Y 坐标排序行
        lines.sort_by(|a, b| a.avg_y.partial_cmp(&b.avg_y).unwrap());

        lines
    }

    /// 段落检测：根据行间距和缩进判断段落边界
    fn detect_paragraphs(lines: &[TextLine]) -> Vec<Paragraph> {
        if lines.is_empty() {
            return Vec::new();
        }

        // 计算平均行间距
        let mut line_gaps: Vec<f32> = Vec::new();
        for i in 1..lines.len() {
            let gap = lines[i].avg_y - lines[i-1].avg_y - lines[i-1].height;
            if gap > 0.0 {
                line_gaps.push(gap);
            }
        }

        let avg_gap = if line_gaps.is_empty() {
            10.0
        } else {
            line_gaps.iter().sum::<f32>() / line_gaps.len() as f32
        };

        // 计算平均左对齐位置
        let avg_left: f32 = lines.iter()
            .map(|l| l.regions.first().map(|r| r.bbox.left()).unwrap_or(0.0))
            .sum::<f32>() / lines.len() as f32;

        // 段落阈值：行间距大于等于平均值的 1.5 倍认为是新段落
        let paragraph_threshold = avg_gap * 1.5;

        let mut paragraphs: Vec<Paragraph> = Vec::new();
        let mut current_lines: Vec<TextLine> = vec![lines[0].clone()];

        for i in 1..lines.len() {
            let current_gap = lines[i].avg_y - lines[i-1].avg_y - lines[i-1].height;
            
            // 检查是否是新段落
            let is_new_paragraph = if current_gap > paragraph_threshold {
                true
            } else {
                // 检查是否有首行缩进
                let current_left = lines[i].regions.first()
                    .map(|r| r.bbox.left())
                    .unwrap_or(0.0);
                let prev_left = lines[i-1].regions.first()
                    .map(|r| r.bbox.left())
                    .unwrap_or(0.0);
                
                // 如果当前行比前一行缩进明显更多，且接近平均左对齐位置，可能是新段落
                (current_left - prev_left > lines[i].height * 1.5) 
                    && (current_left - avg_left).abs() < lines[i].height
            };

            if is_new_paragraph {
                // 完成当前段落
                paragraphs.push(Self::create_paragraph(&current_lines, avg_left));
                current_lines = vec![lines[i].clone()];
            } else {
                current_lines.push(lines[i].clone());
            }
        }

        // 处理最后一个段落
        if !current_lines.is_empty() {
            paragraphs.push(Self::create_paragraph(&current_lines, avg_left));
        }

        paragraphs
    }

    /// 创建段落
    fn create_paragraph(lines: &[TextLine], _avg_left: f32) -> Paragraph {
        if lines.is_empty() {
            return Paragraph {
                lines: Vec::new(),
                is_indented: false,
                indent_level: 0.0,
            };
        }

        // 检测首行缩进
        let first_line = &lines[0];
        let first_left = first_line.regions.first()
            .map(|r| r.bbox.left())
            .unwrap_or(0.0);
        
        // 计算其他行的平均左对齐
        let other_avg_left: f32 = if lines.len() > 1 {
            lines[1..].iter()
                .map(|l| l.regions.first().map(|r| r.bbox.left()).unwrap_or(first_left))
                .sum::<f32>() / (lines.len() - 1) as f32
        } else {
            first_left
        };

        let indent_diff = first_left - other_avg_left;
        let is_indented = indent_diff > first_line.height * 0.8;

        Paragraph {
            lines: lines.to_vec(),
            is_indented,
            indent_level: if is_indented { indent_diff } else { 0.0 },
        }
    }

    /// 生成格式化文本
    fn format_text(paragraphs: &[Paragraph]) -> String {
        let mut result = String::new();

        for (i, paragraph) in paragraphs.iter().enumerate() {
            // 段落之间添加空行
            if i > 0 {
                result.push('\n');
                result.push('\n');
            }

            // 处理首行缩进
            if paragraph.is_indented {
                result.push_str("    "); // 4 空格缩进
            }

            // 拼接段落内的所有行
            for (j, line) in paragraph.lines.iter().enumerate() {
                if j > 0 {
                    // 同一行内不同区域之间添加空格或换行
                    let prev_right = paragraph.lines[j-1].regions.last()
                        .map(|r| r.bbox.right())
                        .unwrap_or(0.0);
                    let current_left = line.regions.first()
                        .map(|r| r.bbox.left())
                        .unwrap_or(0.0);
                    
                    // 如果两行之间有明显间隙，添加空格
                    if current_left - prev_right > line.height * 0.5 {
                        result.push(' ');
                    }
                }
                
                // 段落内多行之间添加换行
                if j > 0 {
                    result.push('\n');
                }

                // 拼接行内的所有文本区域
                for (k, region) in line.regions.iter().enumerate() {
                    if k > 0 {
                        // 根据区域间距决定是否添加空格
                        let prev_right = line.regions[k-1].bbox.right();
                        let current_left = region.bbox.left();
                        
                        if current_left - prev_right > region.bbox.height() * 0.3 {
                            result.push(' ');
                        }
                    }
                    
                    result.push_str(&region.text);
                }
            }
        }

        // 应用 OCR 纠错
        Self::correct_ocr_errors(&result)
    }

    /// OCR 纠错：自动合并因检测断开的单词
    /// 
    /// 例如："Py thon" -> "Python", "hel lo" -> "hello"
    /// 规则：
    /// 1. 如果两个单词之间只有一个空格，且拼接后是一个常见的英文单词，则合并
    /// 2. 处理常见的断开模式（如 "ing", "ed", "tion" 等后缀）
    fn correct_ocr_errors(text: &str) -> String {
        use std::collections::HashSet;
        
        // 常见英文单词集合（用于验证合并后的单词是否有效）
        lazy_static::lazy_static! {
            static ref COMMON_WORDS: HashSet<&'static str> = {
                let mut set = HashSet::new();
                let words = [
                    // 编程相关
                    "python", "rust", "java", "javascript", "typescript", "golang", "csharp",
                    "kotlin", "swift", "objective", "scala", "clojure", "haskell", "elixir",
                    // 常见单词
                    "hello", "world", "function", "class", "object", "method", "variable",
                    "constant", "static", "public", "private", "protected", "internal",
                    "import", "export", "return", "continue", "break", "throw", "catch",
                    "try", "finally", "if", "else", "while", "for", "loop", "match",
                    "string", "integer", "float", "double", "boolean", "character",
                    "array", "list", "vector", "map", "set", "dictionary", "tuple",
                    // 后缀模式
                    "running", "walking", "talking", "working", "learning", "building",
                    "created", "updated", "deleted", "modified", "generated", "calculated",
                    "information", "configuration", "application", "documentation",
                    "library", "directory", "repository", "project", "package", "module",
                ];
                for word in words.iter() {
                    set.insert(*word);
                }
                set
            };
            
            // 常见后缀
            static ref SUFFIXES: Vec<&'static str> = vec![
                "ing", "ed", "er", "est", "ly", "tion", "sion", "ness", "ment", "able",
                "ible", "ful", "less", "ous", "ive", "ize", "ise", "ify", "en",
            ];
        }
        
        let mut result = String::new();
        let lines: Vec<&str> = text.lines().collect();
        
        for (line_idx, line) in lines.iter().enumerate() {
            if line_idx > 0 {
                result.push('\n');
            }
            
            // 保存前导空格（用于缩进保留）
            let leading_spaces: String = line.chars().take_while(|c| *c == ' ').collect();
            if !leading_spaces.is_empty() {
                result.push_str(&leading_spaces);
            }
            
            // 按空格分割单词（去掉前导空格后）
            let trimmed = line.trim_start();
            let words: Vec<&str> = trimmed.split_whitespace().collect();
            let mut i = 0;
            
            while i < words.len() {
                let current = words[i];
                
                // 尝试与下一个单词合并
                if i + 1 < words.len() {
                    let next = words[i + 1];
                    let merged = format!("{}{}", current, next);
                    let merged_lower = merged.to_lowercase();
                    
                    // 检查合并后是否是常见单词
                    let should_merge = COMMON_WORDS.contains(merged_lower.as_str())
                        // 或者当前单词以常见后缀结尾，且下一个单词很短（可能是断开）
                        || (SUFFIXES.iter().any(|s| current.to_lowercase().ends_with(s)) && next.len() <= 3)
                        // 或者当前单词很短且下一个单词以常见后缀开头
                        || (current.len() <= 3 && SUFFIXES.iter().any(|s| next.to_lowercase().starts_with(s)))
                        // 或者合并后的单词包含常见编程术语
                        || merged_lower.contains("python") 
                        || merged_lower.contains("javascript")
                        || merged_lower.contains("typescript")
                        || merged_lower.contains("function")
                        || merged_lower.contains("variable");
                    
                    if should_merge {
                        result.push_str(&merged);
                        i += 2;
                        if i < words.len() {
                            result.push(' ');
                        }
                        continue;
                    }
                    
                    // 检查是否是 "Py thon" 这样的断开模式（首字母大写+小写）
                    if current.len() >= 2 
                        && current.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)
                        && current.chars().nth(1).map(|c| c.is_lowercase()).unwrap_or(false)
                        && next.chars().next().map(|c| c.is_lowercase()).unwrap_or(false) {
                        let combined = format!("{}{}", current, next);
                        // 检查是否是一个合理的单词（首字母大写，其余小写）
                        if combined.chars().skip(1).all(|c| c.is_lowercase()) {
                            result.push_str(&combined);
                            i += 2;
                            if i < words.len() {
                                result.push(' ');
                            }
                            continue;
                        }
                    }
                }
                
                result.push_str(current);
                i += 1;
                if i < words.len() {
                    result.push(' ');
                }
            }
        }
        
        result
    }

    /// 快速排版还原（简化版，用于性能敏感场景）
    /// 
    /// 只进行基本的行聚类和排序，不进行段落检测
    pub fn restore_simple(regions: Vec<OcrTextRegion>) -> String {
        if regions.is_empty() {
            return String::new();
        }

        let lines = Self::cluster_lines(regions);
        
        let mut result = String::new();
        for (i, line) in lines.iter().enumerate() {
            if i > 0 {
                result.push('\n');
            }
            
            for (j, region) in line.regions.iter().enumerate() {
                if j > 0 {
                    result.push(' ');
                }
                result.push_str(&region.text);
            }
        }

        result
    }
}

/// 将 OCR 引擎的 TextRegion 转换为排版还原用的 OcrTextRegion
pub fn convert_ocr_regions(regions: &[crate::ocr::TextRegion]) -> Vec<OcrTextRegion> {
    regions.iter()
        .map(|r| OcrTextRegion {
            text: r.text.clone(),
            bbox: TextBBox::from_array(r.bbox),
            confidence: r.confidence,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_region(text: &str, x: f32, y: f32, w: f32, h: f32) -> OcrTextRegion {
        OcrTextRegion {
            text: text.to_string(),
            bbox: TextBBox {
                x1: x, y1: y,
                x2: x + w, y2: y,
                x3: x + w, y3: y + h,
                x4: x, y4: y + h,
            },
            confidence: 0.95,
        }
    }

    #[test]
    fn test_empty_regions() {
        let regions: Vec<OcrTextRegion> = vec![];
        let result = LayoutRestorer::restore_layout(regions);
        assert_eq!(result, "");
    }

    #[test]
    fn test_single_line() {
        let regions = vec![
            create_test_region("Hello", 10.0, 10.0, 50.0, 20.0),
            create_test_region("World", 70.0, 10.0, 50.0, 20.0),
        ];
        let result = LayoutRestorer::restore_layout(regions);
        assert_eq!(result, "Hello World");
    }

    #[test]
    fn test_multiple_lines() {
        let regions = vec![
            create_test_region("First", 10.0, 10.0, 50.0, 20.0),
            create_test_region("Second", 10.0, 40.0, 60.0, 20.0),
        ];
        let result = LayoutRestorer::restore_layout(regions);
        assert!(result.contains("First"));
        assert!(result.contains("Second"));
        assert!(result.contains('\n'));
    }

    #[test]
    fn test_paragraph_detection() {
        // 模拟两个段落，中间有较大间距
        let regions = vec![
            create_test_region("Line1", 10.0, 10.0, 50.0, 20.0),
            create_test_region("Line2", 10.0, 35.0, 50.0, 20.0),
            // 段落间距（大于正常行间距）
            create_test_region("Para2", 10.0, 100.0, 50.0, 20.0),
        ];
        let result = LayoutRestorer::restore_layout(regions);
        // 应该有两个段落分隔
        assert!(result.contains("\n\n"));
    }

    #[test]
    fn test_indent_detection() {
        // 模拟有首行缩进的段落
        // 第一行缩进，第二行正常对齐（行间距要小于段落阈值）
        let regions = vec![
            // 第一行（缩进）
            create_test_region("First", 50.0, 10.0, 50.0, 20.0),
            // 第二行（正常对齐）- Y坐标差25（行间距5px，小于20*1.5=30阈值）
            create_test_region("Second", 10.0, 35.0, 50.0, 20.0),
        ];
        
        // 先检查行聚类
        let lines = LayoutRestorer::cluster_lines(regions.clone());
        assert_eq!(lines.len(), 2, "Should have 2 lines");
        
        // 检查段落检测
        let paragraphs = LayoutRestorer::detect_paragraphs(&lines);
        assert_eq!(paragraphs.len(), 1, "Should have 1 paragraph");
        let paragraph = &paragraphs[0];
        assert!(paragraph.is_indented, "Paragraph should be indented. Lines: {:?}", paragraph.lines);
        
        let result = LayoutRestorer::restore_layout(regions);
        // 应该检测到缩进并添加4个空格
        assert!(result.starts_with("    "), "Expected result to start with 4 spaces, got: {}", result);
        assert!(result.contains("First"));
        assert!(result.contains("Second"));
    }

    #[test]
    fn test_text_bbox_calculations() {
        let bbox = TextBBox {
            x1: 10.0, y1: 10.0,
            x2: 60.0, y2: 10.0,
            x3: 60.0, y3: 30.0,
            x4: 10.0, y4: 30.0,
        };

        assert_eq!(bbox.left(), 10.0);
        assert_eq!(bbox.right(), 60.0);
        assert_eq!(bbox.top(), 10.0);
        assert_eq!(bbox.bottom(), 30.0);
        assert_eq!(bbox.width(), 50.0);
        assert_eq!(bbox.height(), 20.0);
    }

    #[test]
    fn test_ocr_correction() {
        // 测试单词合并纠错
        let regions = vec![
            create_test_region("Py", 10.0, 10.0, 20.0, 20.0),
            create_test_region("thon", 35.0, 10.0, 30.0, 20.0),
        ];
        let result = LayoutRestorer::restore_layout(regions);
        assert!(result.contains("Python"), "Should merge 'Py' and 'thon' into 'Python', got: {}", result);
        
        // 测试 hel lo -> hello
        let regions2 = vec![
            create_test_region("hel", 10.0, 10.0, 25.0, 20.0),
            create_test_region("lo", 40.0, 10.0, 20.0, 20.0),
        ];
        let result2 = LayoutRestorer::restore_layout(regions2);
        assert!(result2.contains("hello"), "Should merge 'hel' and 'lo' into 'hello', got: {}", result2);
    }

    #[test]
    fn test_simple_restore() {
        let regions = vec![
            create_test_region("A", 10.0, 10.0, 20.0, 20.0),
            create_test_region("B", 40.0, 10.0, 20.0, 20.0),
            create_test_region("C", 10.0, 40.0, 20.0, 20.0),
        ];
        let result = LayoutRestorer::restore_simple(regions);
        assert_eq!(result, "A B\nC");
    }
}
