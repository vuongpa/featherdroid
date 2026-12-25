# Xử lý sự cố

Chạy `featherdroid doctor` trước đã. Nó chỉ ra còn thiếu gì và in dòng `Fix:` để sửa.

## Linux: kernel chưa nạp binder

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

## Linux: Docker báo permission denied

Tài khoản của bạn chưa thuộc nhóm `docker`, hoặc nhóm chưa có hiệu lực.

```bash
sudo usermod -aG docker $USER
```

Đăng xuất, đăng nhập lại rồi chạy `featherdroid doctor`.

## Linux: Docker chưa chạy

Nếu `doctor` báo không kết nối được Docker daemon thì bật nó lên:

```bash
sudo systemctl enable --now docker
```

## macOS: chưa cài Lima hoặc adb

`doctor` báo `[error]` ở `limactl` hoặc `adb`. Cài vào:

```bash
brew install lima android-platform-tools
```

## macOS: máy ảo chưa được tạo

`doctor` báo `[missing]` ở `virtual machine`. Chạy `featherdroid setup`. Lần đầu chạy `featherdroid up` cũng tự tạo.

## macOS: ứng dụng bị giết vì thiếu RAM

Tier `test` khá nhỏ. Bật lại với máy ảo lớn hơn:

```bash
featherdroid down
featherdroid up --tier lite
```

## macOS: Featherdroid.app không mở được

macOS chặn lần mở đầu của bản tải về. Xem [lần đầu macOS sẽ chặn](macos.md#lần-đầu-macos-sẽ-chặn).

Nếu app mở được rồi mới lỗi thì hộp thoại cho biết lý do. Toàn bộ log ở `~/.local/share/featherdroid/launcher.log`, log riêng của emulator ở `~/.local/share/featherdroid/emulator.log`.

## Đổi cài đặt xong thì game không chạy hoặc hiển thị sai

Mở cài đặt bằng Command-dấu phẩy, bấm **Restore Defaults** rồi **Apply and Restart**. Nếu cửa sổ không mở được thì xoá file cài đặt rồi mở lại Featherdroid:

```bash
rm ~/.local/share/featherdroid/settings
```

Ứng dụng và tài khoản Google vẫn còn.

## Tải game bị đứt hoặc lỗi

Chạy lại `featherdroid setup --game`, hoặc mở lại Featherdroid.app. Nó tải tiếp từ chỗ dừng. File không khớp checksum của Google sẽ bị xoá và lần sau tải lại. Kiểm tra xem đĩa còn trống không.

## Chưa cài scrcpy

Chỉ lệnh `featherdroid screen` cần scrcpy. Các lệnh khác vẫn chạy bình thường. Trên Linux chạy `sudo apt install scrcpy`. Trên macOS chạy `brew install scrcpy`. featherdroid cần scrcpy 1.25 trở lên.

## Android dừng giữa chừng hoặc khởi động mãi không xong

`up` in ra mấy dòng cuối của log container. Trên Linux, muốn xem thêm thì chạy:

```bash
docker logs featherdroid
sudo dmesg | tail -n 30
```

Trên macOS, cả hai log nằm trong máy ảo:

```bash
limactl shell featherdroid sudo docker logs featherdroid
limactl shell featherdroid sudo dmesg | tail -n 30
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

## Script kiểm thử không mở được ứng dụng

`monkey` không mở được ứng dụng trên redroid. Dùng `adb shell am start -n <package>/<activity>`.

## Ứng dụng hoặc game không chịu chạy

redroid không có Google Play. Ứng dụng kiểm Play Integrity và game có chống gian lận thường không chạy được.

## Làm lại một Android trắng tinh

Cách này xoá hẳn ứng dụng và dữ liệu Android của bạn.

Trên Linux:

```bash
featherdroid down
docker volume rm featherdroid-data
featherdroid up
```

Trên macOS:

```bash
featherdroid down
limactl delete featherdroid
featherdroid setup
```

Nếu lỗi của bạn không có ở đây, hãy [mở issue](https://github.com/vuongpa/featherdroid/issues) và dán kèm kết quả `featherdroid doctor`.
