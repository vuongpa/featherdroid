# Cài featherdroid

Trang này hướng dẫn cài featherdroid trên Linux x86_64. Máy Mac thì đi theo [đường macOS đang thử nghiệm](macos.md). Windows chưa được hỗ trợ.

Đây là tài liệu của nhánh `macos`. Bản phát hành được build từ `main` và chỉ có engine redroid. Muốn có engine emulator thì [tự build từ mã nguồn](#tự-build-từ-mã-nguồn).

## Cần có gì

- Linux x86_64 có module kernel `binder_linux`
- Docker
- adb
- scrcpy 1.25 trở lên, để nhìn thấy màn hình

Trên Ubuntu, cài ba chương trình rồi thêm tài khoản của bạn vào nhóm `docker`:

```bash
sudo apt install docker.io adb scrcpy
sudo usermod -aG docker $USER
```

Đăng xuất rồi đăng nhập lại thì nhóm mới có hiệu lực. Lưu ý là ai thuộc nhóm `docker` đều có thể lấy được quyền root trên máy.

## Cài bản phát hành mới nhất

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

[Script cài đặt](../../scripts/install.sh) tải bản mới nhất, kiểm tra mã SHA-256 rồi chép chương trình vào `~/.local/bin/featherdroid`. Script không dùng `sudo`. Nếu nó nhắc, hãy thêm `~/.local/bin` vào `PATH`.

## Cài thủ công

Chạy các lệnh sau trong một thư mục trống:

```bash
curl -fLO https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz
curl -fLO https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz.sha256
sha256sum -c featherdroid-linux-x86_64.tar.gz.sha256
tar -xzf featherdroid-linux-x86_64.tar.gz
install -Dm755 featherdroid ~/.local/bin/featherdroid
```

Trong gói có một file chạy được liên kết tĩnh và file giấy phép.

## Tự build từ mã nguồn

Cần Rust 1.85 trở lên.

```bash
cargo install --git https://github.com/vuongpa/featherdroid --branch macos
```

Muốn build loại file tĩnh giống bản phát hành thì clone nhánh `macos` về rồi chạy:

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
install -Dm755 target/x86_64-unknown-linux-musl/release/featherdroid ~/.local/bin/featherdroid
```

## Gỡ bỏ

Lệnh thứ hai xoá hẳn ứng dụng và dữ liệu Android của bạn, không lấy lại được.

```bash
featherdroid down
docker volume rm featherdroid-data
docker rmi redroid/redroid:12.0.0_64only-latest
sudo rm -f /etc/modules-load.d/featherdroid.conf /etc/modprobe.d/featherdroid.conf
rm ~/.local/bin/featherdroid
```

Tiếp theo: [khởi động Android lần đầu](getting-started.md).
