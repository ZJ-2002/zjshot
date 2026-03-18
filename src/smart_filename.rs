//! 智能文件名生成模块
//!
//! 根据 OCR 结果智能生成截图文件名，支持：
//! - 提取关键词
//! - 识别日期、编号等信息
//! - 过滤停用词
//! - 生成符合文件系统规范的文件名

use chrono::Local;
use regex::Regex;
use std::collections::HashSet;
use std::path::Path;

/// 停用词列表（中文和英文）
const STOP_WORDS: &[&str] = &[
    // 中文停用词
    "的", "了", "是", "在", "我", "有", "和", "就", "不", "人", "都", "一", "一个", "上", "也",
    "很", "到", "说", "要", "去", "你", "会", "着", "没有", "看", "好", "自己", "这", "那",
    "之", "与", "及", "等", "或", "但", "而", "因", "于", "乃", "被", "把", "给", "让",
    "向", "往", "从", "自", "到", "关于", "根据", "按照", "通过", "为了", "为", "以",
    // 英文停用词
    "the", "a", "an", "and", "or", "but", "in", "on", "at", "to", "for", "of", "with",
    "by", "from", "as", "is", "was", "are", "were", "be", "been", "being", "have", "has",
    "had", "do", "does", "did", "will", "would", "could", "should", "may", "might",
    "this", "that", "these", "those", "i", "you", "he", "she", "it", "we", "they",
];

/// 文件名最大长度
const MAX_FILENAME_LENGTH: usize = 100;

/// 非法文件名字符（Windows 和 Unix）
const ILLEGAL_CHARS: &[char] = &['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

/// 智能文件名生成器
pub struct SmartFilenameGenerator {
    stop_words: HashSet<String>,
    date_regex: Regex,
    number_regex: Regex,
    title_regex: Regex,
}

impl Default for SmartFilenameGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl SmartFilenameGenerator {
    /// 创建新的智能文件名生成器
    pub fn new() -> Self {
        let stop_words: HashSet<String> = STOP_WORDS
            .iter()
            .map(|&s| s.to_lowercase())
            .collect();

        // 日期匹配正则（支持多种格式）
        let date_regex = Regex::new(
            r"(\d{4}[年/-]\d{1,2}[月/-]\d{1,2}[日]?|\d{4}年第[一二三四]季度|\d{4}Q[1-4]|\d{4}-\d{2})"
        ).unwrap();

        // 编号匹配正则
        let number_regex = Regex::new(r"[A-Z]?\d{4,}|\d+[号#]|No\.?\s*\d+|第\d+[号个条]").unwrap();

        // 标题匹配（常见的标题标记）
        let title_regex = Regex::new(r"^(.*?)[\s\-–—]+|^(.+?)(?::|：|\s+\-\s+)").unwrap();

        Self {
            stop_words,
            date_regex,
            number_regex,
            title_regex,
        }
    }

    /// 从 OCR 文本生成智能文件名
    ///
    /// # 参数
    ///
    /// * `ocr_text` - OCR 识别结果
    /// * `save_dir` - 保存目录（用于检查重复文件名）
    ///
    /// # 返回
    ///
    /// 生成的文件名（不包含扩展名）
    ///
    /// # 示例
    ///
    /// ```
    /// use zjshot::smart_filename::SmartFilenameGenerator;
    ///
    /// let generator = SmartFilenameGenerator::new();
    /// let filename = generator.generate("项目计划书 - 2024年第一季度总结报告", "/tmp");
    /// assert!(filename.contains("项目计划书"));
    /// assert!(filename.contains("2024"));
    /// ```
    pub fn generate(&self, ocr_text: &str, save_dir: &str) -> String {
        if ocr_text.trim().is_empty() {
            return self.generate_default_filename();
        }

        // 提取关键词
        let keywords = self.extract_keywords(ocr_text);

        // 提取日期
        let date_str = self.extract_date(ocr_text);

        // 组合文件名基础部分
        let base_name = self.compose_filename(&keywords, &date_str);

        // 处理非法字符
        let sanitized = self.sanitize_filename(&base_name);

        // 限制长度
        let truncated = self.truncate_filename(&sanitized);

        // 确保唯一性（添加序号）
        let unique_name = self.ensure_unique(&truncated, save_dir);

        unique_name
    }

    /// 生成默认文件名（当 OCR 结果为空时）
    fn generate_default_filename(&self) -> String {
        let now = Local::now();
        format!("zjshot_{}", now.format("%Y%m%d_%H%M%S"))
    }

    /// 提取关键词
    fn extract_keywords(&self, text: &str) -> Vec<String> {
        // 清理文本
        let cleaned = self.clean_text(text);

        // 分词（按空格和标点分割）
        let words: Vec<&str> = cleaned
            .split(|c: char| c.is_whitespace() || ",.。，、;；:：!！?？\"'\"'()[]{}【】".contains(c))
            .filter(|s| !s.is_empty())
            .collect();

        // 过滤停用词并收集有效词汇
        let mut keywords: Vec<String> = words
            .iter()
            .map(|&w| w.to_lowercase())
            .filter(|w| !self.is_stop_word(w) && w.len() >= 2)
            .map(|w| self.capitalize_first(&w))
            .collect();

        // 去重并保持顺序
        let mut seen = HashSet::new();
        keywords.retain(|w| seen.insert(w.clone()));

        // 限制关键词数量
        keywords.truncate(5);

        keywords
    }

    /// 提取日期
    fn extract_date(&self, text: &str) -> Option<String> {
        if let Some(mat) = self.date_regex.find(text) {
            let date_str = mat.as_str();
            // 标准化日期格式
            Some(self.normalize_date(date_str))
        } else {
            None
        }
    }

    /// 标准化日期格式
    fn normalize_date(&self, date_str: &str) -> String {
        // 替换中文年月日为分隔符
        date_str
            .replace('年', "-")
            .replace('月', "-")
            .replace('日', "")
            .replace("第一季度", "Q1")
            .replace("第二季度", "Q2")
            .replace("第三季度", "Q3")
            .replace("第四季度", "Q4")
    }

    /// 组合文件名
    fn compose_filename(&self, keywords: &[String], date: &Option<String>) -> String {
        let mut parts = Vec::new();

        // 添加关键词
        if !keywords.is_empty() {
            let keyword_str = keywords.join("_");
            parts.push(keyword_str);
        }

        // 添加日期
        if let Some(ref d) = date {
            parts.push(d.clone());
        }

        // 如果没有提取到任何信息，使用默认格式
        if parts.is_empty() {
            return self.generate_default_filename();
        }

        parts.join("-")
    }

    /// 处理非法字符
    fn sanitize_filename(&self, filename: &str) -> String {
        let mut result = String::new();

        for c in filename.chars() {
            if ILLEGAL_CHARS.contains(&c) {
                result.push('-');
            } else {
                result.push(c);
            }
        }

        // 移除连续的连字符
        let mut cleaned = String::new();
        let mut prev_was_dash = false;

        for c in result.chars() {
            if c == '-' || c == '_' {
                if !prev_was_dash {
                    cleaned.push(c);
                    prev_was_dash = true;
                }
            } else {
                cleaned.push(c);
                prev_was_dash = false;
            }
        }

        // 移除首尾连字符
        cleaned.trim_matches(|c| c == '-' || c == '_').to_string()
    }

    /// 限制文件名长度
    fn truncate_filename(&self, filename: &str) -> String {
        if filename.len() <= MAX_FILENAME_LENGTH {
            return filename.to_string();
        }

        // 按字符截断（注意中文是多字节）
        let mut result = String::new();
        let mut byte_count = 0;

        for c in filename.chars() {
            let char_len = c.len_utf8();
            if byte_count + char_len > MAX_FILENAME_LENGTH {
                break;
            }
            result.push(c);
            byte_count += char_len;
        }

        result
    }

    /// 确保文件名唯一
    fn ensure_unique(&self, base_name: &str, save_dir: &str) -> String {
        let dir = Path::new(save_dir);

        // 检查基础文件名是否存在
        let base_path = dir.join(format!("{}.png", base_name));
        if !base_path.exists() {
            return base_name.to_string();
        }

        // 添加序号
        for i in 1..=999 {
            let numbered_name = format!("{}-{:03}", base_name, i);
            let numbered_path = dir.join(format!("{}.png", numbered_name));
            if !numbered_path.exists() {
                return numbered_name;
            }
        }

        // 如果都满了，添加时间戳
        let now = Local::now();
        format!("{}-{}", base_name, now.format("%H%M%S"))
    }

    /// 清理文本
    fn clean_text(&self, text: &str) -> String {
        text.trim()
            .replace('\n', " ")
            .replace('\t', " ")
            .replace("  ", " ")
    }

    /// 检查是否是停用词
    fn is_stop_word(&self, word: &str) -> bool {
        self.stop_words.contains(word)
    }

    /// 首字母大写
    fn capitalize_first(&self, s: &str) -> String {
        if s.is_empty() {
            return s.to_string();
        }

        let mut chars = s.chars();
        match chars.next() {
            Some(first) => {
                let mut result = first.to_uppercase().collect::<String>();
                result.push_str(chars.as_str());
                result
            }
            None => s.to_string(),
        }
    }

    /// 从 OCR 文本生成完整的文件路径
    ///
    /// # 参数
    ///
    /// * `ocr_text` - OCR 识别结果
    /// * `save_dir` - 保存目录
    /// * `extension` - 文件扩展名（如 "png", "jpg"）
    ///
    /// # 返回
    ///
    /// 完整的文件路径
    pub fn generate_path(&self, ocr_text: &str, save_dir: &str, extension: &str) -> String {
        let filename = self.generate(ocr_text, save_dir);
        let dir = Path::new(save_dir);
        dir.join(format!("{}.{}", filename, extension))
            .to_string_lossy()
            .to_string()
    }
}

/// 便捷函数：生成智能文件名
///
/// # 参数
///
/// * `ocr_text` - OCR 识别结果
/// * `save_dir` - 保存目录
///
/// # 返回
///
/// 生成的文件名（不包含扩展名）
///
/// # 示例
///
/// ```
/// use zjshot::smart_filename::generate_smart_filename;
///
/// let filename = generate_smart_filename("项目计划书 - 2024年总结", "/tmp");
/// ```
pub fn generate_smart_filename(ocr_text: &str, save_dir: &str) -> String {
    let generator = SmartFilenameGenerator::new();
    generator.generate(ocr_text, save_dir)
}

/// 便捷函数：生成带扩展名的完整路径
///
/// # 参数
///
/// * `ocr_text` - OCR 识别结果
/// * `save_dir` - 保存目录
/// * `extension` - 文件扩展名
///
/// # 返回
///
/// 完整的文件路径
pub fn generate_smart_path(ocr_text: &str, save_dir: &str, extension: &str) -> String {
    let generator = SmartFilenameGenerator::new();
    generator.generate_path(ocr_text, save_dir, extension)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_keywords() {
        let generator = SmartFilenameGenerator::new();
        let keywords = generator.extract_keywords("项目计划书 季度总结报告");
        assert!(!keywords.is_empty());
        assert!(keywords.iter().any(|k| k.contains("项目") || k.contains("计划")));
    }

    #[test]
    fn test_extract_date() {
        let generator = SmartFilenameGenerator::new();

        let date1 = generator.extract_date("项目计划书 - 2024年3月15日");
        assert!(date1.is_some());
        assert!(date1.unwrap().contains("2024"));

        let date2 = generator.extract_date("总结 2024年第一季度");
        assert!(date2.is_some());
        assert!(date2.unwrap().contains("Q1"));
    }

    #[test]
    fn test_sanitize_filename() {
        let generator = SmartFilenameGenerator::new();

        let cleaned = generator.sanitize_filename("test/file:name*?");
        assert!(!cleaned.contains('/'));
        assert!(!cleaned.contains(':'));
        assert!(!cleaned.contains('*'));
    }

    #[test]
    fn test_truncate_filename() {
        let generator = SmartFilenameGenerator::new();

        let long_name = "a".repeat(150);
        let truncated = generator.truncate_filename(&long_name);
        assert!(truncated.len() <= MAX_FILENAME_LENGTH);
    }

    #[test]
    fn test_generate_default_filename() {
        let generator = SmartFilenameGenerator::new();
        let filename = generator.generate_default_filename();

        assert!(filename.starts_with("zjshot_"));
        assert!(filename.len() <= MAX_FILENAME_LENGTH);
    }

    #[test]
    fn test_generate_with_empty_text() {
        let generator = SmartFilenameGenerator::new();
        let filename = generator.generate("", "/tmp");

        assert!(filename.starts_with("zjshot_"));
    }

    #[test]
    fn test_generate_with_stop_words() {
        let generator = SmartFilenameGenerator::new();
        let keywords = generator.extract_keywords("的是一个测试");

        // "的"、"是" 应该被过滤
        assert!(!keywords.iter().any(|k| k == "的" || k == "是"));
    }

    #[test]
    fn test_normalize_date() {
        let generator = SmartFilenameGenerator::new();

        let normalized = generator.normalize_date("2024年3月15日");
        assert_eq!(normalized, "2024-3-15");

        let normalized2 = generator.normalize_date("2024年第一季度");
        assert_eq!(normalized2, "2024-Q1");
    }

    #[test]
    fn test_generate_smart_filename() {
        let filename = generate_smart_filename("项目计划书 - 2024年第一季度总结报告", "/tmp");

        // 应该包含关键词
        assert!(filename.contains("项目") || filename.contains("计划") || filename.contains("总结"));

        // 应该包含日期
        assert!(filename.contains("2024") || filename.contains("Q1"));
    }
}
