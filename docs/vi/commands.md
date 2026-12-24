# Lệnh và cấu hình

```bash
featherdroid <command> [--engine redroid|emulator]
```

featherdroid có hai engine. Mặc định là `redroid` trên Linux và `emulator` trên macOS. Lệnh nào cũng nhận `--engine`, trừ `app` và `help`. Bản đã phát hành chỉ có engine redroid.

## Các lệnh

| Lệnh | Làm gì |
| --- | --- |
| `doctor` | Kiểm tra những thứ engine cần và chỉ cách sửa: Docker, binder, adb, hoặc emulator, adb, máy ảo. Cả hai đều báo scrcpy và cấu hình máy |
| `setup` | redroid: nạp `binder_linux` ngay và ở mỗi lần khởi động, có dùng `sudo`, in từng lệnh ra trước khi chạy. emulator: tải Android và tạo máy ảo |
| `up` | Bật Android, chờ khởi động xong, tắt hiệu ứng chuyển động. Engine emulator còn tắt những ứng dụng game không cần |
| `screen` | Mở màn hình bằng scrcpy. Emulator đã có cửa sổ thì không cần scrcpy |
| `install <apk>` | Cài một file APK |
| `status` | Cho biết Android chưa được tạo, đang chạy hay đã dừng |
| `app` | Chỉ trên macOS: tạo `~/Applications/Featherdroid.app`, mở lên là chạy `up` |
| `down` | Tắt Android, giữ lại dữ liệu |
| `help` | In danh sách lệnh |

## Tuỳ chọn của `up`

| Tuỳ chọn | Ý nghĩa | Mặc định |
| --- | --- | --- |
| `--tier test`, `lite`, `standard`, `full` hoặc `game` | Cỡ màn hình, số khung hình và giới hạn RAM | redroid: tự chọn theo máy. emulator: `game` |
| `--memory <MB>` | RAM cấp cho Android, từ 1024 trở lên | theo tier |
| `--image <image>` | Chỉ redroid: image sẽ chạy | `redroid/redroid:12.0.0_64only-latest` |
| `--port <port>` | Chỉ redroid: cổng ADB trên `127.0.0.1` | 5599 |
| `--headless` | Chỉ emulator: chạy không mở cửa sổ | tắt |

Nếu Android đang chạy thì `up` dùng lại luôn và bỏ qua giá trị mới. Muốn đổi tuỳ chọn, chạy `featherdroid down` trước.

`up` chờ Android khởi động tối đa 180 giây.

## Các cấu hình (tier)

| Tier | Dùng khi nào | Màn hình | FPS | Giới hạn RAM |
| --- | --- | --- | --- | --- |
| `test` | Chỉ khi gọi `--tier test`, dành cho kiểm thử tự động | 270x480, 120 dpi | 15 | 2048 MB |
| `lite` | redroid: RAM dưới 5500 MB, hoặc từ 2 nhân trở xuống | 540x960, 240 dpi | 24 | 2048 MB |
| `standard` | redroid: RAM dưới 12000 MB | 720x1280, 320 dpi | 30 | 3072 MB |
| `full` | redroid: các máy còn lại | 1080x1920, 420 dpi | 60 | không giới hạn |
| `game` | Mặc định của engine emulator | 640x360, 120 dpi, màn ngang | 30 | 2048 MB |

Engine emulator cấp cho Android 2 đến 4 nhân, lấy số nhân của máy trừ 2 rồi ép vào khoảng đó. Với tier `full` nó cấp 4096 MB.

Trên Linux, cả hai engine dùng đồ hoạ phần cứng khi driver là `i915`, `xe`, `amdgpu` hoặc `virtio_gpu`. Card khác, kể cả NVIDIA, sẽ vẽ bằng CPU. Trên macOS, emulator luôn dùng đồ hoạ phần cứng.

## Tên trên máy của bạn

| Cái gì | Tên |
| --- | --- |
| Docker container | `featherdroid` |
| Docker volume chứa dữ liệu | `featherdroid-data` |
| Địa chỉ ADB của redroid | `127.0.0.1:5599`, hoặc cổng bạn chọn |
| Máy ảo của emulator | `featherdroid` |
| ADB serial của emulator | `emulator-5580` |
| PID và log của emulator | `~/.local/share/featherdroid/` |

## Mã thoát

| Mã | Nghĩa |
| --- | --- |
| 0 | Lệnh chạy thành công |
| 1 | Lệnh lỗi, hoặc `doctor` thấy `[error]` |
| 2 | Sai tên lệnh hoặc sai tham số |
