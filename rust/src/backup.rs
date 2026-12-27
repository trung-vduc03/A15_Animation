//! backup.rs — Lưu giá trị gốc (animation scale + debug props) ra JSON
//! trước khi áp dụng, để `--restore` có thể đưa máy về đúng trạng thái cũ.
//! Không bao giờ panic: mọi lỗi I/O trả về qua Result, nơi gọi tự quyết định
//! log warning rồi tiếp tục hay dừng.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;

use crate::tweaks::{self, DEBUG_PROPS};

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Backup {
    pub window_animation_scale: Option<String>,
    pub transition_animation_scale: Option<String>,
    pub animator_duration_scale: Option<String>,
    /// key = tên sysprop (vd "debug.sf.latch_unsignaled"), value = giá trị gốc.
    /// Nếu prop chưa từng được set, getprop trả về chuỗi rỗng — ta vẫn lưu lại
    /// chuỗi rỗng đó để --restore biết là "đưa về trống" chứ không phải bỏ qua.
    pub debug_props: BTreeMap<String, String>,
}

/// Chụp lại trạng thái hiện tại của mọi thứ mà `tweaks::apply_shell_safe`
/// có thể thay đổi. Gọi trước khi áp dụng bất kỳ tweak nào.
pub fn capture_current() -> Backup {
    let mut debug_props = BTreeMap::new();
    for prop in DEBUG_PROPS {
        debug_props.insert(prop.to_string(), tweaks::getprop(prop));
    }

    Backup {
        window_animation_scale: tweaks::settings_get("window_animation_scale"),
        transition_animation_scale: tweaks::settings_get("transition_animation_scale"),
        animator_duration_scale: tweaks::settings_get("animator_duration_scale"),
        debug_props,
    }
}

pub fn save(path: &str, backup: &Backup) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(backup)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    let mut f = std::fs::File::create(path)?;
    f.write_all(json.as_bytes())
}

pub fn load(path: &str) -> std::io::Result<Backup> {
    let data = std::fs::read_to_string(path)?;
    serde_json::from_str(&data).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
}

/// Đưa mọi giá trị trong `backup` trở lại máy. Bỏ qua từng mục lỗi riêng lẻ
/// (log qua closure `warn`) thay vì dừng giữa chừng — một node không tồn tại
/// nữa (vd sau khi update ROM) không được phép làm hỏng việc restore các
/// node còn lại.
pub fn restore(backup: &Backup, mut warn: impl FnMut(&str)) {
    if let Some(v) = &backup.window_animation_scale {
        if !tweaks::settings_put("window_animation_scale", v) {
            warn("không thể khôi phục window_animation_scale");
        }
    }
    if let Some(v) = &backup.transition_animation_scale {
        if !tweaks::settings_put("transition_animation_scale", v) {
            warn("không thể khôi phục transition_animation_scale");
        }
    }
    if let Some(v) = &backup.animator_duration_scale {
        if !tweaks::settings_put("animator_duration_scale", v) {
            warn("không thể khôi phục animator_duration_scale");
        }
    }
    for (prop, value) in &backup.debug_props {
        if !tweaks::setprop(prop, value) {
            warn(&format!("không thể khôi phục prop {prop}"));
        }
    }
}
