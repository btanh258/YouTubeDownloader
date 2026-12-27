---
name: YouTube Downloader
description: Giao diện tải nhanh bằng tiếng Việt trên Windows.
colors:
  primary: "#b93426"
  paper: "#f9f8f4"
  ink: "#23221f"
  muted: "#64625b"
  line: "#d3d1c8"
  field: "#ffffff"
  hover: "#ece9e1"
  pressed: "#e1dcd3"
  selection: "#ffeae2"
typography:
  heading:
    fontFamily: "Segoe UI"
    fontSize: "28px"
    fontWeight: 600
  group:
    fontFamily: "Segoe UI"
    fontSize: "16px"
    fontWeight: 600
  body:
    fontFamily: "Segoe UI"
    fontSize: "15px"
    fontWeight: 400
  label:
    fontFamily: "Segoe UI"
    fontSize: "14px"
    fontWeight: 400
rounded:
  control: "8px"
  action: "8px"
spacing:
  inset-horizontal: "28px"
  inset-vertical: "14px"
  gap-horizontal: "10px"
  gap-vertical: "7px"
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.field}"
    rounded: "{rounded.action}"
    height: "46px"
  selected-format:
    backgroundColor: "{colors.selection}"
    textColor: "{colors.primary}"
    rounded: "{rounded.control}"
    height: "40px"
---

## Overview

Người dùng nhập đường dẫn, chọn định dạng và bắt đầu tải trong cùng một cửa sổ. Trang cài đặt dùng chung thanh đầu trang. Các kích thước dưới đây là đơn vị giao diện logic của egui và thay đổi theo tỷ lệ hiển thị của Windows.

## Colors

Giao diện tự theo chế độ màu ứng dụng của Windows. Chế độ sáng dùng nền giấy và chữ màu mực. Chế độ tối dùng nền than `#1b1b1d`, ô nhập và hộp thoại `#28282b`, chữ chính `#f4f2ee` và chữ phụ `#bfbcb7`. Nút tải màu đỏ `#cd3c2e` giữ chữ trắng. Thanh tiến độ, liên kết và thông báo lỗi dùng màu đỏ sáng hơn `#ff8e7e` để dễ đọc trên nền tối.

## Typography

Segoe UI hiển thị nội dung tiếng Việt. Tiêu đề và tên nhóm dùng mặt Semibold. Khi thiếu phông hệ thống, egui dùng phông dự phòng. Giữ nguyên dấu tiếng Việt và cách viết hoa thông thường trong nhãn thao tác.

## Layout

Thanh đầu trang giữ tên ứng dụng bên trái và nút điều hướng bên phải. Thân biểu mẫu xếp theo chiều dọc. Định dạng và chất lượng nằm trong hai cột cùng hàng. Nhóm tiến độ và kết quả nằm ngay dưới nút tải. Khi chiều cao bị giới hạn, phần nội dung cuộn bên dưới thanh đầu trang.

## Elevation & Depth

Đường phân cách mảnh chia các nhóm thao tác. Nền ô nhập sáng hơn nền biểu mẫu. Trạng thái di chuột và nhấn dùng hai sắc nền khác nhau.

## Shapes

Các điều khiển dùng góc bo nhẹ với đường viền mảnh. Dấu hiệu nhận diện ở thanh đầu trang là tam giác phát và nét khay tải màu trắng trên khối đỏ bo góc.

## Components

- Các nút **Dán link**, **Xem thông tin**, **Xem playlist**, **Làm mới** và **Duyệt…** dùng chung cột rộng 152 đơn vị, cao 40 đơn vị mỗi nút. Biểu tượng và nhãn được căn trái. Ô nhập chiếm phần chiều rộng còn lại.
- Thanh tiêu đề dùng chung nền với nội dung. Kéo phần tên và biểu tượng để di chuyển, nhấp đúp để phóng to hoặc khôi phục. Các nút điều khiển cửa sổ và nút điều hướng nằm ngoài vùng kéo.
- Nút định dạng đang chọn dùng nền đỏ nhạt, viền và chữ đỏ. Bộ chọn thư mục và chất lượng có cùng chiều cao tương tác với các nút bên cạnh.
- Nút tải trải hết chiều rộng biểu mẫu. Nhãn đổi theo lựa chọn hiện tại giữa **Tải video**, **Tải MP3** và **Tải playlist**.
- Thanh trạng thái dành chỗ cho tên video, tiến độ và thao tác hủy khi đang tải. Khi đã lưu tệp, người dùng có thể mở tệp hoặc mở thư mục chứa tệp.
