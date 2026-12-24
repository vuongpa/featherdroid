# Tải featherdroid

<div class="download">
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/Featherdroid-macos-arm64.zip">Tải app Mac {{version}}</a>
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz">Tải {{version}} cho Linux x86_64</a>
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz">Dòng lệnh cho Mac</a>
<p>App là file zip. Mỗi gói tar.gz gồm chương trình dòng lệnh và giấy phép</p>
</div>

| File | Là gì |
| --- | --- |
| [Featherdroid-macos-arm64.zip](https://github.com/vuongpa/featherdroid/releases/latest/download/Featherdroid-macos-arm64.zip) | Featherdroid.app cho Mac chip Apple |
| [Featherdroid-macos-arm64.zip.sha256](https://github.com/vuongpa/featherdroid/releases/latest/download/Featherdroid-macos-arm64.zip.sha256) | Mã SHA-256 của app |
| [featherdroid-linux-x86_64.tar.gz](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz) | Chương trình tĩnh cho Linux x86_64 |
| [featherdroid-linux-x86_64.tar.gz.sha256](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz.sha256) | Mã SHA-256 của gói Linux |
| [featherdroid-macos-arm64.tar.gz](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz) | Chương trình cho Mac chip Apple. Chưa ai chạy thử nó với Android |
| [featherdroid-macos-arm64.tar.gz.sha256](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz.sha256) | Mã SHA-256 của gói macOS |
| [Tất cả bản phát hành](https://github.com/vuongpa/featherdroid/releases) | Các bản cũ và mã nguồn đóng gói |

## App cho Mac

1. Tải file zip. Safari tự giải nén.
2. Kéo **Featherdroid** vào **Applications**.
3. Mở lên. Lần đầu macOS từ chối vì app chưa được Apple công chứng. Bấm **Done**, mở **System Settings > Privacy & Security**, bấm **Open Anyway**. macOS 14 trở về trước thì giữ Control rồi bấm vào app, chọn **Open**.

Lần chạy đầu app hỏi bạn có đồng ý giấy phép của Google không, rồi tải khoảng 1,7 GB. App cần macOS 12 trở lên, không cần cài thêm gì. Chưa được thử trên máy Mac. Chi tiết ở [hướng dẫn macOS](../../../docs/vi/macos.md#chơi-game-màn-hình-ngang).

## Cài chương trình dòng lệnh bằng một dòng

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

[Script cài đặt](../../../scripts/install.sh) chọn đúng file cho máy của bạn, kiểm tra mã SHA-256 rồi chép chương trình vào `~/.local/bin`. Script không dùng `sudo`.

## Tự kiểm tra và cài thủ công trên Linux

Tải gói Linux và file mã vào một thư mục trống, rồi chạy:

```bash
sha256sum -c featherdroid-linux-x86_64.tar.gz.sha256
tar -xzf featherdroid-linux-x86_64.tar.gz
install -Dm755 featherdroid ~/.local/bin/featherdroid
```

## Tự kiểm tra và cài thủ công trên Mac

Tải gói macOS và file mã vào một thư mục trống, rồi chạy:

```bash
shasum -a 256 -c featherdroid-macos-arm64.tar.gz.sha256
tar -xzf featherdroid-macos-arm64.tar.gz
mkdir -p ~/.local/bin
install -m755 featherdroid ~/.local/bin/featherdroid
```

Chương trình không được ký bằng chứng chỉ nhà phát triển của Apple. Nếu bạn tải bằng trình duyệt và bị macOS chặn, chạy `xattr -d com.apple.quarantine featherdroid` trước khi cài.

## Máy cần có gì

| Linux | macOS |
| --- | --- |
| Kernel x86_64 có module `binder_linux` | Chip Apple |
| Docker | [Lima](https://lima-vm.io) |
| adb | adb |
| scrcpy 1.25 trở lên, để nhìn thấy màn hình | scrcpy, để nhìn thấy màn hình |

[Hướng dẫn cài đặt](../../../docs/vi/install.md) có đủ lệnh, kèm cách build từ mã nguồn và gỡ bỏ.

## Mac chip Intel và Windows

Chưa có file tải cho Mac chip Intel. Bạn có thể [tự build từ mã nguồn](../../../docs/vi/install.md#tự-build-từ-mã-nguồn), nhưng chưa ai chạy featherdroid trên máy đó. Không hỗ trợ Windows.
