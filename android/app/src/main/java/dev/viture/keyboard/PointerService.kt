package dev.viture.keyboard

import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.GestureDescription
import android.graphics.Path
import android.graphics.PixelFormat
import android.view.Gravity
import android.view.WindowManager
import android.view.accessibility.AccessibilityEvent
import android.widget.TextView

/** Accessibility touch fallback; does not inject physical mouse events. */
class PointerService : AccessibilityService() {
    companion object { var active: PointerService?=null; private set }
    private var cursor: TextView?=null
    private var x=200f; private var y=200f
    private var busy=false
    private var generation=0
    override fun onServiceConnected() {active=this}
    override fun onAccessibilityEvent(event: AccessibilityEvent?) {}
    override fun onInterrupt() {pause()}
    fun move(dx: Float,dy: Float) {
        val wm=getSystemService(WINDOW_SERVICE) as WindowManager
        val dm=resources.displayMetrics
        x=(x+dx).coerceIn(0f,(dm.widthPixels-24).coerceAtLeast(0).toFloat());y=(y+dy).coerceIn(0f,(dm.heightPixels-24).coerceAtLeast(0).toFloat())
        if(cursor==null) {cursor=TextView(this).apply {text="●";setTextColor(android.graphics.Color.CYAN);textSize=18f};wm.addView(cursor,params())} else wm.updateViewLayout(cursor,params())
    }
    private fun params()=WindowManager.LayoutParams(32,32,WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE,PixelFormat.TRANSLUCENT).apply{gravity=Gravity.TOP or Gravity.LEFT;this.x=this@PointerService.x.toInt();this.y=this@PointerService.y.toInt()}
    fun click() { stroke(x,y,x,y,60) }
    fun scroll(dy:Float) {val dm=resources.displayMetrics;stroke(dm.widthPixels/2f,dm.heightPixels/2f,dm.widthPixels/2f,(dm.heightPixels/2f-dy).coerceIn(1f,dm.heightPixels-1f),180)}
    private fun stroke(x0:Float,y0:Float,x1:Float,y1:Float,duration:Long) {
        if(busy)return
        val path=Path().apply {moveTo(x0,y0);if(x0!=x1||y0!=y1)lineTo(x1,y1)}
        busy=true;val epoch=generation
        val accepted=dispatchGesture(GestureDescription.Builder().addStroke(GestureDescription.StrokeDescription(path,0,duration)).build(),object:GestureResultCallback(){override fun onCompleted(g:GestureDescription?){if(epoch==generation)busy=false};override fun onCancelled(g:GestureDescription?){if(epoch==generation)busy=false}},null)
        if(!accepted)busy=false
    }
    fun pause() {generation++;busy=false;cursor?.let{(getSystemService(WINDOW_SERVICE) as WindowManager).removeView(it)};cursor=null}
    override fun onDestroy(){pause();active=null;super.onDestroy()}
}
