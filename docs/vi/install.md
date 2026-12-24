# Cài featherdroid

featherdroid chạy trên Linux x86_64 và macOS. Windows không được hỗ trợ.

Chỉ muốn chơi game trên máy Mac chip Apple thì không cần làm gì trong trang này. Tải [app](macos.md#chơi-game-màn-hình-ngang).

## Cần có gì

Trên Linux:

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

Trên máy Mac chip Apple, cài Lima, adb và scrcpy bằng [Homebrew](https://brew.sh):

```bash
brew install lima android-platform-tools scrcpy
```

## Cài bản phát hành mới nhất

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

[Script cài đặt](../../scripts/install.sh) chọn đúng file cho máy của bạn, kiểm tra mã SHA-256 rồi chép chương trình vào `~/.local/bin/featherdroid`. Script không dùng `sudo`. Nếu nó nhắc, hãy thêm `~/.local/bin` vào `PATH`.

Máy Mac chip Intel chưa có bản phát hành, bạn phải [tự build từ mã nguồn](#tự-build-từ-mã-nguồn).

## Cài thủ công

Trên Linux, chạy các lệnh sau trong một thư mục trống:

```bash
curl -fLO https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz
curl -fLO https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz.sha256
sha256sum -c featherdroid-linux-x86_64.tar.gz.sha256
tar -xzf featherdroid-linux-x86_64.tar.gz
install -Dm755 featherdroid ~/.local/bin/featherdroid
```

Trên máy Mac chip Apple:

```bash
curl -fLO https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz
curl -fLO https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz.sha256
shasum -a 256 -c featherdroid-macos-arm64.tar.gz.sha256
tar -xzf featherdroid-macos-arm64.tar.gz
mkdir -p ~/.local/bin
install -m755 featherdroid ~/.local/bin/featherdroid
```

Trong mỗi gói có file chạy và file giấy phép. Chưa ai chạy thử bản macOS tải về với Android. Bản macOS không được ký bằng chứng chỉ nhà phát triển của Apple. Nếu bạn tải bằng trình duyệt và bị macOS chặn, chạy `xattr -d com.apple.quarantine featherdroid` trước khi cài.

## Tự build từ mã nguồn

Cần Rust 1.85 trở lên. Lệnh này dùng được trên cả Linux và macOS:

```bash
cargo install --git https://github.com/vuongpa/featherdroid
```

Muốn build đúng loại file tĩnh cho Linux như trong bản phát hành thì clone về rồi chạy:

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
install -Dm755 target/x86_64-unknown-linux-musl/release/featherdroid ~/.local/bin/featherdroid
```

Muốn build Featherdroid.app và gói dòng lệnh cho macOS thì chạy lệnh dưới trong bản clone. File nằm ở `dist/`. Trên Linux x86_64 lệnh này biên dịch chéo, cần [Zig](https://ziglang.org) và [rcodesign](https://github.com/indygreg/apple-platform-rs).

```bash
rustup target add aarch64-apple-darwin
sh scripts/package.sh macos
```

## Gỡ bỏ

Các lệnh dưới đây xoá hẳn ứng dụng và dữ liệu Android của bạn, không lấy lại được.

Trên Linux:

```bash
featherdroid down
docker volume rm featherdroid-data
docker rmi redroid/redroid:12.0.0_64only-latest
sudo rm -f /etc/modules-load.d/featherdroid.conf /etc/modprobe.d/featherdroid.conf
rm ~/.local/bin/featherdroid
```

Trên macOS:

```bash
featherdroid down
limactl delete featherdroid
rm ~/.local/bin/featherdroid
```

Tiếp theo: [khởi động Android lần đầu](getting-started.md).
