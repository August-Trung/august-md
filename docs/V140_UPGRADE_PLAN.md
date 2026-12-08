# August Md v1.4.0 — Kế hoạch nâng cấp toàn diện (14 Notes)

## Phần A: Chi tiết phương án Note 14 — Kiểm duyệt & Cảnh báo HTML/Script nguy hiểm

### 1. Nguyên tắc hoạt động
- **Không báo nhầm code ví dụ:** Các đoạn code minh họa nằm trong fenced code block (```` ```html ```` / ```` ```js ````) hoặc inline code (`` `<script>` ``) đã được `markdown-it` escape thành văn bản thuần nên **không bao giờ bị cảnh báo hay chặn nhầm**.
- **Chỉ kiểm tra HTML thực thi thô** sau bước `markdown-it.render()`:
  - Thẻ nguy hiểm: `<script>`, `<iframe>`, `<object>`, `<embed>`, `<form>`, `<meta http-equiv="refresh">`.
  - Thuộc tính sự kiện: mọi thuộc tính bắt đầu bằng `on*` (`onerror`, `onload`, `onclick`, `onmouseover`...).
  - URL thực thi mã: `href="javascript:..."`, `src="javascript:..."`.

### 2. Trải nghiệm người dùng khi phát hiện nội dung nguy hiểm
1. **Chặn trước theo mặc định (`securityGuard = true` trong SQLite):**
   - Dùng `DOMPurify` lọc sạch phần nguy hiểm trước khi gắn vào DOM (`v-html`), đồng thời ghi lại danh sách `securityFindings: Array<{ kind: string; snippet: string; reason: string }>` (tối đa hiển thị 20 mục tiêu biểu kèm đoạn trích ngắn).
2. **Hiển thị Cảnh báo Bảo mật rõ ràng:**
   - Khi `securityFindings.length > 0` và file chưa được người dùng cho phép ngoại lệ, hiện **Security Warning Dialog / Banner** gồm:
     - **Danh sách chi tiết đã chặn:** Loại (`<script>`, `onerror=...`, `javascript:...`), lý do ngắn gọn dễ hiểu, và đoạn trích mã nguồn bị phát hiện.
     - **Lựa chọn hành động dễ hiểu (Radio / Checkbox):**
       - `(Mặc định) Tiếp tục chặn các đoạn nguy hiểm và đọc nội dung an toàn`
       - `Tôi tin tưởng file này — hiển thị nguyên bản không chặn (chỉ áp dụng cho tab này)`
     - **Nút phụ trợ:** `Mở Cài đặt bảo mật` (mở thẳng tab Bảo mật trong Settings để bật/tắt kiểm duyệt toàn cục).
3. **Trong Settings (`⚙` → Tab Bảo mật):**
   - Công tắc **Bật/Tắt kiểm duyệt HTML/Script nguy hiểm** (mặc định: **Bật**).

---

## Phần B: Tổng hợp đầy đủ 14 Notes trong v1.4.0

| # | Hạng mục | Phương án triển khai |
|---|---|---|
| **1** | **Tách Cài đặt (Settings `⚙`) riêng** | Thêm nút `⚙` ở đáy Activity Rail bên trái; mở modal Settings gồm 3 tab: *Hiển thị & Đọc* (chuyển `Aa` vào hoặc đồng bộ), *Dữ liệu & Lưu trữ* (đổi thư mục SQLite), *Bảo mật & Cập nhật*. |
| **2** | **Chuẩn hóa kích thước nút & tab** | Nâng toàn bộ nút thao tác lên `size="small"` (28–34px, padding thoáng), loại bỏ `x-small` bị dẹt ở Diff, Review, Popover. |
| **3** | **Tinh gọn thanh Tab trên cùng** | Chỉ giữ nút dùng thường xuyên trên Top Bar; chuyển Settings, Check Updates, Connect AI Agent về Activity Rail / Settings. |
| **4** | **Chuyển đổi ngôn ngữ `VI / EN`** | Xây dựng hệ thống `i18n` nhẹ (`useI18n`) lưu vào SQLite (`language: 'vi' | 'en'`), có nút chuyển nhanh **VI / EN** trong Settings & góc Rail. |
| **5** | **Đóng nhiều Tab (Close Others / Close All)** | Thêm vào menu chuột phải trên Tab kèm hộp thoại xác nhận khi đóng nhiều tab (theo Global Rule). |
| **6** | **Image Lightbox (Phóng to ảnh thường)** | Click vào bất kỳ ảnh `<img>` nào trong `.md` để mở modal xem ảnh phóng to + Copy ảnh / Đóng. |
| **7** | **Thu gọn từng mục Heading (Collapse)** | Thêm nút chevron thu gọn/mở rộng nội dung theo từng `H1`–`H3` khi đọc tài liệu dài. |
| **8** | **Chuẩn hóa In / Lưu PDF** | Bổ sung `break-inside: avoid` trong `@media print` cho bảng, code block, callout, Mermaid và ép nền sáng khi in. |
| **9** | **Tài liệu mẫu (Demo) ở màn hình Welcome** | Thêm nút **Mở tài liệu mẫu** trình diễn GFM, bảng, code, KaTeX, Mermaid, Callout. |
| **10** | **Copy Table (Excel / Word / Docs)** | Nút **Copy Bảng** ở góc trên phải mỗi bảng (copy HTML table + TSV cho Excel). |
| **11** | **Tìm kiếm không dấu tiếng Việt** | Tùy chọn **Không phân biệt dấu** (mặc định bật) cho cả `Ctrl+F` và Search toàn Workspace. |
| **12** | **Phóng to bảng rộng (Expand Table)** | Nút **Mở rộng bảng** ở góc bảng để xem bảng 8–12 cột trong modal toàn màn hình. |
| **13** | **Theme theo Windows (`System Auto`) + nút đổi nhanh** | Thêm lựa chọn `system` tự theo Windows Dark/Light + nút đổi nhanh Sáng/Tối ở Activity Rail. |
| **14** | **Kiểm duyệt HTML/Script nguy hiểm có cảnh báo** | Quét + chặn bằng `DOMPurify`, liệt kê chi tiết các đoạn đã chặn, cho phép giữ chặn hoặc tin tưởng mở nguyên bản cho file đó, kèm công tắc trong Settings. |
