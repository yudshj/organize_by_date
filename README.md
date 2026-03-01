# organize_by_date

按 EXIF 拍摄日期自动整理照片到子文件夹的命令行工具。

## 功能

- 扫描当前目录下所有 `.jpg` / `.jpeg` 文件（不区分大小写）
- 读取 EXIF 拍摄日期（依次尝试 `DateTimeOriginal` → `DateTimeDigitized` → `DateTime`）
- 按日期创建子文件夹（格式：`YYYY-MM-DD`），将照片移入对应目录
- 目标文件已存在时交互询问：**Yes**（替换）/ **No**（跳过）/ **All**（全部替换）
- 完成后输出统计信息（移动数、替换数、跳过数）

## 安装

### Rust 版（推荐）

```bash
cargo install --path .
```

安装后可在任意目录下直接运行：

```bash
cd /path/to/your/photos
organize_by_date
```

### Python 版

需要安装 Pillow：

```bash
pip install Pillow
```

运行：

```bash
cd /path/to/your/photos
python3 /path/to/organize_by_date.py
```

## 使用示例

```
$ cd ~/Pictures/Photos
$ organize_by_date

移动: IMG_0001.jpg -> 2025-12-23/IMG_0001.jpg
移动: IMG_0002.jpg -> 2025-12-23/IMG_0002.jpg
已存在: 2025-12-24/IMG_0003.jpg，是否替换？(Yes/No/All): Y
替换: IMG_0003.jpg -> 2025-12-24/IMG_0003.jpg
跳过（无日期信息）: IMG_0004.jpg

完成！移动了 2 个文件，替换了 1 个文件，跳过了 1 个文件。
```

## 项目结构

```
organize_by_date/
├── Cargo.toml              # Rust 项目配置（依赖 kamadak-exif）
├── Cargo.lock
├── src/
│   └── main.rs             # Rust 实现
├── organize_by_date.py     # Python 实现
└── README.md
```

## 依赖

- **Rust 版**: [kamadak-exif](https://crates.io/crates/kamadak-exif) 0.6
- **Python 版**: [Pillow](https://pypi.org/project/Pillow/)

## License

MIT
