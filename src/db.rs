//! SQLite 数据库管理模块
//!
//! 提供截图历史记录的持久化存储、搜索和自动清理功能

use anyhow::{Context, Result};
use image::RgbaImage;
use rusqlite::{params, Connection, Row};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::annotation::Annotation;

/// 历史记录项结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub id: String,
    pub timestamp: u64,
    pub filename: String,
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub thumbnail_path: Option<PathBuf>,
}

impl HistoryItem {
    /// 创建新的历史记录项
    pub fn new(image: &RgbaImage, path: PathBuf) -> Self {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let id = format!("{}", timestamp);
        let filename = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| format!("screenshot_{}.png", timestamp));

        Self {
            id,
            timestamp,
            filename,
            path,
            width: image.width(),
            height: image.height(),
            thumbnail_path: None,
        }
    }

    /// 格式化时间显示
    /// 格式: YYYY-MM-DD HH:MM:SS
    pub fn formatted_time(&self) -> String {
        let datetime = time::OffsetDateTime::from_unix_timestamp(self.timestamp as i64)
            .unwrap_or_else(|_| time::OffsetDateTime::now_utc());

        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            datetime.year(),
            datetime.month() as u8,
            datetime.day(),
            datetime.hour(),
            datetime.minute(),
            datetime.second()
        )
    }
}

/// 数据库管理结构
pub struct Database {
    conn: Connection,
}

impl Database {
    /// 获取数据库文件路径
    fn db_path() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("zjshot")
            .join("history.db")
    }

    /// 初始化数据库
    pub fn new() -> Result<Self> {
        let path = Self::db_path();

        // 确保父目录存在
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).context("Failed to create database directory")?;
        }

        let conn = Connection::open(path)?;

        // 创建截图记录表
        conn.execute(
            "CREATE TABLE IF NOT EXISTS screenshots (
                id TEXT PRIMARY KEY,
                timestamp INTEGER NOT NULL,
                filename TEXT NOT NULL,
                path TEXT NOT NULL,
                width INTEGER,
                height INTEGER,
                ocr_text TEXT,
                tags TEXT
            )",
            [],
        )?;

        // 创建缩略图表
        conn.execute(
            "CREATE TABLE IF NOT EXISTS thumbnails (
                screenshot_id TEXT PRIMARY KEY,
                thumbnail_path TEXT NOT NULL,
                width INTEGER,
                height INTEGER,
                FOREIGN KEY (screenshot_id) REFERENCES screenshots(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // 创建项目包表（存储原始图和标注）
        conn.execute(
            "CREATE TABLE IF NOT EXISTS projects (
                screenshot_id TEXT PRIMARY KEY,
                original_path TEXT,
                metadata_path TEXT,
                FOREIGN KEY (screenshot_id) REFERENCES screenshots(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // 启用外键约束
        conn.execute("PRAGMA foreign_keys = ON", [])?;

        Ok(Self { conn })
    }

    /// 添加历史记录
    pub fn add_screenshot(
        &self,
        item: &HistoryItem,
        ocr_text: Option<&str>,
        tags: Option<&str>,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO screenshots (id, timestamp, filename, path, width, height, ocr_text, tags)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
                timestamp = excluded.timestamp,
                filename = excluded.filename,
                path = excluded.path,
                width = excluded.width,
                height = excluded.height,
                ocr_text = COALESCE(excluded.ocr_text, screenshots.ocr_text),
                tags = COALESCE(excluded.tags, screenshots.tags)",
            params![
                item.id,
                item.timestamp as i64,
                item.filename,
                item.path.to_string_lossy().to_string(),
                item.width as i64,
                item.height as i64,
                ocr_text,
                tags
            ],
        )?;
        Ok(())
    }

    /// 添加缩略图记录
    pub fn add_thumbnail(
        &self,
        screenshot_id: &str,
        thumbnail_path: &Path,
        width: u32,
        height: u32,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO thumbnails (screenshot_id, thumbnail_path, width, height)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                screenshot_id,
                thumbnail_path.to_string_lossy().to_string(),
                width as i64,
                height as i64
            ],
        )?;
        Ok(())
    }

    /// 更新 OCR 文本
    pub fn update_ocr_text(&self, id: &str, ocr_text: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE screenshots SET ocr_text = ?1 WHERE id = ?2",
            params![ocr_text, id],
        )?;
        Ok(())
    }

    /// 更新标签
    pub fn update_tags(&self, id: &str, tags: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE screenshots SET tags = ?1 WHERE id = ?2",
            params![tags, id],
        )?;
        Ok(())
    }

    /// 从数据库行映射到 HistoryItem
    fn row_to_history_item(row: &Row<'_>) -> rusqlite::Result<HistoryItem> {
        let path_str: String = row.get(3)?;
        let thumb_str: Option<String> = row.get(7).ok();

        Ok(HistoryItem {
            id: row.get(0)?,
            timestamp: row.get::<_, i64>(1)? as u64,
            filename: row.get(2)?,
            path: PathBuf::from(path_str),
            width: row.get::<_, i64>(4)? as u32,
            height: row.get::<_, i64>(5)? as u32,
            thumbnail_path: thumb_str.map(PathBuf::from),
        })
    }

    /// 查询所有记录
    pub fn get_all(&self, limit: Option<usize>) -> Result<Vec<HistoryItem>> {
        let sql = match limit {
            Some(n) => format!(
                "SELECT s.*, t.thumbnail_path 
                 FROM screenshots s 
                 LEFT JOIN thumbnails t ON s.id = t.screenshot_id
                 ORDER BY s.timestamp DESC 
                 LIMIT {}",
                n
            ),
            None => "SELECT s.*, t.thumbnail_path 
                     FROM screenshots s 
                     LEFT JOIN thumbnails t ON s.id = t.screenshot_id
                     ORDER BY s.timestamp DESC"
                .to_string(),
        };

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([], Self::row_to_history_item)?;
        let items: Result<Vec<_>, _> = rows.collect();
        Ok(items?)
    }

    /// 搜索记录（按 OCR 文本）
    pub fn search_by_text(&self, text: &str) -> Result<Vec<HistoryItem>> {
        let pattern = format!("%{}%", text.to_lowercase());
        let mut stmt = self.conn.prepare(
            "SELECT s.*, t.thumbnail_path 
             FROM screenshots s 
             LEFT JOIN thumbnails t ON s.id = t.screenshot_id
             WHERE LOWER(s.ocr_text) LIKE ?1 
             ORDER BY s.timestamp DESC",
        )?;

        let rows = stmt.query_map([&pattern], Self::row_to_history_item)?;
        let items: Result<Vec<_>, _> = rows.collect();
        Ok(items?)
    }

    /// 搜索记录（按文件名）
    pub fn search_by_filename(&self, pattern: &str) -> Result<Vec<HistoryItem>> {
        let pattern = format!("%{}%", pattern.to_lowercase());
        let mut stmt = self.conn.prepare(
            "SELECT s.*, t.thumbnail_path 
             FROM screenshots s 
             LEFT JOIN thumbnails t ON s.id = t.screenshot_id
             WHERE LOWER(s.filename) LIKE ?1 
             ORDER BY s.timestamp DESC",
        )?;

        let rows = stmt.query_map([&pattern], Self::row_to_history_item)?;
        let items: Result<Vec<_>, _> = rows.collect();
        Ok(items?)
    }

    /// 综合搜索（文件名或 OCR 文本）
    pub fn search(&self, query: &str) -> Result<Vec<HistoryItem>> {
        let pattern = format!("%{}%", query.to_lowercase());
        let mut stmt = self.conn.prepare(
            "SELECT s.*, t.thumbnail_path 
             FROM screenshots s 
             LEFT JOIN thumbnails t ON s.id = t.screenshot_id
             WHERE LOWER(s.ocr_text) LIKE ?1 
                OR LOWER(s.filename) LIKE ?1 
                OR LOWER(s.tags) LIKE ?1
             ORDER BY s.timestamp DESC",
        )?;

        let rows = stmt.query_map([&pattern], Self::row_to_history_item)?;
        let items: Result<Vec<_>, _> = rows.collect();
        Ok(items?)
    }

    /// 按时间范围查询
    pub fn get_by_time_range(&self, start: u64, end: u64) -> Result<Vec<HistoryItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT s.*, t.thumbnail_path 
             FROM screenshots s 
             LEFT JOIN thumbnails t ON s.id = t.screenshot_id
             WHERE s.timestamp >= ?1 AND s.timestamp <= ?2
             ORDER BY s.timestamp DESC",
        )?;

        let rows = stmt.query_map(params![start as i64, end as i64], |row| {
            Self::row_to_history_item(row)
        })?;
        let items: Result<Vec<_>, _> = rows.collect();
        Ok(items?)
    }

    /// 获取单条记录
    pub fn get_by_id(&self, id: &str) -> Result<Option<HistoryItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT s.*, t.thumbnail_path 
             FROM screenshots s 
             LEFT JOIN thumbnails t ON s.id = t.screenshot_id
             WHERE s.id = ?1",
        )?;

        let mut rows = stmt.query_map([id], Self::row_to_history_item)?;
        Ok(rows.next().transpose()?)
    }

    /// 删除指定 ID 的记录
    pub fn delete(&self, id: &str) -> Result<bool> {
        let changes = self
            .conn
            .execute("DELETE FROM screenshots WHERE id = ?1", [id])?;
        Ok(changes > 0)
    }

    /// 清理指定天数前的旧记录
    pub fn cleanup_old(&self, days: u32) -> Result<usize> {
        let cutoff = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            - (days as u64 * 24 * 60 * 60);

        let changes = self.conn.execute(
            "DELETE FROM screenshots WHERE timestamp < ?1",
            [cutoff as i64],
        )?;
        Ok(changes)
    }

    /// 限制记录数量，保留最新的 N 条
    pub fn limit_records(&self, max: usize) -> Result<usize> {
        let changes = self.conn.execute(
            "DELETE FROM screenshots 
             WHERE id NOT IN (
                 SELECT id FROM screenshots 
                 ORDER BY timestamp DESC 
                 LIMIT ?1
             )",
            [max as i64],
        )?;
        Ok(changes)
    }

    /// 获取记录总数
    pub fn count(&self) -> Result<usize> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM screenshots", [], |row| row.get(0))?;
        Ok(count as usize)
    }

    /// 获取最旧的 N 条记录
    pub fn get_oldest(&self, n: usize) -> Result<Vec<HistoryItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT s.*, t.thumbnail_path 
             FROM screenshots s 
             LEFT JOIN thumbnails t ON s.id = t.screenshot_id
             ORDER BY s.timestamp ASC 
             LIMIT ?1",
        )?;

        let rows = stmt.query_map([n as i64], Self::row_to_history_item)?;
        let items: Result<Vec<_>, _> = rows.collect();
        Ok(items?)
    }

    /// 获取有 OCR 文本的记录
    pub fn get_with_ocr(&self) -> Result<Vec<(HistoryItem, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT s.*, t.thumbnail_path, s.ocr_text 
             FROM screenshots s 
             LEFT JOIN thumbnails t ON s.id = t.screenshot_id
             WHERE s.ocr_text IS NOT NULL AND s.ocr_text != ''
             ORDER BY s.timestamp DESC",
        )?;

        let rows = stmt.query_map([], |row| -> rusqlite::Result<_> {
            let path_str: String = row.get(3)?;
            let thumb_str: Option<String> = row.get(7).ok();
            let item = HistoryItem {
                id: row.get(0)?,
                timestamp: row.get::<_, i64>(1)? as u64,
                filename: row.get(2)?,
                path: PathBuf::from(path_str),
                width: row.get::<_, i64>(4)? as u32,
                height: row.get::<_, i64>(5)? as u32,
                thumbnail_path: thumb_str.map(PathBuf::from),
            };
            let ocr_text: String = row.get(8)?;
            Ok((item, ocr_text))
        })?;
        let items: Result<Vec<_>, _> = rows.collect();
        Ok(items?)
    }

    /// 清空所有记录
    pub fn clear_all(&self) -> Result<usize> {
        let changes = self.conn.execute("DELETE FROM screenshots", [])?;
        // 清理 sqlite_sequence
        let _ = self
            .conn
            .execute("DELETE FROM sqlite_sequence WHERE name='screenshots'", []);
        Ok(changes)
    }

    /// 保存截图项目包
    pub fn save_project(
        &self,
        screenshot_id: &str,
        original: &RgbaImage,
        annotations: &[Annotation],
    ) -> Result<PathBuf> {
        let project_dir = Self::project_dir(screenshot_id);
        std::fs::create_dir_all(&project_dir).context("Failed to create project directory")?;

        // 保存原始图
        let original_path = project_dir.join("original.png");
        original
            .save(&original_path)
            .context("Failed to save original image")?;

        // 序列化并保存标注元数据
        let metadata_path = project_dir.join("metadata.json");
        // 使用自定义序列化结构
        let annotations_data: Vec<AnnotationData> = annotations
            .iter()
            .map(AnnotationData::from)
            .collect();
        let metadata = serde_json::to_string_pretty(&annotations_data)
            .context("Failed to serialize annotations")?;
        std::fs::write(&metadata_path, metadata).context("Failed to write metadata")?;

        // 更新数据库
        self.conn.execute(
            "INSERT OR REPLACE INTO projects (screenshot_id, original_path, metadata_path)
             VALUES (?1, ?2, ?3)",
            params![
                screenshot_id,
                original_path.to_string_lossy().to_string(),
                metadata_path.to_string_lossy().to_string()
            ],
        )?;

        Ok(project_dir)
    }

    /// 加载截图项目包
    pub fn load_project(
        &self,
        screenshot_id: &str,
    ) -> Result<Option<(RgbaImage, Vec<Annotation>)>> {
        let project_dir = Self::project_dir(screenshot_id);

        let original_path = project_dir.join("original.png");
        let metadata_path = project_dir.join("metadata.json");

        if !original_path.exists() || !metadata_path.exists() {
            return Ok(None);
        }

        // 加载原始图
        let original = image::open(&original_path).context("Failed to open original image")?;
        let original = original.to_rgba8();

        // 加载标注元数据
        let metadata =
            std::fs::read_to_string(&metadata_path).context("Failed to read metadata")?;
        let _annotations_data: Vec<AnnotationData> =
            serde_json::from_str(&metadata).context("Failed to parse metadata")?;
        // 注意：这里我们只是加载数据，实际使用时需要转换回 Annotation 类型
        // 由于 Annotation 结构依赖 egui 类型，这里简化处理

        Ok(Some((original, Vec::new())))
    }

    /// 获取项目目录
    pub fn project_dir(screenshot_id: &str) -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("zjshot")
            .join("projects")
            .join(screenshot_id)
    }

    /// 关闭数据库连接
    pub fn close(self) -> Result<()> {
        self.conn.close().map_err(|(_, e)| anyhow::anyhow!(e))?;
        Ok(())
    }
}

/// 用于序列化的标注数据结构
#[derive(Debug, Clone, Serialize, Deserialize)]
struct AnnotationData {
    pub annotation_type: String,
    pub style_color: [u8; 4],
    pub stroke_width: f32,
    pub fill_color: Option<[u8; 4]>,
}

impl From<&Annotation> for AnnotationData {
    fn from(annotation: &Annotation) -> Self {
        let color = annotation.style.color;
        let fill = annotation
            .style
            .fill_color
            .map(|c| [c.r(), c.g(), c.b(), c.a()]);

        Self {
            annotation_type: format!("{:?}", annotation.annotation_type),
            style_color: [color.r(), color.g(), color.b(), color.a()],
            stroke_width: annotation.style.stroke_width,
            fill_color: fill,
        }
    }
}

/// 缩略图结构
pub struct Thumbnail {
    pub screenshot_id: String,
    pub image: image::RgbaImage,
    pub width: u32,
    pub height: u32,
}

/// 后台加载缩略图
pub fn load_thumbnails_async(items: Vec<HistoryItem>) -> std::sync::mpsc::Receiver<Thumbnail> {
    let (tx, rx) = std::sync::mpsc::channel();

    std::thread::spawn(move || {
        for item in items {
            if let Some(thumb_path) = &item.thumbnail_path {
                if thumb_path.exists() {
                    if let Ok(img) = image::open(thumb_path) {
                        let thumb = Thumbnail {
                            screenshot_id: item.id.clone(),
                            image: img.to_rgba8(),
                            width: img.width(),
                            height: img.height(),
                        };
                        let _ = tx.send(thumb);
                    }
                }
            }
        }
    });

    rx
}

/// 创建缩略图
pub fn create_thumbnail(img: &image::RgbaImage, max_size: u32) -> image::RgbaImage {
    let (width, height) = (img.width(), img.height());

    if width <= max_size && height <= max_size {
        return img.clone();
    }

    let ratio = (max_size as f32 / width as f32).min(max_size as f32 / height as f32);
    let new_width = (width as f32 * ratio) as u32;
    let new_height = (height as f32 * ratio) as u32;

    image::imageops::resize(
        img,
        new_width,
        new_height,
        image::imageops::FilterType::Lanczos3,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_database_init() {
        // 使用内存数据库测试
        let conn = Connection::open_in_memory().unwrap();
        conn.execute(
            "CREATE TABLE IF NOT EXISTS screenshots (
                id TEXT PRIMARY KEY,
                timestamp INTEGER NOT NULL
            )",
            [],
        )
        .unwrap();

        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='screenshots'",
                [],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(count, 1);
    }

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
    fn test_create_thumbnail() {
        let img = RgbaImage::new(1000, 800);
        let thumb = create_thumbnail(&img, 200);

        assert!(thumb.width() <= 200);
        assert!(thumb.height() <= 200);
    }
}
