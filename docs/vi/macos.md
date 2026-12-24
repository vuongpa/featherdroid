# macOS (thử nghiệm)

> **Đường này chưa từng chạy trên máy Mac thật.** Nó mới được kiểm bằng unit test với công cụ giả và kiểm tra kiểu cho Apple Silicon. Hãy chuẩn bị tinh thần gặp lỗi, và [báo lại giúp](https://github.com/vuongpa/featherdroid/issues).

Mã nằm ở [nhánh `macos`](https://github.com/vuongpa/featherdroid/tree/macos). Bản phát hành không có phần này, nên bạn phải tự build bằng cargo.

redroid cần kernel Linux. Trên Mac, featherdroid điều khiển Android Emulator chính thức với image Android 11 có Google Play. Mục tiêu là chơi được game mobile màn hình ngang mà tốn ít RAM và CPU nhất có thể.

## Cài đặt

Cài [Homebrew](https://brew.sh) và [Rust](https://rustup.rs), rồi chạy:

```bash
brew install --cask android-commandlinetools temurin
cargo install --git https://github.com/vuongpa/featherdroid --branch macos
```

featherdroid tìm Android SDK ở `$ANDROID_HOME`, sau đó tới `/opt/homebrew/share/android-commandlinetools`, `~/Library/Android/sdk` và `~/Android/Sdk`. Máy Mac chip Intel thì Homebrew cài vào `/usr/local`, không nằm trong danh sách đó. Hãy đặt `ANDROID_HOME` trước khi làm tiếp:

```bash
export ANDROID_HOME=/usr/local/share/android-commandlinetools
```

## Chuẩn bị và khởi động

```bash
featherdroid setup
featherdroid up
```

`setup` tải emulator và image Android, vài GB, rồi tạo một máy ảo tên `featherdroid`. Khi nó hỏi giấy phép thì bấm đồng ý.

`up` mở màn hình ngang 640x360, 30 khung hình mỗi giây, 2048 MB RAM và 2 đến 4 nhân. Không có âm thanh, camera, GPS, cảm biến chuyển động hay SIM. `up` tắt hiệu ứng chuyển động và tắt những ứng dụng mà game không cần, ví dụ YouTube, Maps, Photos, Gmail. Play Store, dịch vụ Play, Chrome, bàn phím và màn hình chính vẫn giữ.

Muốn mở Android từ Finder thì tạo một ứng dụng:

```bash
featherdroid app
```

`app` tạo `~/Applications/Featherdroid.app`, mở lên là chạy `featherdroid up`. Log ghi vào `~/.local/share/featherdroid/launcher.log`. Nếu bạn chuyển file `featherdroid` đi chỗ khác thì chạy lại `featherdroid app`. Ứng dụng này không đọc được biến môi trường trong shell của bạn, chẳng hạn `ANDROID_HOME`.

## Cài game

> **Đọc luật của game trước.** Có game không chạy trên emulator, có game hạn chế hoặc phạt tài khoản chơi trên emulator. featherdroid không giấu chuyện đang chạy emulator và không giả mạo thiết bị.

1. Chạy `featherdroid up` và chờ cửa sổ emulator hiện ra.
2. Mở **Play Store** trong cửa sổ đó và đăng nhập tài khoản Google.
3. Tìm game rồi bấm **Cài đặt**.
4. Mở game từ danh sách ứng dụng. Bấm chuột là chạm vào màn hình.

## Game tự thoát hoặc không tải được

Cho Android thêm RAM:

```bash
featherdroid down
featherdroid up --memory 3072
```

Ứng dụng do `featherdroid app` tạo ra thì luôn dùng mức mặc định 2048 MB.

## Màn hình bị nhoè

Màn Retina phóng to khung hình nhỏ cho vừa cửa sổ. Muốn nét hơn ở màn hình dọc thì chạy `featherdroid down`, rồi `featherdroid up --tier standard`.

## Tắt và xoá

`featherdroid down` tắt Android và lưu snapshot, nên lần `up` sau nhanh hơn.

Muốn xoá hẳn ứng dụng và dữ liệu Android:

```bash
featherdroid down
avdmanager delete avd --name featherdroid
```

## Chạy thử trên Linux

Engine emulator cũng chạy được trên Linux, thêm `--engine emulator` vào mỗi lệnh. Máy cần hỗ trợ ảo hoá phần cứng và có Android command-line tools ở `~/Android/Sdk/cmdline-tools/latest`, hoặc ở chỗ `ANDROID_HOME` trỏ tới.

## Số đo

Chưa có số nào đo trên Mac. Các số dưới đây đo trên một máy Linux 36 luồng, chạy cùng tier `game`, không mở cửa sổ và vẽ bằng phần mềm. Mỗi số là trung bình của hai lần chạy.

| Đo cái gì | Kết quả |
| --- | --- |
| Khởi động nguội | 40 giây |
| Lần khởi động sau từ snapshot | 5 giây |
| RAM máy chủ mà emulator dùng | 3,1 GB |
| CPU máy chủ khi đang cuộn màn hình | 1,5 nhân |
