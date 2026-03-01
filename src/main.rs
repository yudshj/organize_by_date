use exif::{In, Reader, Tag};
use std::fs;
use std::io::{self, BufReader, Write};
use std::path::{Path, PathBuf};

const EXTENSIONS: &[&str] = &["jpg", "jpeg"];

fn get_capture_date(path: &Path) -> Option<String> {
    let file = fs::File::open(path).ok()?;
    let exif = Reader::new().read_from_container(&mut BufReader::new(file)).ok()?;

    // 依次尝试 DateTimeOriginal、DateTimeDigitized、DateTime
    for tag in &[Tag::DateTimeOriginal, Tag::DateTimeDigitized, Tag::DateTime] {
        if let Some(field) = exif.get_field(*tag, In::PRIMARY) {
            let val = field.display_value().to_string();
            // 格式: "2025-12-23 18:21:31"
            let date_part = val.split_whitespace().next()?;
            return Some(date_part.replace(':', "-"));
        }
    }
    None
}

fn main() {
    let work_dir = std::env::current_dir().expect("无法获取当前目录");

    // 收集所有 jpg/jpeg 文件
    let mut files: Vec<PathBuf> = fs::read_dir(&work_dir)
        .expect("无法读取目录")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
        })
        .collect();

    files.sort();
    println!("找到 {} 个图片文件", files.len());

    let mut moved: u32 = 0;
    let mut replaced: u32 = 0;
    let mut skipped: u32 = 0;
    let mut replace_all = false;

    for f in &files {
        let file_name = f.file_name().unwrap().to_string_lossy().to_string();

        let date = match get_capture_date(f) {
            Some(d) => d,
            None => {
                println!("  跳过（无日期）: {file_name}");
                skipped += 1;
                continue;
            }
        };

        let dest_dir = work_dir.join(&date);
        fs::create_dir_all(&dest_dir).expect("无法创建目录");

        let dest = dest_dir.join(&file_name);

        if dest.exists() {
            if !replace_all {
                print!("  已存在: {date}/{file_name}，是否替换？(Yes/No/All): ");
                io::stdout().flush().unwrap();

                let mut input = String::new();
                io::stdin().read_line(&mut input).unwrap();
                let answer = input.trim().to_ascii_lowercase();

                if answer == "a" || answer == "all" {
                    replace_all = true;
                } else if answer != "y" && answer != "yes" {
                    println!("  跳过: {file_name}");
                    skipped += 1;
                    continue;
                }
            }
            fs::remove_file(&dest).expect("无法删除已有文件");
            fs::rename(f, &dest).expect("无法移动文件");
            replaced += 1;
        } else {
            fs::rename(f, &dest).expect("无法移动文件");
            moved += 1;
        }
    }

    println!("\n完成: 移动 {moved} 个, 替换 {replaced} 个, 跳过 {skipped} 个");
}
