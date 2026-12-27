# YouTube Downloader 3.1.0

Tải video YouTube dưới dạng **MP4** hoặc lưu âm thanh **MP3** trên Windows x64. Dán liên kết để xem thông tin video, chọn từng mục trong playlist và theo dõi tiến độ tải.

**[Tải bộ cài Windows (.exe)](https://github.com/btanh258/YouTubeDownloader/releases/download/v3.1.0/YouTubeDownloader-Setup-3.1.0.exe)** · [Bản portable (.zip)](https://github.com/btanh258/YouTubeDownloader/releases/download/v3.1.0/YouTubeDownloader-v3.1.0.zip) · [Ghi chú phát hành](https://github.com/btanh258/YouTubeDownloader/releases/latest)

## Xem trước giao diện

| Xem thông tin video | Chọn video trong playlist |
| :---: | :---: |
| [![Ảnh thu nhỏ, tên kênh, thời lượng, ngày đăng và tùy chọn chất lượng MP4](docs/screenshots/video.png)](docs/screenshots/video.png) | [![Đã chọn video thứ 1 và thứ 3 trong playlist gồm 17 video](docs/screenshots/playlist.png)](docs/screenshots/playlist.png) |

<details>
<summary>Xem thêm màn hình tải MP3 và cài đặt</summary>

| Lưu âm thanh MP3 | Cài đặt |
| :---: | :---: |
| [![Chọn MP3 và thư mục lưu âm thanh](docs/screenshots/mp3.png)](docs/screenshots/mp3.png) | [![Thiết lập tiện ích trình duyệt và kiểm tra cập nhật ứng dụng, FFmpeg](docs/screenshots/settings.png)](docs/screenshots/settings.png) |

</details>

## Chạy trên Windows

- Với bộ cài, chạy `YouTubeDownloader-Setup-3.1.0.exe`. Khi nâng cấp, đóng ứng dụng cũ và chọn đúng thư mục cũ để tiếp tục dùng cấu hình, công cụ media và thư mục extension hiện có.
- Với bản portable, giải nén toàn bộ `YouTubeDownloader-v3.1.0.zip` vào thư mục riêng rồi mở `YouTubeDownloader.exe`. Giữ thư mục `_internal` cạnh EXE.
- Khi mở, cửa sổ nằm giữa vùng làm việc của màn hình có con trỏ. Kích thước điều chỉnh theo tỷ lệ hiển thị của Windows. Với màn hình nhỏ, cuộn để xem phần còn lại. Nhấn Esc để bỏ qua hộp xác nhận.
- Trong **Cài đặt**, sao chép đường dẫn extension. Trên Chrome hoặc Edge, mở trang tiện ích, bật chế độ nhà phát triển, chọn **Load unpacked** rồi dán đường dẫn. Bấm **Reload** nếu trước đó đã nạp cùng thư mục.
- Mở một video YouTube và bấm **TẢI VIDEO** để chuyển liên kết sang ứng dụng. Khi tải playlist, chọn **Tải playlist** nếu liên kết chứa cả video và playlist. Bấm **Xem playlist** để xem danh sách và chọn các mục muốn tải. Lượt tải hiển thị tiến độ theo từng video.
- Theo dõi tiến độ và hủy tác vụ ở cuối cửa sổ. Khi tải xong, dùng nút **Mở tệp** hoặc **Mở thư mục** tại đó. Các lần mở sau ghi nhớ tối đa năm thư mục lưu gần đây.

## Công cụ xử lý media

Giao diện, cấu hình và việc điều phối tác vụ chạy bằng Rust và egui. Khi xem thông tin video hoặc tải lần đầu, ứng dụng tải yt-dlp và Deno từ GitHub Releases nếu chưa có. Khi tải media, ứng dụng cũng tải FFmpeg và ffprobe từ GitHub Releases của Gyan nếu cần, với gyan.dev làm nguồn dự phòng. Trong khi tải công cụ, ứng dụng hiển thị dung lượng đã tải và cho phép hủy. Ứng dụng xác minh SHA-256 của các gói tải về và dùng lại các công cụ đã có ở lần sau. Các nút cập nhật kiểm tra phiên bản trước. Khi có bản mới, chọn **Cài đặt** để tải gói đã xác minh SHA-256.

Các thao tác mạng và xử lý media chạy trên luồng nền. Tiến độ yt-dlp cập nhật theo khoảng 300 ms. Giao diện dùng egui và bộ đệm phần mềm của Windows, chỉ vẽ lại khi có sự kiện hoặc đến hạn cập nhật. Windows Job Object quản lý các tiến trình tải và chuyển mã khi hủy tác vụ.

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
