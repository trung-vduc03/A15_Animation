//! detect.rs — Phát hiện quyền thực thi (root/non-root) và phát hiện
//! hai module đang chạy song song (Encore Tweaks, A15 Cool Companion)
//! để tweaks.rs biết đường nào TUYỆT ĐỐI không được đụng vào.

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Privilege {
    Root,
    NonRoot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeArg {
    Auto,
    Root,
    NonRoot,
}

impl ModeArg {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "auto" => Some(ModeArg::Auto),
            "root" => Some(ModeArg::Root),
            "nonroot" => Some(ModeArg::NonRoot),
            _ => None,
        }
    }
}

/// `--mode root` / `--mode nonroot` ép buộc; `auto` (mặc định) tự dò qua euid.
/// Không bao giờ panic: nếu ép root mà euid != 0, hạ cấp về NonRoot và log cảnh báo
/// (gọi ở main.rs), vì daemon vẫn phải chạy được thay vì chết cứng.
pub fn detect_privilege(forced: ModeArg) -> Privilege {
    let euid_is_root = unsafe { libc::geteuid() } == 0;
    match forced {
        ModeArg::Root => {
            if euid_is_root {
                Privilege::Root
            } else {
                Privilege::NonRoot
            }
        }
        ModeArg::NonRoot => Privilege::NonRoot,
        ModeArg::Auto => {
            if euid_is_root {
                Privilege::Root
            } else {
                Privilege::NonRoot
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct OtherModule {
    pub present: bool,
    /// true nếu thư mục module tồn tại VÀ không có cờ `disable`/`remove`
    /// (quy ước chuẩn của Magisk/KernelSU module).
    pub active: bool,
}

#[derive(Debug, Default)]
pub struct OtherModules {
    pub encore: OtherModule,
    pub a15_cool: OtherModule,
}

fn probe_module(id: &str) -> OtherModule {
    let dir = format!("/data/adb/modules/{id}");
    let present = Path::new(&dir).is_dir();
    let disabled =
        Path::new(&format!("{dir}/disable")).exists() || Path::new(&format!("{dir}/remove")).exists();
    OtherModule {
        present,
        active: present && !disabled,
    }
}

/// Chỉ dùng để LOG / hiển thị ở `--status`, không dùng để quyết định có áp
/// dụng tweak hay không — việc tránh xung đột được đảm bảo bằng thiết kế
/// (danh sách node cố định ở dưới), không phải bằng việc dò module lúc chạy.
pub fn scan_other_modules() -> OtherModules {
    OtherModules {
        encore: probe_module("encore"),
        a15_cool: probe_module("a15_cool_companion"),
    }
}

/// Danh sách (khớp theo chuỗi con) các node/khu vực đã xác nhận thuộc về
/// Encore Tweaks hoặc A15 Cool Companion bằng cách đọc ngược hai bộ cài đặt
/// đó (service.sh, customize.sh, encore_profiler, encore_utility, chuỗi
/// trong binary a15_cool_daemon). a15_anim KHÔNG BAO GIỜ được ghi vào bất kỳ
/// đường dẫn/sysprop nào khớp các mẫu này — `tweaks::setprop` gọi
/// `reserved_owner()` và từ chối ngay ở runtime, không chỉ là quy ước trong
/// code.
///
/// Encore Tweaks sở hữu: CPU governor/cpufreq, GPU freq (MTK gpufreq/devfreq,
/// Qualcomm kgsl), DRAM/dvfsrc, PPM, FPSGO, EAS, GED KPI, mali power_policy,
/// battery throttle/saver, eara_thermal, schedtune/stune, sched_features,
/// split_lock_mitigate, các sched_* sysctl, vm.vfs_cache_pressure/page-cluster/
/// stat_interval/compaction_proactiveness, I/O (iostats/add_random/
/// read_ahead_kb/nr_requests), tcp_*, kernel.panic*, touchpanel (Oppo/Realme,
/// không áp dụng trên Samsung nhưng vẫn chặn phòng hờ), thermal_zone policy.
///
/// A15 Cool Companion sở hữu: cpuset background & system-background, cpuctl
/// background uclamp.max, zram0, vm.swappiness, đèn nền (backlight/lcd/leds),
/// và việc renice luồng RenderThread/GameThread/RHIThread/UnityMain **bên
/// trong các tiến trình game** (theo games.txt / gamelist Encore).
const RESERVED_SUBSTRINGS: &[(&str, &str)] = &[
    // --- Encore Tweaks ---
    ("cpufreq/scaling_", "encore"),
    ("/proc/ppm/", "encore"),
    ("fpsgo/common/force_onoff", "encore"),
    ("cpufreq/cpufreq_cci_mode", "encore"),
    ("cpufreq/cpufreq_power_mode", "encore"),
    ("boot_dramboost", "encore"),
    ("cpu/eas/enable", "encore"),
    ("sspm_v3/holders/ged", "encore"),
    ("/proc/gpufreq", "encore"),
    ("ged/hal/custom_boost_gpu_freq", "encore"),
    (".mali", "encore"), // match "*.mali*/power_policy"
    ("mtk_batoc_throttling", "encore"),
    ("dvfsrc", "encore"),
    ("eara_thermal", "encore"),
    ("kgsl-3d0", "encore"),
    ("bus_dcvs", "encore"),
    ("memlat", "encore"),
    ("latfloor", "encore"),
    ("ddr-lat", "encore"),
    ("kernel/panic", "encore"),
    ("softlockup_panic", "encore"),
    ("sched_schedstats", "encore"),
    ("task_sched_info_enable", "encore"),
    ("oplus_scheduler/sched_assist", "encore"),
    ("sched_autogroup_enabled", "encore"),
    ("sched_child_runs_first", "encore"),
    ("sched_nr_migrate", "encore"),
    ("sched_migration_cost_ns", "encore"),
    ("sched_min_granularity_ns", "encore"),
    ("sched_wakeup_granularity_ns", "encore"),
    ("sched_lib_name", "encore"),
    ("sched_lib_mask_force", "encore"),
    ("vm/vfs_cache_pressure", "encore"),
    ("vm/page-cluster", "encore"),
    ("vm/stat_interval", "encore"),
    ("vm/compaction_proactiveness", "encore"),
    ("mmc_core/parameters/use_spi_crc", "encore"),
    ("thermal_zone", "encore"),
    ("split_lock_mitigate", "encore"),
    ("debug/sched_features", "encore"),
    ("stune/top-app", "encore"),
    ("/proc/touchpanel", "encore"),
    ("battery_saver/parameters", "encore"),
    ("net/ipv4/tcp_", "encore"),
    ("queue/iostats", "encore"),
    ("queue/add_random", "encore"),
    ("queue/read_ahead_kb", "encore"),
    ("queue/nr_requests", "encore"),
    // --- A15 Cool Companion ---
    ("cpuset/background", "a15_cool"),
    ("cpuset/system-background", "a15_cool"),
    ("cpuctl/background", "a15_cool"),
    ("block/zram0", "a15_cool"),
    ("vm/swappiness", "a15_cool"),
    ("class/backlight", "a15_cool"),
    ("class/lcd", "a15_cool"),
    ("leds/lcd-backlight", "a15_cool"),
];

/// Trả về chủ sở hữu nếu `path` khớp vùng cấm; `None` nghĩa là an toàn để ghi.
pub fn reserved_owner(path: &str) -> Option<&'static str> {
    RESERVED_SUBSTRINGS
        .iter()
        .find(|entry| path.contains(entry.0))
        .map(|entry| entry.1)
}
