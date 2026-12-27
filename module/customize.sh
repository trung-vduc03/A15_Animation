#!/system/bin/sh
# shellcheck disable=SC2154
# $MODPATH, ui_print, set_perm do ksud/magiskd cung cấp lúc flash.

ui_print "- A15 Anim: kiểm tra kiến trúc CPU"
case "$ARCH" in
"arm64") : ;;
*)
	ui_print "*********************************************************"
	ui_print "! Chỉ hỗ trợ arm64 (Galaxy A15 4G). Dừng cài đặt."
	abort "*********************************************************"
	;;
esac

ui_print "- Cấp quyền thực thi cho a15_anim"
set_perm "$MODPATH/a15_anim" 0 0 0755
set_perm "$MODPATH/service.sh" 0 0 0755
set_perm "$MODPATH/action.sh" 0 0 0755
set_perm "$MODPATH/uninstall.sh" 0 0 0755

ui_print "- Cài đặt xong."
ui_print "- Module chỉ thật sự áp dụng tweak khi máy ĐANG CÓ ROOT (qua DFRoot)."
ui_print "- Nếu DFRoot đã bật 'Start on Boot', service.sh sẽ tự chạy sau khi boot xong."
ui_print "- Không thì chạy tay: nhấn vào module trong Manager -> Action,"
ui_print "  hoặc 'su -c \"/data/adb/modules/a15_anim/a15_anim --apply\"'."
