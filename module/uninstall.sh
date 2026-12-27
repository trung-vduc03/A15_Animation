#!/system/bin/sh
MODDIR=${0%/*}
[ -x "$MODDIR/a15_anim" ] && "$MODDIR/a15_anim" "$MODDIR" --restore >/dev/null 2>&1
