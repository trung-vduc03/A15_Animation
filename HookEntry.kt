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
 * QUAN TRỌNG VỀ TÍNH XÁC THỰC: các class/method bên dưới được đánh dấu TODO
 * là CHỖ TRỐNG — theo đúng yêu cầu gốc ("tuyệt đối không bịa đặt"), file
 * này không tự chế tên lớp/hàm nội bộ của One UI 9 vì mỗi bản build Samsung
 * có thể khác nhau và việc đoán sai sẽ chỉ tạo cảm giác "có vẻ hoạt động"
 * trong khi thực chất không hook được gì. Hãy tự xác nhận bằng jadx/apktool
 * trên đúng file SystemUI/Launcher lấy từ máy A15 của bạn rồi điền vào.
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
        // --- Ví dụ 1: đổi đường cong interpolator sang "nhanh-mượt" hơn ---
        // KHÔNG đổi animation scale/duration ở đây (việc đó Rust binary đã
        // lo qua Settings.Global), chỉ đổi SHAPE của đường cong nếu One UI
        // 9 expose field tương tự AOSP Interpolators.
        //
        // TODO: xác nhận lại bằng jadx trước khi bật thật:
        //  - Tên lớp thật (thường nằm trong
        //    com.android.systemui.animation hoặc gói riêng kiểu
        //    com.samsung.android.systemui.*)
        //  - Tên field tĩnh kiểu android.view.animation.Interpolator
        safeHook(lpparam, "com.android.systemui.animation.Interpolators") { clazz ->
            val fastSmooth = XposedHelpers.getStaticObjectField(clazz, "LINEAR_OUT_SLOW_IN")
            XposedHelpers.setStaticObjectField(clazz, "FAST_OUT_SLOW_IN", fastSmooth) // TODO: tên field thật
        }

        // --- Ví dụ 2: giảm độ trễ một chuyển cảnh cụ thể ---
        // Khung minh hoạ cách hook một method trả về thời lượng (ms) của
        // một transition và ép nó về giá trị nhỏ hơn, KHÔNG tắt hẳn (giữ độ
        // mượt "dòng S" theo yêu cầu, không phải animation=0 kiểu dev mode).
        //
        // TODO: thay "<TODO_ClassName>" và "<todoMethodName>" bằng thực tế.
        safeHookMethod(
            lpparam,
            className = "<TODO_ClassName>",
            methodName = "<todoMethodName>",
        ) { param ->
            val original = param.result as? Long ?: return@safeHookMethod
            val faster = (original * 0.8).toLong().coerceAtLeast(1L)
            param.result = faster
        }

        if (blurRequested()) {
            log(
                "Cờ blur đang BẬT nhưng chưa có hook blur thật (cần class/method " +
                    "thật của One UI, xem TODO trong hookSystemUi())",
            )
        } else {
            log("Cờ blur TẮT (mặc định) — không đụng gì tới blur")
        }
    }

    private fun hookLauncher(lpparam: LoadPackageParam) {
        // One UI Home không phải AOSP Launcher3 thuần — cần tự dò bằng
        // jadx trên đúng bản launcher cài trên máy.
        safeHook(lpparam, "<TODO_LauncherTransitionClass>") { clazz ->
            log("TODO: điền method/field thật của ${clazz.name} tại đây")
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

    private fun log(msg: String) {
        XposedBridge.log("$TAG $msg")
    }
}
