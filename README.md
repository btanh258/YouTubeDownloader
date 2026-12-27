# YouTube Downloader 3.2.0

Tải video YouTube dưới dạng **MP4** hoặc lưu âm thanh **MP3** trên Windows x64. Dán liên kết để xem thông tin video, chọn từng mục trong playlist và theo dõi tiến độ tải.

**[Tải bộ cài Windows (.exe)](https://github.com/btanh258/YouTubeDownloader/releases/download/v3.2.0/YouTubeDownloader-Setup-3.2.0.exe)** · [Bản portable (.zip)](https://github.com/btanh258/YouTubeDownloader/releases/download/v3.2.0/YouTubeDownloader-v3.2.0.zip) · [Ghi chú phát hành](https://github.com/btanh258/YouTubeDownloader/releases/latest)

## Xem trước giao diện

Ứng dụng tự đổi màu theo Windows, kể cả khi đang tải. Thanh tiêu đề cùng màu với cửa sổ. Nhấp đúp vào thanh tiêu đề để phóng to hoặc khôi phục.

| Giao diện sáng | Giao diện tối |
| :---: | :---: |
| [![Thông tin video và chất lượng MP4 ở chế độ sáng](docs/screenshots/video.png)](docs/screenshots/video.png) | [![Thông tin video và chất lượng MP4 ở chế độ tối](docs/screenshots/video-dark.png)](docs/screenshots/video-dark.png) |
| [![Chọn video 1 và 3 trong playlist ở chế độ sáng](docs/screenshots/playlist.png)](docs/screenshots/playlist.png) | [![Chọn video 1 và 3 trong playlist ở chế độ tối](docs/screenshots/playlist-dark.png)](docs/screenshots/playlist-dark.png) |

<details>
<summary>Xem thêm màn hình tải MP3 và cài đặt</summary>

| Lưu âm thanh MP3 | Cài đặt |
| :---: | :---: |
| [![Chọn MP3 và thư mục lưu âm thanh](docs/screenshots/mp3.png)](docs/screenshots/mp3.png) | [![Tiện ích trình duyệt và cập nhật ứng dụng, FFmpeg](docs/screenshots/settings.png)](docs/screenshots/settings.png) |

</details>

## Chạy trên Windows

- Với bộ cài, chạy `YouTubeDownloader-Setup-3.2.0.exe`. Khi nâng cấp, đóng ứng dụng cũ và chọn đúng thư mục cũ để tiếp tục dùng cấu hình, công cụ media và thư mục extension hiện có.
- Với bản portable, giải nén toàn bộ `YouTubeDownloader-v3.2.0.zip` vào thư mục riêng rồi mở `YouTubeDownloader.exe`. Giữ thư mục `_internal` cạnh EXE.
- Khi mở, cửa sổ nằm giữa vùng làm việc của màn hình có con trỏ. Kích thước điều chỉnh theo tỷ lệ hiển thị của Windows. Với màn hình nhỏ, cuộn để xem phần còn lại. Nhấn Esc để bỏ qua hộp xác nhận.
- Trong **Cài đặt**, sao chép đường dẫn extension. Trên Chrome hoặc Edge, mở trang tiện ích, bật chế độ nhà phát triển, chọn **Load unpacked** rồi dán đường dẫn. Bấm **Reload** nếu trước đó đã nạp cùng thư mục.
- Mở một video YouTube và bấm **TẢI VIDEO** để chuyển liên kết sang ứng dụng. Khi tải playlist, chọn **Tải playlist** nếu liên kết chứa cả video và playlist. Bấm **Xem playlist** để xem danh sách và chọn các mục muốn tải. Lượt tải hiển thị tiến độ theo từng video.
- Theo dõi tiến độ và hủy tác vụ ở cuối cửa sổ. Khi tải xong, dùng nút **Mở tệp** hoặc **Mở thư mục** tại đó. Các lần mở sau ghi nhớ tối đa năm thư mục lưu gần đây.

## Công cụ xử lý media

Ứng dụng tải yt-dlp khi cần xem thông tin hoặc tải tệp lần đầu. Khi xem trước, ứng dụng chỉ yêu cầu các trường cần hiển thị và thử lấy thông tin trước khi dùng Deno. Nếu cần bổ sung thông tin hoặc khi tải tệp, ứng dụng chuẩn bị Deno để yt-dlp tìm đủ các lựa chọn chất lượng. Khi tải media, ứng dụng cũng tải FFmpeg và ffprobe từ GitHub Releases của Gyan nếu cần, với gyan.dev làm nguồn dự phòng. Trong khi tải công cụ, ứng dụng hiển thị dung lượng đã tải và cho phép hủy. Ứng dụng xác minh SHA-256 của các gói tải về và dùng lại các công cụ đã có ở lần sau. Các nút cập nhật kiểm tra phiên bản trước. Khi có bản mới, chọn **Cài đặt** để tải gói đã xác minh SHA-256.

## Hiệu suất bản 3.2

- Playlist hiển thị dần theo từng nhóm video. Ứng dụng giữ nguyên vị trí gốc và kiểm tra lại ID khi tải các mục đã chọn.
- Ứng dụng lưu kết quả xem trước trong RAM tối đa 5 phút, giới hạn 8 liên kết và tổng cộng 2.000 dòng playlist. Chọn **Làm mới** trong playlist để đọc lại từ YouTube.
- Khi thu nhỏ cửa sổ, ứng dụng tiếp tục xử lý tiến độ và tạm dừng vẽ giao diện. Khi hủy, Windows Job Object dừng các tiến trình con của yt-dlp.
- Số phân đoạn tải song song phụ thuộc số luồng CPU khả dụng, tối đa 2 cho MP3, 3 cho playlist MP4 và 4 cho video MP4 riêng lẻ.

[Xem số liệu RAM, CPU và thời gian xử lý](docs/performance.md)

## Build và kiểm thử

Cần Rust stable với MSVC x64, Visual Studio C++ Build Tools và Windows SDK. Cài Node.js để chạy kiểm thử extension. Inno Setup 6 dùng để tạo bộ Setup.

```powershell
cargo run --release --locked
cargo test --release --locked
node tests/extension-navigation.cjs
.\build.ps1 -Test
```

`build.ps1` tạo bản portable trong `Output` và tạo bộ Setup khi tìm thấy ISCC. Dùng `-Compiler "đường dẫn tới ISCC.exe"` để chỉ định compiler. Khi chạy từ source, **Cài đặt → Đăng ký ytdl://** liên kết trình duyệt với EXE đang chạy.

Kiểm thử media có thể chạy riêng bằng cách đặt `YTDL_TEST_TOOLS` tới thư mục thử nghiệm có quyền ghi và `YTDL_TEST_URL` tới URL video thử rồi chạy `cargo test --release --locked media_pipeline -- --ignored`. Công cụ còn thiếu sẽ được tải vào thư mục thử nghiệm. Bài kiểm thử tạo MP4 và MP3 trong thư mục tạm và đọc các luồng âm thanh/hình ảnh bằng ffprobe.

Để kiểm tra lựa chọn và tiến độ theo từng mục, đặt `YTDL_TEST_PLAYLIST` tới playlist công khai có ít nhất bốn video. Mục 2 và 4 cần có cả hình lẫn âm thanh. Chạy `cargo test --release --locked playlist_pipeline -- --ignored`.
