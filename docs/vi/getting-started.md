# Bắt đầu

Bài này đi từ đầu tới cuối: bật Android, mở màn hình, cài một file APK rồi tắt đi. Bạn cần [cài featherdroid](install.md) trước. Bài dùng engine redroid, mặc định trên Linux. Máy Mac thì làm theo [hướng dẫn macOS](macos.md).

## 1. Chuẩn bị máy

```bash
featherdroid setup
```

`setup` nạp module kernel `binder_linux` ngay lúc đó và cả ở những lần khởi động máy sau. Nó in ra ba lệnh `sudo` rồi mới chạy. Mỗi máy chỉ cần làm một lần.

## 2. Kiểm tra máy

```bash
featherdroid doctor
```

Mỗi dòng bắt đầu bằng `[ok]`, `[error]` hoặc `[missing]`. Dòng nào chưa `[ok]` thì kèm một dòng `Fix:` chỉ cách sửa. Đây là kết quả thật trên một máy chưa chạy `setup` và chưa cài scrcpy:

```text
[ok]      docker: server 29.10.1
[error]   binder: the kernel has not loaded binder
          Fix: featherdroid setup
[ok]      adb: Android Debug Bridge version 1.0.41
[missing] scrcpy: not installed
          Fix: sudo apt install scrcpy
[ok]      machine: RAM 61885 MB, 36 cores, GPU nouveau -> tier full, graphics guest
This machine is not ready. Fix the [error] items above.
```

Khi không còn dòng `[error]` nào thì đi tiếp.

## 3. Bật Android

```bash
featherdroid up
```

Lần đầu sẽ tải image redroid, khoảng 646 MB, giải ra chiếm 2,17 GB trên đĩa. Sau đó `up` tạo container, chờ Android khởi động xong và tắt hiệu ứng chuyển động. Khi xong, `up` in ra thời gian khởi động và địa chỉ ADB.

Trên một máy ảo 2 nhân, 4 GB RAM, lần khởi động đầu mất 13,7 giây khi image đã tải sẵn.

## 4. Mở màn hình

```bash
featherdroid screen
```

Một cửa sổ scrcpy tên `featherdroid` hiện ra. Bấm chuột là chạm vào màn hình.

## 5. Cài ứng dụng

```bash
featherdroid install app.apk
```

Thay `app.apk` bằng đường dẫn tới file của bạn. Image mặc định chỉ có 64-bit, nên file APK chỉ chứa thư viện 32-bit sẽ không cài được.

## 6. Tắt Android

```bash
featherdroid down
```

`down` xoá container. Ứng dụng và dữ liệu vẫn nằm trong Docker volume `featherdroid-data`, lần `featherdroid up` sau sẽ thấy lại.

Tiếp theo: [toàn bộ lệnh và các cấu hình](commands.md). Nếu vướng ở bước nào, xem [xử lý sự cố](troubleshooting.md).
