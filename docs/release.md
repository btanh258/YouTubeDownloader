## YouTube Downloader 3.4.0 · Windows x64

Tải **[YouTubeDownloader.exe](https://github.com/btanh258/YouTubeDownloader/releases/download/v3.4.0/YouTubeDownloader.exe)** và mở trực tiếp. Đây là tệp duy nhất cần tải. Ứng dụng tự chuẩn bị yt-dlp, Deno, FFmpeg và ffprobe khi cần. Lần tải đầu tiên cần Internet và đủ dung lượng trống cho các công cụ.

### Chuyển từ phiên bản cũ

Bản 3.3.0 tìm ZIP khi cập nhật, còn các bản trước đó tìm bộ cài. Hãy tải thủ công EXE 3.4.0 một lần, đặt ngoài thư mục cũ và chọn **Cài đặt → Nhập từ bản cũ** nếu muốn dùng lại cấu hình và công cụ. Nếu bạn đã gỡ bản cũ, có thể bỏ qua bước nhập.

### Có gì mới

- Giao diện, trình cập nhật, tải công cụ và các thao tác với Windows được viết bằng Rust. Tệp EXE tận dụng phông chữ hệ thống và WinHTTP. Không cần chạy script PowerShell.
- Chọn **Cài đặt → Mở dữ liệu** để xem `%LOCALAPPDATA%\YouTubeDownloader\Data`. Có thể đặt thư mục cha khác bằng biến môi trường `YTDL_DATA_HOME`. Các tệp video và âm thanh vẫn nằm ở nơi bạn chọn.
- **Cập nhật ứng dụng** kiểm tra phiên bản và SHA-256, thay EXE tại chỗ và đợi cửa sổ mới xác nhận phiên bản. Ứng dụng thử khôi phục khi không mở được bản mới.
- Tiện ích trình duyệt được nhúng sẵn. Nếu dùng Chrome hoặc Edge, nạp lại tiện ích từ đường dẫn trong **Cài đặt** và chọn **Đăng ký ytdl://**.

[Xem giao diện và hướng dẫn sử dụng](https://github.com/btanh258/YouTubeDownloader/tree/v3.4.0#readme)
