<p align="center">
  <img src="docs/images/minuxkey-leaf.svg" width="112" alt="Biểu tượng MinuxKey: một chiếc lá tre">
</p>

# MinuxKey

[English](README.en.md) · **Tiếng Việt**

[![CI](https://github.com/mrkhoa99/minuxkey/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/mrkhoa99/minuxkey/actions/workflows/ci.yml)

Bộ gõ tiếng Việt đa nền tảng cho **Windows, macOS và Linux**, viết bằng **Rust**.

> ✅ Ổn định. MinuxKey đã sẵn sàng để gõ hằng ngày và đang được dùng mỗi ngày như một bộ gõ thật.
> Gặp lỗi? Hãy [báo lỗi tại đây](https://github.com/mrkhoa99/minuxkey/issues).
>
> MinuxKey được xây dựng công khai với [GitHub Spec Kit](https://github.com/github/spec-kit)
> (phát triển theo đặc tả), đồng thời là hành trình học Rust. Mọi bước đều được ghi lại để bạn
> có thể theo dõi.

## Cài đặt

| Hệ điều hành | Tải về | Hướng dẫn |
|---|---|---|
| **macOS** 13+ | file `.dmg` từ [bản phát hành mới nhất](https://github.com/mrkhoa99/minuxkey/releases/latest), hoặc `brew install --cask mrkhoa99/tap/minuxkey` | [Từng bước, có ảnh minh hoạ](docs/macos/install.vi.md) · [Dùng trên macOS](#dùng-trên-macos) |
| **Windows** 10 / 11 | file `-setup.exe` từ [bản phát hành mới nhất](https://github.com/mrkhoa99/minuxkey/releases/latest) | [Dùng trên Windows](#dùng-trên-windows) |
| **Linux** (IBus) | file `.deb` từ [bản phát hành mới nhất](https://github.com/mrkhoa99/minuxkey/releases/latest) | [Dùng trên Linux](#dùng-trên-linux) |

Sau đó gõ Telex (`tieengs vieetj` → `tiếng việt`) hoặc VNI trong mọi ứng dụng; bảng tra cứu phím
nằm ở mục [Chạy thử bộ gõ trong terminal](#chạy-thử-bộ-gõ-trong-terminal).

## Dùng trên macOS

MinuxKey chạy như một bộ gõ thật trên macOS (macOS 13 trở lên, chip Apple và Intel).
Lần đầu cài? Xem [hướng dẫn từng bước có ảnh minh hoạ](docs/macos/install.vi.md).

**Cài đặt**: tải `MinuxKey-<phiên bản>.dmg` từ
[bản phát hành mới nhất](https://github.com/mrkhoa99/minuxkey/releases/latest), mở ra và nhấp đúp
**Install MinuxKey.pkg** (file `.pkg` riêng cũng có sẵn). Cả hai đều được ký và công chứng
(notarize) bởi Apple, và mỗi bản phát hành có chứng thực bản dựng (build attestation) của GitHub,
chứng minh nó được dựng từ kho mã này
(`gh attestation verify MinuxKey-<phiên bản>.dmg --repo mrkhoa99/minuxkey`; ghi chú phát hành
liệt kê mọi bước kiểm tra). MinuxKey chỉ cài cho tài khoản của bạn (không cần mật khẩu quản trị),
và ghi chú phát hành giải thích từng bước. Sau đó, một lần: System Settings → Keyboard → Text
Input → Input Sources → Edit… → **+** → Vietnamese → **MinuxKey** → Add, rồi chọn **MinuxKey**
trong menu nguồn nhập trên thanh menu. MinuxKey thêm biểu tượng **VI**/**EN** riêng lên thanh menu.

**Hoặc dùng Homebrew**: `brew install --cask mrkhoa99/tap/minuxkey` (cùng ứng dụng đã ký, từ tap
riêng của người bảo trì), rồi làm bước Input Sources như trên; Homebrew sẽ in hướng dẫn cho bạn.
(MinuxKey 0.1.0 cài từ Homebrew sẽ hỏi một lần, lúc chạy đầu tiên, có mở "ứng dụng tải từ
Internet" không: chọn **Open**. Các phiên bản sau kiểm tra ứng dụng và không hỏi nữa.)
`brew upgrade` để cập nhật. Chỉ chọn một cách cài: nếu trước đó bạn đã cài từ `.pkg`, Homebrew
dừng lại với thông báo "there is already an Input Method"; thêm `--force` để Homebrew tiếp quản
(cài đặt của bạn được giữ lại).

**Sử dụng**: gõ Telex (hoặc VNI) trong mọi ứng dụng. Từ đang gõ được gạch chân cho đến khi gõ
xong; ô tìm kiếm và danh sách gợi ý (ví dụ thanh địa chỉ của Chrome) có thể chỉ cập nhật khi gõ
xong từ, vì từ đang gạch chân chưa nằm trong ô; chế độ gõ không gạch chân là lộ trình 017. Nhấn rồi thả **⌃⇧** (Control+Shift, không kèm phím nào khác), hoặc chọn "Turn Vietnamese
Off" trong menu của biểu tượng VI/EN, để chuyển sang tiếng Anh (biểu tượng **EN**) và ngược lại.
**Settings…** trong cùng menu đó cho chọn kiểu gõ (Telex hoặc VNI) và kiểu bỏ dấu (mới `hoà` hoặc
cũ `hòa`); thay đổi có hiệu lực từ từ tiếp theo. Mọi thứ được ghi nhớ giữa các ứng dụng và sau
khi khởi động lại.

**Cập nhật**: mở bộ cài mới hơn (hoặc `brew upgrade`); cài đặt của bạn được giữ lại. Sau đó chuyển
sang nguồn nhập khác rồi quay lại MinuxKey.

**Gỡ cài đặt**: `scripts/macos/uninstall.sh`, hoặc các lệnh trong ghi chú phát hành
([docs/macos/release-notes.md](docs/macos/release-notes.md)); với Homebrew,
`brew uninstall --cask minuxkey` (giữ cài đặt) hoặc `brew uninstall --zap --cask minuxkey`
(xoá cả cài đặt). Sau đó xoá MinuxKey khỏi Input Sources.

**Dựng từ mã nguồn** (cho lập trình viên; cần Rust và Xcode Command Line Tools,
`xcode-select --install`): `scripts/macos/install.sh` dựng MinuxKey và cài vào cùng chỗ với bản
phát hành, nên hai bản thay thế cho nhau. Chạy lại để cập nhật. `scripts/macos/package.sh
--unsigned` dựng bộ cài và file ảnh đĩa trên máy; cách ký và phát hành nằm trong
[CONTRIBUTING.md](CONTRIBUTING.md).

**Quyền riêng tư**: MinuxKey không bao giờ ghi log, lưu hay gửi những gì bạn gõ, và không bao giờ
kết nối mạng. Nó chỉ lưu ba cài đặt: bật/tắt, kiểu gõ và kiểu bỏ dấu. macOS tự tắt bộ gõ của bên
thứ ba trong ô mật khẩu, nên mật khẩu không bao giờ đến được MinuxKey.

## Dùng trên Windows

MinuxKey cũng chạy như một bộ gõ trên Windows (Windows 10 và 11; máy x64 và Arm64; ứng dụng 64-bit
và 32-bit), với cùng bộ máy xử lý như trên macOS.

1. Tải **MinuxKey-<phiên bản>-setup.exe** từ
   [bản phát hành mới nhất](https://github.com/mrkhoa99/minuxkey/releases/latest) và mở nó. Bộ cài
   chưa được ký mã, nên Windows có thể báo "Windows protected your PC": bấm
   **More info → Run anyway** (ghi chú phát hành hướng dẫn cách kiểm tra file trước).
2. Đồng ý khi được hỏi quyền quản trị. Ở trang cuối, giữ dấu chọn **"Use MinuxKey as my default
   keyboard"** để vẫn dùng MinuxKey sau khi khởi động lại, mở khoá máy và khi có hộp hỏi quyền quản
   trị: khi đó mỗi cửa sổ ứng dụng giữ bàn phím riêng của nó, và phím chuyển bàn phím Ctrl+Shift của
   Windows được tắt để Ctrl+Shift đến được MinuxKey.
3. Chọn **MinuxKey** ở biểu tượng ngôn ngữ trên thanh tác vụ (hoặc Win+Space) và gõ Telex.

**Sử dụng**:
- **Gõ**: từ đang gõ được gạch chân cho đến khi gõ xong, như trên macOS (ô tìm kiếm có thể chỉ
  cập nhật khi gõ xong từ; lộ trình 017).
- **Bật/tắt**: nhấn rồi thả **Ctrl+Shift** (không kèm phím nào khác), hoặc nhấp chuột trái vào
  biểu tượng **VI**/**EN** trên thanh tác vụ, để chuyển giữa tiếng Việt và tiếng Anh.
- **Cài đặt**: nhấp chuột phải vào biểu tượng để chọn **Telex** hoặc **VNI** và kiểu bỏ dấu (mới
  `hoà` hoặc cũ `hòa`). Cài đặt áp dụng cho mọi ứng dụng và được ghi nhớ.

**Cập nhật**: chạy bộ cài mới hơn; không cần đóng ứng dụng, cài đặt được giữ lại.

**Gỡ cài đặt**: Settings → Apps → MinuxKey → Uninstall. Việc gỡ cũng trả lại các cài đặt Windows mà
bộ cài đã thay đổi. Cài đặt MinuxKey của bạn vẫn nằm trong `HKCU\Software\MinuxKey`;
`reg delete HKCU\Software\MinuxKey /f` để xoá chúng.

**Quyền riêng tư**: giống như trên macOS. MinuxKey không bao giờ ghi log, lưu hay gửi những gì bạn
gõ, và không bao giờ kết nối mạng. Windows tự tắt bộ gõ trong ô mật khẩu.

**Lập trình viên**: để dựng và cài từ mã nguồn, xem
[CONTRIBUTING.md](CONTRIBUTING.md#windows-develop-and-build-the-installer).

## Dùng trên Linux

MinuxKey cũng chạy như một bộ gõ **IBus** trên Linux (X11 và Wayland; máy x86_64 và ARM64), với
cùng bộ máy xử lý như trên macOS và Windows. GNOME (Ubuntu) là môi trường đã được thử.

1. Trên Ubuntu 22.04, 24.04, 26.04, Debian 12 trở lên và Linux Mint: tải
   **minuxkey_<phiên bản>_amd64.deb** (đa số máy) hoặc **…_arm64.deb** (máy ARM64) từ
   [bản phát hành mới nhất](https://github.com/mrkhoa99/minuxkey/releases/latest), rồi mở nó bằng
   trình cài phần mềm hoặc chạy `sudo apt install ./minuxkey_<phiên bản>_amd64.deb`.
2. Đăng xuất rồi đăng nhập lại.
3. Vào **Settings → Keyboard → Add Input Source → Vietnamese → MinuxKey**, rồi chọn nó bằng
   Super+Space.

**Ctrl+Shift** chuyển giữa **VI** và **EN** (hiện trên thanh trên cùng); menu của biểu tượng có
Telex/VNI và kiểu bỏ dấu. **Cập nhật**: cài file `.deb` mới hơn, cài đặt được giữ lại. **Gỡ cài
đặt**: bỏ MinuxKey trong Settings → Keyboard, rồi `sudo apt remove minuxkey`; cài đặt của bạn nằm
trong `~/.config/minuxkey` (`rm -r ~/.config/minuxkey` để xoá).

Các bản phân phối khác (Fedora, Arch, …) và lập trình viên: cài từ mã nguồn bằng
`scripts/linux/dev-install.sh` (cần Rust và IBus), xem [docs/linux/README.md](docs/linux/README.md).

Như trên macOS và Windows, từ đang gõ được gạch chân cho đến khi gõ xong, và ô tìm kiếm có thể
chỉ cập nhật lúc đó (lộ trình 017).

Chi tiết, quyền riêng tư và các điểm khác biệt: [docs/linux/README.md](docs/linux/README.md)
(tiếng Anh).

## Chạy thử bộ gõ trong terminal

Bộ gõ cũng chạy được dưới dạng chương trình dòng lệnh, tiện để thử quy tắc Telex và VNI mà không
cần cài đặt (cần Rust). Các bảng bên dưới là phần tra cứu nhanh cách gõ trong mọi ứng dụng.

```bash
# 1. Cài Rust (một lần): https://rustup.rs
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 2. Tải mã nguồn và chạy thử. Gõ từ, nhấn Enter, Ctrl-D để thoát
cargo run -q -p minuxkey-cli
```

```text
tieengs vieetj   →  tiếng việt
dduowcj nguowif  →  được người
hoaf muaf        →  hoà mùa       (bỏ dấu kiểu mới; --tone-style old cho hòa)
CHAAN            →  CHÂN
```

Hoặc đưa văn bản qua nó: `printf 'ddaau\n' | cargo run -q -p minuxkey-cli`.

| Phím Telex | `aa` | `aw` | `ee` | `oo` | `ow` | `uw` | `uow` | `dd` |
|---|---|---|---|---|---|---|---|---|
| Kết quả | â | ă | ê | ô | ơ | ư | ươ | đ |

| Phím dấu | `s` | `f` | `r` | `x` | `j` | `z` |
|---|---|---|---|---|---|---|
| Dấu | sắc `á` | huyền `à` | hỏi `ả` | ngã `ã` | nặng `ạ` | xoá dấu |

Gõ phím dấu ở bất kỳ đâu sau nguyên âm, thường là cuối từ. Dấu được tự đặt đúng nguyên âm và tự
chuyển chỗ nếu cần khi bạn gõ tiếp.

Dấu chữ cũng gõ sau được, giống kiểu gõ tự do của Unikey: `xuaw` → `xưa`, `nguoiwf` → `người`,
`dongd` → `đong`, `tienes` → `tiến`. Nguyên âm gõ lặp chỉ tác dụng ngược về trước phím dấu thanh,
nên hãy gõ dấu thanh sau cùng (`tienes`, không phải `tiesne`).

**Bỏ dấu kiểu cũ**: `--tone-style old` đặt dấu ở nguyên âm đầu của `oa`, `oe`, `uy` khi không có
chữ nào theo sau (`hòa`, `khỏe`, `thủy` thay vì `hoà`, `khoẻ`, `thuỷ`); các từ khác không đổi
(`hoàn`, `ngoài`). Mặc định vẫn là kiểu mới.

**VNI** dùng được trong bản dòng lệnh với `--method vni`: chữ số là phím dấu, gõ ở bất kỳ đâu sau
chữ cái, và chữ số không áp dụng được thì giữ nguyên (`2024`, `mp3`; `a11` → `a1` để gõ chữ số
sau nguyên âm).

```bash
printf 'tieng61 vie65t nguoi72 d9uong7 2024\n' | cargo run -q -p minuxkey-cli -- --method vni
# tiếng việt người đương 2024
```

| Phím VNI | `1` | `2` | `3` | `4` | `5` | `0` | `6` | `7` | `8` | `9` |
|---|---|---|---|---|---|---|---|---|---|---|
| Kết quả | sắc `á` | huyền `à` | hỏi `ả` | ngã `ã` | nặng `ạ` | xoá dấu | `â ê ô` | `ơ ư` | `ă` | `đ` |

**Từ tiếng Anh giữ nguyên như đã gõ.** Ngay khi một từ không thể là tiếng Việt, bạn nhận lại đúng
các phím đã gõ, nên không cần tắt Telex để gõ tiếng Anh:

| Phím | `text` | `class` | `fix` | `address` | `keep` |
|---|---|---|---|---|---|
| Kết quả | text | class | fix | address | keep |

Việc này dựa vào quy tắc chính tả tiếng Việt chứ không dùng từ điển, nên từ tiếng Anh nào cũng
đúng chính tả tiếng Việt thì vẫn thành tiếng Việt (`mix` → `mĩ`). Chạy bản dòng lệnh với
`--no-restore` để thấy riêng quy tắc Telex (`text` → `tẽt`).

**Thêm tuỳ chọn** (cũng có trong cửa sổ Settings trên macOS): có thể tắt khôi phục;
`--placement strict` chỉ cho phím dấu sửa chữ ngay trước nó (`dduongw` giữ nguyên `dduongw`;
mặc định đặt dấu tự do cho `đương`); và khi tắt khôi phục, `--split-tone last` hoặc `plain`
quyết định dấu thanh nằm ở đâu khi nguyên âm của từ bị phụ âm tách ra (`minus` → `minú` hoặc
`minus`; mặc định nhóm đầu cho `mínu`).

**Đổi ý?** Nhấn lại đúng phím đó để huỷ dấu và gõ ra chữ cái. Sau khi huỷ, từ được giữ đúng như
bạn thấy:

| Phím | `ass` | `aaa` | `ddd` | `hass` | `bosss` | `cofffee` |
|---|---|---|---|---|---|---|
| Kết quả | as | aa | dd | has | boss | coffee |

**Backspace** xoá ký tự cuối của từ đang gõ (`hoà` → `hò`). Bản dòng lệnh chạy trong terminal,
nơi terminal tự xử lý phím Backspace thật, nên hãy gõ `\b` thay vào: `hoaf\b` → `hò`.

Chạy kiểm thử: `cargo test --workspace`. Danh sách đầy đủ các bước kiểm tra mà CI chạy trên
Windows, macOS và Linux nằm trong [CONTRIBUTING.md](CONTRIBUTING.md) (tiếng Anh).

## Mục tiêu

- Gõ Telex và VNI, xuất Unicode (NFC), bỏ dấu kiểu cũ/mới
- Một bộ máy xử lý dùng chung (`minuxkey-core`) với các lớp giao diện mỏng cho từng hệ điều hành:
  Windows TSF, macOS InputMethodKit, Linux IBus / Fcitx5
- Riêng tư ngay từ thiết kế: không mạng, không thu thập dữ liệu, không bao giờ ghi lại những gì bạn gõ

Các nguyên tắc bắt buộc nằm trong [hiến chương](.specify/memory/constitution.md) (tiếng Anh).

## Theo dõi hành trình

| Ở đâu | Bạn sẽ thấy gì |
|---|---|
| [`ROADMAP.md`](ROADMAP.md) | Danh sách các tính năng nhỏ theo thứ tự và trạng thái của chúng |
| [`docs/journey/`](docs/journey/) | Nhật ký từng bước: các lệnh Spec Kit đã chạy, các quyết định, các khái niệm Rust đã học |
| [`.specify/memory/constitution.md`](.specify/memory/constitution.md) | Các nguyên tắc của dự án mà mọi kế hoạch đều được đối chiếu |
| `specs/NNN-feature/` | `spec.md` → `plan.md` → `tasks.md` cho từng tính năng |

Các tài liệu này viết bằng tiếng Anh.

## Quy trình Spec Kit được dùng ở đây

```
/speckit-constitution   nguyên tắc dự án (làm một lần, hiếm khi sửa)
/speckit-specify        CÁI GÌ và TẠI SAO của một tính năng → specs/NNN-x/spec.md
/speckit-clarify        làm rõ chỗ còn mơ hồ          (tuỳ chọn)
/speckit-plan           LÀM THẾ NÀO: công nghệ, kiến trúc → plan.md, research.md, data-model.md
/speckit-tasks          danh sách việc theo thứ tự      → tasks.md
/speckit-analyze        kiểm tra tính nhất quán        (tuỳ chọn)
/speckit-implement      thực hiện các việc
```

## Giấy phép

Cấp phép kép theo MIT hoặc Apache-2.0, tuỳ bạn chọn.
