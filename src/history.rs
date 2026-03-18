//! 历史记录管理模块
//!
//! 使用 SQLite 作为后端存储，提供持久化、搜索和自动清理功能

use image::RgbaImage;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::db::{create_thumbnail, load_thumbnails_async, Database, HistoryItem, Thumbnail};

/// 历史记录管理器
///
/// 使用 SQLite 数据库作为后端，支持：
/// - 持久化存储
/// - 按 OCR 文本搜索
/// - 自动清理旧记录
/// - 缩略图管理
pub struct HistoryManager {
    db: Database,
    max_items: usize,
    auto_cleanup_days: Option<u32>,
}

impl HistoryManager {
    /// 创建新的历史记录管理器
    pub fn new() -> Self {
        let db = Database::new().expect("Failed to open database");
        let manager = Self {
            db,
            max_items: 100,
            auto_cleanup_days: Some(30), // 默认保留30天
        };

        // 应用自动清理策略
        manager.apply_cleanup_policy();

        manager
    }

    /// 创建带自定义配置的管理器
    pub fn with_config(max_items: usize, auto_cleanup_days: Option<u32>) -> Self {
        let db = Database::new().expect("Failed to open database");
        let manager = Self {
            db,
            max_items,
            auto_cleanup_days,
        };

        manager.apply_cleanup_policy();
        manager
    }

    /// 应用清理策略
    fn apply_cleanup_policy(&self) {
        // 按天数清理
        if let Some(days) = self.auto_cleanup_days {
            match self.cleanup_old_records(days) {
                Ok(count) => {
                    if count > 0 {
                        log::info!(
                            "Auto-cleanup: removed {} old screenshots (older than {} days)",
                            count,
                            days
                        );
                    }
                }
                Err(e) => log::error!("Failed to cleanup old records: {}", e),
            }
        }

        // 限制总数量
        match self.db.limit_records(self.max_items) {
            Ok(count) => {
                if count > 0 {
                    log::info!(
                        "Auto-cleanup: removed {} excess screenshots (limit: {})",
                        count,
                        self.max_items
                    );
                }
            }
            Err(e) => log::error!("Failed to limit records: {}", e),
        }
    }

    /// 添加历史记录项
    ///
    /// 如果提供了 OCR 文本，会一并存储到数据库
    pub fn add(&mut self, item: HistoryItem, ocr_text: Option<String>) {
        // 保存到数据库
        let tags: Option<String> = None; // 可以扩展标签功能
        if let Err(e) = self
            .db
            .add_screenshot(&item, ocr_text.as_deref(), tags.as_deref())
        {
            log::error!("Failed to add screenshot to database: {}", e);
        }

        // 检查是否需要清理
        self.apply_cleanup_policy();
    }

    /// 添加历史记录（不带 OCR）
    pub fn add_without_ocr(&mut self, item: HistoryItem) {
        self.add(item, None);
    }

    /// 更新记录的 OCR 文本
    pub fn update_ocr(&self, id: &str, ocr_text: &str) -> bool {
        match self.db.update_ocr_text(id, ocr_text) {
            Ok(()) => {
                log::debug!("Updated OCR text for screenshot: {}", id);
                true
            }
            Err(e) => {
                log::error!("Failed to update OCR text: {}", e);
                false
            }
        }
    }

    /// 获取所有历史记录
    pub fn items(&self) -> Vec<HistoryItem> {
        self.db.get_all(None).unwrap_or_default()
    }

    /// 获取指定数量的最近记录
    pub fn recent_items(&self, count: usize) -> Vec<HistoryItem> {
        self.db.get_all(Some(count)).unwrap_or_default()
    }

    /// 获取记录总数
    pub fn count(&self) -> usize {
        self.db.count().unwrap_or(0)
    }

    /// 删除指定 ID 的历史记录
    ///
    /// 同时删除关联的截图文件和缩略图
    pub fn remove(&mut self, id: &str) -> Option<HistoryItem> {
        // 先获取记录信息
        let item = match self.db.get_by_id(id) {
            Ok(Some(item)) => item,
            Ok(None) => return None,
            Err(e) => {
                log::error!("Failed to get screenshot for removal: {}", e);
                return None;
            }
        };

        // 删除数据库记录
        match self.db.delete(id) {
            Ok(true) => {
                // 删除截图文件
                if let Err(e) = std::fs::remove_file(&item.path) {
                    log::warn!("Failed to remove screenshot file: {}", e);
                }
                // 删除缩略图文件
                if let Some(thumb) = &item.thumbnail_path {
                    let _ = std::fs::remove_file(thumb);
                }

                log::info!("Screenshot removed from history: {}", id);
                Some(item)
            }
            Ok(false) => None,
            Err(e) => {
                log::error!("Failed to delete screenshot from database: {}", e);
                None
            }
        }
    }

    /// 清空所有历史记录
    ///
    /// 同时删除所有关联的文件
    pub fn clear(&mut self) {
        // 获取所有记录以删除文件
        let items = self.items();

        for item in &items {
            if let Err(e) = std::fs::remove_file(&item.path) {
                log::warn!("Failed to remove screenshot: {}", e);
            }
            if let Some(thumb) = &item.thumbnail_path {
                let _ = std::fs::remove_file(thumb);
            }
        }

        // 清空数据库
        match self.db.clear_all() {
            Ok(count) => log::info!("History cleared, removed {} records", count),
            Err(e) => log::error!("Failed to clear history: {}", e),
        }
    }

    /// 搜索历史记录
    ///
    /// 在文件名和 OCR 文本中进行模糊搜索
    pub fn search(&self, query: &str) -> Vec<HistoryItem> {
        if query.trim().is_empty() {
            return self.items();
        }
        self.db.search(query).unwrap_or_default()
    }

    /// 按 OCR 文本搜索
    pub fn search_by_text(&self, text: &str) -> Vec<HistoryItem> {
        self.db.search_by_text(text).unwrap_or_default()
    }

    /// 按文件名搜索
    pub fn search_by_filename(&self, pattern: &str) -> Vec<HistoryItem> {
        self.db.search_by_filename(pattern).unwrap_or_default()
    }

    /// 获取有 OCR 文本的记录
    pub fn get_with_ocr(&self) -> Vec<(HistoryItem, String)> {
        self.db.get_with_ocr().unwrap_or_default()
    }

    /// 按时间范围查询
    pub fn get_by_time_range(&self, start: u64, end: u64) -> Vec<HistoryItem> {
        self.db.get_by_time_range(start, end).unwrap_or_default()
    }

    /// 清理指定天数前的旧记录
    pub fn cleanup_old_records(&self, days: u32) -> anyhow::Result<usize> {
        // 获取要删除的记录列表
        let cutoff = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            - (days as u64 * 24 * 60 * 60);

        let old_items = self.db.get_by_time_range(0, cutoff).unwrap_or_default();

        // 删除关联文件
        for item in &old_items {
            if let Err(e) = std::fs::remove_file(&item.path) {
                log::warn!("Failed to remove old screenshot: {}", e);
            }
            if let Some(thumb) = &item.thumbnail_path {
                let _ = std::fs::remove_file(thumb);
            }
        }

        // 删除数据库记录
        self.db.cleanup_old(days)
    }

    /// 限制记录数量，保留最新的 N 条
    pub fn limit_to(&self, max: usize) -> anyhow::Result<usize> {
        let all_count = self.count();
        if all_count <= max {
            return Ok(0);
        }

        // 获取要删除的旧的记录
        let to_remove = self.db.get_oldest(all_count - max).unwrap_or_default();

        // 删除关联文件
        for item in &to_remove {
            if let Err(e) = std::fs::remove_file(&item.path) {
                log::warn!("Failed to remove excess screenshot: {}", e);
            }
            if let Some(thumb) = &item.thumbnail_path {
                let _ = std::fs::remove_file(thumb);
            }
        }

        // 限制数据库记录
        self.db.limit_records(max)
    }

    /// 获取截图保存目录: ~/.local/share/zjshot/history/
    pub fn screenshots_dir() -> PathBuf {
        let data_dir = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
        data_dir.join("zjshot").join("history")
    }

    /// 获取缩略图目录: ~/.local/share/zjshot/thumbnails/
    pub fn thumbnails_dir() -> PathBuf {
        let data_dir = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
        data_dir.join("zjshot").join("thumbnails")
    }

    /// 生成缩略图并保存
    pub fn create_and_save_thumbnail(&self, item: &HistoryItem, max_size: u32) -> Option<PathBuf> {
        // 确保缩略图目录存在
        let thumbs_dir = Self::thumbnails_dir();
        if let Err(e) = std::fs::create_dir_all(&thumbs_dir) {
            log::error!("Failed to create thumbnails directory: {}", e);
            return None;
        }

        // 加载原图
        let img = match image::open(&item.path) {
            Ok(img) => img.to_rgba8(),
            Err(e) => {
                log::error!("Failed to open image for thumbnail: {}", e);
                return None;
            }
        };

        // 创建缩略图
        let thumbnail = create_thumbnail(&img, max_size);

        // 保存缩略图
        let thumb_filename = format!("thumb_{}.png", item.id);
        let thumb_path = thumbs_dir.join(&thumb_filename);

        if let Err(e) = thumbnail.save(&thumb_path) {
            log::error!("Failed to save thumbnail: {}", e);
            return None;
        }

        // 更新数据库记录
        if let Err(e) =
            self.db
                .add_thumbnail(&item.id, &thumb_path, thumbnail.width(), thumbnail.height())
        {
            log::error!("Failed to save thumbnail info to database: {}", e);
        }

        Some(thumb_path)
    }

    /// 异步加载缩略图
    pub fn load_thumbnails_async(
        &self,
        items: Vec<HistoryItem>,
    ) -> std::sync::mpsc::Receiver<Thumbnail> {
        load_thumbnails_async(items)
    }

    /// 设置最大记录数
    pub fn set_max_items(&mut self, max: usize) {
        self.max_items = max;
        if let Err(e) = self.limit_to(max) {
            log::error!("Failed to limit records: {}", e);
        }
    }

    /// 设置自动清理天数
    pub fn set_auto_cleanup_days(&mut self, days: Option<u32>) {
        self.auto_cleanup_days = days;
        if let Some(d) = days {
            if let Err(e) = self.cleanup_old_records(d) {
                log::error!("Failed to cleanup old records: {}", e);
            }
        }
    }
}

impl Default for HistoryManager {
    fn default() -> Self {
        Self::new()
    }
}

/// 添加截图到历史记录（便捷函数）
///
/// 保存图片到 ~/.local/share/zjshot/history/ 并添加到历史记录
pub fn add_to_history(image: &RgbaImage) -> Option<HistoryItem> {
    add_to_history_with_ocr(image, None)
}

/// 添加截图到历史记录，包含 OCR 文本
pub fn add_to_history_with_ocr(image: &RgbaImage, ocr_text: Option<String>) -> Option<HistoryItem> {
    let screenshots_dir = HistoryManager::screenshots_dir();

    // 创建截图目录
    if let Err(e) = std::fs::create_dir_all(&screenshots_dir) {
        log::error!("Failed to create screenshots directory: {}", e);
        return None;
    }

    // 生成文件名：zjshot_{timestamp}_{random}.png
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let random: u32 = rand::random();

    let filename = format!("zjshot_{}_{:04x}.png", timestamp, random);
    let path = screenshots_dir.join(&filename);

    // 保存图片
    if let Err(e) = image.save(&path) {
        log::error!("Failed to save screenshot to history: {}", e);
        return None;
    }

    // 创建历史记录项
    let item = HistoryItem::new(image, path);

    // 添加到管理器
    let mut manager = HistoryManager::new();
    manager.add(item.clone(), ocr_text.clone());

    log::info!(
        "Screenshot added to history: {} (OCR: {})",
        item.id,
        if ocr_text.is_some() { "yes" } else { "no" }
    );
    Some(item)
}

/// 获取所有历史记录（便捷函数）
pub fn get_history() -> Vec<HistoryItem> {
    let manager = HistoryManager::new();
    manager.items()
}

/// 搜索历史记录（便捷函数）
pub fn search_history(query: &str) -> Vec<HistoryItem> {
    let manager = HistoryManager::new();
    manager.search(query)
}

/// 从历史记录中删除指定 ID 的项（便捷函数）
pub fn remove_from_history(id: &str) -> Option<HistoryItem> {
    let mut manager = HistoryManager::new();
    let result = manager.remove(id);
    if result.is_some() {
        log::info!("Screenshot removed from history: {}", id);
    }
    result
}

/// 清空所有历史记录（便捷函数）
pub fn clear_history() {
    let mut manager = HistoryManager::new();
    manager.clear();
    log::info!("History cleared");
}

/// 生成唯一 ID（预留功能）
#[allow(dead_code)]
fn generate_id() -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let random: u16 = rand::random();
    format!("{}_{:04x}", timestamp, random)
}

// 添加 rand crate 用于生成随机数
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_history_item_new() {
        let image = RgbaImage::new(100, 100);
        let path = PathBuf::from("/tmp/test.png");
        let item = HistoryItem::new(&image, path.clone());

        assert_eq!(item.width, 100);
        assert_eq!(item.height, 100);
        assert_eq!(item.path, path);
        assert!(item.thumbnail_path.is_none());
    }

    #[test]
    fn test_formatted_time() {
        let image = RgbaImage::new(100, 100);
        let path = PathBuf::from("/tmp/test.png");
        let item = HistoryItem::new(&image, path);

        let formatted = item.formatted_time();
        // 格式应为: YYYY-MM-DD HH:MM:SS
        assert_eq!(formatted.len(), 19);
        assert!(formatted.contains('-'));
        assert!(formatted.contains(':'));
        assert!(formatted.contains(' '));
    }

    #[test]
    fn test_history_manager_paths() {
        let screenshots = HistoryManager::screenshots_dir();
        let thumbnails = HistoryManager::thumbnails_dir();

        assert!(screenshots.to_string_lossy().contains("zjshot/history"));
        assert!(thumbnails.to_string_lossy().contains("zjshot/thumbnails"));
    }

    #[test]
    fn test_generate_id() {
        let id1 = generate_id();
        let id2 = generate_id();

        assert_ne!(id1, id2);
        assert!(!id1.is_empty());
        assert!(id1.contains('_'));
    }
}
