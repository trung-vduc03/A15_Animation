package dev.a15anim.hook

import de.robv.android.xposed.IXposedHookLoadPackage
import de.robv.android.xposed.XC_MethodHook
import de.robv.android.xposed.XposedBridge
import de.robv.android.xposed.XposedHelpers
import de.robv.android.xposed.callbacks.XC_LoadPackage.LoadPackageParam
import java.io.File

/**
 * Companion LSPosed module cho a15_anim — CHỦ ĐÍCH thu hẹp phạm vi còn hai
 * tiến trình: SystemUI và One UI Home (launcher). Không bao giờ mở rộng
 * TARGET_PACKAGES bằng cách quét gói cài trên máy; danh sách phải là hằng
 * số tĩnh, review được bằng mắt.
 *
 * VỀ TÍNH XÁC THỰC CỦA CÁC TÊN LỚP/HÀM: hai class dưới đây
 * (KeyguardSecLegacyUnlockAnimationControllerImpl và RectFSpringAnim)
 * KHÔNG phải tự bịa — mình đọc trực tiếp mã nguồn thật để lấy:
 *  - KeyguardSecLegacyUnlockAnimationControllerImpl#playAppUnlockAnimation:
 *    từ mã nguồn module LSPosed mã nguồn mở "Fluid Motion"
 *    (github.com/hychian/fluid-motion, file AppUnlock.java), test trên
 *    Galaxy Tab S9 / One UI 8.5 (Android 16).
 *  - RectFSpringAnim: xác nhận trực tiếp từ mã nguồn AOSP Launcher3/
 *    Quickstep (gói com.android.quickstep.util), không chỉ dựa vào một
 *    repo bên thứ ba.
 * Cả hai đều CHƯA được test trên đúng One UI 9 (Android 16, A15/Helio
 * G99) của bạn — có thể Samsung đã đổi tên ở bản này. safeHook/
 * safeHookMethod bên dưới vẫn tolerate việc đó: nếu không khớp, chỉ log
 * "bỏ qua", không crash SystemUI/Launcher. Hãy tự xác nhận lại bằng jadx
 * trước khi tin tưởng dùng lâu dài.
 */
class HookEntry : IXposedHookLoadPackage {

    companion object {
        private const val TAG = "[a15_anim]"

        // Phải khớp với tweaks::TARGET_PACKAGES bên Rust. Hai nơi lặp lại
        // độc lập (không build chung) để không ai lỡ nới scope một phía mà
        // quên phía kia.
        private val TARGET_PACKAGES = setOf(
            "com.android.systemui",
            "com.sec.android.app.launcher",
        )

        // File cờ do a15_anim (binary Rust) ghi ra; "1" = người dùng truyền
        // --enable-blur ở lần --apply gần nhất, "0"/không có file = mặc
        // định tắt blur nặng.
        private const val BLUR_FLAG_PATH = "/data/local/tmp/a15_anim_blur_enabled"

        // Nguồn: github.com/hychian/fluid-motion, app/src/main/java/dev/
        // flexy/fluidmotion/AppUnlock.java (xem ghi chú lớp ở trên).
        private const val UNLOCK_ANIM_CONTROLLER =
            "com.android.systemui.keyguard.KeyguardSecLegacyUnlockAnimationControllerImpl"
        private const val UNLOCK_ANIM_METHOD = "playAppUnlockAnimation"

        // Giảm thời lượng animator bên trong khối mở-khoá-vào-app còn 85%
        // — nhanh hơn một chút cho cảm giác "nhạy" hơn, KHÔNG rút về 0 như
        // kiểu tắt animation trong Developer options (sẽ mất hẳn độ mượt).
        private const val UNLOCK_ANIM_SPEEDUP = 0.85

        // Đếm số lần đang ở TRONG playAppUnlockAnimation, dùng để giới hạn
        // hook ValueAnimator#setDuration (toàn cục trong tiến trình) chỉ
        // tác động đúng animation này, không đụng animation khác của
        // SystemUI. @Volatile vì before/after có thể chạy trên luồng khác
        // luồng UI (Binder) theo đúng ghi chú của chính Fluid Motion.
        @Volatile
        private var insideUnlockAnim = 0
    }

    override fun handleLoadPackage(lpparam: LoadPackageParam) {
        // Guard phòng hờ thứ hai: dù Manager LSPosed có lỡ bật scope rộng
        // hơn, hook cũng không chạy ở bất kỳ process nào khác ngoài hai
        // package này. Scope "thật" vẫn phải được set đúng trong LSPosed
        // Manager (chỉ tick com.android.systemui và
        // com.sec.android.app.launcher) — guard này không thay thế việc đó.
        if (lpparam.packageName !in TARGET_PACKAGES) return

        log("Nạp hook cho ${lpparam.packageName} (process=${lpparam.processName})")

        when (lpparam.packageName) {
            "com.android.systemui" -> hookSystemUi(lpparam)
            "com.sec.android.app.launcher" -> hookLauncher(lpparam)
        }
    }

    private fun blurRequested(): Boolean =
        runCatching { File(BLUR_FLAG_PATH).readText().trim() == "1" }.getOrDefault(false)

    private fun hookSystemUi(lpparam: LoadPackageParam) {
        // --- Giảm nhẹ thời lượng animation "mở khoá -> vào thẳng app" ---
        // Bước 1: đánh dấu đang ở trong playAppUnlockAnimation (before tăng
        // cờ, after giảm cờ) — KHÔNG đổi gì ở chính method này, chỉ dùng để
        // giới hạn phạm vi hook ValueAnimator#setDuration ở bước 2.
        safeHookBeforeAfter(
            lpparam,
            UNLOCK_ANIM_CONTROLLER,
            UNLOCK_ANIM_METHOD,
            before = { insideUnlockAnim++ },
            after = { insideUnlockAnim = (insideUnlockAnim - 1).coerceAtLeast(0) },
        )

        // Bước 2: ValueAnimator là lớp Android chuẩn (không cần tìm qua
        // classLoader của app), nên hook trực tiếp bằng lớp Java thật.
        // Chỉ thực sự rút ngắn duration khi cờ insideUnlockAnim > 0 — animator
        // của mọi chỗ khác trong SystemUI (thông báo, QS, status bar...)
        // không bị đụng tới.
        try {
            XposedHelpers.findAndHookMethod(
                android.animation.ValueAnimator::class.java,
                "setDuration",
                Long::class.javaPrimitiveType,
                object : XC_MethodHook() {
                    override fun beforeHookedMethod(param: MethodHookParam) {
                        if (insideUnlockAnim <= 0) return
                        val original = param.args[0] as? Long ?: return
                        if (original <= 0L) return
                        param.args[0] = (original * UNLOCK_ANIM_SPEEDUP).toLong().coerceAtLeast(1L)
                    }
                },
            )
            log("Hook OK: ValueAnimator#setDuration (giảm tốc animation mở khoá vào app)")
        } catch (t: Throwable) {
            log("Bỏ qua hook ValueAnimator#setDuration: ${t.message}")
        }

        if (blurRequested()) {
            log(
                "Cờ blur đang BẬT nhưng chưa có hook blur thật (tính năng blur là UI " +
                    "flag riêng của One UI, mình chưa xác nhận được tên field/method " +
                    "thật — cần bạn tự jadx SystemUI để tìm, xem README)",
            )
        } else {
            log("Cờ blur TẮT (mặc định) — không đụng gì tới blur")
        }
    }

    private fun hookLauncher(lpparam: LoadPackageParam) {
        // RectFSpringAnim: xác nhận có thật trong mã nguồn AOSP Launcher3/
        // Quickstep (com.android.quickstep.util), dùng cho hiệu ứng lò xo
        // khi mở/đóng app từ launcher. One UI Home dựa trên Launcher3 nên
        // nhiều khả năng vẫn còn gói/tên lớp này — nhưng field nội bộ
        // (stiffness/damping) là private và KHÔNG xác nhận được tên chính
        // xác chỉ qua tìm kiếm, nên ở đây mình chỉ xác nhận lớp tồn tại
        // (log OK) thay vì đoán tên field, để không lặp lại đúng lỗi "bịa
        // đặt" mà bạn đã yêu cầu tránh.
        safeHook(lpparam, "com.android.quickstep.util.RectFSpringAnim") { clazz ->
            log(
                "Tìm thấy ${clazz.name} trên ROM này — mở lớp này bằng jadx để tìm " +
                    "đúng field stiffness/damping rồi báo lại, mình viết tiếp phần " +
                    "tinh chỉnh animation mở/đóng app từ launcher.",
            )
        }
    }

    /** Hook một field tĩnh/kiểm tra sự tồn tại của class — không ném exception ra ngoài. */
    private fun safeHook(
        lpparam: LoadPackageParam,
        className: String,
        block: (Class<*>) -> Unit,
    ) {
        try {
            val clazz = XposedHelpers.findClass(className, lpparam.classLoader)
            block(clazz)
            log("Hook OK: $className")
        } catch (t: Throwable) {
            log("Bỏ qua hook $className (không khớp bản ROM này): ${t.message}")
        }
    }

    /**
     * Hook một method cụ thể bằng XC_MethodHook, bọc try/catch ở NGOÀI
     * findAndHookMethod (lỗi "không tìm thấy method" không được làm crash
     * SystemUI/Launcher) VÀ bên trong afterHookedMethod (một exception ném
     * từ trong callback cũng không được lan ra ngoài runtime Xposed).
     */
    private fun safeHookMethod(
        lpparam: LoadPackageParam,
        className: String,
        methodName: String,
        after: (XC_MethodHook.MethodHookParam) -> Unit,
    ) {
        try {
            val clazz = XposedHelpers.findClass(className, lpparam.classLoader)
            XposedHelpers.findAndHookMethod(
                clazz,
                methodName,
                object : XC_MethodHook() {
                    override fun afterHookedMethod(param: MethodHookParam) {
                        try {
                            after(param)
                        } catch (t: Throwable) {
                            log("Lỗi trong hook $className#$methodName, bỏ qua lần này: ${t.message}")
                        }
                    }
                },
            )
            log("Hook OK: $className#$methodName")
        } catch (t: Throwable) {
            log("Bỏ qua hook $className#$methodName (không khớp bản ROM này): ${t.message}")
        }
    }

    /**
     * Hook một method với cả before lẫn after (vd để đếm "đang ở trong
     * method X hay không"), bọc try/catch hai lớp giống safeHookMethod.
     */
    private fun safeHookBeforeAfter(
        lpparam: LoadPackageParam,
        className: String,
        methodName: String,
        before: (XC_MethodHook.MethodHookParam) -> Unit,
        after: (XC_MethodHook.MethodHookParam) -> Unit,
    ) {
        try {
            val clazz = XposedHelpers.findClass(className, lpparam.classLoader)
            XposedHelpers.findAndHookMethod(
                clazz,
                methodName,
                object : XC_MethodHook() {
                    override fun beforeHookedMethod(param: MethodHookParam) {
                        try {
                            before(param)
                        } catch (t: Throwable) {
                            log("Lỗi before-hook $className#$methodName, bỏ qua lần này: ${t.message}")
                        }
                    }

                    override fun afterHookedMethod(param: MethodHookParam) {
                        try {
                            after(param)
                        } catch (t: Throwable) {
                            log("Lỗi after-hook $className#$methodName, bỏ qua lần này: ${t.message}")
                        }
                    }
                },
            )
            log("Hook OK: $className#$methodName")
        } catch (t: Throwable) {
            log("Bỏ qua hook $className#$methodName (không khớp bản ROM này): ${t.message}")
        }
    }

    private fun log(msg: String) {
        XposedBridge.log("$TAG $msg")
    }
}
