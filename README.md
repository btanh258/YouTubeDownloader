# YouTube Downloader 3.5.3 Portable

Tải video YouTube dưới dạng **MP4** hoặc lưu âm thanh **MP3** trên Windows x64. Dán liên kết để xem thông tin video, chọn từng mục trong playlist và theo dõi tiến độ tải.

**[Tải YouTubeDownloader.exe cho Windows x64](https://github.com/btanh258/YouTubeDownloader/releases/download/v3.5.3/YouTubeDownloader.exe)** · [Ghi chú phát hành](https://github.com/btanh258/YouTubeDownloader/releases/tag/v3.5.3)

Tải một tệp EXE và mở trực tiếp. Bạn có thể đặt EXE trên Desktop, trong Downloads hoặc trên USB. Ứng dụng chỉ tạo lối tắt và đăng ký liên kết trình duyệt khi bạn chọn trong **Cài đặt**.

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

## Hướng dẫn trong ứng dụng

Chọn **Hướng dẫn** cạnh **Cài đặt** hoặc nhấn **F1**, kể cả khi đang tải. Bảy chủ đề giải thích cách chạy tệp EXE, tải MP4 và MP3, chọn video trong playlist và Mix, cài tiện ích cho Chrome và Edge, chọn thư mục lưu, cập nhật hoặc gỡ ứng dụng và xử lý sự cố.

- Nhấn **Ctrl + F** để tìm, có thể gõ không dấu như `menu chuot phai`. Nhấn **Enter** để mở kết quả đầu tiên.
- Chọn **Xem ảnh** để xem minh họa rồi bấm **Phóng to** nếu cần. Nội dung và ảnh có sẵn trong EXE, dùng được khi ngoại tuyến.
- Nhấn **Esc** để đóng ảnh, xóa từ khóa hoặc quay lại màn hình trước đó. Mở hướng dẫn không làm gián đoạn lượt tải.

[![Hướng dẫn tải video đầu tiên](docs/screenshots/guide.png)](docs/screenshots/guide.png)

## Dữ liệu nằm ở đâu?

Chọn **Cài đặt → Mở dữ liệu** để xem thư mục của tài khoản Windows hiện tại. Mặc định ứng dụng dùng `%LOCALAPPDATA%\YouTubeDownloader\Data`. Tệp EXE có thể di chuyển độc lập trên cùng máy. Khi mang EXE sang máy khác, ứng dụng dùng dữ liệu riêng trên máy đó.

| Thành phần | Nơi lưu |
| --- | --- |
| Cấu hình và thư mục gần đây | `Data\config.json` |
| yt-dlp, Deno, FFmpeg và ffprobe | `Data\Tools` |
| Tiện ích Chrome và Edge | `Data\extension`, tạo khi người dùng cần |
| Video và âm thanh | Thư mục bạn chọn trong ứng dụng |

Để lưu ở ổ khác, đặt biến môi trường người dùng `YTDL_DATA_HOME` thành một đường dẫn tuyệt đối có quyền ghi rồi mở lại ứng dụng. Ví dụ, với `D:\UngDung`, dữ liệu nằm trong `D:\UngDung\YouTubeDownloader\Data`. Nếu muốn giữ dữ liệu hiện có, đóng ứng dụng và sao chép thư mục Data sang vị trí mới trước khi mở lại.

## Chuyển từ 3.3.0 hoặc cũ hơn

Tải tệp EXE mới thủ công một lần, đặt bên ngoài thư mục cũ và chọn lại thư mục lưu video. Ứng dụng sẽ tải các công cụ còn thiếu khi cần. Video đã tải vẫn ở vị trí cũ. Nếu dùng tiện ích trình duyệt, hãy nạp tiện ích từ đường dẫn mới rồi đăng ký lại `ytdl://`.

## Cập nhật và gỡ ứng dụng

- Từ bản 3.4.0, chọn **Cài đặt → Cập nhật ứng dụng**. Nếu có bản mới, chọn **Cập nhật** để tải EXE và kiểm tra SHA-256. Cần quyền ghi trong thư mục chứa EXE. Nếu GitHub giới hạn số lượt gọi API, ứng dụng kiểm tra trang phát hành chính thức và đối chiếu mã SHA-256 trước khi cài. yt-dlp và Deno cũng có đường dự phòng này.
- Bản 3.5.3 chặn hai lượt cập nhật cùng lúc. Khi EXE và thư mục dữ liệu ở cùng ổ đĩa, ứng dụng tải và lưu bản dự phòng trong thư mục dữ liệu. Nếu khác ổ, ứng dụng dùng thư mục tạm cạnh EXE để thay tệp trên cùng ổ. Khi bản mới mở thành công, ứng dụng dọn tệp tạm. Nếu bản mới không khởi động hoặc báo sai phiên bản, ứng dụng khôi phục bản cũ.
- Nếu bản cũ báo lỗi 183 hoặc 403, hãy đóng ứng dụng rồi tải EXE ở đầu trang và thay vào đúng vị trí cũ. Bản 3.5.3 tự dọn thư mục `.ytdl-update` cũ khi trống hoặc đã có xác nhận hoàn tất. Nếu bị mất điện khi cập nhật, giữ lại `previous.exe` chưa được xác nhận để phục hồi.
- Trong lúc thay tệp, ứng dụng dùng thư mục tạm có đuôi `.ytdl-update` cạnh EXE. Bản cũ chỉ đóng khi bản mới vẽ được cửa sổ và xác nhận đúng phiên bản. Nếu khởi động thất bại, ứng dụng thử khôi phục EXE trước. Nếu mất điện trong lúc cập nhật, hãy giữ tệp `previous.exe` trong thư mục tạm để phục hồi.
- Khi di chuyển EXE, có thể tạo lại lối tắt Desktop và đăng ký lại liên kết trình duyệt trong **Cài đặt**.
- Để giữ cấu hình và công cụ, chỉ xóa EXE sau khi đóng ứng dụng. **Cài đặt → Gỡ ứng dụng** xóa cả tệp chạy, các tệp dữ liệu do ứng dụng quản lý, lối tắt và đăng ký trình duyệt trỏ tới bản này. Các bản EXE của cùng tài khoản dùng chung dữ liệu. Video đã tải được giữ lại.

## Sử dụng

- Khi mở, cửa sổ nằm giữa vùng làm việc của màn hình có con trỏ. Kích thước điều chỉnh theo tỷ lệ hiển thị của Windows. Với màn hình nhỏ, cuộn để xem phần còn lại. Nhấn Esc để bỏ qua hộp xác nhận.
- Theo dõi tiến độ và hủy tác vụ ở cuối cửa sổ. Khi tải xong, dùng nút **Mở tệp** hoặc **Mở thư mục** tại đó. Các lần mở sau ghi nhớ tối đa năm thư mục lưu gần đây.

## Tiện ích Chrome và Edge

| Giao diện sáng | Giao diện tối |
| :---: | :---: |
| ![Chọn MP4 và giới hạn độ phân giải](docs/screenshots/extension-light.png) | ![Cửa sổ tiện ích ở chế độ tối](docs/screenshots/extension-dark.png) |

**Nếu đã dùng tiện ích 3.4.x hoặc 3.5.0**, hãy cập nhật ứng dụng trước. Tại `chrome://extensions` hoặc `edge://extensions`, chọn **Reload** cho YouTube Downloader và tải lại các thẻ YouTube đang mở một lần. Sau đó bạn có thể chuyển từ trang chủ sang video mà không cần F5.

**Nếu mới cài**, mở **Cài đặt** trong ứng dụng, chọn **Đăng ký ytdl://** và **Sao chép đường dẫn**. Tại trang quản lý tiện ích, bật chế độ nhà phát triển, chọn **Load unpacked** và dán đường dẫn vừa sao chép. Dùng thư mục do ứng dụng tạo để bật được tải nhanh. Nếu đã đổi thư mục dữ liệu, hãy nạp lại tiện ích từ đường dẫn mới.

- Trên video hoặc Shorts, bấm nút tải để mở ứng dụng. Bấm mũi tên bên cạnh để chọn **MP4**, **MP3**, xem playlist nếu có hoặc sao chép liên kết. Tiện ích chỉ ghi vào bộ nhớ tạm khi bạn chọn sao chép.
- Trên trang chủ và trang tìm kiếm, rê chuột lên ảnh video rồi bấm biểu tượng tải. Nhấp chuột phải vào liên kết video hoặc playlist rồi chọn **Tải bằng YouTube Downloader** để gửi liên kết đó. Trên trang video, Shorts hoặc playlist, bạn có thể nhấp chuột phải vào vùng trống để gửi nội dung đang xem.
- Nếu thiếu mục tải trong menu chuột phải, mở biểu tượng tiện ích một lần để tạo lại menu, rồi thử lại.
- Bấm biểu tượng tiện ích để xem ảnh, tiêu đề, kênh và thời lượng nếu có. Mặc định tải MP4. Chọn **MP3** để lấy âm thanh cho một lần gửi. Tiện ích chỉ ghi nhớ giới hạn độ phân giải MP4 và tùy chọn tải ngay.
- Mặc định bạn xác nhận trong ứng dụng. Bật **Cài đặt → Tải ngay video vào thư mục gần nhất** trong tiện ích để bỏ qua bước này với video đơn. Trình duyệt vẫn có thể hỏi trước khi cho phép mở ứng dụng.
- **Xem playlist** luôn mở bản xem trước. Bấm **Bỏ chọn hết** nếu bạn chỉ muốn chọn vài mục. Ứng dụng hiển thị tiến độ từng mục khi tải. Với YouTube Mix, ứng dụng hiển thị tối đa 50 mục, ban đầu chưa chọn mục nào. Video được tải theo mã đã chọn kể cả khi YouTube sắp xếp lại Mix.
- Các yêu cầu đưa tới cùng bản EXE và thư mục dữ liệu dùng chung cửa sổ. Khi đang tải, các liên kết khác được xếp hàng trong phiên hiện tại. Bạn có thể xóa hàng chờ mà vẫn giữ lượt tải đang chạy.

## Công cụ xử lý media

Ứng dụng tải yt-dlp khi cần xem thông tin hoặc tải tệp lần đầu. Khi xem trước, ứng dụng chỉ yêu cầu các trường cần hiển thị và thử lấy thông tin trước khi dùng Deno. Nếu cần bổ sung thông tin hoặc khi tải tệp, ứng dụng chuẩn bị Deno để yt-dlp tìm đủ các lựa chọn chất lượng. Khi tải media, ứng dụng cũng tải FFmpeg và ffprobe từ GitHub Releases của Gyan nếu cần, với gyan.dev làm nguồn dự phòng. Trong khi tải công cụ, ứng dụng hiển thị dung lượng đã tải và cho phép hủy. Ứng dụng xác minh SHA-256 của các gói tải về và dùng lại các công cụ đã có ở lần sau. Các nút cập nhật kiểm tra phiên bản trước. Với FFmpeg, chọn **Cài đặt** khi có bản mới.

## Hiệu suất

- Từ bản 3.4.1, sau lần kiểm tra FFmpeg và ffprobe thành công, các lượt tải tiếp theo trong cùng phiên chỉ kiểm tra thông tin tệp. Nếu tệp thay đổi hoặc bị thiếu, ứng dụng kiểm tra lại. Nút **Cập nhật FFmpeg** vẫn đọc trực tiếp phiên bản công cụ.
- Khi nhiều thông báo tiến độ đến liên tiếp trước khi giao diện kịp xử lý, ứng dụng chỉ gửi một yêu cầu đánh thức giao diện và giữ đủ các thông báo.

- Playlist hiển thị dần theo từng nhóm video. Ứng dụng giữ nguyên vị trí gốc và kiểm tra lại ID khi tải các mục đã chọn.
- Ứng dụng lưu kết quả xem trước trong RAM tối đa 5 phút, giới hạn 8 liên kết và tổng cộng 2.000 dòng playlist. Chọn **Làm mới** trong playlist để đọc lại từ YouTube.
- Khi thu nhỏ cửa sổ, ứng dụng tiếp tục xử lý tiến độ và tạm dừng vẽ giao diện. Khi hủy, Windows Job Object dừng các tiến trình con của yt-dlp.
- Số phân đoạn tải song song phụ thuộc số luồng CPU khả dụng, tối đa 2 cho MP3, 3 cho playlist MP4 và 4 cho video MP4 riêng lẻ.

Để đo riêng thời gian kiểm tra công cụ, đặt `YTDL_TEST_TOOLS` tới thư mục dữ liệu thử nghiệm có sẵn FFmpeg và ffprobe trong `Tools`, rồi chạy `cargo test --release --locked measure_preflight -- --ignored --nocapture`. Kiểm thử so sánh trung vị của 15 lần chạy lệnh đọc phiên bản với 15 lần dùng lại kết quả trong cùng phiên.

[Xem số liệu RAM, CPU và thời gian xử lý](docs/performance.md)

## Build và kiểm thử

Ứng dụng Windows, trình cập nhật và quản lý tệp được viết bằng Rust. Ứng dụng sử dụng WinHTTP và các API của Windows. Tiện ích Chrome và Edge dùng JavaScript. Các công cụ media được tải riêng khi cần.

Cần Rust stable với MSVC x64, Visual Studio C++ Build Tools và Windows SDK. Node.js chỉ dùng khi kiểm thử tiện ích trình duyệt.

```powershell
cargo build --release --locked
cargo test --release --locked
$env:YTDL_TEST_APP = (Resolve-Path 'target/release/YouTubeDownloader.exe').Path
cargo test --release --locked single_exe_update -- --ignored
node tests/extension-navigation.cjs
```

Bản phát hành là `target/release/YouTubeDownloader.exe`. Kiểm thử cập nhật chạy trong thư mục tạm, kiểm tra cả trường hợp mở bản mới thành công và khôi phục khi phiên bản không khớp.

Kiểm thử media có thể chạy riêng bằng cách đặt `YTDL_TEST_TOOLS` tới thư mục dữ liệu thử nghiệm có quyền ghi và `YTDL_TEST_URL` tới URL video thử rồi chạy `cargo test --release --locked media_pipeline -- --ignored`. Công cụ còn thiếu sẽ được tải vào thư mục thử nghiệm. Bài kiểm thử tạo MP4 và MP3 trong thư mục tạm và đọc các luồng âm thanh/hình ảnh bằng ffprobe.

Để kiểm tra lựa chọn và tiến độ theo từng mục, đặt `YTDL_TEST_PLAYLIST` tới playlist công khai có ít nhất bốn video. Mục 2 và 4 cần có cả hình lẫn âm thanh. Chạy `cargo test --release --locked playlist_pipeline -- --ignored`.
