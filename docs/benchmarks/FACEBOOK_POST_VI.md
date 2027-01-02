# Bài Đăng Facebook: Đánh Giá Hiệu Năng Thực Tế Banana Browser v0.8.1 vs Google Chrome

## Gợi ý cách đăng đạt tương tác tự nhiên (Reach) cao nhất trên Facebook
- **Đính kèm**: Đăng kèm ảnh biểu đồ Retina [`banana_vs_chrome_facebook_chart.png`](banana_vs_chrome_facebook_chart.png) **cùng với** video thuyết minh Tiếng Việt [`banana_vs_chrome_benchmark_vi.mp4`](banana_vs_chrome_benchmark_vi.mp4) (hoặc đăng Ảnh biểu đồ trên bài chính và thả Video + Link tải ở **Bình luận đầu tiên** để thuật toán Facebook không bóp reach bài có link ngoài).

---

## Nội Dung Bài Đăng Chính (Copy & Paste)

🔥 **THỬ THÁCH ĐO RAM THỰC TẾ (ONE-TAKE KHÔNG CẮT GHÉP): TRÌNH DUYỆT RUST 3.1 MB ĐỐI ĐẦU GOOGLE CHROME TRÊN WINDOWS 11!**

Anh em nào hay phải mở cùng lúc 4–5 nick Facebook, Shopee, TikTok, Zalo Web để làm việc, bán hàng hoặc vừa bật chục tab tài liệu vừa code / chơi game trên máy 8GB – 16GB RAM chắc đều quá quen cảnh: mở 5 Profile Chrome là bay đứt **3.5 – 4 GB RAM**, quạt hú ầm ầm.

Nhiều anh em hỏi mình: *"Banana Browser viết bằng Rust dùng WebView2 thì thực tế nhẹ hơn Chrome bao nhiêu, hay chỉ đo mỗi cái vỏ Rust rồi báo ảo?"*

Hôm nay mình bấm máy quay **One-Take 1080p liên tục không cắt ghép** trên máy **Core i5-11400 · 16GB RAM · Windows 11 Pro**, viết tool móc trực tiếp vào syscall nhân Windows (`NtQueryInformationProcess`) lấy mẫu mỗi 350ms và **cộng đủ 100% cây tiến trình cha–con** (`banana-browser.exe` + toàn bộ `msedgewebview2.exe` con cháu đối chiếu sòng phẳng với cây `chrome.exe` Profile sạch).

📊 **KẾT QUẢ THỰC NGHIỆM QUA 4 CHẶNG:**

1️⃣ **Chặng 1 — Khởi động lạnh (New Tab):**
• **Banana Browser:** `36.5 MB` (7 tiến trình)
• **Google Chrome:** `277.4 MB` (14 tiến trình)
👉 **Tiết kiệm 86.8% RAM (Nhẹ hơn 7.6 lần)** ngay từ vạch xuất phát vì giao diện vỏ chạy trên Rust Zero-GC, không cõng dịch vụ ngầm hay trang tin rác.

2️⃣ **Chặng 2 — Cùng mở 5 Website nặng trên 1 Hồ sơ (`VnExpress`, `Wikipedia`, `GitHub`, `Hacker News`, `StackOverflow`):**
*(Chặng này mình tắt hẳn giới hạn RAM `Hard RAM Cap = Off` bên Banana để ép 100% tab chạy sống hoàn toàn giống Chrome)*
• **Banana Browser:** `1,069.4 MB` (32 tiến trình)
• **Google Chrome:** `1,512.2 MB` (56 tiến trình)
👉 **Tiết kiệm 443 MB RAM (-29.3%)**. Lý do rất thực tế: trên Chrome mặc định, các banner và iframe quảng cáo chéo tên miền kích hoạt cơ chế Site Isolation đẻ thêm hơn 20 tiến trình phụ. Trong khi Banana tích hợp sẵn nhân **`adblock-rust`** chặn thẳng ở biên mạng COM mà không tốn thêm 1 MB nào cho extension MV3.

3️⃣ **Chặng 3 — "Sát thủ phần cứng": Mở 5 Hồ sơ tài khoản độc lập Cookie × 14 Tab sống 100%:**
• **Google Chrome:** Bắt buộc phải nhân bản **5 cửa sổ trình duyệt rời rạc** (5 icon dưới Taskbar), tổng tiến trình phình lên **202 tiến trình**, ngốn **`3,906.5 MB` (~3.91 GB RAM)** và `5.62 GB` Private Commit!
• **Banana Browser:** Cô lập cả 5 Hồ sơ (`Personal`, `Shop 1`, `Shop 2`, `Work`, `Private` — mỗi hồ sơ gắn được cả Proxy `HTTP/SOCKS5` riêng!) ngay trong **1 CỬA SỔ DUY NHẤT**, chỉ dùng **`1,893.8 MB`** (81 tiến trình).
👉 Dù giữ cả 14 tab thức 100%, Banana vẫn **dư ra cho máy hơn 2.01 GB RAM vật lý (-51.5%)**!

4️⃣ **Chặng 4 — Bật Ngủ đông 13 Tab nền về `0-MB` (`Sleep BG Tabs`):**
• Chỉ 1 cú click trong mục *Memory Saver*, Banana **đóng thật sự 68 tiến trình renderer nền** (từ `81` xuống còn `13` tiến trình), giải phóng thực **`2.21 GB` Private Commit** (chứng minh hủy bộ nhớ thật chứ không phải đẩy tạm xuống Pagefile!), kéo RAM trên Task Manager về vỏn vẹn **`89.4 MB`** — trong khi cả 14 tab và 5 phiên đăng nhập vẫn nằm nguyên trên thanh tab sẵn sàng bật lại tức thì!
• Ở phía bên kia, 5 cửa sổ Chrome sau khi tự thu dọn vẫn giữ **`2,968.9 MB` (~2.97 GB RAM)**.
👉 **Chênh lệch 33.2 lần (-97.0% RAM)!**

💡 **Điểm mình tâm đắc nhất (Nay đã chính thức được duyệt lên MICROSOFT STORE!):**
- **Chính thức có mặt trên Microsoft Store (`Banana Browser` — Nhà phát hành `LE THAI BINH DUONG`)**: Anh em dùng Windows 10/11 chỉ cần mở Microsoft Store gõ **"Banana Browser"** (hoặc chạy `winget install 9NZ64GDP0GJP`) là cài 1 chạm với chữ ký số chính chủ Microsoft, không bao giờ lo cảnh báo SmartScreen!
- Bộ cài `.EXE` độc lập chỉ **`~3.8 MB`** (cài 1 chạm chưa tới 1 giây, có sẵn bản `.DMG` Universal cho cả anh em dùng **macOS Apple Silicon M1–M4 & Intel**).
- Tạo tới **24 Hồ sơ độc lập Cookie + gắn Proxy riêng (`ip:port:user:pass`)** ngay trên 1 cửa sổ, không cần thuê trình duyệt nuôi nick đắt đỏ.
- Có sẵn **1-Click Secure DNS (`1.1.1.1` / `AdGuard` DoH + ECH)** vượt chặn web tốn `0 MB` RAM, dịch song ngữ từng đoạn `Alt + A` và bắt link tải video 4 luồng.
- **100% Mã nguồn mở chuẩn MIT, hoàn toàn miễn phí, 0 quảng cáo, 0 thu thập dữ liệu.**

Mình để toàn bộ **Video quay màn hình One-Take 1080p + File CSV dữ liệu đo gốc + Link tải bản Windows / macOS & GitHub mã nguồn** ở dưới phần bình luận cho anh em tự tay tải về test và kiểm chứng trực tiếp trên máy của anh em nhé! 👇

#BananaBrowser #RustLang #OpenSource #TrinhDuyetSieuNhe #WebBrowser #Windows11 #macOS #Benchmark

---

## Bình Luận Đầu Tiên (Thả dưới bài đăng để không bị Facebook bóp tương tác)

📥 **Link tải miễn phí & Mã nguồn mở (Microsoft Store · Windows 10/11 · macOS Universal):**
• Tải chính thức trên Microsoft Store (1-Click): https://apps.microsoft.com/detail/9NZ64GDP0GJP
• Hoặc cài nhanh bằng lệnh WinGet: `winget install --id 9NZ64GDP0GJP --source msstore`
• Trang chủ tải bản `.EXE` / macOS `.DMG`: https://duongbirken.deta.vn/banana-browser
• Mã nguồn mở GitHub (MIT) & Bộ script tự chạy kiểm chứng Benchmark: https://github.com/duongbirken2510/Banana-Browser

Anh em tải về mở thử vài hồ sơ hoặc bấm thử nút **Sleep BG Tabs** xem máy mình giảm được bao nhiêu MB RAM rồi thả ảnh chụp xuống đây giao lưu nhé! 🚀
