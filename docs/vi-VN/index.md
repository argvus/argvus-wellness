---
title: ARGVUS Wellness
description: Lời nhắc riêng tư, cục bộ để nghỉ mắt, uống nước và vận động, trong cửa sổ hoặc trong terminal.
---

# ARGVUS Wellness

ARGVUS Wellness nhắc bạn nghỉ mắt, uống nước và vận động. Ứng dụng chỉ chạy trên máy tính của bạn. Nó không có quyền truy cập mạng và không gửi dữ liệu đo từ xa. Các thời gian mặc định chỉ là điểm khởi đầu, không phải lời khuyên y tế.

ARGVUS Wellness vẫn chạy khi không có ARGVUS desktop. Khi có ARGVUS desktop, màu sắc lấy từ chủ đề đang dùng, và `argvus wellness` chạy các lệnh giống hệt.

```bash
argvus-wellness            # cửa sổ, hoặc giao diện terminal khi không có màn hình
argvus-wellness --gui      # cửa sổ
argvus-wellness --tui      # giao diện terminal
argvus-wellness status     # bộ hẹn giờ và lượng nước hôm nay
```

## Lời nhắc

Có ba lời nhắc:

- **Chăm sóc mắt**: mỗi 20 phút, nghỉ 20 giây. Hãy nhìn vào một vật ở xa.
- **Uống nước**: mỗi 45 phút. Uống một cốc nước (250 ml). Không có thời gian nghỉ.
- **Vận động**: mỗi 60 phút, nghỉ 2 phút. Đứng dậy và cử động cơ thể.

Mỗi lời nhắc có bộ đếm ngược riêng. Chỉ một lời nhắc hiển thị trên màn hình tại một thời điểm, và giữa hai lời nhắc có khoảng cách một phút. Lời nhắc chỉ đếm lại sau khi đã được trả lời hoặc đã hết hạn.

Trả lời một lời nhắc bằng **Xong**, **Hoãn** hoặc **Bỏ qua**. Lời nhắc chăm sóc mắt và vận động còn có **Bắt đầu nghỉ**. Với nước, **Xong** ghi nhận một cốc. Lời nhắc mà không ai trả lời trong hai phút sẽ được tính là không trả lời.

## Cách lời nhắc hiển thị

Cài đặt **Cách hiển thị lời nhắc** chọn kiểu hiển thị:

- **Thông báo**: lời nhắc hiện như thông báo của máy tính, với các câu trả lời giống nhau dưới dạng nút. Thời gian nghỉ vẫn mở dưới dạng thẻ, vì thời gian nghỉ cần bộ đếm ngược.
- **Thẻ trên màn hình** (mặc định): một thẻ nổi có các câu trả lời.
- **Nghỉ toàn màn hình**: lời nhắc chăm sóc mắt và vận động mở ngay thời gian nghỉ toàn màn hình. Uống nước dùng thẻ.

Nếu không mở được thẻ, một thông báo của máy tính sẽ được dùng thay thế. Nhấn **Esc** hoặc đóng thẻ để bỏ qua.

## Thời gian nghỉ và khoảng vắng mặt

Nếu máy tính ngủ 5 phút trở lên, lời nhắc chăm sóc mắt và vận động bắt đầu đếm ngược lại từ đầu, vì bạn đã rời khỏi màn hình. Điều tương tự xảy ra nếu dịch vụ bị dừng 5 phút trở lên sau khi một lời nhắc đến hạn. Việc uống nước không bị đặt lại.

## Cửa sổ

Cửa sổ mở bằng `argvus-wellness` khi có màn hình, hoặc bằng `argvus-wellness --gui`. Chạy lại sẽ đưa cửa sổ đang mở lên trước.

Cửa sổ có năm trang: **Tổng quan**, **Chăm sóc mắt**, **Uống nước**, **Vận động** và **Cài đặt**. Trang Tổng quan hiển thị các lời nhắc sắp tới, nước hôm nay và thao tác nhanh. Trang Uống nước cho phép thêm một cốc hoặc một lượng khác, và sửa hoặc xóa các mục của ngày.

| Phím | Thao tác |
|---|---|
| Ctrl+1 đến Ctrl+5 | Chuyển trang |
| Tab | Di chuyển giữa các điều khiển |
| Enter | Chọn |
| Ctrl+P | Tạm dừng hoặc tiếp tục lời nhắc |
| F5 | Làm mới |
| Esc | Đóng hộp thoại, hoặc đóng cửa sổ |

## Giao diện terminal

`argvus-wellness --tui` mở giao diện terminal. Giao diện này có các trang và thao tác giống như cửa sổ.

| Phím | Thao tác |
|---|---|
| Tab, Shift+Tab, 1 đến 5 | Chuyển trang |
| Lên, Xuống, j, k | Di chuyển |
| Trái, Phải, h, l | Thay đổi một cài đặt |
| Enter, Space | Chọn |
| P | Tạm dừng hoặc tiếp tục lời nhắc |
| Delete, D | Xóa mục nước đã chọn |
| F5 | Làm mới |
| ? hoặc F1 | Hiển thị các phím |
| Q, Esc | Thoát từ một trang; Esc quay lại ở các màn hình khác |
| Ctrl+C | Thoát |

Khi được mở bên ngoài terminal, chẳng hạn từ menu ứng dụng, nó sẽ mở trong một cửa sổ terminal thông qua `argvus tui-terminal`. Cần có gói `argvus`.

## Chọn giao diện

`argvus-wellness` không có tùy chọn sẽ chọn giao diện theo thứ tự sau:

1. Tùy chọn `--gui` hoặc `--tui`.
2. Không có màn hình (`WAYLAND_DISPLAY` hoặc `DISPLAY`), giao diện terminal.
3. Khi đã cài ARGVUS, lựa chọn trong Trung tâm điều khiển ARGVUS: Giao diện → Kiểu ứng dụng → Giao diện ứng dụng.
4. Nếu không, cửa sổ.

## Tạm dừng và không làm phiền

**Tạm dừng** dừng mọi lời nhắc và đóng băng bộ đếm ngược. Dùng **Tạm dừng 1 giờ** trong các thao tác nhanh, hoặc chạy `argvus-wellness pause --duration 30m`. Nếu không có thời lượng, việc tạm dừng kéo dài đến khi bạn tiếp tục. Chạy `argvus-wellness resume` để kết thúc.

Khi **Chờ khi đang không làm phiền** được bật (mặc định), lời nhắc sẽ chờ trong lúc chế độ không làm phiền đang bật. ARGVUS Wellness chỉ nhận biết chế độ này trong Dunst. Với máy chủ thông báo khác, nó giả định chế độ này đang tắt.

## Biểu tượng thanh tác vụ

Biểu tượng thanh tác vụ tắt theo mặc định. Bật tại Control Center → Diện mạo → Thanh tác vụ → Biểu tượng → Mô- đun tùy chọn → ARGVUS Wellness (`/taskbar/icons/wellness_enabled`). Tùy chọn này chỉ hiện khi đã cài gói tùy chọn `argvus-wellness`.

Biểu tượng lấy màu từ chủ đề: màu thường khi nhắc nhở đang chạy, màu nhấn khi có nhắc nhở trên màn hình, màu tạm dừng khi tạm dừng, và màu nhạt khi dịch vụ đã dừng. Chú thích hiển thị nhắc nhở kế tiếp và thời gian, nhắc nhở trên màn hình (hoặc trạng thái tạm dừng hay đã dừng), và lượng nước hôm nay. Nhấp chuột trái để mở ARGVUS Wellness trong giao diện đã chọn. Nhấp chuột phải để tạm dừng hoặc tiếp tục nhắc nhở, và khởi động dịch vụ nếu đang dừng. Việc đọc trạng thái cho biểu tượng không bao giờ khởi động dịch vụ.

## Khởi động cùng phiên

Tự động khởi động mặc định là tắt. Lần đầu tiên một giao diện mở, nó hỏi: **Khởi động lời nhắc cùng phiên của bạn?** Chọn **Để sau** để giữ nó tắt.

Cài đặt **Khởi động cùng phiên** bật dịch vụ người dùng systemd `argvus-wellness.service`. Không có cài đặt này, dịch vụ vẫn khởi động khi một giao diện hoặc dòng lệnh cần đến nó.

## Cài đặt

Cài đặt được lưu trong `config.toml`. Hãy thay đổi chúng ở trang Cài đặt của cửa sổ hoặc giao diện terminal. Khóa không được ghi trong tệp sẽ dùng giá trị mặc định của nó. Nếu tệp không hợp lệ, hoặc một giá trị nằm ngoài phạm vi cho phép, các giá trị mặc định được dùng và tệp được giữ lại.

**Xóa lịch sử** (Cài đặt, Dữ liệu) xóa mọi mục nước và mọi lời nhắc đã được trả lời. Các cài đặt của bạn vẫn còn.

| Cài đặt | Khóa | Mặc định | Giá trị cho phép |
|---|---|---|---|
| Cách hiển thị lời nhắc | `delivery` | `overlay` | `gentle`, `overlay`, `immersive` |
| Thời gian hoãn | `snooze_minutes` | 5 | 1 đến 120 phút |
| Chờ khi đang không làm phiền | `respect_do_not_disturb` | `true` | `true`, `false` |
| Chăm sóc mắt | `eye.enabled`, `eye.interval_minutes`, `eye.break_seconds` | `true`, 20, 20 | khoảng cách 1 đến 480 phút; thời gian nghỉ 5 đến 3600 giây |
| Uống nước | `hydration.enabled`, `hydration.interval_minutes`, `hydration.glass_ml`, `hydration.goal_ml` | `true`, 45, 250, 0 | khoảng cách 1 đến 480 phút; cốc 10 đến 5000 ml; mục tiêu 0 (không có mục tiêu) đến 20000 ml |
| Vận động | `movement.enabled`, `movement.interval_minutes`, `movement.break_seconds` | `true`, 60, 120 | khoảng cách 1 đến 480 phút; thời gian nghỉ 5 đến 3600 giây |

## Dữ liệu của bạn ở đâu

| Dữ liệu | Vị trí |
|---|---|
| Cài đặt | `~/.config/argvus/wellness/config.toml` |
| Lịch sử: câu trả lời và nước | `~/.local/share/argvus/wellness/wellness.db` |
| Bộ hẹn giờ: thời điểm đến hạn tiếp theo của mỗi lời nhắc | `~/.local/state/argvus/wellness/timers.json` |

Các thư mục này thuộc về người dùng của bạn. Dữ liệu không bao giờ rời khỏi máy tính. Các biến `XDG_CONFIG_HOME`, `XDG_DATA_HOME` và `XDG_STATE_HOME` sẽ thay đổi các thư mục này khi chúng chứa đường dẫn tuyệt đối.

## Tham khảo dòng lệnh

Thời lượng được viết như `90s`, `25m` hoặc `1h30m`. Thời lượng dài nhất là 24 giờ. `--day` nhận một ngày theo định dạng `YYYY-MM-DD`. Chạy `argvus-wellness --help` để xem danh sách đầy đủ.

| Lệnh | Mục đích |
|---|---|
| `argvus-wellness status [--json \| --taskbar] [--follow]` | Bộ hẹn giờ và lượng nước hôm nay. Không khởi động dịch vụ. Với `--taskbar`, in một dòng JSON gồm `text`, `tooltip` và `class` (`running`, `reminder`, `paused` hoặc `stopped`) cho biểu tượng thanh tác vụ; không dùng chung với `--json`. |
| `argvus-wellness done` | Đánh dấu lời nhắc trên màn hình là đã xong. Với nước, ghi nhận một cốc. |
| `argvus-wellness snooze [--duration THỜI_LƯỢNG]` | Hiển thị lại lời nhắc trên màn hình sau. Không có thời lượng thì dùng độ trễ đã cài đặt. |
| `argvus-wellness skip` | Bỏ qua lời nhắc trên màn hình. |
| `argvus-wellness pause [--duration THỜI_LƯỢNG \| --toggle]` | Dừng lời nhắc cho đến khi `resume`, hoặc trong một khoảng thời gian. Với `--toggle`, tạm dừng lời nhắc đang chạy hoặc tiếp tục nếu đang tạm dừng; dịch vụ đã dừng chỉ được khởi động, với lời nhắc đang bật. Không dùng chung với `--duration`. |
| `argvus-wellness resume` | Tiếp tục sau khi tạm dừng. |
| `argvus-wellness break start eye\|movement` | Bắt đầu thời gian nghỉ ngay bây giờ. |
| `argvus-wellness hydration add [ML]` | Ghi nhận lượng nước. Không có lượng thì ghi một cốc. |
| `argvus-wellness hydration list [--json]` | Liệt kê các mục nước của hôm nay. |
| `argvus-wellness hydration edit ID ML` | Thay đổi lượng của một mục. |
| `argvus-wellness hydration remove ID` | Xóa một mục. |
| `argvus-wellness stats [--today \| --day YYYY-MM-DD] [--json]` | Hiển thị những việc đã làm trong một ngày. |
| `argvus-wellness completions SHELL` | In tệp hoàn thành lệnh tự động của một shell. |

## Mã thoát

| Mã | Ý nghĩa |
|---|---|
| 0 | Thành công |
| 1 | Thất bại |
| 2 | Dùng sai cách |
| 3 | Dịch vụ không khả dụng |
| 4 | Không có gì để thực hiện: không có lời nhắc nào trên màn hình, hoặc lời nhắc đã được trả lời hoặc không còn tồn tại |

## Chưa có trong phiên bản này

Bộ hẹn giờ Pomodoro, nhận biết trạng thái rảnh và toàn màn hình, âm thanh, hồ sơ, thời gian sử dụng màn hình, bài tập thở và lời nhắc chớp mắt chưa có trong phiên bản này.
