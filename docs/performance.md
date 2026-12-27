# Đo hiệu suất YouTube Downloader 3.2.0

Trong lượt thử với [Me at the zoo](https://www.youtube.com/watch?v=jNQXAC9IVRw), khi xem thông tin lần đầu, RAM đỉnh của ứng dụng và các tiến trình con giảm khoảng **78%**. Lần này yt-dlp lấy đủ thông tin mà không cần chạy Deno. Khi mở lại cùng liên kết trong phiên đó, giao diện báo dùng bộ nhớ đệm sau khoảng **64 ms**, không khởi chạy yt-dlp.

| Thao tác | RAM đỉnh trước | RAM đỉnh sau | Thời gian trước | Thời gian sau | CPU ứng dụng trước → sau |
| --- | ---: | ---: | ---: | ---: | ---: |
| Xem thông tin video | 318,49 MiB | 69,57 MiB | 8,89 s | 3,83 s | 0,088% → 0,102% |
| Xem playlist 17 video | 64,55 MiB | 64,90 MiB | 2,62 s | 2,70 s | 0,409% → 0,289% |
| Tải MP4 | 279,02 MiB | 285,06 MiB | 5,17 s | 6,72 s | 0,585% → 0,145% |
| Tải MP3 | 297,74 MiB | 289,58 MiB | 5,36 s | 4,97 s | 0,547% → 0,314% |

Khi tải tệp, ứng dụng vẫn cho phép yt-dlp dùng Deno để giữ các tùy chọn chất lượng. Riêng Deno chiếm khoảng 208–211 MiB tại hai thời điểm đỉnh. Lượt MP4 dùng thêm khoảng 6 MiB và mất thêm 1,55 giây. Với [playlist NASA 4K](https://www.youtube.com/playlist?list=UU9V9zPoCrCjFYCztJOAu22A) ngắn, RAM đỉnh gần như giữ nguyên. Cách đọc theo nhóm cho phép hiển thị những mục đầu khi các mục sau còn đang được đọc.

## Cách đo

- So sánh bản dựng nội bộ trước sáu thay đổi hiệu suất, đã có giao diện mới, với bản dựng 3.2.0 ở chế độ release trên cùng máy Windows x64 có 16 luồng CPU. Máy đã có yt-dlp 2026.12.06, Deno 2.9.8 và FFmpeg 9.1. Mỗi bản dùng thư mục đầu ra riêng.
- Mở ứng dụng với liên kết video, xem thông tin, tải MP4 chất lượng cao nhất, chuyển sang MP3 và tải âm thanh. Mở cửa sổ mới để xem playlist. Dùng Windows UI Automation thao tác và kiểm tra trạng thái khoảng mỗi 200 ms. Thời gian lấy từ khoảng quan sát tác vụ, có sai số lấy mẫu và phụ thuộc mạng.
- Dùng psutil lấy mẫu khoảng mỗi 80 ms. RAM đỉnh là tổng bộ nhớ riêng đang ở trong RAM (USS) của ứng dụng và các tiến trình con tại cùng thời điểm. CPU là thời gian CPU của riêng ứng dụng Rust chia cho thời gian đo và số luồng CPU.
- Khi mới mở với liên kết video, trung vị USS của ứng dụng là 8,91 MiB, bộ nhớ thường trú (RSS) là 30,53 MiB. Sau khi tải cả hai định dạng, USS là 13,37 MiB. Khi thu nhỏ cửa sổ playlist trong khoảng 3 giây, CPU ứng dụng đo được là 0%.

Đây là một lượt đo cho mỗi trường hợp. Kết quả không đại diện cho mọi video, đường truyền hay máy tính. Xem [hướng dẫn kiểm thử](../README.md#build-và-kiểm-thử) để kiểm tra luồng hình, âm thanh và thứ tự các mục playlist bằng tệp thực.
