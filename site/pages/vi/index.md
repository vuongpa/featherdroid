# Android cho máy Linux yếu và để kiểm thử trên Mac

featherdroid là một lệnh nhỏ, chạy Android trong container [redroid](https://github.com/remote-android/redroid-doc) và hiện màn hình ra một cửa sổ. Dùng để chạy và thử ứng dụng Android ở những chỗ Android Emulator quá nặng. Trên Linux không cần máy ảo, không cần VT-x. Trên macOS, cùng container đó chạy trong một máy ảo nhỏ của [Lima](https://lima-vm.io).

<div class="download">
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/Featherdroid-macos-arm64.zip">Tải app Mac {{version}}</a>
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz">Tải {{version}} cho Linux x86_64</a>
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz">Dòng lệnh cho Mac</a>
<p>App Mac dành cho chip Apple, để chơi game. Bản dòng lệnh cho Linux khoảng 500 KB. Hai bản Mac tải về đều chưa được chạy thử trên máy Mac. <a href="download.md">Mã kiểm tra và các cách cài khác</a></p>
</div>

## Chơi game trên Mac

Tải app, kéo **Featherdroid** vào **Applications** rồi mở. App hỏi bạn có đồng ý giấy phép của Google không, tải Android có Google Play rồi mở màn hình game. Không cần Java, Homebrew hay terminal. Lần đầu macOS bắt bạn cho phép app một lần: [hướng dẫn macOS](../../../docs/vi/macos.md#lần-đầu-macos-sẽ-chặn) chỉ cách làm.

## Chạy Android

Trước hết cài những thứ featherdroid cần điều khiển. Trên Ubuntu:

```bash
sudo apt install docker.io adb scrcpy
sudo usermod -aG docker $USER
```

Đăng xuất rồi đăng nhập lại. Trên máy Mac:

```bash
brew install lima android-platform-tools scrcpy
```

Sau đó cài featherdroid, hệ nào cũng dùng lệnh này:

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

Ba lệnh là có Android chạy:

```bash
featherdroid setup
featherdroid up
featherdroid screen
```

| Lệnh | Chuyện gì xảy ra |
| --- | --- |
| `setup` | Linux: nạp module kernel `binder_linux` bằng `sudo`. macOS: tạo máy ảo và tải Android. Mỗi máy một lần |
| `up` | Khởi động Android. Trên Linux lần đầu còn tải image (646 MB) |
| `screen` | Mở Android trong một cửa sổ. Bấm chuột là chạm |

[Hướng dẫn bắt đầu](../../../docs/vi/getting-started.md) đi qua từng bước, cài thử một file APK rồi tắt Android.

## Trông nó thế nào

<p class="caption">featherdroid help, trên Linux</p>

```text
Usage: featherdroid <command>

  doctor                 check whether this machine is ready
  setup                  load the binder module (needs sudo)
  up [--tier test|lite|standard|full] [--image <image>] [--port <port>]
                         start Android
  screen                 open the Android screen with scrcpy
  install <apk>          install an APK file
  status                 show the current state
  down                   shut Android down and keep its data
  help                   show this help

Add --game to a command to use the Android Emulator, with Google Play and
hardware graphics: a 640x360 screen, or up to 1920x1080, for one landscape game.
  up --game [--memory <MB>]     2048 MB unless you say otherwise
```

<p class="caption">featherdroid doctor, trên máy Linux còn thiếu bước setup và scrcpy</p>

```text
[ok]      docker: server 29.10.1
[error]   binder: the kernel has not loaded binder
          Fix: featherdroid setup
[ok]      adb: Android Debug Bridge version 1.0.41
[missing] scrcpy: not installed
          Fix: sudo apt install scrcpy
This machine is not ready. Fix the [error] items above.
```

## Số đo trên một máy Linux yếu

Máy ảo Ubuntu 24.04, 2 nhân Xeon, 4 GB RAM, SSD, không GPU, tier `lite`, redroid Android 12 bản 64-bit:

| Đo cái gì | Kết quả |
| --- | --- |
| Khởi động lần đầu (image đã tải sẵn) | 13,7 giây |
| Những lần sau | 7,1 đến 10,0 giây |
| RAM của container | 520 MiB đến 1,02 GiB trên giới hạn 2 GiB |
| scrcpy 1.25 | khoảng 170 MB RSS |

Máy CPU cũ hơn hoặc dùng ổ cứng quay sẽ chậm hơn.

## Số đo trên Mac

Apple M4 (10 nhân, 16 GB RAM), macOS 15.8.3, tier `test`, đang mở F-Droid, build từ mã nguồn. Trung vị của 5 lần chạy, đặt cạnh Android Emulator (ATD API 31, không cửa sổ):

| Đo cái gì | featherdroid | Android Emulator |
| --- | --- | --- |
| Bộ nhớ của tiến trình máy ảo | 777 MB | 2415 MB |
| Các tiến trình phụ, resident | 35 MB | 20 MB |
| CPU lúc rảnh, phần trăm một nhân | 1,6 | 3,6 |
| Giây CPU từ lúc bật đến 45 giây sau khi mở ứng dụng | 16,4 | 12,6 |
| Khởi động nguội | 13,3 giây | 9,9 giây |

featherdroid tốn khoảng một phần ba bộ nhớ. Đổi lại nó khởi động chậm hơn và tốn nhiều CPU hơn lúc bật. Khoảng dao động xem ở [hướng dẫn macOS](../../../docs/vi/macos.md).

## Nên biết trước khi cài

- Image mặc định chỉ có 64-bit. File APK chỉ chứa thư viện 32-bit sẽ không cài được.
- redroid không có Google Play. Ứng dụng kiểm Play Integrity và game có chống gian lận thường không chạy được ở đó.
- Trên macOS, mọi thứ đều vẽ bằng CPU.
- Chưa có file tải cho Mac chip Intel, và không hỗ trợ Windows.
- Muốn chơi game màn hình ngang thì thêm `--game`: lệnh này chạy Android Emulator có Google Play. Trên Mac thì tải app. Xem [hướng dẫn macOS](../../../docs/vi/macos.md#chơi-game-màn-hình-ngang).

> **Bảo mật.** Container chạy với `--privileged`, gần như là giao quyền root trên máy đang chạy nó. Trên macOS máy đó là máy ảo, không chia sẻ thư mục nào với Mac của bạn. ADB chỉ nghe ở `127.0.0.1`. Đừng mở nó ra mạng, và đừng cài file APK bạn không tin tưởng.
