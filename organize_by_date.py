#!/usr/bin/env python3
"""按拍摄日期整理照片到子文件夹，例如 2026-02-14/"""

import os
import shutil
from pathlib import Path
from PIL import Image

SCRIPT_DIR = Path(__file__).resolve().parent
EXTENSIONS = {".jpg", ".jpeg"}


def get_capture_date(filepath):
    """读取 EXIF DateTimeOriginal，返回 'YYYY-MM-DD' 或 None"""
    try:
        img = Image.open(filepath)
        exif = img._getexif()
        if exif:
            # 36867 = DateTimeOriginal, 36868 = DateTimeDigitized, 306 = DateTime
            for tag in (36867, 36868, 306):
                val = exif.get(tag)
                if val:
                    # EXIF 格式: "2025:12:23 18:21:31"
                    date_part = val.split(" ")[0]
                    return date_part.replace(":", "-")
    except Exception:
        pass
    return None


def main():
    files = [
        f for f in SCRIPT_DIR.iterdir()
        if f.is_file() and f.suffix.lower() in EXTENSIONS
    ]
    print(f"找到 {len(files)} 个图片文件")

    moved = 0
    replaced = 0
    skipped = 0
    replace_all = False
    for f in sorted(files):
        date = get_capture_date(f)
        if not date:
            print(f"  跳过（无日期）: {f.name}")
            skipped += 1
            continue

        dest_dir = SCRIPT_DIR / date
        dest_dir.mkdir(exist_ok=True)

        dest = dest_dir / f.name
        if dest.exists():
            if not replace_all:
                answer = input(f"  已存在: {date}/{f.name}，是否替换？(Yes/No/All): ").strip().lower()
                if answer in ("a", "all"):
                    replace_all = True
                elif answer not in ("y", "yes"):
                    print(f"  跳过: {f.name}")
                    skipped += 1
                    continue
            dest.unlink()
            shutil.move(str(f), str(dest))
            replaced += 1
        else:
            shutil.move(str(f), str(dest))
            moved += 1

    print(f"\n完成: 移动 {moved} 个, 替换 {replaced} 个, 跳过 {skipped} 个")


if __name__ == "__main__":
    main()
