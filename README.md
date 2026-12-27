# YouTube Downloader 3.3.0 Portable

Tải video YouTube dưới dạng **MP4** hoặc lưu âm thanh **MP3** trên Windows x64. Dán liên kết để xem thông tin video, chọn từng mục trong playlist và theo dõi tiến độ tải.

**[Tải bản portable cho Windows x64 (.zip)](https://github.com/btanh258/YouTubeDownloader/releases/download/v3.3.0/YouTubeDownloader-v3.3.0.zip)** · [Ghi chú phát hành](https://github.com/btanh258/YouTubeDownloader/releases/tag/v3.3.0)

Giải nén toàn bộ ZIP vào thư mục riêng có quyền ghi và mở **YouTubeDownloader.exe**. Giữ nguyên `_internal`, `extension` và `package-files.json` bên cạnh tệp chạy. Ứng dụng chỉ tạo lối tắt và đăng ký liên kết trình duyệt khi bạn chọn trong **Cài đặt**.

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

## Chuyển từ 3.2.0 trở về trước

Trình cập nhật cũ chỉ tìm bộ cài EXE. Từ 3.3.0 dự án chỉ phát hành ZIP, nên cần tải thủ công một lần.

1. Đóng bản cũ. Giải nén ZIP vào một thư mục mới. Tránh giải nén đè vào thư mục do bộ cài cũ quản lý.
2. Chạy bản portable, chọn **Cài đặt → Nhập từ bản cũ** và chọn thư mục chứa ứng dụng cũ mà bạn tin cậy. Đường dẫn mặc định của bản cài trước đây là `%LOCALAPPDATA%\YouTubeDownloader`.
3. Ứng dụng sao chép các tệp còn thiếu gồm `config.json`, yt-dlp, Deno, FFmpeg và ffprobe. Các tệp hiện có được giữ nguyên. Video vẫn ở thư mục lưu cũ. Kiểm tra thư mục lưu và thử tải trước khi gỡ bản cài cũ trong Windows.
4. Nếu đã gỡ bản cũ, bỏ qua bước nhập. Công cụ còn thiếu sẽ được tải khi cần. Bạn có thể chọn lại thư mục video cũ bằng **Duyệt…**.

## Cập nhật và di chuyển

- Từ 3.3.0, chọn **Cài đặt → Cập nhật ứng dụng**. Khi có bản mới, bấm **Cập nhật**. Ứng dụng xác minh SHA-256 của ZIP, sao lưu các tệp sắp thay thế trong `.ytdl-update` và mở lại ở đúng thư mục hiện tại. Các tệp cấu hình, công cụ đã tải và video nằm ngoài danh sách thay thế.
- Nếu thay tệp thất bại hoặc cửa sổ mới không xác nhận khởi động, trình cập nhật thử khôi phục bản trước. Khi mất điện hoặc khôi phục chưa xong, hãy giữ thư mục `.ytdl-update/old` để phục hồi. Có thể giải nén ZIP mới vào thư mục khác và nhập dữ liệu như hướng dẫn ở trên.
- Để di chuyển bản portable, đóng ứng dụng rồi di chuyển cả thư mục. Tạo lại lối tắt Desktop và đăng ký lại `ytdl://` nếu đang dùng. Đường dẫn thư mục video được lưu dưới dạng đường dẫn tuyệt đối.
- Chọn **Cài đặt → Gỡ ứng dụng** để dọn các tệp ứng dụng, cấu hình, công cụ, lối tắt và liên kết thuộc bản này. Các video đã tải được giữ lại.

## Sử dụng

- Khi mở, cửa sổ nằm giữa vùng làm việc của màn hình có con trỏ. Kích thước điều chỉnh theo tỷ lệ hiển thị của Windows. Với màn hình nhỏ, cuộn để xem phần còn lại. Nhấn Esc để bỏ qua hộp xác nhận.
- Trong **Cài đặt**, chọn **Đăng ký ytdl://** rồi sao chép đường dẫn tiện ích. Trên Chrome hoặc Edge, mở trang tiện ích, bật chế độ nhà phát triển, chọn **Load unpacked** rồi dán đường dẫn. Nếu đổi thư mục, bỏ tiện ích trỏ tới bản cũ rồi nạp từ đường dẫn mới. Nếu vẫn dùng cùng thư mục, bấm **Reload**.
- Mở một video YouTube và bấm **TẢI VIDEO** để chuyển liên kết sang ứng dụng. Khi tải playlist, chọn **Tải playlist** nếu liên kết chứa cả video và playlist. Bấm **Xem playlist** để xem danh sách và chọn các mục muốn tải. Lượt tải hiển thị tiến độ theo từng video.
- Theo dõi tiến độ và hủy tác vụ ở cuối cửa sổ. Khi tải xong, dùng nút **Mở tệp** hoặc **Mở thư mục** tại đó. Các lần mở sau ghi nhớ tối đa năm thư mục lưu gần đây.

## Công cụ xử lý media

Ứng dụng tải yt-dlp khi cần xem thông tin hoặc tải tệp lần đầu. Khi xem trước, ứng dụng chỉ yêu cầu các trường cần hiển thị và thử lấy thông tin trước khi dùng Deno. Nếu cần bổ sung thông tin hoặc khi tải tệp, ứng dụng chuẩn bị Deno để yt-dlp tìm đủ các lựa chọn chất lượng. Khi tải media, ứng dụng cũng tải FFmpeg và ffprobe từ GitHub Releases của Gyan nếu cần, với gyan.dev làm nguồn dự phòng. Trong khi tải công cụ, ứng dụng hiển thị dung lượng đã tải và cho phép hủy. Ứng dụng xác minh SHA-256 của các gói tải về và dùng lại các công cụ đã có ở lần sau. Các nút cập nhật kiểm tra phiên bản trước. Với FFmpeg, chọn **Cài đặt** khi có bản mới.

## Hiệu suất bản 3.2

- Playlist hiển thị dần theo từng nhóm video. Ứng dụng giữ nguyên vị trí gốc và kiểm tra lại ID khi tải các mục đã chọn.
- Ứng dụng lưu kết quả xem trước trong RAM tối đa 5 phút, giới hạn 8 liên kết và tổng cộng 2.000 dòng playlist. Chọn **Làm mới** trong playlist để đọc lại từ YouTube.
- Khi thu nhỏ cửa sổ, ứng dụng tiếp tục xử lý tiến độ và tạm dừng vẽ giao diện. Khi hủy, Windows Job Object dừng các tiến trình con của yt-dlp.
- Số phân đoạn tải song song phụ thuộc số luồng CPU khả dụng, tối đa 2 cho MP3, 3 cho playlist MP4 và 4 cho video MP4 riêng lẻ.

[Xem số liệu RAM, CPU và thời gian xử lý](docs/performance.md)

## Build và kiểm thử

Cần Rust stable với MSVC x64, Visual Studio C++ Build Tools và Windows SDK. Cài Node.js để chạy kiểm thử extension.

```powershell
cargo run --release --locked
cargo test --release --locked
node tests/extension-navigation.cjs
.\build.ps1 -Test
```

`build.ps1` tạo ZIP trong `Output`. Tham số `-Test` chạy kiểm thử Rust, tiện ích trình duyệt và hai tình huống cập nhật trên bản giải nén tạm. Kiểm thử mở rồi đóng cửa sổ mẫu, kiểm tra cả trường hợp thành công và trường hợp phải khôi phục do tệp bị khóa.

Kiểm thử media có thể chạy riêng bằng cách đặt `YTDL_TEST_TOOLS` tới thư mục thử nghiệm có quyền ghi và `YTDL_TEST_URL` tới URL video thử rồi chạy `cargo test --release --locked media_pipeline -- --ignored`. Công cụ còn thiếu sẽ được tải vào thư mục thử nghiệm. Bài kiểm thử tạo MP4 và MP3 trong thư mục tạm và đọc các luồng âm thanh/hình ảnh bằng ffprobe.

Để kiểm tra lựa chọn và tiến độ theo từng mục, đặt `YTDL_TEST_PLAYLIST` tới playlist công khai có ít nhất bốn video. Mục 2 và 4 cần có cả hình lẫn âm thanh. Chạy `cargo test --release --locked playlist_pipeline -- --ignored`.
