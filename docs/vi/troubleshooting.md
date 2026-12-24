# Xử lý sự cố

Chạy `featherdroid doctor` trước đã. Nó chỉ ra còn thiếu gì và in dòng `Fix:` để sửa.

Các mục từ đây tới phần engine emulator nói về redroid, engine mặc định trên Linux.

## Kernel chưa nạp binder

```text
[error]   binder: the kernel has not loaded binder
          Fix: featherdroid setup
```

Chạy `featherdroid setup`. Sau đó kiểm lại xem kernel đã có binder chưa:

```bash
grep -w binder /proc/filesystems
```

Lệnh in ra một dòng kết thúc bằng `binder`.

Nếu `setup` báo không tìm thấy module `binder_linux`, cài thêm gói module của kernel rồi chạy `setup` lại:

```bash
sudo apt install linux-modules-extra-$(uname -r)
featherdroid setup
```

Kernel không có module binder thì redroid không chạy được.

## Docker báo permission denied

Tài khoản của bạn chưa thuộc nhóm `docker`, hoặc nhóm chưa có hiệu lực.

```bash
sudo usermod -aG docker $USER
```

Đăng xuất, đăng nhập lại rồi chạy `featherdroid doctor`.

## Docker chưa chạy

Nếu `doctor` báo không kết nối được Docker daemon thì bật nó lên:

```bash
sudo systemctl enable --now docker
```

## Chưa cài scrcpy

Chỉ lệnh `featherdroid screen` cần scrcpy. Các lệnh khác vẫn chạy bình thường.

```bash
sudo apt install scrcpy
```

featherdroid cần scrcpy 1.25 trở lên.

## Android dừng giữa chừng hoặc khởi động mãi không xong

`up` in ra mấy dòng cuối của log container. Muốn xem thêm thì chạy:

```bash
docker logs featherdroid
sudo dmesg | tail -n 30
```

Sau đó thử lại với container mới:

```bash
featherdroid down
featherdroid up
```

## Cổng 5599 đã có chương trình khác dùng

Chọn cổng khác:

```bash
featherdroid down
featherdroid up --port 6000
```

## Không cài được APK

Image mặc định chỉ có 64-bit. File APK chỉ chứa thư viện 32-bit sẽ không cài được.

## Ứng dụng hoặc game không chịu chạy

redroid không có Google Play. Ứng dụng kiểm Play Integrity và game có chống gian lận thường không chạy được. Engine emulator có Google Play, nhưng game vẫn có thể không chịu chạy trên emulator.

## Engine emulator báo không tìm thấy sdkmanager

Cài Android command-line tools, hoặc đặt `ANDROID_HOME` trỏ tới SDK đã có sẵn chúng. Trên Mac:

```bash
brew install --cask android-commandlinetools temurin
```

## Engine emulator báo máy ảo chưa tồn tại

Chạy `featherdroid setup`. Trên Linux thì thêm `--engine emulator`.

## Emulator tắt giữa lúc khởi động

`up` in ra mấy dòng cuối của log emulator. Log đầy đủ nằm ở `~/.local/share/featherdroid/emulator.log`.

## Làm lại một Android trắng tinh

Cách này xoá hẳn ứng dụng và dữ liệu Android của bạn.

```bash
featherdroid down
docker volume rm featherdroid-data
featherdroid up
```

Nếu lỗi của bạn không có ở đây, hãy [mở issue](https://github.com/vuongpa/featherdroid/issues) và dán kèm kết quả `featherdroid doctor`.
