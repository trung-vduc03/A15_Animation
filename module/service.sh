#!/system/bin/sh
# service.sh chỉ chạy nếu ksud/magiskd đã xử lý được module này ở service
# stage — tức là máy ĐANG CÓ ROOT tại thời điểm đó (ví dụ DFRoot đã bật
# "Start on Boot" nên KernelSU được nạp sớm, giống cách Encore Tweaks và
# A15 Cool Companion của bạn đang hoạt động). Nếu bạn dùng DFRoot kiểu bấm
# tay sau khi mở khoá màn hình, service.sh này sẽ KHÔNG chạy lần nào cả
# (vì lúc ksud xử lý service stage chưa có root) — khi đó dùng Action trong
# Manager hoặc chạy tay qua adb (xem README).

MODDIR=${0%/*}

until [ "$(getprop sys.boot_completed)" = "1" ]; do
	sleep 5
done

# Chờ thêm sau Encore (~boot+40s) và A15 Cool (~boot+45s) để không cạnh
# tranh I/O/CPU lúc hai module kia vừa áp tweak CPU/GPU xong.
sleep 55

"$MODDIR/a15_anim" "$MODDIR" --apply >/dev/null 2>&1 &
