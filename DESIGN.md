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
  selection: "#fad6ca"
typography:
  heading:
    fontFamily: "Segoe UI"
    fontSize: "36px"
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
  control: "6px"
  action: "7px"
spacing:
  inset-horizontal: "30px"
  inset-vertical: "18px"
  gap-horizontal: "9px"
  gap-vertical: "7px"
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.field}"
    rounded: "{rounded.action}"
    height: "46px"
  selected-format:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.field}"
    rounded: "{rounded.control}"
    height: "34px"
---

## Overview

Người dùng nhập đường dẫn, chọn định dạng và bắt đầu tải trong cùng một cửa sổ. Trang cài đặt dùng chung thanh đầu trang. Các kích thước dưới đây là đơn vị giao diện logic của egui và thay đổi theo tỷ lệ hiển thị của Windows.

## Colors

Nền giấy sáng và chữ màu mực giữ nội dung dễ đọc. Nút tải và thanh tiến độ cùng dùng màu đỏ. Văn bản trạng thái cho biết đang tải, hoàn thành hay có lỗi. Nhãn phụ dùng màu xám đậm.

## Typography

Segoe UI hiển thị nội dung tiếng Việt. Tiêu đề và tên nhóm dùng mặt Semibold. Khi thiếu phông hệ thống, egui dùng phông dự phòng. Giữ nguyên dấu tiếng Việt và cách viết hoa thông thường trong nhãn thao tác.

## Layout

Thanh đầu trang giữ tên ứng dụng bên trái và nút điều hướng bên phải. Thân biểu mẫu xếp theo chiều dọc. Định dạng và chất lượng nằm trong hai cột cùng hàng. Nhóm tiến độ và kết quả nằm ngay dưới nút tải. Khi chiều cao bị giới hạn, phần nội dung cuộn bên dưới thanh đầu trang.

## Elevation & Depth

Đường phân cách mảnh chia các nhóm thao tác. Nền trắng của ô nhập giúp phân biệt nội dung có thể sửa với nền biểu mẫu. Trạng thái di chuột và nhấn dùng hai sắc nền ấm kế tiếp nhau.

## Shapes

Các điều khiển dùng góc bo nhẹ với đường viền mảnh. Dấu hiệu nhận diện ở thanh đầu trang là tam giác phát và nét khay tải màu trắng trên khối đỏ bo góc.

## Components

- Ô liên kết và nút **Dán link** cao 40 đơn vị. Ô nhập chiếm phần chiều rộng còn lại.
- Nút định dạng đang chọn có nền màu mực và chữ trắng. Bộ chọn thư mục và chất lượng có cùng chiều cao tương tác với các nút bên cạnh.
- Nút tải trải hết chiều rộng biểu mẫu. Nhãn đổi theo lựa chọn hiện tại giữa **Tải video**, **Tải MP3** và **Tải playlist**.
- Thanh trạng thái dành chỗ cho tên video, tiến độ và thao tác hủy khi đang tải. Khi đã lưu tệp, người dùng có thể mở tệp hoặc mở thư mục chứa tệp.
