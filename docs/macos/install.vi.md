# Cài MinuxKey trên macOS

[English](install.md) · **Tiếng Việt**

Dành cho macOS 13 trở lên, chip Apple và Intel. Ảnh chụp từ macOS 27; các phiên bản cũ hơn
trông hơi khác nhưng các bước giống nhau.

## 1. Tải về và cài đặt

Chọn một cách:

- **Trình cài đặt**: tải **MinuxKey-&lt;phiên bản&gt;.dmg** từ
  [bản phát hành mới nhất](https://github.com/mrkhoa99/minuxkey/releases/latest), mở ra và nhấp
  đúp **Install MinuxKey.pkg**, rồi làm theo các bước. MinuxKey chỉ cài cho tài khoản của bạn nên
  không cần mật khẩu quản trị.
- **Homebrew**: chạy `brew install --cask mrkhoa99/tap/minuxkey` trong Terminal.

## 2. Thêm MinuxKey vào nguồn nhập (một lần)

1. Mở **System Settings → Keyboard**. Ở mục **Text Input**, bấm **Edit…** cạnh
   **Input Sources**.

   ![Cài đặt Keyboard: dòng Input Sources với nút Edit…](../images/macos/keyboard-text-input.png)

2. Bấm **+** ở góc dưới bên trái, chọn **Vietnamese** trong danh sách ngôn ngữ, rồi chọn
   **MinuxKey** và bấm **Add**. Nếu không thấy MinuxKey, hãy đăng xuất rồi đăng nhập lại một lần
   và thử lại.
3. MinuxKey giờ nằm trong danh sách nguồn nhập. Bấm **Done**.

   ![Danh sách Input Sources có ABC và MinuxKey](../images/macos/input-sources.png)

## 3. Bắt đầu gõ

1. Chọn **MinuxKey** trong menu nguồn nhập trên thanh menu (hoặc nhấn phím 🌐 / Control+Space để
   đổi nguồn nhập). MinuxKey thêm biểu tượng **VI**/**EN** riêng lên thanh menu.
2. Gõ Telex trong mọi ứng dụng: `tieengs vieetj` → **tiếng việt**. Từ đang gõ được gạch chân cho
   đến khi gõ xong.
3. Nhấn rồi thả **⌃⇧** (Control+Shift, không kèm phím nào khác) để chuyển giữa tiếng Việt
   (**VI**) và tiếng Anh (**EN**).
4. Bấm biểu tượng **VI**/**EN** → **Settings…** để chọn **Telex** hoặc **VNI** và kiểu bỏ dấu
   (kiểu mới `hoà` hoặc kiểu cũ `hòa`).

Bảng phím Telex và VNI nằm trong [README](../../README.md#chạy-thử-bộ-gõ-trong-terminal).

## Cập nhật và gỡ cài đặt

- **Cập nhật**: mở trình cài đặt mới hơn, hoặc chạy `brew upgrade`. Cài đặt của bạn được giữ
  nguyên. Sau đó chuyển sang nguồn nhập khác rồi quay lại MinuxKey.
- **Gỡ cài đặt**: xem mục [Dùng trên macOS](../../README.md#dùng-trên-macos) trong README.

## Gặp sự cố?

- **Không thấy MinuxKey trong danh sách Vietnamese**: đăng xuất rồi đăng nhập lại một lần.
- **Gõ không thay đổi sau khi cập nhật**: chuyển sang nguồn nhập khác rồi quay lại.
- Vấn đề khác: [báo lỗi tại đây](https://github.com/mrkhoa99/minuxkey/issues).
