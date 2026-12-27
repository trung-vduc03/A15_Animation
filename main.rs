//! a15_anim — bộ tối ưu animation/rendering cho Samsung Galaxy A15 4G
//! (SM-A155F, Helio G99, 8GB RAM, Android 16 / One UI 9).
//!
//! Thiết kế để chạy CẠNH Encore Tweaks và A15 Cool Companion mà không đụng
//! node nào của hai module đó — xem detect::RESERVED_SUBSTRINGS và
//! tweaks.rs để biết ranh giới chính xác.
//!
//! CLI: a15_anim [MODDIR] --apply|--status|--restore
//!              [--compile-ui] [--enable-blur] [--mode auto|root|nonroot]
//!
//! MODDIR (tham số vị trí, tuỳ chọn) chỉ dùng để log/ghi chú đường dẫn module
//! khi được run_opt.sh gọi kiểu `a15_anim "$MODDIR" --apply`; binary không
//! cần đọc file nào bên trong MODDIR để hoạt động.

mod backup;
mod detect;
mod tweaks;

use detect::ModeArg;
use std::process::ExitCode;

const BACKUP_PATH: &str = "/data/local/tmp/a15_anim_backup.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Apply,
    Status,
    Restore,
    None,
}

struct Opts {
    action: Action,
    mode: ModeArg,
    compile_ui: bool,
    enable_blur: bool,
    #[allow(dead_code)]
    mod_dir: Option<String>,
}

fn parse_args() -> Result<Opts, String> {
    let mut action = Action::None;
    let mut mode = ModeArg::Auto;
    let mut compile_ui = false;
    let mut enable_blur = false;
    let mut mod_dir = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--apply" => action = Action::Apply,
            "--status" => action = Action::Status,
            "--restore" => action = Action::Restore,
            "--compile-ui" => compile_ui = true,
            "--enable-blur" => enable_blur = true,
            "--mode" => {
                let value = args.next().ok_or("--mode cần tham số (auto|root|nonroot)")?;
                mode = ModeArg::parse(&value)
                    .ok_or_else(|| format!("--mode không hợp lệ: {value}"))?;
            }
            other if !other.starts_with("--") && mod_dir.is_none() => {
                mod_dir = Some(other.to_string());
            }
            other => return Err(format!("Tham số không nhận diện được: {other}")),
        }
    }

    Ok(Opts {
        action,
        mode,
        compile_ui,
        enable_blur,
        mod_dir,
    })
}

fn print_usage() {
    eprintln!(
        "Dùng: a15_anim [MODDIR] --apply|--status|--restore [--compile-ui] [--enable-blur] [--mode auto|root|nonroot]"
    );
}

fn cmd_apply(opts: &Opts, privilege: detect::Privilege) -> u32 {
    let mut failures = 0u32;

    if std::path::Path::new(BACKUP_PATH).exists() {
        tweaks::log_line("Backup đã tồn tại, giữ nguyên (không ghi đè giá trị gốc)");
    } else {
        let snapshot = backup::capture_current();
        match backup::save(BACKUP_PATH, &snapshot) {
            Ok(()) => tweaks::log_line(&format!("Đã lưu backup vào {BACKUP_PATH}")),
            Err(e) => {
                tweaks::log_line(&format!("Cảnh báo: không lưu được backup ({e}), vẫn tiếp tục"));
                failures += 1;
            }
        }
    }

    failures += tweaks::apply_shell_safe(&tweaks::ShellSafeOpts {
        compile_ui: opts.compile_ui,
    });

    match privilege {
        detect::Privilege::Root => {
            failures += tweaks::apply_root_only();
        }
        detect::Privilege::NonRoot => {
            tweaks::log_line(
                "Chế độ non-root: bỏ qua phần tinh chỉnh RenderThread (cần root)",
            );
        }
    }

    if !tweaks::write_blur_flag(opts.enable_blur) {
        tweaks::log_line("Cảnh báo: không ghi được cờ blur");
        failures += 1;
    }
    tweaks::log_line(&format!(
        "Live blur: {}",
        if opts.enable_blur { "BẬT (cờ cho LSPosed hook)" } else { "TẮT (mặc định)" }
    ));

    failures
}

fn cmd_restore(privilege: detect::Privilege) -> u32 {
    let mut failures = 0u32;
    match backup::load(BACKUP_PATH) {
        Ok(snapshot) => {
            backup::restore(&snapshot, |w| tweaks::log_line(w));
            tweaks::log_line("Đã khôi phục animation scale và debug props về giá trị gốc");
        }
        Err(e) => {
            tweaks::log_line(&format!("Lỗi: không đọc được backup ({e}), không có gì để khôi phục"));
            failures += 1;
        }
    }

    if privilege == detect::Privilege::Root {
        failures += tweaks::restore_root_only();
        tweaks::log_line(
            "Đã đưa nice của RenderThread về mặc định Android (-4). \
             Lưu ý: cmd package compile (AOT) không thể hoàn tác bằng lệnh này.",
        );
    }

    let _ = tweaks::write_blur_flag(false);
    failures
}

fn cmd_status(privilege: detect::Privilege) {
    let others = detect::scan_other_modules();

    println!("== a15_anim status ==");
    println!(
        "Quyền thực thi : {}",
        match privilege {
            detect::Privilege::Root => "root",
            detect::Privilege::NonRoot => "non-root (adb/Shizuku)",
        }
    );
    println!(
        "Encore Tweaks  : {}",
        describe_module(&others.encore)
    );
    println!(
        "A15 Cool Comp. : {}",
        describe_module(&others.a15_cool)
    );
    println!();
    println!("Animation scale hiện tại:");
    for key in [
        "window_animation_scale",
        "transition_animation_scale",
        "animator_duration_scale",
    ] {
        println!("  {key} = {}", tweaks::settings_get(key).unwrap_or_else(|| "(chưa đặt)".into()));
    }
    println!();
    println!("Debug props:");
    for prop in tweaks::DEBUG_PROPS {
        let v = tweaks::getprop(prop);
        println!("  {prop} = {}", if v.is_empty() { "(trống)".to_string() } else { v });
    }
    println!();
    println!(
        "Backup         : {}",
        if std::path::Path::new(BACKUP_PATH).exists() { "có" } else { "chưa tạo" }
    );
}

fn describe_module(m: &detect::OtherModule) -> &'static str {
    match (m.present, m.active) {
        (true, true) => "đang hoạt động",
        (true, false) => "có cài nhưng đang tắt",
        (false, _) => "không cài",
    }
}

fn main() -> ExitCode {
    let opts = match parse_args() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("Lỗi: {e}");
            print_usage();
            return ExitCode::FAILURE;
        }
    };

    if opts.action == Action::None {
        print_usage();
        return ExitCode::FAILURE;
    }

    let privilege = detect::detect_privilege(opts.mode);

    let failures = match opts.action {
        Action::Apply => {
            tweaks::log_line("=== a15_anim --apply ===");
            cmd_apply(&opts, privilege)
        }
        Action::Restore => {
            tweaks::log_line("=== a15_anim --restore ===");
            cmd_restore(privilege)
        }
        Action::Status => {
            cmd_status(privilege);
            0
        }
        Action::None => unreachable!(),
    };

    if failures > 0 {
        tweaks::log_line(&format!("Hoàn tất với {failures} lỗi/cảnh báo"));
        ExitCode::FAILURE
    } else {
        if opts.action != Action::Status {
            tweaks::log_line("Hoàn tất, không lỗi");
        }
        ExitCode::SUCCESS
    }
}
