//! tweaks.rs — Toàn bộ thay đổi thật sự lên hệ thống nằm ở đây.
//!
//! Phạm vi CỐ Ý thu hẹp để không dẫm chân Encore Tweaks / A15 Cool Companion:
//! chỉ đụng tới (1) animation scale của Settings.Global, (2) sysprop
//! `debug.sf.*` / `debug.hwui.*` (namespace debug_prop — shell/Shizuku UID
//! 2000 được phép set, không cần root), (3) biên dịch AOT cho SystemUI/
//! Launcher qua `cmd package compile`, và (4) — CHỈ khi có root — độ ưu tiên
//! luồng RenderThread của đúng hai tiến trình SystemUI/Launcher (không phải
//! cpuset/cgroup background mà A15 Cool đang quản lý). Không có dòng nào ở
//! đây đụng tới CPU governor, GPU freq, DRAM, zram, swappiness, backlight —
//! những thứ đó là lãnh địa của hai module kia.

use std::process::Command;
use std::time::Duration;

use crate::detect::reserved_owner;

/// Hai tiến trình duy nhất mà a15_anim được phép chỉnh RenderThread.
/// Không bao giờ mở rộng danh sách này bằng cách quét toàn hệ thống —
/// đó chính là điều user yêu cầu LSPosed hook tránh ("tuyệt đối không hook
/// toàn hệ thống").
pub const TARGET_PACKAGES: &[&str] = &["com.android.systemui", "com.sec.android.app.launcher"];

/// Các sysprop debug_prop mà binary này quản lý (và sẽ backup/restore).
/// Toàn bộ đều thuộc namespace `debug.*`, KHÔNG đụng tới `ro.*` / `persist.*`
/// theo đúng yêu cầu an toàn (tránh bị app ngân hàng / VNeID phát hiện).
pub const DEBUG_PROPS: &[&str] = &[
    "debug.sf.latch_unsignaled",
    "debug.sf.disable_backpressure",
    "debug.hwui.renderer",
];

const LOG_PATH: &str = "/data/local/tmp/a15_opt.log";

pub fn log_line(msg: &str) {
    use std::io::Write;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG_PATH)
    {
        let _ = writeln!(f, "[{now}] {msg}");
    }
    eprintln!("{msg}");
}

fn run(bin: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(bin).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub fn getprop(name: &str) -> String {
    run("getprop", &[name]).unwrap_or_default()
}

/// true nếu set thành công. Không panic nếu `setprop` không tồn tại trên
/// PATH hoặc bị SELinux chặn — chỉ trả về false để nơi gọi log warning.
pub fn setprop(name: &str, value: &str) -> bool {
    if let Some(owner) = reserved_owner(name) {
        log_line(&format!(
            "BỎ QUA setprop {name}: thuộc vùng quản lý của {owner}, không được đụng"
        ));
        return false;
    }
    run("setprop", &[name, value]).is_some()
}

pub fn settings_get(key: &str) -> Option<String> {
    run("settings", &["get", "global", key]).filter(|s| s != "null")
}

pub fn settings_put(key: &str, value: &str) -> bool {
    run("settings", &["put", "global", key, value]).is_some()
}

/// Áp dụng mọi tweak được phép chạy ở cả hai chế độ (root hoặc
/// ADB/Shizuku UID 2000). Trả về số lượng bước thất bại (để main.rs quyết
/// định exit code), KHÔNG panic và KHÔNG dừng giữa chừng nếu một bước lỗi.
pub struct ShellSafeOpts {
    pub compile_ui: bool,
}

pub fn apply_shell_safe(opts: &ShellSafeOpts) -> u32 {
    let mut failures = 0u32;

    // Animation scale giữ nguyên 1.0 để tương thích với tuỳ biến trên
    // Home Up — KHÔNG tắt animation, chỉ tối ưu renderer phía dưới.
    for key in [
        "window_animation_scale",
        "transition_animation_scale",
        "animator_duration_scale",
    ] {
        if !settings_put(key, "1.0") {
            log_line(&format!("Lỗi: không thể set {key}"));
            failures += 1;
        }
    }

    // SurfaceFlinger: giảm khựng khung hình khi vuốt cử chỉ, ổn định cho
    // skiagl/skiavk trên Mali-G57 MC2.
    if !setprop("debug.sf.latch_unsignaled", "1") {
        failures += 1;
    }
    if !setprop("debug.sf.disable_backpressure", "1") {
        failures += 1;
    }

    // HWUI renderer: để trống nghĩa là giữ mặc định One UI 9 (thường đã là
    // skiagl trên thiết bị tầm trung MediaTek). Chỉ set nếu đang rỗng/khác.
    let current_renderer = getprop("debug.hwui.renderer");
    if current_renderer.is_empty() {
        // Không ép buộc skiavk (Vulkan) trên Mali-G57 MC2: driver Vulkan của
        // dòng A1x/Helio G99 chưa đủ ổn định cho mọi app, dễ gây crash hơn là
        // mượt hơn. Giữ skiagl làm mặc định an toàn.
        if !setprop("debug.hwui.renderer", "skiagl") {
            failures += 1;
        }
    }

    if opts.compile_ui {
        for &pkg in TARGET_PACKAGES {
            log_line(&format!("Biên dịch AOT (speed) cho {pkg} ..."));
            let ok = Command::new("cmd")
                .args(["package", "compile", "-m", "speed", pkg])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
            if !ok {
                log_line(&format!("Lỗi: biên dịch AOT thất bại cho {pkg}"));
                failures += 1;
            }
        }
    }

    failures
}

/// Chỉ chạy khi có root: nudge độ ưu tiên luồng RenderThread của đúng hai
/// tiến trình SystemUI/Launcher. KHÔNG đụng tới cpuset/cgroup (đó là lãnh
/// địa A15 Cool) — chỉ gọi setpriority() trực tiếp lên từng tid, tương tự
/// cách Android tự renice RenderThread (THREAD_PRIORITY_DISPLAY = -4) nhưng
/// nhích thêm một chút cho luồng UI hệ thống.
const RENDER_THREAD_NICE: i32 = -6;

pub fn apply_root_only() -> u32 {
    let mut failures = 0u32;
    for &pkg in TARGET_PACKAGES {
        let pids = find_pids_by_exact_cmdline(pkg);
        if pids.is_empty() {
            log_line(&format!("Không tìm thấy tiến trình đang chạy cho {pkg}, bỏ qua"));
            continue;
        }
        for pid in pids {
            match find_tid_by_comm(pid, "RenderThread") {
                Some(tid) => {
                    if set_thread_nice(tid, RENDER_THREAD_NICE) {
                        log_line(&format!(
                            "Đặt nice={RENDER_THREAD_NICE} cho RenderThread (tid {tid}) của {pkg}"
                        ));
                    } else {
                        log_line(&format!(
                            "Cảnh báo: setpriority thất bại cho RenderThread (tid {tid}) của {pkg}"
                        ));
                        failures += 1;
                    }
                }
                None => log_line(&format!(
                    "Không tìm thấy RenderThread trong tiến trình {pkg} (pid {pid}), bỏ qua"
                )),
            }
        }
    }
    failures
}

/// Best-effort revert cho phần root-only: đưa nice của RenderThread về -4,
/// đúng bằng `android.os.Process.THREAD_PRIORITY_DISPLAY` mà chính Android
/// tự gán cho luồng này theo mặc định. Không có "giá trị gốc" đáng tin cậy
/// nào khác để lưu/khôi phục ở đây vì nice của một thread mới luôn do hệ
/// thống gán lại mỗi lần tiến trình được tạo.
const ANDROID_DEFAULT_RENDER_THREAD_NICE: i32 = -4;

pub fn restore_root_only() -> u32 {
    let mut failures = 0u32;
    for &pkg in TARGET_PACKAGES {
        for pid in find_pids_by_exact_cmdline(pkg) {
            if let Some(tid) = find_tid_by_comm(pid, "RenderThread") {
                if !set_thread_nice(tid, ANDROID_DEFAULT_RENDER_THREAD_NICE) {
                    failures += 1;
                }
            }
        }
    }
    failures
}

fn find_pids_by_exact_cmdline(package: &str) -> Vec<i32> {
    let mut result = Vec::new();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return result;
    };
    for entry in entries.flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<i32>() else {
            continue;
        };
        let cmdline_path = format!("/proc/{pid}/cmdline");
        if let Ok(raw) = std::fs::read(&cmdline_path) {
            // /proc/<pid>/cmdline là các tham số nối nhau, phân cách bằng NUL.
            let first_arg = raw
                .split(|&b| b == 0)
                .next()
                .map(|s| String::from_utf8_lossy(s).to_string())
                .unwrap_or_default();
            if first_arg == package {
                result.push(pid);
            }
        }
    }
    result
}

fn find_tid_by_comm(pid: i32, want: &str) -> Option<i32> {
    let task_dir = format!("/proc/{pid}/task");
    let entries = std::fs::read_dir(&task_dir).ok()?;
    for entry in entries.flatten() {
        let Ok(tid) = entry.file_name().to_string_lossy().parse::<i32>() else {
            continue;
        };
        let comm_path = format!("{task_dir}/{tid}/comm");
        if let Ok(comm) = std::fs::read_to_string(&comm_path) {
            if comm.trim() == want {
                return Some(tid);
            }
        }
    }
    None
}

fn set_thread_nice(tid: i32, nice: i32) -> bool {
    // PRIO_PROCESS áp dụng cho một tid cụ thể khi gọi setpriority() trên
    // Linux/Android (NPTL ánh xạ mỗi thread thành một "process" riêng ở
    // tầng kernel). Cần CAP_SYS_NICE / root để hạ nice xuống dưới 0.
    let ret = unsafe { libc::setpriority(libc::PRIO_PROCESS, tid as libc::id_t, nice) };
    ret == 0
}

/// Ghi cờ bật/tắt blur ra file world-readable để companion LSPosed module
/// đọc được (LSPosed hook chạy trong tiến trình app sau zygote fork, không
/// nên phụ thuộc vào việc đọc /data/adb). Không có sysfs/setprop chuẩn nào
/// bật được live blur ở tầng SystemUI của One UI — việc này BẮT BUỘC phải
/// qua hook, binary Rust chỉ truyền cấu hình.
const BLUR_FLAG_PATH: &str = "/data/local/tmp/a15_anim_blur_enabled";

pub fn write_blur_flag(enabled: bool) -> bool {
    let content = if enabled { "1" } else { "0" };
    let result = std::fs::write(BLUR_FLAG_PATH, content).is_ok();
    if result {
        // world-readable để hook (chạy trong UID của systemui/launcher) đọc được.
        let _ = Command::new("chmod").args(["644", BLUR_FLAG_PATH]).output();
    }
    result
}

/// Timeout nhỏ dùng khi gọi các lệnh có thể treo trên vài ROM lỗi (ví dụ
/// `cmd package compile` trên máy đang busy). Hiện tại các Command ở trên
/// đều là lệnh ngắn nên không cần, nhưng để sẵn cho tweak tương lai.
#[allow(dead_code)]
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(20);
