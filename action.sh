#!/system/bin/sh
# Chạy khi bạn bấm vào module trong KernelSU/Magisk Manager -> Action.
# Chỉ IN TRẠNG THÁI (an toàn, không đổi gì) — các lệnh thực sự thay đổi hệ
# thống (--apply/--restore/--compile-ui) cố tình KHÔNG gán vào đây, để
# tránh bấm nhầm. Chạy chúng bằng tay qua adb/Termux, xem README.

MODDIR=${0%/*}

if [ ! -x "$MODDIR/a15_anim" ]; then
	echo "Không tìm thấy binary a15_anim trong $MODDIR"
	exit 1
fi

"$MODDIR/a15_anim" "$MODDIR" --status

echo
echo "Để áp dụng / khôi phục, chạy tay (cần root):"
echo "  su -c \"$MODDIR/a15_anim --apply\""
echo "  su -c \"$MODDIR/a15_anim --apply --compile-ui\"   # + biên dịch AOT"
echo "  su -c \"$MODDIR/a15_anim --restore\""
