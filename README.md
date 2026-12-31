# 📦 Sổ Kho Hàng Nhỏ
**Biết ngay món nào sắp hết, còn bao nhiêu, đáng bao nhiêu tiền — tất cả nằm gọn trong tab trình duyệt.**

_Sổ kho đơn giản lưu ngay trên máy, dành cho shop nhỏ và hộ kinh doanh._

![Rust](https://img.shields.io/badge/Rust-WebAssembly-1d4e3e?style=for-the-badge&logo=rust)
![Privacy](https://img.shields.io/badge/Privacy-100%25%20Client--Side-1d4e3e?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-22c55e?style=for-the-badge)

## 💡 Tại sao lại làm tool này?

Ghi kho ra giấy hay file Excel rải rác thì lúc cần **không nhớ hàng còn mấy cái**. Tool này coi mọi thứ trên một màn hình, cảnh báo khi sắp hết.

Dữ liệu lưu trong trình duyệt của bạn, không cần đăng ký, không tốn phí.

## ✨ Tính năng nổi bật

* ➕ **Thêm hàng nhanh**: Tên hàng, số lượng, giá nhập và mức cảnh báo sắp hết.
* ⚠️ **Cảnh báo sắp hết**: Hàng nào dưới mức tối thiểu sẽ được đánh dấu màu đỏ.
* 🔍 **Tìm kiếm**: Gõ tên để lọc nhanh khi kho có nhiều món.
* 💰 **Giá trị tồn kho**: Tự cộng tổng số lượng và tổng giá trị hàng đang có.
* 🔒 **Riêng tư 100%**: Mọi thứ xử lý ngay trên máy bạn. Không có server, không lưu dữ liệu của bạn đi đâu cả.

## 🚀 Chạy nhanh trên máy

Cài Rust stable bằng rustup. Chạy hai lệnh sau một lần để cài đích WebAssembly và Trunk.

```shell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

```shell
git clone https://github.com/shirmtry/so-kho-hang.git
cd so-kho-hang
cargo test --locked
trunk serve
```

Mở http://localhost:5173. Trunk biên dịch Rust thành WebAssembly và tạo mã nạp mô-đun cho trình duyệt.

```shell
trunk build --release
```

Đưa nguyên thư mục `dist/` lên máy chủ tĩnh. Máy chủ cần trả về `application/wasm` cho tệp `.wasm`. Đường dẫn tài nguyên tương đối cho phép đặt ứng dụng trong thư mục con. Có thể dùng các lệnh npm cũ sau khi cài Trunk.

Dữ liệu cũ trong localStorage được đọc lại khi bạn dùng cùng trình duyệt, giao thức, tên miền và cổng.

## 🎮 Cách dùng

1. Nhập tên hàng, số lượng, giá nhập và mức tối thiểu.
2. Bấm Thêm vào kho.
3. Dùng nút + / − để cập nhật khi nhập thêm hoặc bán ra.
4. Nhìn thẻ "Giá trị tồn kho" và dấu cảnh báo để biết khi nào cần nhập thêm hàng.

## ☕ Donate / Ủng hộ tác giả

Nếu thấy tool giúp bạn tiết kiệm thời gian, mời tác giả ly cà phê nha **hẹ hẹ**!

| Ngân hàng | Số tài khoản |
| --- | --- |
| **MB Bank** | `0374756847` |

Made with ❤️ & Rust · **Sổ Kho Hàng Nhỏ**
