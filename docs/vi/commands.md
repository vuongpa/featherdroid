# Lệnh và cấu hình

```bash
featherdroid <command>
```

Các lệnh trên Linux và macOS giống nhau.

## Các lệnh

| Lệnh | Làm gì |
| --- | --- |
| `doctor` | Kiểm tra những thứ featherdroid cần và chỉ cách sửa chỗ thiếu. Linux: Docker, binder, adb, scrcpy, cấu hình máy. macOS: Lima, adb, máy ảo, scrcpy, cấu hình máy |
| `setup` | Linux: nạp `binder_linux` ngay và ở mỗi lần khởi động, có dùng `sudo`, in từng lệnh ra trước khi chạy. macOS: tạo máy ảo và tải Android |
| `up` | Bật Android, chờ khởi động xong, tắt hiệu ứng chuyển động. Trên macOS còn tắt các ứng dụng hệ thống mà kiểm thử ít khi cần |
| `screen` | Mở màn hình bằng scrcpy |
| `install <apk>` | Cài một file APK |
| `status` | Cho biết Android chưa được tạo, đang chạy hay đã dừng |
| `down` | Xoá container, giữ lại dữ liệu. Trên macOS tắt cả máy ảo |
| `help` | In danh sách lệnh |

Thêm `--game` vào `doctor`, `setup`, `up`, `screen`, `install`, `status` hoặc `down` để dùng Android Emulator. Xem [chơi game màn hình ngang](macos.md#chơi-game-màn-hình-ngang). Khi có `--game`, `up` chỉ nhận `--memory <MB>` (từ 1024, mặc định 2048), và serial ADB là `emulator-5580`. `setup --game` hỏi bạn có đồng ý giấy phép của Google không rồi tải emulator và Android từ Google. Nếu `ANDROID_HOME`, Homebrew hoặc Android Studio đã có sẵn thì không tải gì.

## Tuỳ chọn của `up`

| Tuỳ chọn | Ý nghĩa | Mặc định |
| --- | --- | --- |
| `--tier test`, `lite`, `standard` hoặc `full` | Cỡ màn hình, số khung hình và lượng RAM | tự chọn theo máy |
| `--image <image>` | Image redroid sẽ chạy | `redroid/redroid:12.0.0_64only-latest` |
| `--port <port>` | Cổng ADB trên `127.0.0.1` | 5599 |

Nếu Android đang chạy thì `up` dùng lại luôn và bỏ qua giá trị mới. Muốn đổi tuỳ chọn, chạy `featherdroid down` trước.

`up` chờ Android khởi động tối đa 180 giây.

## Các cấu hình (tier)

| Tier | Dùng khi nào | Màn hình | FPS | Giới hạn RAM của container |
| --- | --- | --- | --- | --- |
| `test` | Chỉ khi gọi `--tier test`, dành cho kiểm thử tự động | 270x480, 120 dpi | 15 | 2048 MB |
| `lite` | RAM dưới 5500 MB, hoặc từ 2 nhân trở xuống | 540x960, 240 dpi | 24 | 2048 MB |
| `standard` | RAM dưới 12000 MB | 720x1280, 320 dpi | 30 | 3072 MB |
| `full` | Các máy còn lại | 1080x1920, 420 dpi | 60 | không giới hạn |

Trên macOS, tier còn quyết định cỡ máy ảo, và chính cỡ máy ảo mới là thứ giới hạn Android:

| Tier | RAM máy ảo | CPU máy ảo |
| --- | --- | --- |
| `test` | 768 MiB | 1 |
| `lite` | 1 GiB | tối đa 4 |
| `standard` | 3 GiB | tối đa 4 |
| `full` | 4 GiB | tối đa 4 |

Máy Mac từ 12 GB RAM trở lên sẽ nhận `full` nếu bạn không truyền `--tier`.

Trên Linux, đồ hoạ phần cứng chỉ dùng với driver `i915`, `xe`, `amdgpu` và `virtio_gpu`. Card khác, kể cả NVIDIA, sẽ vẽ bằng CPU. Trên macOS, mọi thứ đều vẽ bằng CPU.

## Tên trên máy của bạn

| Cái gì | Tên |
| --- | --- |
| Docker container | `featherdroid` |
| Docker volume chứa dữ liệu | `featherdroid-data` |
| Máy ảo, chỉ trên macOS | `featherdroid` |
| Địa chỉ ADB | `127.0.0.1:5599`, hoặc cổng bạn chọn |

## Mã thoát

| Mã | Nghĩa |
| --- | --- |
| 0 | Lệnh chạy thành công |
| 1 | Lệnh lỗi, hoặc `doctor` thấy `[error]` |
| 2 | Sai tên lệnh hoặc sai tham số |
