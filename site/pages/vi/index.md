# Chạy Android trên máy Linux yếu

featherdroid là một lệnh nhỏ, chạy Android trong container [redroid](https://github.com/remote-android/redroid-doc) và hiện màn hình ra một cửa sổ. Không cần máy ảo, không cần VT-x. Dùng để chạy và thử ứng dụng Android trên máy quá yếu so với Android Emulator.

<div class="download">
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz">Tải {{version}} cho Linux x86_64</a>
<p>Một file chạy tĩnh khoảng 500 KB. <a href="download.md">Mã kiểm tra và các cách cài khác</a></p>
</div>

## Chạy Android

Trước hết cài những thứ featherdroid cần điều khiển, trên Ubuntu:

```bash
sudo apt install docker.io adb scrcpy
sudo usermod -aG docker $USER
```

Đăng xuất rồi đăng nhập lại, sau đó cài featherdroid:

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

Rồi ba lệnh là có Android chạy:

```bash
featherdroid setup
featherdroid up
featherdroid screen
```

| Lệnh | Chuyện gì xảy ra |
| --- | --- |
| `setup` | Nạp module kernel `binder_linux` bằng `sudo`. Mỗi máy một lần |
| `up` | Lần đầu tải image (646 MB), sau đó khởi động Android |
| `screen` | Mở Android trong một cửa sổ. Bấm chuột là chạm |

[Hướng dẫn bắt đầu](../../../docs/vi/getting-started.md) đi qua từng bước, cài thử một file APK rồi tắt Android.

## Trông nó thế nào

<p class="caption">featherdroid help</p>

```text
Usage: featherdroid <command> [--engine redroid|emulator]

  doctor                 check whether this machine is ready
  setup                  prepare this machine
                         (redroid: load binder with sudo, emulator: download Android)
  up [--tier test|lite|standard|full|game] [--memory <MB>]
     [--image <image>] [--port <port>]     redroid only
     [--headless]                          emulator only
                         start Android
  screen                 open the Android screen
  install <apk>          install an APK file
  status                 show the current state
  down                   shut Android down and keep its data
  app                    create a macOS app in ~/Applications that runs up
  help                   show this help

The engine is emulator on macOS and redroid on Linux unless --engine says otherwise.
```

<p class="caption">featherdroid doctor, trên máy còn thiếu bước setup và scrcpy</p>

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

## Số đo trên một máy yếu

Máy ảo Ubuntu 24.04, 2 nhân Xeon, 4 GB RAM, SSD, không GPU, tier `lite`, redroid Android 12 bản 64-bit:

| Đo cái gì | Kết quả |
| --- | --- |
| Khởi động lần đầu (image đã tải sẵn) | 13,7 giây |
| Những lần sau | 7,1 đến 10,0 giây |
| RAM của container | 520 MiB đến 1,02 GiB trên giới hạn 2 GiB |
| scrcpy 1.25 | khoảng 170 MB RSS |

Máy CPU cũ hơn hoặc dùng ổ cứng quay sẽ chậm hơn.

## Nên biết trước khi cài

- Image mặc định chỉ có 64-bit. File APK chỉ chứa thư viện 32-bit sẽ không cài được.
- Không có Google Play. Ứng dụng kiểm Play Integrity và game có chống gian lận thường không chạy được.
- Chưa hỗ trợ Windows. [Bản macOS](../../../docs/vi/macos.md) đang thử nghiệm và chưa từng chạy trên máy Mac thật.

> **Bảo mật.** Container chạy với `--privileged`, gần như là giao quyền root trên máy cho nó. ADB chỉ nghe ở `127.0.0.1`. Đừng mở nó ra mạng, và đừng cài file APK bạn không tin tưởng.
