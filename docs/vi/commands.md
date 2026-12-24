# Lệnh và cấu hình

```bash
featherdroid <command>
```

Đây là các lệnh có trong bản đã phát hành. [Nhánh macOS đang thử nghiệm](macos.md) có thêm vài lệnh nữa.

## Các lệnh

| Lệnh | Làm gì |
| --- | --- |
| `doctor` | Kiểm tra Docker, binder, adb, scrcpy và cấu hình máy, chỉ cách sửa chỗ thiếu |
| `setup` | Nạp `binder_linux` ngay và ở mỗi lần khởi động. Có dùng `sudo`, in từng lệnh ra trước khi chạy |
| `up` | Bật Android, chờ khởi động xong, tắt hiệu ứng chuyển động |
| `screen` | Mở màn hình bằng scrcpy |
| `install <apk>` | Cài một file APK |
| `status` | Cho biết Android chưa được tạo, đang chạy hay đã dừng |
| `down` | Xoá container, giữ lại dữ liệu |
| `help` | In danh sách lệnh |

## Tuỳ chọn của `up`

| Tuỳ chọn | Ý nghĩa | Mặc định |
| --- | --- | --- |
| `--tier test`, `lite`, `standard` hoặc `full` | Cỡ màn hình, số khung hình và giới hạn RAM | tự chọn theo máy |
| `--image <image>` | Image redroid sẽ chạy | `redroid/redroid:12.0.0_64only-latest` |
| `--port <port>` | Cổng ADB trên `127.0.0.1` | 5599 |

Nếu Android đang chạy thì `up` dùng lại luôn và bỏ qua giá trị mới. Muốn đổi tuỳ chọn, chạy `featherdroid down` trước.

`up` chờ Android khởi động tối đa 180 giây.

## Các cấu hình (tier)

| Tier | Dùng khi nào | Màn hình | FPS | Giới hạn RAM |
| --- | --- | --- | --- | --- |
| `test` | Chỉ khi gọi `--tier test`, dành cho kiểm thử tự động | 270x480, 120 dpi | 15 | 2048 MB |
| `lite` | RAM dưới 5500 MB, hoặc từ 2 nhân trở xuống | 540x960, 240 dpi | 24 | 2048 MB |
| `standard` | RAM dưới 12000 MB | 720x1280, 320 dpi | 30 | 3072 MB |
| `full` | Các máy còn lại | 1080x1920, 420 dpi | 60 | không giới hạn |

Đồ hoạ phần cứng chỉ dùng với driver `i915`, `xe`, `amdgpu` và `virtio_gpu`. Card khác, kể cả NVIDIA, sẽ vẽ bằng CPU.

## Tên trên máy của bạn

| Cái gì | Tên |
| --- | --- |
| Docker container | `featherdroid` |
| Docker volume chứa dữ liệu | `featherdroid-data` |
| Địa chỉ ADB | `127.0.0.1:5599`, hoặc cổng bạn chọn |

## Mã thoát

| Mã | Nghĩa |
| --- | --- |
| 0 | Lệnh chạy thành công |
| 1 | Lệnh lỗi, hoặc `doctor` thấy `[error]` |
| 2 | Sai tên lệnh hoặc sai tham số |
