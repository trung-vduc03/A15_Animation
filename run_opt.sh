#!/system/bin/sh
# run_opt.sh — chạy thủ công SAU KHI DFRoot (DirtyFrag) đã cấp root tạm thời.
#
# KHÔNG đăng ký script này vào service.d/post-fs-data.d để tự chạy lúc
# early-boot — đúng theo yêu cầu thiết kế: DFRoot cấp root sau khi máy đã
# boot xong, sớm hơn thế thì su/KernelSU chưa sẵn sàng. Cách dùng thực tế:
# mở app DFRoot -> chờ root xong -> chạy tay script này (hoặc gán phím tắt
# qua Tasker/MacroDroid gọi `sh /data/adb/a15_anim/run_opt.sh`).
#
# Vị trí đặt gợi ý: /data/adb/a15_anim/ (cùng cấp với binary a15_anim).

set -u
MODDIR="$(cd "$(dirname "$0")" && pwd)"
BIN="$MODDIR/a15_anim"
LOG="/data/local/tmp/a15_opt.log"

log() {
	echo "[run_opt.sh] $1" | tee -a "$LOG" >&2
}

# 1) Có su không? Không có thì vẫn chạy tiếp ở chế độ non-root (--mode auto
#    tự hạ cấp), vì binary được thiết kế để không cần root vẫn làm được việc.
HAVE_SU=0
if command -v su >/dev/null 2>&1; then
	if su -c true >/dev/null 2>&1; then
		HAVE_SU=1
		log "Phát hiện su hoạt động (root tạm thời qua DFRoot đang có hiệu lực)"
	else
		log "Có binary su nhưng không cấp quyền (chưa DFRoot hoặc bị từ chối) — chạy ở chế độ non-root"
	fi
else
	log "Không tìm thấy su trên PATH — chạy ở chế độ non-root"
fi

# 2) Đảm bảo binary tồn tại và có quyền thực thi.
if [ ! -f "$BIN" ]; then
	log "LỖI: không tìm thấy $BIN"
	exit 1
fi
chmod 0755 "$BIN" 2>/dev/null

# 3) Chạy. Nếu có root thật sự thì chạy qua `su -c` để binary thấy euid=0
#    (detect::detect_privilege sẽ tự nhận ra); nếu không thì chạy thẳng dưới
#    UID hiện có (shell/Shizuku).
#
# Lưu ý: `su -c` nhận ĐÚNG MỘT chuỗi lệnh (giống `sh -c`), không phải mảng
# argv — nên phải gộp thành một chuỗi duy nhất trước khi gọi, chứ không
# truyền "$BIN" "$MODDIR" "$@" rời rạc (sẽ bị hiểu sai thành $0 $1 $2...).
run_bin() {
	cmd_str="\"$BIN\" \"$MODDIR\""
	for a in "$@"; do
		cmd_str="$cmd_str \"$a\""
	done

	if [ "$HAVE_SU" -eq 1 ]; then
		su -c "$cmd_str"
	else
		eval "$cmd_str"
	fi
}

log "Chạy: a15_anim --apply $*"
run_bin --apply "$@"
STATUS=$?

if [ "$STATUS" -ne 0 ]; then
	log "a15_anim thoát với mã lỗi $STATUS — xem chi tiết ở $LOG"
else
	log "Hoàn tất."
fi

exit "$STATUS"
