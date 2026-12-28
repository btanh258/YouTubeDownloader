use super::Icon;

#[derive(Clone, Copy)]
pub(super) enum Photo {
    Video,
    Mp3,
    Playlist,
    Settings,
    Extension,
}

impl Photo {
    pub(super) fn bytes(self, dark: bool) -> &'static [u8] {
        match (self, dark) {
            (Self::Video, false) => include_bytes!("../../../docs/screenshots/video.png"),
            (Self::Video, true) => include_bytes!("../../../docs/screenshots/video-dark.png"),
            (Self::Mp3, _) => include_bytes!("../../../docs/screenshots/mp3.png"),
            (Self::Playlist, false) => include_bytes!("../../../docs/screenshots/playlist.png"),
            (Self::Playlist, true) => include_bytes!("../../../docs/screenshots/playlist-dark.png"),
            (Self::Settings, _) => include_bytes!("../../../docs/screenshots/settings.png"),
            (Self::Extension, false) => {
                include_bytes!("../../../docs/screenshots/extension-light.png")
            }
            (Self::Extension, true) => {
                include_bytes!("../../../docs/screenshots/extension-dark.png")
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Block {
    Intro(&'static str),
    Step(&'static str, &'static str),
    Tip(&'static str),
    Pictures(&'static [(Photo, &'static str)]),
    Address,
    Question(&'static str, &'static str),
}

pub(super) struct Topic {
    pub name: &'static str,
    pub title: &'static str,
    pub icon: Icon,
    pub keywords: &'static str,
    pub blocks: &'static [Block],
    pub alternate: Option<&'static [Block]>,
}

use Block::*;

const VIDEO: &[Block] = &[
    Step(
        "Kiểm tra video",
        "Bấm *Dán link → Xem thông tin*. Bỏ chọn *Tải playlist* nếu bạn chỉ cần video đang xem.",
    ),
    Step(
        "Chọn độ phân giải",
        "Giữ *Cao nhất* để lấy chất lượng tốt nhất hiện có, hoặc chọn *Tối đa 720p* để tiết kiệm dung lượng.",
    ),
    Step(
        "Tải hình và tiếng",
        "Chọn thư mục lưu và bấm *Tải video*. Chờ ứng dụng ghép hình với âm thanh rồi bấm *Mở tệp*.",
    ),
    Tip("Tiện ích mặc định gửi MP4. Nếu muốn MP3, hãy chọn lại MP3 cho mỗi lần gửi."),
    Pictures(&[(Photo::Video, "Xem ảnh minh họa")]),
];

const AUDIO: &[Block] = &[
    VIDEO[0],
    Step(
        "Chỉ lưu âm thanh",
        "Chọn *MP3* trong mục *Định dạng*. Ô chất lượng video được thay bằng dòng *Chỉ lưu âm thanh*.",
    ),
    Step(
        "Lưu tệp MP3",
        "Chọn nơi lưu bằng *Duyệt…* rồi bấm *Tải MP3*. Chờ ứng dụng chuyển đổi xong và bấm *Mở tệp* để nghe.",
    ),
    VIDEO[3],
    Pictures(&[(Photo::Mp3, "Xem ảnh minh họa")]),
];

pub(super) const TOPICS: &[Topic] = &[
    Topic {
        name: "Bắt đầu",
        title: "Tải video đầu tiên",
        icon: Icon::Start,
        keywords: "cài đặt portable exe desktop khởi động",
        alternate: None,
        blocks: &[
            Intro("Tải tệp EXE từ mục Releases trên GitHub cho Windows 64 bit."),
            Step(
                "Mở ứng dụng",
                "Lưu *YouTubeDownloader.exe* vào thư mục riêng rồi nhấp đúp để chạy. Bạn không cần cài đặt.",
            ),
            Step(
                "Dán liên kết YouTube",
                "Sao chép địa chỉ video. Trong ứng dụng, bấm *Dán link* rồi *Xem thông tin* để kiểm tra tên và thời lượng.",
            ),
            Step(
                "Chọn nơi lưu và tải",
                "Giữ *Video MP4*, chọn chất lượng, rồi bấm *Duyệt…* để chọn thư mục. Bấm *Tải video*. Khi hoàn tất, chọn *Mở tệp*.",
            ),
            Tip(
                "*Lần đầu tải* có thể lâu hơn vì ứng dụng tự tải các công cụ cần thiết. Bạn có thể theo dõi tiến độ ở cuối cửa sổ.",
            ),
            Pictures(&[(Photo::Video, "Xem ảnh màn hình tải video")]),
        ],
    },
    Topic {
        name: "MP4 và MP3",
        title: "Chọn định dạng tải",
        icon: Icon::Video,
        keywords: "audio video nhạc chất lượng",
        blocks: VIDEO,
        alternate: Some(AUDIO),
    },
    Topic {
        name: "Playlist và Mix",
        title: "Chọn video trong danh sách",
        icon: Icon::List,
        keywords: "danh sách phát tải nhiều video",
        alternate: None,
        blocks: &[
            Intro("Bạn có thể lưu vài video hoặc cả danh sách."),
            Step(
                "Mở bản xem trước",
                "Dán liên kết playlist rồi bấm *Xem playlist*. Nếu liên kết có cả video và danh sách, đánh dấu *Tải playlist* trước.",
            ),
            Step(
                "Đánh dấu những video cần tải",
                "Playlist thường chọn sẵn mọi video có thể tải. Bấm *Bỏ chọn hết* rồi tích từng mục. Kiểm tra số lượng ở dòng *Đã chọn*.",
            ),
            Step(
                "Tải các mục đã chọn",
                "Chọn MP4 hoặc MP3 và thư mục lưu. Bấm nút tải màu đỏ rồi theo dõi tiến độ ở từng dòng.",
            ),
            Tip(
                "*YouTube Mix* hiển thị tối đa 50 mục và ban đầu chưa chọn mục nào. Bấm *Làm mới* nếu muốn lấy lại danh sách.",
            ),
            Pictures(&[(Photo::Playlist, "Xem ảnh chọn hai video")]),
        ],
    },
    Topic {
        name: "Chrome và Edge",
        title: "Cài tiện ích trình duyệt",
        icon: Icon::Browser,
        keywords: "extension addon ytdl edge://extensions chrome://extensions",
        alternate: None,
        blocks: &[
            Step(
                "Kết nối với ứng dụng",
                "Trong ứng dụng, mở *Cài đặt → Đăng ký ytdl://*. Nếu thấy *Gỡ liên kết*, hãy bỏ qua bước này.",
            ),
            Step(
                "Nạp tiện ích",
                "Dán địa chỉ sau vào thẻ mới rồi nhấn Enter.",
            ),
            Address,
            Step(
                "Thử trên YouTube",
                "Tải lại thẻ YouTube, bấm *Tải xuống* cạnh nút Thích rồi cho phép mở ứng dụng.",
            ),
            Pictures(&[
                (Photo::Settings, "Xem Cài đặt"),
                (Photo::Extension, "Xem tiện ích"),
            ]),
        ],
    },
    Topic {
        name: "Thư mục lưu",
        title: "Tìm và đổi nơi lưu tệp",
        icon: Icon::Folder,
        keywords: "đường dẫn thư mục dữ liệu file AppData",
        alternate: None,
        blocks: &[
            Step(
                "Đổi thư mục tải",
                "Trong màn hình tải, bấm *Duyệt…* ở mục *Thư mục lưu*. Bấm mũi tên cạnh đường dẫn để chọn lại một trong năm thư mục gần đây.",
            ),
            Step(
                "Mở tệp vừa lưu",
                "Sau khi tải, bấm *Mở tệp* để xem hoặc nghe. Bấm *Mở thư mục* để tìm tệp trong File Explorer.",
            ),
            Step(
                "Xem dữ liệu ứng dụng",
                "Vào *Cài đặt → Mở dữ liệu*. Đây là nơi lưu cấu hình, thư mục *Tools* và tiện ích trình duyệt. Video và âm thanh nằm ở nơi bạn chọn khi tải.",
            ),
            Tip(
                "Khi di chuyển tệp EXE trên cùng máy, bạn vẫn dùng được cấu hình của tài khoản Windows hiện tại.",
            ),
            Pictures(&[(Photo::Settings, "Xem vị trí nút Mở dữ liệu")]),
        ],
    },
    Topic {
        name: "Cập nhật và gỡ",
        title: "Quản lý ứng dụng",
        icon: Icon::Refresh,
        keywords: "xóa phiên bản update uninstall",
        alternate: None,
        blocks: &[
            Step(
                "Kiểm tra phiên bản",
                "Mở *Cài đặt → Cập nhật ứng dụng*. Nếu có bản mới, bấm *Cập nhật* và chờ ứng dụng tự mở lại. Tệp EXE mới thay thế tệp cũ tại chỗ.",
            ),
            Step(
                "Làm mới tiện ích",
                "Vào *edge://extensions* hoặc *chrome://extensions*. Bấm *Reload* trên YouTube Downloader, sau đó tải lại các thẻ YouTube đang mở.",
            ),
            Step(
                "Cập nhật FFmpeg",
                "Chọn *Cài đặt → Cập nhật FFmpeg*. Khi có phiên bản mới, ứng dụng sẽ đề nghị cài đặt.",
            ),
            Question(
                "Gỡ ứng dụng và giữ video đã tải",
                "Chọn *Cài đặt → Gỡ ứng dụng* để xóa EXE và dữ liệu dùng chung của app. Nhớ chuyển video ra ngoài thư mục dữ liệu ứng dụng trước khi gỡ nếu bạn đã chọn lưu ở đó. Gỡ tiện ích riêng trong trình duyệt. Nếu muốn giữ cấu hình và công cụ, chỉ cần đóng app rồi xóa tệp EXE.",
            ),
            Pictures(&[(Photo::Settings, "Xem ảnh màn hình Cài đặt")]),
        ],
    },
    Topic {
        name: "Xử lý sự cố",
        title: "Bạn gặp vấn đề gì?",
        icon: Icon::Help,
        keywords: "lỗi khắc phục trợ giúp không hoạt động",
        alternate: None,
        blocks: &[
            Question(
                "Làm sao để tải ngay từ trình duyệt?",
                "Trong cửa sổ tiện ích, bấm *Cài đặt* và bật *Tải ngay video vào thư mục gần nhất*. Playlist vẫn mở bản xem trước. Bạn cũng có thể nhấp phải vào liên kết và chọn *Tải bằng YouTube Downloader*.",
            ),
            Question(
                "Bấm nút trên YouTube mà app không mở",
                "Mở EXE, vào *Cài đặt* và chọn *Đăng ký ytdl://*. Nếu thấy *Gỡ liên kết ytdl://*, liên kết đã được đăng ký. Thử lại và cho phép trình duyệt mở ứng dụng khi được hỏi.",
            ),
            Question(
                "Không thấy nút tải hoặc menu chuột phải",
                "Mở biểu tượng tiện ích để tạo lại menu. Nếu vẫn thiếu, vào *edge://extensions* hoặc *chrome://extensions*, bật tiện ích, bấm *Reload* rồi tải lại thẻ YouTube. Trên trang chủ, nhấp phải vào chính liên kết video.",
            ),
            Question(
                "Vì sao lần tải đầu tiên lâu hơn?",
                "Ứng dụng cần tải thêm công cụ xử lý video. Xem tiến độ ở cuối cửa sổ. Nếu tiến độ dừng hẳn, kiểm tra mạng và dung lượng ổ đĩa, bấm *Hủy* rồi thử lại.",
            ),
            Question(
                "Không mở được YouTube Mix",
                "Mở một video trong Mix rồi chọn *Xem playlist* từ menu của nút tải. Nếu dán liên kết vào app, hãy giữ cả mã video và mã danh sách, đánh dấu *Tải playlist* rồi bấm *Xem playlist*.",
            ),
            Question(
                "Không tìm thấy tệp vừa tải",
                "Bấm *Mở thư mục* ở cuối cửa sổ sau khi tải xong. Nếu đã đóng app, mở lại và xem *Thư mục lưu*. Các mục của playlist có thể nằm trong thư mục con.",
            ),
            Question(
                "Không cập nhật được ứng dụng",
                "Kiểm tra mạng và quyền ghi vào thư mục chứa EXE. Nếu OneDrive đang đồng bộ, chờ đồng bộ xong rồi thử lại. Nếu cập nhật bị gián đoạn và EXE bị mất, hãy tải lại EXE từ *GitHub Releases* vào đúng thư mục cũ. Giữ lại *previous.exe* nếu cần phục hồi.",
            ),
        ],
    },
];

pub(super) const LOAD: &str = "Bật *Chế độ nhà phát triển*. Trong ứng dụng, chọn *Cài đặt → Sao chép đường dẫn*. Trở về trình duyệt, bấm *Load unpacked*, dán đường dẫn và chọn thư mục.";
