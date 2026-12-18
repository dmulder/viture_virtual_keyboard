package dev.viture.keyboard

import android.inputmethodservice.InputMethodService
import android.os.SystemClock
import android.view.KeyEvent
import android.view.View
import android.widget.Button
import android.widget.LinearLayout

/** Literal text; input is never retained, predicted or logged. */
class SurfaceIme : InputMethodService() {
    private val held = linkedMapOf<Int, Long>()
    private var modifiers = 0
    companion object { var active: SurfaceIme? = null; private set }
    override fun onStartInput(info: android.view.inputmethod.EditorInfo?, restarting: Boolean) { super.onStartInput(info,restarting); releaseAll(); active=this }
    override fun onFinishInput() { releaseAll(); active=null; super.onFinishInput() }
    override fun onDestroy() { releaseAll(); if(active===this) active=null; super.onDestroy() }
    fun releaseAll() { held.keys.toList().forEach { raw(it,false) }; modifiers=0 }
    fun raw(code: Int, down: Boolean) {
        val now=SystemClock.uptimeMillis()
        val mask=when(code) { KeyEvent.KEYCODE_SHIFT_LEFT->KeyEvent.META_SHIFT_ON; KeyEvent.KEYCODE_CTRL_LEFT->KeyEvent.META_CTRL_ON; KeyEvent.KEYCODE_ALT_LEFT->KeyEvent.META_ALT_ON; KeyEvent.KEYCODE_META_LEFT->KeyEvent.META_META_ON; else->0 }
        if(down) modifiers=modifiers or mask else modifiers=modifiers and mask.inv()
        val start=if(down) held.getOrPut(code){now} else held.remove(code)?:now
        currentInputConnection?.sendKeyEvent(KeyEvent(start,now,if(down) KeyEvent.ACTION_DOWN else KeyEvent.ACTION_UP,code,0,modifiers))
    }
    fun literal(text: String) { currentInputConnection?.commitText(text,1) }
    override fun onCreateInputView(): View {
        val root=LinearLayout(this).apply { orientation=LinearLayout.VERTICAL }
        val control=LinearLayout(this)
        control.addView(Button(this).apply { text="Pause / release"; setOnClickListener { releaseAll(); PointerService.active?.pause() } })
        control.addView(Button(this).apply { text="Change keyboard"; setOnClickListener { (getSystemService(INPUT_METHOD_SERVICE) as android.view.inputmethod.InputMethodManager).showInputMethodPicker() } })
        root.addView(control)
        // Usable manual fallback while skeletal acquisition is being validated.
        for(row in listOf("1234567890-=", "qwertyuiop[]", "asdfghjkl;'", "zxcvbnm,./")) {
            val line=LinearLayout(this)
            for(c in row) line.addView(Button(this).apply { text=c.toString(); minWidth=0; setOnClickListener { literal(c.toString()) } },LinearLayout.LayoutParams(0,48,1f))
            root.addView(line)
        }
        val line=LinearLayout(this)
        for((label,code) in listOf("Space" to KeyEvent.KEYCODE_SPACE,"Tab" to KeyEvent.KEYCODE_TAB,"Backspace" to KeyEvent.KEYCODE_DEL,"Enter" to KeyEvent.KEYCODE_ENTER)) line.addView(Button(this).apply { text=label; setOnClickListener {raw(code,true);raw(code,false)} },LinearLayout.LayoutParams(0,56,1f))
        root.addView(line);return root
    }
}
