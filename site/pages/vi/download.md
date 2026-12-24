# Tải featherdroid

<div class="download">
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz">Tải {{version}} cho Linux x86_64</a>
<p>Gói tar.gz gồm file chạy tĩnh và giấy phép</p>
</div>

| File | Là gì |
| --- | --- |
| [featherdroid-linux-x86_64.tar.gz](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz) | Chương trình, cho Linux x86_64 |
| [featherdroid-linux-x86_64.tar.gz.sha256](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz.sha256) | Mã SHA-256 của gói |
| [Tất cả bản phát hành](https://github.com/vuongpa/featherdroid/releases) | Các bản cũ và mã nguồn đóng gói |

## Cài bằng một dòng lệnh

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

[Script cài đặt](../../../scripts/install.sh) kiểm tra mã SHA-256 rồi chép chương trình vào `~/.local/bin`. Script không dùng `sudo`.

## Tự kiểm tra và cài thủ công

Tải cả hai file vào một thư mục trống, rồi chạy:

```bash
sha256sum -c featherdroid-linux-x86_64.tar.gz.sha256
tar -xzf featherdroid-linux-x86_64.tar.gz
install -Dm755 featherdroid ~/.local/bin/featherdroid
```

## Máy cần có gì

- Linux x86_64 có module kernel `binder_linux`
- Docker
- adb
- scrcpy 1.25 trở lên, để nhìn thấy màn hình

[Hướng dẫn cài đặt](../../../docs/vi/install.md) có đủ lệnh, kèm cách build từ mã nguồn và gỡ bỏ.

## macOS và Windows

Không có file tải cho macOS. Bản macOS đang thử nghiệm phải tự build bằng cargo từ nhánh `macos`, và chưa từng chạy trên máy Mac thật. Đọc [hướng dẫn macOS](../../../docs/vi/macos.md) trước.

Chưa hỗ trợ Windows.
