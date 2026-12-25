# macOS

Muốn chơi game thì tải app: xem [chơi game màn hình ngang](#chơi-game-màn-hình-ngang). Phần còn lại của trang này nói về việc kiểm thử ứng dụng Android bằng dòng lệnh.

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

Featherdroid.app dùng Android Emulator thay cho redroid. Bản này có Google Play và đồ hoạ phần cứng. Màn hình 640x360, 30 khung hình mỗi giây, trừ khi bạn đổi trong [Cài đặt](#cài-đặt-trong-cửa-sổ-game). Không có tiếng. Cần máy Mac chip Apple chạy macOS 12 trở lên. Không cần Java, Homebrew hay terminal.

> **Đọc luật của game trước.** Có game không chạy trên emulator, có game hạn chế hoặc phạt tài khoản chơi trên emulator. featherdroid không giấu việc đang dùng emulator và không giả thiết bị.

### Cài app

1. Tải [Featherdroid-macos-arm64.zip](https://github.com/vuongpa/featherdroid/releases/latest/download/Featherdroid-macos-arm64.zip). Safari tự giải nén. Dùng trình duyệt khác thì bấm đúp vào file zip.
2. Kéo **Featherdroid** vào **Applications**.
3. Mở lên.

### Lần đầu macOS sẽ chặn

App chỉ được ký ad hoc, không có chứng chỉ Developer ID của Apple và chưa được Apple công chứng (notarize). Vì vậy macOS không cho mở bản tải về và báo là Apple không xác minh được. Mỗi bản tải mới chỉ cần cho phép một lần:

- macOS 15 trở lên: bấm **Done**, mở **System Settings**, vào **Privacy & Security**, kéo xuống, bấm **Open Anyway** ở dòng Featherdroid rồi xác nhận.
- macOS 14 trở về trước: giữ Control rồi bấm vào app, chọn **Open**, rồi **Open** lần nữa.

### Lần chạy đầu

1. Một hộp thoại hỏi bạn có đồng ý hai giấy phép của Google không. **Read licenses** mở nội dung. **Accept** bắt đầu tải. **Quit** thì không tải gì.
2. Một cửa sổ hiện tiến độ tải: khoảng 1,7 GB từ Google, có đối chiếu checksum của Google. Đóng cửa sổ là huỷ. Mở lại Featherdroid thì tải tiếp từ chỗ dừng.
3. Android khởi động trong cửa sổ Featherdroid. Đăng nhập **Play Store**, cài game rồi mở. Bấm chuột là chạm.

Sau lần chạy đầu máy cần khoảng 7 GB đĩa, cài thêm gì thì tăng thêm.

Những lần sau mở là vào thẳng. Đóng cửa sổ hoặc bấm Command-Q là tắt Android. Ứng dụng và tài khoản Google vẫn nằm trong máy ảo, `~/.android/avd/featherdroid.avd`.

Nếu máy đã có Android SDK đủ emulator, platform tools và image Android 11 có Google Play, ví dụ cài bằng Homebrew, featherdroid dùng luôn và không tải gì. Nếu chưa có thì nó để SDK riêng ở `~/.local/share/featherdroid/sdk`.

Có lỗi thì một hộp thoại cho biết lý do. Toàn bộ log ở `~/.local/share/featherdroid/launcher.log`.

### Cửa sổ game

Cửa sổ chỉ hiện Android, không có thanh công cụ bên hông của emulator. Kéo giãn thì vẫn giữ đúng tỉ lệ màn hình game, và lần sau mở lại đúng kích thước, vị trí bạn để.

| Muốn | Làm |
| --- | --- |
| Chạm hoặc vuốt | Bấm hoặc kéo chuột |
| Cuộn | Con lăn chuột hoặc hai ngón trên trackpad |
| Quay lại | Nút quay lại trên thanh tiêu đề, hoặc phím Esc |
| Màn hình chính, ứng dụng gần đây | Các nút trên thanh tiêu đề |
| Lưu ảnh chụp màn hình ra Desktop | Nút máy ảnh |
| Toàn màn hình | Nút mũi tên, hoặc Control-Command-F |
| Gõ và dán | Bàn phím, và Command-V |
| Mở cài đặt | Nút bánh răng, hoặc Command-dấu phẩy |

Khi toàn màn hình, đưa con trỏ lên mép trên để hiện các nút. Lần đầu lưu ảnh, macOS có thể hỏi bạn có cho Featherdroid dùng thư mục Desktop không.

Bàn phím máy chỉ gửi được chữ Latin không dấu, số và dấu câu. Ký tự khác thì bấm trên bàn phím ảo của Android.

Nếu bạn từng tạo app bằng `featherdroid app` ở bản 0.2, hãy xoá `~/Applications/Featherdroid.app`. Bản tải về thay cho lệnh đó.

### Cài đặt trong cửa sổ game

| Cài đặt | Lựa chọn | Mặc định |
| --- | --- | --- |
| Con trỏ chuột trên màn hình game | White Hand (bàn tay trắng), Open Hand (bàn tay xoè), Arrow (mũi tên), Crosshair (chữ thập), Touch Dot (chấm chạm) | White Hand |
| Độ phân giải (Resolution) | 640x360, 960x540, 1280x720, 1600x900, 1920x1080 | 640x360 |
| Số khung hình (Frame rate) | 30 fps, 60 fps | 30 fps |
| Đồ hoạ (Graphics) | GPU, Software | GPU |

Con trỏ đổi ngay. Ba mục còn lại có hiệu lực khi bấm **Apply and Restart**: Android tắt rồi bật lại, ứng dụng và tài khoản Google vẫn còn. Độ phân giải cao thì nét hơn, 60 fps thì mượt hơn, và cả hai đều làm máy phải làm việc nhiều hơn. Chữ và nút giữ nguyên cỡ ở mọi độ phân giải.

Dòng **Android is using** cho biết Android đang vẽ bằng gì. Chọn **GPU** thì nó phải ghi tên chip đồ hoạ của máy Mac. Nếu ghi SwiftShader tức là CPU đang vẽ.

Nếu đổi cài đặt xong mà Android không khởi động nổi, featherdroid đưa ba mục đó về mặc định và báo cho bạn. Mở lại là được. Lúc Android còn đang khởi động bạn cũng mở cài đặt và đổi được. Cài đặt lưu ở `~/.local/share/featherdroid/settings`.

### Thêm RAM

App cho Android 2048 MB. Game tự thoát hoặc không tải được thì thoát Featherdroid rồi mở lại từ terminal với nhiều RAM hơn. Thiết lập này giữ đến khi bạn thoát:

```bash
/Applications/Featherdroid.app/Contents/MacOS/featherdroid launch --memory 3072
```

### Dùng terminal

Chương trình dòng lệnh làm được y như app, hỏi giấy phép bằng câu `y/N`, và hiện Android trong cửa sổ của emulator. Chạy được cả trên Linux x86_64.

```bash
featherdroid setup --game
featherdroid up --game
featherdroid down --game
```

`up --game` cũng dùng độ phân giải, số khung hình và đồ hoạ đã lưu. Trên Linux, **GPU** nghĩa là để emulator tự chọn.

Trên Linux x86_64, vẽ bằng CPU và không mở cửa sổ, bật từ đầu mất 40 giây và emulator dùng 3,1 GB RAM.

### Đã thử tới đâu

`up --game` đã chạy được game trên máy Mac chip Apple, với SDK cài bằng Homebrew, và app đã tự cài đặt rồi khởi động được Android trên máy đó.

Cửa sổ cài đặt và năm kiểu con trỏ đã được chạy thử trên một máy Mac Intel, dùng ảnh thử thay cho Android. Việc đổi độ phân giải, số khung hình và đồ hoạ trên một máy ảo có sẵn được kiểm trên Linux x86_64 với image Android 16. Phần cài đặt chưa được thử trên chip Apple.

Cửa sổ game chưa được thử trên chip Apple. Nó đã được chạy thử trên một máy Mac Intel vẽ đồ hoạ bằng CPU: Android khởi động trong cửa sổ, bấm chuột, cuộn, gõ phím, các nút trên thanh tiêu đề, chụp màn hình, toàn màn hình, đóng và mở lại đều chạy. Phần dán đoạn chữ dài được kiểm trên emulator thật ở Linux x86_64.

`up --game` tắt hiệu ứng chuyển động và tắt những thứ game không cần, trong đó có YouTube, Maps, Photos, Gmail, Meet, Android Auto, Bluetooth, in ấn và giọng đọc. Play Store, Play services, Chrome, bàn phím và màn hình chính vẫn giữ.

### Gỡ app

Lệnh này xoá hẳn game và tài khoản Google trong máy ảo. Kéo Featherdroid khỏi Applications vào thùng rác, rồi chạy:

```bash
rm -rf ~/.local/share/featherdroid ~/.android/avd/featherdroid.avd ~/.android/avd/featherdroid.ini
```
