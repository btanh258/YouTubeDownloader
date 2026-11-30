# YouTube Downloader 2.4.1

Ứng dụng Windows tải video, playlist và MP3 bằng yt-dlp và FFmpeg. Extension thêm nút **TẢI VIDEO** trên YouTube để mở ứng dụng với đường dẫn đang xem.

## Cài đặt hoặc nâng cấp

1. Mở [GitHub Releases](https://github.com/btanh258/YouTubeDownloader/releases/latest), tải **YouTubeDownloader-Setup-2.4.1.exe** và chạy bộ cài. Nếu đang dùng bản 2.4.0 trở xuống, hãy đóng ứng dụng và nâng cấp bằng bộ Setup lần này để giữ dữ liệu và trình gỡ của Windows.
2. Mở YouTube Downloader. Khi khởi động, ứng dụng đăng ký liên kết `ytdl://` và kiểm tra FFmpeg. Nếu thiếu FFmpeg, ứng dụng tải về trong lần đầu.
3. Bấm **🧩 Cài Extension**, mở `chrome://extensions` hoặc `edge://extensions`, bật **Developer mode**, chọn **Load unpacked** rồi dán đường dẫn ứng dụng đã sao chép. Nếu đã cài extension, bấm **Reload**.

Để chạy portable, giải nén toàn bộ **YouTubeDownloader-v2.4.1.zip**, mở EXE trong thư mục **YouTubeDownloader** và chọn **No** khi được hỏi cài đặt. Giữ thư mục `_internal` cạnh EXE.

> **Vì sao extension vẫn cần 1 bước tay?** Chrome không cho app tự cài
> extension lén trên máy cá nhân. Cách duy nhất để Chrome tự cài + tự cập
> nhật extension là đăng extension lên Chrome Web Store rồi ép cài qua
> chính sách (ExtensionInstallForcelist) — trên máy không quản lý bởi tổ
> chức, Chrome cũng bỏ qua chính sách nếu update URL không phải Web Store.
> Nên bản này làm tới mức tối đa có thể tự động: copy sẵn extension, mở
> sẵn trang Extensions, copy sẵn đường dẫn vào clipboard.

Sau này mở video YouTube, bấm **TẢI VIDEO**, lần đầu Chrome hỏi thì tick
**Always allow** rồi bấm **Open**.

Thử nhanh không cần mở YouTube: bấm `Win+R`, dán rồi Enter:

```
ytdl://https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3DdQw4w9WgXcQ
```

## Tự cập nhật (bấm nút 🔄 trong app)

- Từ 2.4.1, nút 🔄 tải bộ Setup đúng phiên bản, kiểm tra kích thước và SHA-256 rồi chạy nâng cấp tại thư mục hiện tại. Bản portable tiếp tục dùng chế độ portable. Setup mở lại ứng dụng sau khi hoàn tất.
- **Extension:** exe mới khi mở lên sẽ copy đè extension mới vào thư mục cài
  đặt, rồi nhắc bạn bấm **Reload** extension trên `chrome://extensions`
  (hoặc khởi động lại Chrome). Chrome không tự cập nhật extension nạp tay,
  nên đây là bước duy nhất còn phải bấm tay khi cập nhật extension.
- **FFmpeg:** bấm nút 🎬 để tải lại bản FFmpeg mới nhất từ Gyan.dev.
- **yt-dlp (bản chạy .py):** khi chạy từ source thì nút 🔄 chỉ cập nhật
  yt-dlp qua pip như cũ, xong khởi động lại app.

## FFmpeg tự tải

- **Lần đầu mở app:** nếu thiếu `ffmpeg.exe` / `ffprobe.exe` (hoặc file bị
  hỏng, nhỏ bất thường, chạy `--version` lỗi), app tự tải bản Essentials
  mới nhất từ [Gyan.dev](https://www.gyan.dev/ffmpeg/builds/)
  (`ffmpeg-release-essentials.zip`, khoảng 119 MB, chỉ 1 lần), chỉ giải nén
  `bin/ffmpeg.exe` + `bin/ffprobe.exe` vào thư mục cài đặt, kiểm tra chạy
  được mới thay file cũ, file zip tạm luôn được xóa. Có sẵn 2 file này thì
  app dùng luôn, không tải lại.
- **Trước khi tải video:** app kiểm tra lại FFmpeg rồi mới cho yt-dlp tải,
  tránh trường hợp tải xong cả video mới báo lỗi ở bước gộp video + audio.

## Luồng hoạt động

```
YouTube (extension/content.js)  -- bấm TẢI VIDEO -->
  ytdl://https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3D...
    -- Windows (registry HKCU\Software\Classes\ytdl) -->
      YouTubeDownloader.exe "ytdl://..."
        -- app bóc link, lấy thông tin, tải bằng yt-dlp + FFmpeg -->
```

## Chạy từ source (cho dev)

Yêu cầu Python 3.11+ và `pip install yt-dlp`. Chạy `app/youtube_gui.py`,
rồi chạy `register_protocol.bat` để đăng ký `ytdl://` trỏ tới Python.
Build exe trên Windows: chạy `Build_YouTubeDownloader.bat`
(PyInstaller theo `YouTubeDownloader.spec`).

## Cấu trúc

```
YouTubeDownloader.spec     PyInstaller: EXE + _internal + danh sách tệp đóng gói
Build_YouTubeDownloader.bat  Build exe tren Windows
.github/workflows/build.yml GitHub Actions: build exe khi push tag vX.Y.Z
register_protocol.bat      Đăng ký ytdl:// (exe uu tien, khong thi .py)
unregister_protocol.bat    Gỡ đăng ký ytdl://
README.md                  File này
app/
  youtube_gui.py           App chính (Tkinter + yt-dlp)
  icon_Youtube.ico
  ffmpeg.exe               Tự tải lần đầu mở app (không có trong repo)
  ffprobe.exe              Tự tải lần đầu mở app (không có trong repo)
  config.json              Tự tạo khi chạy (thư mục lưu, phiên bản FFmpeg)
extension/
  content.js               Chèn nút TẢI VIDEO, mở ytdl://...
  manifest.json            Manifest MV3 tối giản, không quyền gì cả
```

## Thay đổi trong 2.4.1

- Gỡ cài đặt giữ lại video và tệp riêng, kể cả khi lưu trong thư mục ứng dụng.
- Bản portable chỉ cài sau khi người dùng đồng ý. Nâng cấp sử dụng bộ Setup và giữ trình gỡ của Windows.
- Giữ đường dẫn playlist gốc khi lấy thông tin video. Cho phép chọn lại thư mục lưu nếu tạo thư mục thất bại.
- Nút tải hoạt động khi chuyển từ trang chủ YouTube sang video và được gỡ khi rời trang video.

## Thay đổi trong 2.4.0 (so với 2.3.3)

- Hộp thoại Cài Extension nay dùng icon của dự án (trước đây là icon
  mặc định của Windows).
- Thêm link "ℹ️ Giới thiệu" ở góc dưới cửa sổ chính: bấm vào mở hộp
  thoại giới thiệu (tên, version, mô tả ngắn) với link dẫn tới trang
  GitHub của dự án (bấm vào link để mở bằng trình duyệt).
- Gọn lại release: chỉ còn 1 bản exe duy nhất là bộ cài đặt Inno Setup
  (`YouTubeDownloader-Setup-2.4.0.exe`) + file zip cho tính năng tự cập
  nhật trong app. Bỏ bản exe 1 file (cầu nối cho bản 2.2.x, không còn
  cần nữa vì bản 2.2.x đã có cầu nối 2.3.1/2.3.2/2.3.3 để lên onedir).

## Thay đổi trong 2.3.3 (so với 2.3.2)

- **Sửa lỗi clipboard khi cài extension:** hộp thoại Cài Extension copy
  đường dẫn thư mục extension vào clipboard, nhưng nút "Mở trang
  Extensions" lại ghi đè clipboard bằng chuỗi `edge://extensions` (hoặc
  `chrome://extensions`) nên lúc bấm Load unpacked, dán ra được chuỗi URL
  đó thay vì đường dẫn thư mục. Nay nút mở trang không động vào clipboard
  nữa, đường dẫn thư mục extension vẫn nằm trong clipboard như hộp thoại
  đã nói.
- **Thêm bộ cài đặt (Inno Setup):** file exe trong file zip báo thiếu DLL
  vì nó chỉ chạy được khi thư mục `_internal` nằm cạnh nó — bấm đúp file
  exe ngay trong cửa sổ zip, hoặc chỉ kéo mỗi file exe ra ngoài, đều làm
  mất `_internal`. Bộ cài đặt `YouTubeDownloader-Setup-2.3.3.exe` (tải về
  ở mục Releases) tự giải nén cả thư mục app vào
  `%LOCALAPPDATA%\YouTubeDownloader`, tạo shortcut Desktop, tạo mục gỡ
  cài đặt — chỉ cần tải 1 file, chạy là xong, không cần giải nén tay.
  File zip vẫn giữ lại cho tính năng tự cập nhật trong app, file exe 1
  file vẫn giữ lại làm cầu nối cho bản 2.2.x.

## Thay đổi trong 2.3.2 (so với 2.3.1)

- **Sửa triệt để lỗi DLL khi bấm cập nhật lần 2:** nghĩ kỹ lại thì bước
  "chạy thử exe mới để kiểm tra" (thêm từ 2.2.4) mới chính là thủ phạm:
  nó chạy file exe vừa tải về ngay lúc Defender đang quét file đó, nên
  Defender hiện hộp thoại lỗi DLL. File tải về đã được kiểm tra SHA-256
  + kích thước (đủ byte, đúng file gốc trên Releases, đã được Actions
  chạy thử `--version` khi build) nên không cần chạy thử nữa. Từ 2.3.2,
  cập nhật và cài đặt không chạy thử file mới, chỉ kiểm tra SHA/size rồi
  đổi thẳng — hộp thoại lỗi DLL không còn đường nào để hiện ra nữa.
- **Extension không bị dư 2 nơi nữa:** trước đây dữ liệu app (config,
  FFmpeg, extension, log) lưu theo chỗ exe đang chạy, nên chạy bản
  portable ở Downloads thì extension tạo ở đó, chạy bản đã cài thì
  extension tạo trong AppData — thành 2 bản. Nay nếu máy đã có bản cài
  trong AppData thì mọi bản (kể cả bản portable) đều dùng chung thư mục
  AppData, chỉ khi máy chưa cài gì mới lưu bên cạnh exe. App cũng tự
  xóa thư mục extension thừa bên cạnh file exe (nếu có) khi mở lên.

## Thay đổi trong 2.3.1 (so với 2.3.0)

- **Sửa lỗi "Release mới không có file YouTubeDownloader.exe để tải" khi
  cập nhật từ bản 2.2.x:** bản cũ chỉ biết tải file exe, mà release 2.3.0
  chỉ có file zip nên cập nhật thất bại. Từ 2.3.1, release kèm cả 2 file:
  file zip onedir (cho người mới) và file exe 1 file làm cầu nối. Bản
  2.2.x bấm cập nhật sẽ tải exe cầu nối 2.3.1 về trước, rồi bấm cập nhật
  thêm 1 lần nữa để chuyển sang dạng thư mục app (hết lỗi DLL). Bản
  2.3.0 onedir cập nhật lên 2.3.1 bình thường bằng file zip.
- Cài đặt: bản onefile cũ vẫn cài bằng cách copy 1 file exe như trước,
  bản onedir cài bằng cách copy cả thư mục app.

## Thay đổi trong 2.3.0 (so với 2.2.6) — SỬA TRIỆT ĐỂ LỖI DLL

- **Đổi từ onefile sang onedir (thư mục app).** Đây mới là gốc của lỗi
  "Failed to load Python DLL" cứ tái diễn sau mỗi lần cập nhật: bản onefile
  tự giải nén `python311.dll` ra `%TEMP%\_MEI*` mỗi lần mở app, mà file
  vừa cập nhật xong thì Defender vẫn đang quét, nên lần mở đầu tiên sau
  cập nhật hay bị chặn DLL (mở lại lần sau thì hết, vì Defender đã quét
  xong). Đợi 5 giây (2.2.5) không sửa được vì Defender quét file DLL lúc
  giải nén, tức là SAU khi mở app. Bản onedir để `python311.dll` và các
  DLL nằm cạnh file exe trong thư mục app, không còn bước giải nén ra
  `%TEMP%` nữa nên lỗi này không thể xảy ra.
- **Cách dùng mới:** tải file `YouTubeDownloader-v2.3.0.zip` ở trang
  Releases, giải nén ra thư mục `YouTubeDownloader`, chạy file
  `YouTubeDownloader.exe` trong đó (vẫn chỉ có 1 file exe để bấm).
  Lần đầu chạy vẫn hỏi cài đặt như cũ (copy cả thư mục app vào
  `%LOCALAPPDATA%\YouTubeDownloader`).
- **Tự cập nhật đổi theo:** app tải file zip bản mới về, giải nén, kiểm
  tra exe mới chạy được, mang config/FFmpeg/log sang thư mục mới rồi đổi
  cả thư mục app (thư mục cũ đổi tên thành `YouTubeDownloader.old` để
  phòng hờ, app mở lên được sẽ tự xóa). Bản 2.2.x cập nhật lên 2.3.0
  vẫn chạy được (app cũ tải zip mới về rồi đổi thư mục như thường).

## Thay đổi trong 2.2.6 (so với 2.2.5)

- **Mở file/thư mục thì đóng luôn phần mềm:** hộp thoại "ĐÃ TẢI XONG!" trước
  đây bấm "Mở File" hoặc "Mở Thư mục" xong cửa sổ app vẫn ở lại, phải bấm
  thêm "Đóng phần mềm". Nay bấm "Mở File" / "Mở Thư mục" xong app tự đóng
  luôn. Muốn tải tiếp thì bấm "Tải tiếp video" như cũ.

## Thay đổi trong 2.2.5 (so với 2.2.4)

- **Sửa lỗi DLL chỉ xảy ra 1 lần ngay sau khi cập nhật:** nguyên nhân là
  file exe mới vừa ghi xuống đĩa, Defender vẫn đang quét nó, mà script
  cập nhật mở exe mới lên ngay lập tức nên bootloader không tải được
  `python311.dll` lần đầu (mở lại lần sau thì hết, vì Defender đã quét
  xong). Nay script cập nhật đợi 5 giây sau khi thay file mới mở app,
  và bước kiểm tra `exe --version` trước khi thay cũng thử lại 3 lần
  cách nhau 3 giây thay vì thử 1 lần rồi hủy cập nhật.

## Thay đổi trong 2.2.4 (so với 2.2.3)

- **Gỡ cài đặt khi chạy portable:** trước đây nút Gỡ cài đặt luôn nhắm vào
  thư mục cài đặt, nên chạy portable (exe ở Downloads) thì bấm xong app
  tắt mà file exe vẫn còn nguyên. Nay gỡ đúng file exe đang chạy: bản đã
  cài thì xóa cả thư mục cài đặt, bản portable thì chỉ xóa file exe và các
  file của app bên cạnh nó (FFmpeg, extension, config, log), không xóa cả
  thư mục chung như Downloads.
- **Kiểm tra exe mới chạy được trước khi thay:** khi cập nhật, app tải exe
  mới về rồi chạy thử `exe --version` trước khi thay exe cũ. Exe mới mà
  không chạy được (vd lỗi DLL) thì hủy cập nhật, giữ nguyên bản cũ. Tương
  tự, lúc cài đặt, bản vừa copy vào thư mục cài đặt mà không chạy được thì
  app báo lỗi chứ không mở bản hỏng.
- **Chẩn đoán lỗi "Failed to load Python DLL":** lỗi này là do bootloader
  PyInstaller không tải được `python311.dll` lúc giải nén ra `%TEMP%`,
  thường do Defender cách ly file DLL hoặc thiếu Visual C++ Runtime.
  Cách kiểm tra nhanh: mở cmd, chạy `YouTubeDownloader.exe --version` —
  nếu báo lỗi DLL thì kiểm tra Windows Security → Protection history,
  thêm thư mục cài đặt vào Exclusions, xóa thư mục `%TEMP%\_MEI*` rồi
  chạy lại.

## Thay đổi trong 2.2.3 (so với 2.2.2)

- **Không hỏi cài đặt mỗi lần mở nữa:** trước đây cứ chạy exe ở chỗ khác
  (vd Downloads) là hỏi lại. Nay chỉ hỏi 1 lần cho mỗi bản exe: chọn No
  thì ghi file đánh dấu `YouTubeDownloader.portable` bên cạnh exe, lần sau
  không hỏi nữa (xóa file đó để app hỏi lại). Nếu đã có bản cài sẵn bằng
  hoặc mới hơn thì mở thẳng bản đó, không hỏi.
- **Nút Mở trang Extensions trên Edge:** trước đây chạy thẳng `msedge.exe`
  với `edge://extensions` làm đối số, Edge chỉ mở lên mà không mở trang.
  Nay Edge mở qua scheme `microsoft-edge:` (cách Windows mở Edge với URL),
  Chrome vẫn chạy thẳng `chrome.exe`. Nút này cũng copy sẵn URL trang
  Extensions vào clipboard để dán tay nếu cần.
- **Gỡ cài đặt sạch sẽ:** bấm link "🗑 Gỡ cài đặt" ở góc dưới cửa sổ chính
  (hoặc chạy `Uninstall_YouTubeDownloader.bat`). App sẽ xóa thư mục cài
  đặt (exe, FFmpeg, extension, config, log), gỡ đăng ký protocol `ytdl://`
  và shortcut Desktop. Video đã tải không bị xóa. Extension trên Chrome
  sẽ báo lỗi vì thư mục đã bị xóa, bấm Remove trên `chrome://extensions`
  để gỡ nốt.

## Thay đổi trong 2.2.2 (so với 2.2.1)

- **Sửa lỗi "Failed to load Python DLL" sau khi cập nhật:** nguyên nhân là
  quá trình tải exe mới không kiểm tra độ đầy đủ — mạng ngắt giữa chừng thì
  file exe bị cắt ngắn mà app vẫn thay exe cũ bằng file lỗi đó, nên lần mở
  sau PyInstaller giải nén thiếu `python311.dll` và không chạy được nữa.
  Nay trước khi thay exe, app kiểm tra cả 3 thứ: số byte tải về phải khớp
  `Content-Length`, kích thước phải khớp asset trên Releases, và SHA-256
  phải khớp `digest` của asset. Sai một thứ là hủy cập nhật, bản cũ giữ nguyên.
- **Sao lưu exe cũ:** trước khi thay, app copy exe cũ thành
  `YouTubeDownloader.exe.bak`. Nếu exe mới vẫn lỗi thì đổi tên file `.bak`
  lại là có bản cũ chạy được. Bản mới mở lên được thì tự xóa file `.bak`.
- **Tắt UPX khi đóng gói:** UPX làm Defender dễ chặn file DLL khi giải nén
  ra `%TEMP%`, cũng là một nguyên nhân gây lỗi trên.

  **Nếu máy bạn đang bị lỗi này:** xóa các thư mục `%TEMP%\_MEI*`, tải lại
  `YouTubeDownloader.exe` ở trang Releases rồi chép đè vào
  `%LOCALAPPDATA%\YouTubeDownloader\YouTubeDownloader.exe` và chạy lại.
  Nếu vẫn lỗi, kiểm tra Windows Security → Protection history xem
  `python311.dll` có bị cách ly không, và thêm thư mục cài đặt vào Exclusions.

## Thay đổi trong 2.2.1 (so với 2.2)

- **Sửa lỗi mở trang Extensions:** trước đây nút 🧩 dùng `webbrowser.open("chrome://extensions")`
  nên Windows báo "Get an app to open this 'chrome' link" (Windows không có app nào
  đăng ký scheme `chrome`). Nay app chạy thẳng `chrome.exe` / `msedge.exe` với URL
  làm đối số, không tìm thấy trình duyệt thì báo rõ cách gõ tay.
- **FFmpeg chỉ cập nhật khi có bản mới hơn:** nút 🎬 giờ đọc bản mới nhất từ link
  redirect của Gyan.dev (vd 9.1) rồi so với bản đang có; đã là bản mới nhất thì
  báo luôn, không tải lại file 119 MB nữa. Không kiểm tra được bản mới thì hỏi
  người dùng có muốn tải lại không.
- **Bấm TẢI VIDEO không có gì xảy ra:** nguyên nhân là protocol `ytdl://` chưa
  đăng ký tới exe (vd chạy portable rồi chọn No, hoặc registry trỏ sai chỗ).
  Nay app tự đăng ký / tự sửa protocol mỗi lần mở (cả chế độ portable), và
  hiện cảnh báo trên thanh trạng thái nếu đăng ký thất bại. Nút trên YouTube
  giờ dùng thẻ `<a>` click, copy link vào clipboard làm dự phòng, và hiện
  toast báo đã gửi link sang app.
- **Thêm file log:** `%LOCALAPPDATA%\YouTubeDownloader\YouTubeDownloader.log`
  ghi lần mở app, link nhận được và lỗi tải FFmpeg, để gửi lại khi cần chẩn đoán.

## Thay đổi trong 2.2 (so với 2.1)

- **1 file exe:** PyInstaller onefile, kèm extension + icon bên trong.
  Lần đầu chạy exe hỏi cài đặt: tự copy vào `%LOCALAPPDATA%`,
  tự đăng ký protocol, tự copy extension, tạo shortcut Desktop.
- **Tự cập nhật app:** nút 🔄 kiểm tra Releases, tải exe mới, tự thay file
  và mở lại. Trước đây nút này chỉ cập nhật yt-dlp qua pip (không có tác
  dụng với bản exe vì yt-dlp đã đóng gói bên trong).
- **Tự cập nhật extension:** exe mới copy đè extension mới, nhắc Reload
  trên `chrome://extensions`. Trước đây extension nạp tay không có đường
  nào cập nhật.
- **Nút Cài Extension 🧩:** copy extension + mở trang Extensions + copy
  đường dẫn vào clipboard, kèm hướng dẫn 3 bước trong app.
- **Sửa lỗi đóng gói:** `ffmpeg_location` và thư mục config trước đây dùng
  `__file__` (khi đóng gói sẽ trỏ vào thư mục tạm `_MEIPASS` rồi mất);
  nay dùng thư mục cài đặt / thư mục chứa exe.
- **Kiểm tra nhanh:** `YouTubeDownloader.exe --version` in ra phiên bản,
  để GitHub Actions kiểm chứng sau khi build.

## Đề xuất chưa làm (để lần sau)

- **Chặn mở trùng app:** bấm nút 2 lần hiện mở 2 cửa sổ. Cần thêm cơ chế
  single-instance (vd socket localhost) để lần bấm sau chuyển link sang cửa
  sổ đang mở thay vì mở cửa sổ mới.
- **Video giới hạn độ tuổi / cần đăng nhập:** yt-dlp sẽ lỗi nếu video yêu
  cầu đăng nhập. Hướng sửa: thêm tùy chọn lấy cookies từ Chrome
  (`--cookies-from-browser`), hiện đang comment sẵn trong code.
- **Chrome Web Store:** nếu đăng extension lên Web Store thì mới ép cài +
  tự cập nhật extension hoàn toàn tự động được (cần tài khoản dev, phí
  đăng ký 1 lần, chờ duyệt).
- **Tiến trình gộp file:** lúc FFmpeg gộp video + audio thì thanh tiến trình
  đứng ở 100% vì yt-dlp không báo tiến độ bước này; có thể hiện trạng thái
  "Đang gộp..." cho rõ.
