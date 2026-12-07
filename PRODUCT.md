# YouTube Downloader
Ứng dụng Windows cho người dùng tiếng Việt muốn lưu video YouTube, playlist hoặc âm thanh MP3 vào thư mục của mình. Người dùng đã chọn ưu tiên tải nhanh và giao diện sáng.

## Platform
Windows desktop x64. Extension Chrome và Edge chuyển URL sang ứng dụng qua ytdl://.

## Stack
Rust cho giao diện, cấu hình, điều phối tiến trình và tiến độ. yt-dlp đảm nhiệm giao tiếp với YouTube. FFmpeg xử lý tệp âm thanh và video.
