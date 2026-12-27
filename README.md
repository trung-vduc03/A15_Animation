# a15_anim — bộ tối ưu animation cho Galaxy A15 4G, sống cạnh Encore Tweaks & A15 Cool Companion

## 0. Phạm vi thực sự của bộ này

Tool này **không tự implement DFRoot/DirtyFrag** — nó giả định bạn đã có root
tạm thời qua DFRoot (hoặc KernelSU tương đương) sẵn trên máy, giống như
Encore Tweaks và A15 Cool Companion cũng chỉ là module chạy BÊN TRONG một
môi trường đã root, không phải công cụ khai thác lỗ hổng.

## 1. Cách nhanh nhất để có file FLASH ĐƯỢC: GitHub Actions

File zip này **tự nó chưa flash được** — nó là mã nguồn, không có
`module.prop`/`update-binary` ở gốc zip, nên nếu bạn đưa thẳng
`a15_anim_toolkit.zip` vào KernelSU/Magisk Manager sẽ gặp đúng lỗi
"specified file not found in archive" (vì manager tìm `module.prop` ngay
tại gốc zip mà không thấy). Sandbox soạn mã này cũng không có mạng tới NDK
của Google nên mình không tự cross-compile binary được.

Cách để có một file zip flash y hệt Encore/A15 Cool của bạn, không cần cài
gì trên máy tính:

1. Tạo một repo GitHub mới (hoặc fork), đẩy (`git push`) toàn bộ thư mục
   `a15_anim_toolkit/` này lên (đã có sẵn `.github/workflows/build.yml`).
2. Vào tab **Actions** của repo → chọn workflow **"Build a15_anim module"**
   → **Run workflow** (hoặc nó tự chạy khi bạn push lên nhánh `main`).
3. Đợi build xong (vài phút) → mở lần chạy đó → mục **Artifacts** → tải
   `a15_anim-module.zip`.
4. Chuyển file này vào máy (qua Google Drive, cáp USB, hoặc Telegram-to-self)
   rồi mở **KernelSU/Magisk Manager → Modules → Install from storage**,
   chọn đúng file `a15_anim-module.zip` này — đây mới là file flash được,
   đóng gói sẵn `module.prop`, `customize.sh`, `service.sh`, `action.sh`,
   `uninstall.sh` và binary đã biên dịch.

Mình **chưa chạy thử pipeline này** (không có môi trường để test) — nếu
Action báo lỗi đỏ, mở log chi tiết của bước lỗi và gửi lại cho mình, thường
là do phiên bản action `nttld/setup-ndk`/`cargo-ndk` cần cập nhật.

Nếu bạn có máy tính cài sẵn Android Studio/NDK, mục 4 bên dưới có cách build
thủ công tương đương, không cần GitHub.

## 2. Vì sao không xung đột với 2 module kia

Mình đã giải nén cả hai file bạn đưa (`encore-5_2_2-...zip`,
`A15_Cool_Companion_v4.zip`) và đọc ngược service.sh/customize.sh/
encore_profiler/encore_utility (Encore) cùng chuỗi trong binary
`a15_cool_daemon` (A15 Cool) để biết chính xác từng node chúng đụng vào.
Kết quả:

| Vùng | Encore Tweaks | A15 Cool Companion | a15_anim (bộ này) |
|---|---|---|---|
| CPU governor/cpufreq, PPM | ✅ sở hữu | – | ❌ không đụng |
| GPU freq (gpufreq/devfreq/kgsl/mali) | ✅ sở hữu | – | ❌ không đụng |
| DRAM/dvfsrc, FPSGO, EAS, eara_thermal | ✅ sở hữu | – | ❌ không đụng |
| schedtune/stune, sched_features, các sched_* sysctl | ✅ sở hữu | – | ❌ không đụng |
| vm.vfs_cache_pressure, I/O read_ahead/nr_requests | ✅ sở hữu | – | ❌ không đụng |
| cpuset background/system-background, cpuctl uclamp | – | ✅ sở hữu | ❌ không đụng |
| zram0, vm.swappiness | – | ✅ sở hữu | ❌ không đụng |
| Đèn nền (backlight/lcd/leds) | – | ✅ sở hữu | ❌ không đụng |
| Renice RenderThread/GameThread **trong các tiến trình game** | – | ✅ sở hữu | ❌ không đụng (chỉ renice RenderThread của SystemUI/Launcher — tập tiến trình khác hẳn, không giao nhau) |
| Settings.Global animation scale | – | – | ✅ (giữ 1.0) |
| `debug.sf.*` / `debug.hwui.*` sysprop | – | – | ✅ |
| `cmd package compile` cho SystemUI/Launcher | – | – | ✅ |
| LSPosed hook interpolator/blur trong SystemUI/Launcher | – | – | ✅ (code injection, khác cơ chế shell-script của 2 module kia) |

Danh sách đầy đủ (dạng chuỗi con để chặn runtime) nằm ở
`rust/src/detect.rs::RESERVED_SUBSTRINGS`. Mọi lời gọi `setprop` trong
`tweaks.rs` đều đi qua kiểm tra này trước khi ghi — nếu ai đó sau này lỡ
thêm một tweak trùng vùng, chương trình sẽ TỪ CHỐI và ghi log thay vì ghi
đè, chứ không chỉ dựa vào "không viết nhầm" trong lúc code.

**An toàn ngân hàng/VNeID:** toàn bộ sysprop mà `a15_anim` set đều nằm
trong namespace `debug.*` (shell/Shizuku UID 2000 được phép set theo đúng
mô tả của bạn), tuyệt đối không đụng `ro.debuggable`, `ro.secure`,
`ro.build.tags`, `ro.build.type`, `persist.*`.

## 3. Cấu trúc thư mục

```
a15_anim_toolkit/
├── rust/                     # binary chính, build cho aarch64-linux-android
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs           # CLI: --apply --status --restore --compile-ui --enable-blur --mode
│       ├── detect.rs         # phát hiện root/non-root + danh sách vùng cấm
│       ├── tweaks.rs         # mọi thay đổi hệ thống thật sự
│       └── backup.rs         # backup/restore JSON
├── companion-lsposed/        # module LSPosed (Kotlin), scope SystemUI + One UI Home
│   ├── settings.gradle.kts
│   ├── build.gradle.kts
│   └── app/
│       ├── build.gradle.kts
│       └── src/main/
│           ├── AndroidManifest.xml
│           ├── assets/xposed_init
│           └── java/dev/a15anim/hook/HookEntry.kt
├── module/                    # module.prop + customize/service/action/uninstall.sh
│                              # (GitHub Actions nhét binary đã build vào đây rồi zip lại)
├── .github/workflows/build.yml  # CI: build binary + đóng gói zip flash được
└── scripts/
    └── run_opt.sh             # chạy tay sau khi DFRoot xong (cách thủ công, không qua module)
```

## 4. Build binary Rust thủ công (nếu không dùng GitHub Actions)

Build trên PC (Linux/macOS/WSL), rồi push file binary đã dịch sang máy A15.

### Cách A — `cargo-ndk` (khuyên dùng, đơn giản nhất)

```bash
# Cài Android NDK (qua Android Studio SDK Manager hoặc sdkmanager) rồi:
cargo install cargo-ndk
rustup target add aarch64-linux-android

cd rust
cargo ndk -t arm64-v8a -o ./dist build --release
# Binary nằm ở: rust/dist/arm64-v8a/a15_anim
```

### Cách B — `cross` (dùng Docker, không cần cài NDK tay)

```bash
cargo install cross --git https://github.com/cross-rs/cross
cd rust
cross build --release --target aarch64-linux-android
# Binary nằm ở: rust/target/aarch64-linux-android/release/a15_anim
```

### Đẩy sang máy và chạy

```bash
adb push rust/dist/arm64-v8a/a15_anim /data/local/tmp/a15_anim
adb push scripts/run_opt.sh /data/local/tmp/run_opt.sh
adb shell chmod 0755 /data/local/tmp/a15_anim /data/local/tmp/run_opt.sh

# Khuyến nghị: dọn vào thư mục riêng thay vì để mãi trong /data/local/tmp
adb shell mkdir -p /data/adb/a15_anim
adb shell cp /data/local/tmp/a15_anim /data/local/tmp/run_opt.sh /data/adb/a15_anim/
adb shell sh /data/adb/a15_anim/run_opt.sh --compile-ui
```

(Nếu muốn build thẳng trên máy bằng Termux: cài `rust` qua pkg, nhưng
cross-compile từ PC vẫn nhanh và ít rủi ro hơn nhiều so với build trên A15.)

## 5. Dùng binary (CLI)

```
a15_anim [MODDIR] --apply|--status|--restore [--compile-ui] [--enable-blur] [--mode auto|root|nonroot]
```

- `--apply` — áp mọi tweak animation/rendering an toàn (cả root lẫn
  non-root), tự backup lần đầu ra `/data/local/tmp/a15_anim_backup.json`.
- `--status` — in quyền thực thi hiện tại, trạng thái Encore/A15 Cool, giá
  trị animation scale/debug prop hiện tại.
- `--restore` — đưa animation scale + debug props về giá trị gốc đã backup;
  nếu có root thì cũng đưa nice RenderThread về mặc định Android (-4).
  **Lưu ý:** biên dịch AOT (`--compile-ui`) không thể hoàn tác bằng lệnh
  này (đó là thuộc tính một chiều của `cmd package compile`).
- `--compile-ui` — chạy `cmd package compile -m speed` cho
  `com.android.systemui` và `com.sec.android.app.launcher`.
- `--enable-blur` — chỉ ghi một cờ (`/data/local/tmp/a15_anim_blur_enabled`)
  để companion LSPosed module đọc; bản thân binary Rust không tự bật được
  blur (đó là tính năng tầng UI, không phải sysfs).
- `--mode root|nonroot|auto` — ép chế độ; mặc định `auto` tự dò qua euid.
  Nếu ép `root` mà thực tế không phải uid 0, chương trình tự hạ xuống
  non-root thay vì lỗi (không có root tạm thời qua DFRoot cũng không sao,
  chỉ mất phần tinh chỉnh RenderThread cần root).

Log ghi vào `/data/local/tmp/a15_opt.log`, không trùng thư mục log của
Encore (`/data/adb/.config/encore/`).

## 6. Module LSPosed companion

```bash
cd companion-lsposed
./gradlew assembleRelease
# APK: app/build/outputs/apk/release/app-release-unsigned.apk — cần ký trước khi cài
```

**Việc PHẢI làm trước khi coi hook là "xong":**

1. Mở `HookEntry.kt`, đọc các khối đánh dấu `TODO`. Mình **cố tình để
   trống** tên class/field/method nội bộ của SystemUI và One UI Home thay
   vì bịa — đúng yêu cầu gốc của bạn ("tuyệt đối không bịa đặt"). One UI 9
   không phải AOSP thuần, Samsung thường tách interpolator/transition
   riêng, và mỗi bản cập nhật có thể đổi tên.
2. Lấy `SystemUI.apk`/APK launcher thật từ máy (`adb shell pm path
   com.android.systemui`, `adb pull ...`), giải mã bằng `jadx`, tìm đúng
   class/method rồi điền vào chỗ TODO.
3. Cài module, mở **LSPosed Manager → Modules → A15 Anim Companion →
   Scope**, chỉ tick đúng **System UI** và **One UI Home** (không tick gì
   khác). `HookEntry.kt` có thêm một lớp chặn runtime
   (`lpparam.packageName !in TARGET_PACKAGES`) phòng khi scope bị bật
   nhầm, nhưng việc chọn đúng scope trong Manager vẫn là bước chính.
4. Reboot (LSPosed cần zygote restart để hook có hiệu lực).

Mọi hook trong file đều bọc try/catch hai lớp (`safeHook`/`safeHookMethod`)
— nếu một class/method không khớp bản ROM, module chỉ ghi log qua
`XposedBridge.log`, không làm crash-loop SystemUI.

## 7. Giới hạn đã biết / việc còn phải tự làm

- Hook LSPosed thật sự (đổi interpolator/duration) cần bạn tự điền tên lớp
  sau khi jadx — mình không có quyền truy cập bản SystemUI/Launcher thật
  trên máy bạn nên không thể xác nhận tên chính xác.
- `--restore` không hoàn tác được AOT compile.
- Chưa test trên thiết bị thật (không có môi trường Android/NDK trong
  sandbox này để build & chạy thử), và cũng chưa chạy thử pipeline GitHub
  Actions ở mục 1 — hãy chạy `--status` trước, rồi `--apply` một lần xem
  log `/data/local/tmp/a15_opt.log` trước khi tin tưởng dùng lâu dài.
- `service.sh` trong `module/` chỉ tự chạy nếu máy đã có root ĐÚNG lúc
  ksud/magiskd xử lý service stage (tức DFRoot đã bật "Start on Boot" hoặc
  tương đương). Nếu bạn dùng DFRoot kiểu bấm tay sau khi mở khoá, service.sh
  sẽ không bao giờ tự chạy — dùng nút Action trong Manager hoặc
  `scripts/run_opt.sh` qua adb thay thế.
