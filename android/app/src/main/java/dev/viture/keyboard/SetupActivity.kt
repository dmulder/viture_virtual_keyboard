package dev.viture.keyboard

import android.app.Activity
import android.os.Bundle
import android.content.Intent
import android.hardware.camera2.CameraManager
import android.provider.Settings
import android.widget.*

class SetupActivity : Activity() {
    override fun onCreate(state:Bundle?) {
        super.onCreate(state)
        val root=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;setPadding(24,24,24,24)}
        root.addView(TextView(this).apply{text="Surface Input — development build\nA stable desk or tray is required. No reliability guarantee without a surface.\nSkeletal provider is unavailable pending supported VITURE integration. Manual keyboard works; optical typing is not enabled."})
        fun button(label:String,action:()->Unit){root.addView(Button(this).apply{text=label;setOnClickListener{action()}})}
        button("1. Enable keyboard"){startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS))}
        button("2. Select keyboard"){(getSystemService(INPUT_METHOD_SERVICE) as android.view.inputmethod.InputMethodManager).showInputMethodPicker()}
        button("3. Optional pointer accessibility"){startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))}
        button("Emergency pause / release"){SurfaceIme.active?.releaseAll();PointerService.active?.pause()}
        val report=TextView(this)
        button("Inspect Camera2 inventory (no capture)") {
            report.text=try{val m=getSystemService(CAMERA_SERVICE) as CameraManager;"Android ${android.os.Build.VERSION.RELEASE} / API ${android.os.Build.VERSION.SDK_INT}\n"+m.cameraIdList.joinToString("\n"){id-> val c=m.getCameraCharacteristics(id);"Camera $id facing=${c.get(android.hardware.camera2.CameraCharacteristics.LENS_FACING)} capabilities=${c.get(android.hardware.camera2.CameraCharacteristics.REQUEST_AVAILABLE_CAPABILITIES)?.joinToString()}"}}catch(e:Exception){"Inventory unavailable: ${e.javaClass.simpleName}"}
        }
        root.addView(report)
        root.addView(EditText(this).apply{hint="Local typing test — never recorded";inputType=android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS})
        setContentView(ScrollView(this).apply{addView(root)})
    }
}
