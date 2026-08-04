# NEXUS Dashboard → Figma (Dark + Light)

Plugin Figma dựng lại giao diện trong `dashboard thiết kế.png` (1672 × 941) thành
layer thật trong Figma — frame, text, vector, icon, biểu đồ — sửa được toàn bộ.
Chạy một lần ra **2 frame**: bản **Dark** (bám ảnh gốc) và bản **Light** cùng bố cục.

## Cách 1 — KÉO THẢ FILE SVG (không cần plugin, khuyên dùng)

Kéo thẳng 2 file này vào canvas Figma (web hay desktop đều được):

- `NEXUS-dashboard-DARK.svg`
- `NEXUS-dashboard-LIGHT.svg`

Figma tự chuyển thành layer thật: frame, path, text (chữ vẫn sửa được), ảnh nhúng.
Khác biệt duy nhất so với plugin: SVG không mang theo hiệu ứng glow — vào Figma
thêm Drop shadow nếu cần.

## Cách 2 — CHẠY PLUGIN

1. Mở **Figma Desktop** (bản web không cho import plugin từ manifest).
   Tải tại https://www.figma.com/downloads/
2. Mở file thiết kế của bạn:
   https://www.figma.com/design/fB751OwCCP6el4oQJzH63H/Untitled
3. Menu **Plugins → Development → Import plugin from manifest…**
4. Chọn file: `D:\thiết kế\nexus-figma-plugin\manifest.json`
5. Chạy: **Plugins → Development → NEXUS Dashboard Builder**

Kết quả tạo ra:

| Frame | Vị trí |
|---|---|
| `NEXUS Dashboard — Dark — 1672x941` | giữa màn hình |
| `NEXUS Dashboard — Light — 1672x941` | ngay bên dưới |
| `REFERENCE (anh goc)` | bên phải, để đối chiếu — xoá được |

Mỗi frame chia sẵn 13 group: Sidebar, Top bar, KPI row, Global Overview,
AI Performance Monitor, Real-time Activity, System Alerts, Upcoming Events,
Revenue Analytics, Top Projects, Resource Utilization, AI Assistant, Footer.

## Biểu đồ

Đường biểu đồ **không vẽ ước lượng** — toạ độ được trace từng pixel từ ảnh gốc
(`src/chart-data.js`):

- **Revenue Analytics** — 51 điểm, trace vùng x 226–496 / y 636–756, đã bỏ vùng
  bị tooltip che rồi nội suy lại.
- **Sparkline sidebar** — 30 điểm, trace vùng x 21–147.
- **Resource Utilization** — bán kính (71.5 / 59 / 47) và góc quét của 3 cung
  đo bằng cách quét cường độ pixel theo góc trên ảnh gốc.
- **Progress bar** (Top Projects, System Alerts) — đúng phần trăm hiển thị.

## Ảnh bitmap được nhúng

3 phần không thể vẽ bằng vector đã cắt từ ảnh gốc và nhúng thẳng vào plugin:

| Thành phần | Kích thước | Dark | Light |
|---|---|---|---|
| Bản đồ thế giới | 545 × 269 | `assets/map.png` | `assets/map_light.png` |
| Đồ hoạ sóng lưới | 397 × 136 | `assets/wave.png` | `assets/wave_light.png` |
| Ảnh đại diện | 28 × 28 | `assets/avatar.png` | dùng chung |

Bản light của map/wave được sinh bằng cách **đảo độ sáng nhưng giữ nguyên tông
màu (hue/saturation)**, và cân nền về trắng để liền với card — không phải invert thô.

## Theme sáng hoạt động thế nào

`src/theme-light.js` là bảng ánh xạ `màu tối → màu sáng`. Mọi màu đều đi qua
`hx()` trong `lib.js` nên chỉ cần đổi bảng này là đổi được toàn bộ tông màu:

- màu nào **không có** trong bảng thì giữ nguyên (accent thương hiệu, ô icon KPI)
- `ON_ACCENT` là màu trắng "miễn ánh xạ", dùng cho icon/chữ nằm trên nền màu đậm
- hiệu ứng glow tự động hạ còn 32% ở theme sáng

## Font

Dùng **Inter** (Figma có sẵn). Đổi font: sửa `var FONT = 'Inter';` đầu `src/lib.js`
rồi chạy lại `node build.js`.

Lưu ý: ảnh gốc dùng một font hẹp hơn Inter ~20% (ảnh do AI sinh nên metric chữ
không nhất quán — có cả lỗi "Subscribbers"). Cỡ chữ ở đây đã hiệu chỉnh theo
**chiều rộng đo được** để mọi thứ khớp đúng khung.

## Sửa & build lại

```
src/icons.js        bộ icon SVG 24×24
src/chart-data.js   toạ độ đường biểu đồ trace từ ảnh
src/theme-light.js  bảng ánh xạ màu theme sáng
src/lib.js          helper (theme, màu, box, text, icon, gradient, arc, chart)
src/main.js         toàn bộ layout theo toạ độ tuyệt đối
build.js            gộp assets + 5 file trên thành code.js

node build.js             # build lại code.js sau khi sửa src/
node preview/export-svg.js  # xuất lại 2 file .svg
node preview/render.js    # xuất preview/preview.html xem nhanh bằng trình duyệt
```

## Lỗi đã sửa

Bản đầu tiên bị lệch khi chạy trong Figma: các đường vector (biểu đồ doanh thu,
vùng tô dưới đường, sparkline, đường nét đứt của marker) bị dồn về góc trên trái.
Nguyên nhân: Figma **chuẩn hoá `vectorPaths` về gốc toạ độ của node** khi gán,
nên dùng toạ độ tuyệt đối rồi ép `x = 0, y = 0` là sai. Nay `path()` tự dời path
về `0,0` rồi đặt node đúng vị trí — đúng trong cả hai trường hợp.

`so-sanh-goc-vs-dung-lai.png` — 3 tầng xếp chồng: ảnh gốc / bản Dark / bản Light.
