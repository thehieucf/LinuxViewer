# LinuxViewer

Ứng dụng Linux tương thích **UltraViewer**, do **thehieucf** port từ [MacViewer](https://github.com/DeanOpen/MacViewer) (Swift/SwiftUI) sang Rust + GTK4/libadwaita.
Điều khiển máy tính khác, hoặc chia sẻ máy Linux này. Không dùng Wine, không chạy mã Windows.

> LinuxViewer là bản triển khai độc lập, không phải sản phẩm chính thức của UltraViewer.
> Chỉ kết nối tới máy tính bạn được phép truy cập.

<p align="center">
  <img src="docs/images/home.png" alt="Màn hình chính của LinuxViewer: kết nối đến máy khác và chia sẻ máy tính này" width="820">
</p>

## Cách dùng nhanh

1. **Điều khiển máy khác**: nhập *ID đối tác* và *Mật khẩu đối tác* mà máy kia (UltraViewer trên Windows hoặc
   LinuxViewer) đang hiển thị, rồi bấm **Kết nối đến máy khác**. Bật *Điều khiển* trên thanh công cụ của phiên
   để dùng bàn phím và chuột.
2. **Cho người khác điều khiển máy này**: bấm **Bắt đầu chia sẻ máy này**, gửi ID và mật khẩu hiện ra cho người kia.
   Mỗi yêu cầu kết nối đều phải được bạn chấp thuận; desktop sẽ hỏi chọn màn hình cần chia sẻ.
   Trong **Cài đặt → Chia sẻ máy tính này** có thể bật *Tự bắt đầu chia sẻ khi mở LinuxViewer* và chọn
   *Kết nối đến*: **Cho phép xem** hoặc **Cho phép điều khiển** để chấp nhận ngay, không hiện hộp thoại hỏi.
3. Lần đầu đăng ký, UltraViewer có thể hiện cửa sổ **Xác minh máy tính này** (captcha). Thường cửa sổ tự đóng
   sau vài giây. Nếu được hỏi, nhập mã trong ảnh rồi bấm Confirm.
4. Khi có phiên bản mới, một dải thông báo **Đã có LinuxViewer x.y.z** hiện trên màn hình chính (kèm thông báo
   của desktop). Bấm **Tải về** để mở trang phát hành.

## Cấu trúc

```
crates/ultraviewer-protocol/   Engine giao thức (port 1:1 từ UltraViewerProtocol của MacViewer)
  vendor/zstd, vendor/g722     Mã C đi kèm (Zstandard 1.5.7, WebRTC G.722)
  tests/codec.rs               41 test vector byte-level port từ bộ test Swift
  examples/                    loopback, host_demo, viewer_demo, tls_probe (kiểm thử qua relay thật)
crates/linuxviewer/            Ứng dụng GTK4 (giao diện, chụp màn hình, input, âm thanh)
packaging/                     .desktop, metainfo, udev rule, PKGBUILD, .spec, script build gói phát hành
install.sh                     Build + cài đặt / gỡ cài đặt
```

## Tải về

Bản cài sẵn ở trang [Releases](https://github.com/thehieucf/LinuxViewer/releases/latest):

| Distro | File | Cài đặt |
|---|---|---|
| Ubuntu 24.04+, Debian 13, Linux Mint 22… | `linuxviewer_<phiên bản>_amd64.deb` | `sudo apt install ./linuxviewer_*_amd64.deb` |
| Arch Linux, CachyOS, EndeavourOS | `linuxviewer-<phiên bản>-1-x86_64.pkg.tar.zst` | `sudo pacman -U linuxviewer-*-x86_64.pkg.tar.zst` |
| Fedora 43+, openSUSE Tumbleweed | `linuxviewer-<phiên bản>-1.x86_64.rpm` | `sudo dnf install ./linuxviewer-*.rpm` / `sudo zypper install --allow-unsigned-rpm ./linuxviewer-*.rpm` |
| Distro khác (x86_64, glibc ≥ 2.39, có PipeWire) | `LinuxViewer-<phiên bản>-x86_64.AppImage` | `chmod +x LinuxViewer-*.AppImage && ./LinuxViewer-*.AppImage` |

## Yêu cầu (build từ mã nguồn)

Rust ≥ 1.80, GTK ≥ 4.16, libadwaita ≥ 1.6 (hoặc GTK 4.14 / libadwaita 1.5 với `--no-default-features`), WebKitGTK 6.0, OpenSSL, libjpeg-turbo (turbojpeg), libpulse,
PipeWire, xdg-desktop-portal (+ backend của desktop), clang (bindgen cho PipeWire).
Tùy chọn: `ffmpeg` (quay video), một Secret Service như gnome-keyring/KWallet (lưu mật khẩu).

Arch: `sudo pacman -S gtk4 libadwaita webkitgtk-6.0 openssl libjpeg-turbo libpulse pipewire xdg-desktop-portal clang`
Debian/Ubuntu: `sudo apt install libgtk-4-dev libadwaita-1-dev libwebkitgtk-6.0-dev libssl-dev libturbojpeg0-dev libpulse-dev libpipewire-0.3-dev clang pkg-config`
Fedora: `sudo dnf install gtk4-devel libadwaita-devel webkitgtk6.0-devel openssl-devel turbojpeg-devel pulseaudio-libs-devel pipewire-devel clang`

## Build & chạy

```sh
git clone https://github.com/thehieucf/LinuxViewer.git && cd LinuxViewer
cargo test --workspace            # 55 test
cargo build --release
./target/release/linuxviewer
```

## Cài đặt

```sh
./install.sh                      # vào ~/.local (bin, menu ứng dụng, biểu tượng)
sudo ./install.sh --system        # vào /usr/local + udev rule cho /dev/uinput
./install.sh --uninstall          # gỡ (thêm --system nếu đã cài hệ thống)
cd packaging && makepkg -si       # Arch: tạo gói pacman từ thư mục mã nguồn này
```

Tạo gói phát hành: `packaging/release.sh [deb] [appimage] [arch] [rpm]` → `dist/`, mỗi gói build trong
container Docker của distro tương ứng (`packaging/docker/`). `.deb` và AppImage build trên Ubuntu 24.04 với
`--no-default-features` (API GTK 4.14 / libadwaita 1.5); các gói khác và bản build mặc định (GTK ≥ 4.16)
chỉ tải lên GPU phần màn hình thay đổi.

udev rule `60-linuxviewer-uinput.rules` cho phép người dùng đang đăng nhập tạo bàn phím/chuột ảo,
cần cho chế độ cho phép điều khiển trên compositor không có portal RemoteDesktop (Hyprland, sway).

## Tính năng

- **Kết nối**: ID + mật khẩu UltraViewer, relay TLS (OpenSSL, tự bổ sung chứng chỉ trung gian qua AIA),
  LAN direct, giải mã màn hình (zstd + từ điển, RGB555, JPEG atlas bằng TurboJPEG, tile cache, scroll),
  bàn phím/chuột (Super→Win), gõ tiếng Việt qua IME (fcitx5/ibus), nhiều màn hình, vừa cửa sổ/100%,
  chất lượng ảnh, hình nền, con trỏ từ xa, âm thanh máy tính (PulseAudio/PipeWire), chụp màn hình,
  trình chú thích ảnh chụp (chọn vùng, bút, khung chữ nhật, 3 màu, hoàn tác, sao chép/lưu PNG),
  quay video H.264 15 fps (cần `ffmpeg`), chat, clipboard hai chiều, lưu mật khẩu trong keyring (Secret Service),
  Ctrl-Alt-Del / khóa / khởi động lại, đổi chiều điều khiển.
- **Chia sẻ**: chụp màn hình qua portal ScreenCast + PipeWire (Wayland & X11), điều khiển qua portal
  RemoteDesktop, **uinput** (Hyprland/sway — cần quyền ghi `/dev/uinput`, ví dụ thuộc nhóm `input`) hoặc XTest (X11);
  chấp thuận từng kết nối, chỉ xem/cho phép điều khiển, chat, clipboard.
- Giao diện Tiếng Việt / English (Cài đặt → Ngôn ngữ; mặc định theo `LC_MESSAGES`).
- **Thông báo cập nhật**: hỏi GitHub Releases khi mở ứng dụng và mỗi 12 giờ; có bản mới thì hiện dải thông báo và
  thông báo desktop (mỗi phiên bản một lần). Tắt ở Cài đặt → Cập nhật. Yêu cầu này chỉ gửi tới `api.github.com`
  tên và phiên bản ứng dụng, không gửi dữ liệu nào khác.

<p align="center">
  <img src="docs/images/settings.png" alt="Hộp thoại Cài đặt: ngôn ngữ, lịch sử, màn hình từ xa, kết nối và cập nhật" width="420">
</p>

## Gõ tiếng Việt khi điều khiển từ xa

Để gõ tiếng Việt tốt nhất:

- **Máy điều khiển** (máy chạy LinuxViewer): để bộ gõ ở chế độ **tiếng Anh** (tắt gõ tiếng Việt của fcitx5/ibus).
- **Máy được điều khiển**: bật bộ gõ **tiếng Việt** ở đó (Unikey, EVKey…).

Khi đó phím được gửi nguyên trạng và bộ gõ của máy kia tự ghép dấu; bật tiếng Việt ở cả hai máy
dễ bị sai dấu.

## Khác biệt so với bản Mac

- Dùng chung một đăng ký UltraViewer cho cả hai chiều (server định tuyến yêu cầu đến tới lần đăng ký mới nhất).
- Gửi keepalive kênh lệnh mỗi 30s kể từ lúc đăng ký (bản Mac có thể bị server ngắt sau ~70s nếu duyệt lâu).
- Viewer chờ tối đa 60s để máy kia chấp thuận (thay vì 20s).
- Atlas JPEG nhiều cột của UltraViewer 6.6 (màn hình lớn, ví dụ 2240×1400) bị Windows làm tròn chiều cao xuống,
  mất 1–2 ô cuối; LinuxViewer bỏ qua các ô đó thay vì từ chối cả khung hình (bản Mac báo "invalid image tile").
- Có thông báo khi GitHub có bản phát hành mới (bản Mac không có). Việc cài đặt vẫn qua trình quản lý gói hoặc build lại.
- Hỗ trợ captcha của UltraViewer (lệnh server 60, bản Mac chưa có): khi máy mới đăng ký lần đầu, server có thể
  yêu cầu giải captcha trước khi cấp ID. LinuxViewer mở trang xác minh của UltraViewer trong cửa sổ WebKitGTK,
  nhận token qua `window.external.FromJS_CaptchaCorrect` như bản Windows rồi đăng ký lại trên chính kết nối đã
  nhận captcha. Trang này kiểm tra trình duyệt: nó tính một trường ẩn theo việc có `String.prototype.includes`
  hay không, và server chờ giá trị của trình duyệt IE nhúng trong bản Windows (không có `includes`). Nếu giá trị
  không khớp, mã đúng vẫn bị báo sai, nên LinuxViewer bỏ `includes` trong trang captcha. Khi khớp, server thường
  chấp nhận ngay mà không cần gõ mã.

## Gỡ lỗi

Log của lần chạy gần nhất nằm ở `~/.local/state/linuxviewer/linuxviewer.log` (lần trước: `.log.old`).
Chạy `RUST_LOG=debug linuxviewer` để có log chi tiết hơn. Để phân tích lỗi hiển thị, chạy
`env LINUXVIEWER_DUMP_SCREEN=$HOME/linuxviewer-dump linuxviewer` (thoát ứng dụng trước): các atlas JPEG
cùng vị trí ô được lưu vào thư mục đó — chúng chứa nội dung màn hình máy kia.

## Giới hạn đã biết

- Khi chia sẻ máy qua **uinput** hoặc **XTest**, ký tự Unicode do máy kia gửi dạng VK_PACKET (ví dụ tiếng Việt
  gõ bằng Unikey) chỉ gõ được nếu là ASCII; gõ đầy đủ Unicode cần portal RemoteDesktop (GNOME, KDE).

## Giấy phép

MIT (`LICENSE`). Thành phần bên thứ ba giữ giấy phép riêng (xem `THIRD_PARTY_NOTICES.md`);
`8bit.dat` là dữ liệu của UltraViewer, không thuộc giấy phép MIT.
