# macOS

Trên máy Mac, featherdroid chạy redroid bên trong một máy ảo nhỏ của [Lima](https://lima-vm.io). redroid là container nên cần kernel Linux, và máy ảo lo phần đó. Máy ảo chạy Ubuntu 24.04 với Docker, module `binder_linux` và swap nén. Nó không chia sẻ thư mục nào với máy Mac của bạn.

featherdroid đã được đo trên Apple M4, macOS 15.8.3, Lima 2.3.1. Các lần đo đó dùng bản build từ mã nguồn. Chưa ai chạy thử bản macOS tải về với Android, và chưa ai chạy featherdroid trên máy Mac chip Intel.

## Cài đặt

```bash
brew install lima android-platform-tools scrcpy
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

Cách cài thủ công xem ở [cài featherdroid](install.md).

## Chạy Android

```bash
featherdroid setup
featherdroid up --tier test
featherdroid install app.apk
adb -s 127.0.0.1:5599 shell am start -n <package>/<activity>
featherdroid down
```

`setup` tạo máy ảo và tải image Android. Lần `setup` đầu mất 203 giây trên đường truyền nhanh, và máy ảo chiếm 4,9 GB đĩa.

`monkey` không mở được ứng dụng trên redroid, hãy dùng `am start`. Muốn nhìn màn hình thì chạy `featherdroid screen`.

`down` tắt máy ảo nên RAM được trả lại. Dữ liệu Android vẫn nằm trên đĩa của máy ảo.

## RAM và tier

Tier quyết định cỡ máy ảo. Nếu không truyền `--tier`, máy Mac từ 12 GB RAM trở lên sẽ nhận `full`, nên khi kiểm thử hãy truyền `--tier test`. Ứng dụng bị giết vì thiếu RAM thì chuyển sang `--tier lite`. Tier mới có hiệu lực sau khi `featherdroid down`.

| Tier | RAM máy ảo | CPU máy ảo |
| --- | --- | --- |
| `test` | 768 MiB | 1 |
| `lite` | 1 GiB | tối đa 4 |
| `standard` | 3 GiB | tối đa 4 |
| `full` | 4 GiB | tối đa 4 |

Một app mua bán viết bằng React Native đã được đo ở màn hình của `lite` (540x960) trong lúc cuộn trang chủ. Trung vị của 3 lần chạy trên Apple M4:

| RAM máy ảo | RAM thực chiếm | Thời gian bị khựng vì thiếu RAM | Tiến trình nền bị giết |
| --- | --- | --- | --- |
| 768 MiB | 777 MB | 4,2% | 1 hoặc 2 |
| 1 GiB | 1033 MB | 1,2% | 0 |
| 1,5 GiB | 1538 MB | 0,1% | 0 |

App không bị tắt trong lần chạy nào. Các màn nặng hơn chưa được đo. App của bạn cần nhiều RAM hơn thì dùng `--tier standard`.

Máy ảo cũng tắt các dịch vụ Ubuntu không dùng tới, như multipath, modem, ổ đĩa và tự cập nhật.

## Ứng dụng hệ thống bị tắt

Để đỡ tốn RAM, `up` tắt các ứng dụng hệ thống mà kiểm thử ít khi cần, trong đó có Bluetooth, điện thoại, in ấn, lịch, danh bạ, đồng hồ, camera, thư viện ảnh, nhạc và sao lưu. Chúng bị tắt luôn trong volume dữ liệu đó. Muốn bật lại cái nào thì chạy:

```bash
adb -s 127.0.0.1:5599 shell pm enable <package>
```

## Đồ hoạ

Mọi thứ đều vẽ bằng CPU. Game cần chip đồ hoạ sẽ chạy chậm hoặc không chạy.

## Số đo

Apple M4 (10 nhân, 16 GB RAM), macOS 15.8.3, Lima 2.3.1, tier `test`, đang mở F-Droid, build từ mã nguồn. Mỗi số là trung vị của 5 lần chạy, kèm khoảng dao động. Cột cuối là Android Emulator (ATD API 31, không cửa sổ) mà featherdroid dùng trước đây, đo xen kẽ từng lần.

| Đo cái gì | redroid trong Lima | Android Emulator |
| --- | --- | --- |
| Bộ nhớ của tiến trình máy ảo (`top`) | 777 MB (776 đến 778) | 2415 MB (2411 đến 2795) |
| Các tiến trình phụ, resident | 35 MB (32 đến 74) | 20 MB (12 đến 26) |
| CPU lúc rảnh, phần trăm một nhân | 1,6 (1,0 đến 2,9) | 3,6 (3,2 đến 4,2) |
| Giây CPU từ lúc bật đến 45 giây sau khi mở ứng dụng | 16,4 (14,9 đến 33,5) | 12,6 (12,1 đến 27,5) |
| `up` nguội, thời gian thực | 13,3 giây (13,0 đến 41,5) | 9,9 giây (8,9 đến 19,1) |
| Màn hình | 270x480, 120 dpi | 270x480, 120 dpi |

Máy ảo redroid tốn khoảng một phần ba bộ nhớ và lúc rảnh ăn CPU ít hơn. Đổi lại nó khởi động chậm hơn và tốn nhiều CPU hơn lúc bật.

## Xoá

Lệnh này xoá hẳn ứng dụng và dữ liệu Android của bạn.

```bash
featherdroid down
limactl delete featherdroid
```

## Chơi game màn hình ngang

`--game` dùng Android Emulator thay cho redroid. Bản này có Google Play và đồ hoạ phần cứng, màn hình 640x360, tối đa 30 khung hình mỗi giây, không có tiếng. Có trong bản phát hành từ 0.2.0. Chưa được thử trên máy Mac và chưa thử game nào.

> **Đọc luật của game trước.** Có game không chạy trên emulator, có game hạn chế hoặc phạt tài khoản chơi trên emulator. featherdroid không giấu việc đang dùng emulator và không giả thiết bị.

```bash
brew install --cask android-commandlinetools temurin
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
featherdroid setup --game
featherdroid up --game
```

`setup --game` tải emulator và image Android 11 có Google Play, vài GB. Được hỏi thì đồng ý giấy phép. Sau đó đăng nhập **Play Store** ngay trong cửa sổ emulator, cài game rồi mở. Bấm chuột là chạm.

`featherdroid app` tạo `~/Applications/Featherdroid.app`, mở lên là vào màn chơi game. Log nằm ở `~/.local/share/featherdroid/launcher.log`.

`featherdroid down --game` tắt máy và giữ dữ liệu.

Game tự thoát hoặc không tải được thì cho Android thêm RAM:

```bash
featherdroid down --game
featherdroid up --game --memory 3072
```

App tạo bởi `featherdroid app` luôn dùng 2048 MB.

`up --game` tắt hiệu ứng chuyển động và tắt những thứ game không cần, trong đó có YouTube, Maps, Photos, Gmail, Meet, Android Auto, Bluetooth, in ấn và giọng đọc. Play Store, Play services, Chrome, bàn phím và màn hình chính vẫn giữ.

Lệnh này chạy được cả trên Linux x86_64. Ở đó, vẽ bằng CPU và không mở cửa sổ, bật từ đầu mất 40 giây và emulator dùng 3,1 GB RAM.
