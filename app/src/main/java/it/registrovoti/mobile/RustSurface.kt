package it.registrovoti.mobile

import android.app.ActivityManager
import android.content.ClipboardManager
import android.content.Context
import android.graphics.Rect
import android.opengl.GLSurfaceView
import android.os.Bundle
import android.os.SystemClock
import android.provider.Settings
import android.text.InputType
import android.text.Selection
import android.text.SpannableStringBuilder
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.VelocityTracker
import android.view.ViewConfiguration
import android.view.View
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputMethodManager
import androidx.core.view.ViewCompat
import androidx.core.view.accessibility.AccessibilityNodeInfoCompat
import androidx.customview.widget.ExploreByTouchHelper
import org.json.JSONArray
import org.json.JSONObject
import javax.microedition.khronos.egl.EGLConfig
import javax.microedition.khronos.opengles.GL10

internal class RustSurface(
    context: Context,
    private val services: AndroidServices,
    private val command: (JSONObject) -> Unit
) : GLSurfaceView(context) {
    private val keyboard = context.getSystemService(InputMethodManager::class.java)
    private var ime = ""
    private var note: JSONArray? = null
    private var noteRevision = 0L
    private var noteConnection: NoteConnection? = null
    private val controls = Controls(this)
    private val redraw = Runnable { requestRender() }
    private val touchSettings = ViewConfiguration.get(context)
    private var touchVelocity: VelocityTracker? = null
    @Volatile private var animatePages = true
    @Volatile var topInset = 0
    @Volatile private var paused = false
    private val es = if (context.getSystemService(ActivityManager::class.java)
            .deviceConfigurationInfo.reqGlEsVersion >= 0x30000) 3 else 2

    init {
        isFocusableInTouchMode = true
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_YES
        ViewCompat.setAccessibilityDelegate(this, controls)
        setEGLContextClientVersion(es)
        setRenderer(object : Renderer {
            private var w=0
            private var h=0

            override fun onSurfaceCreated(gl:GL10?, config:EGLConfig?) { Rust.surface(es) }
            override fun onSurfaceChanged(gl:GL10?, width:Int, height:Int) { w=width; h=height }
            override fun onDrawFrame(gl:GL10?) {
                if (paused || w<=0 || h<=0) return
                val result=JSONObject(Rust.frame(services.session,w,h,resources.displayMetrics.density,
                    resources.configuration.fontScale,topInset,SystemClock.elapsedRealtimeNanos()/1.0e9,animatePages,services.drain()))
                val delay=result.getLong("delay")
                if (delay==0L) requestRender()
                post {
                    val commands=result.getJSONArray("commands")
                    for (i in 0 until commands.length()) command(commands.getJSONObject(i))
                    if (paused || !isAttachedToWindow) return@post
                    result.optJSONArray("nodes")?.let { controls.update(it) }
                    val focus=result.getString("ime")
                    val snapshot=result.optJSONArray("note")
                    // A frame in flight must not roll back text already entered on the UI thread.
                    val moved = snapshot!=null && result.optLong("revision")==noteRevision &&
                        snapshot.toString()!=note?.toString()
                    if (ime!=focus || moved) {
                        noteConnection=null
                        note=snapshot
                        noteRevision=result.optLong("revision")
                        ime=focus
                        if (focus.isEmpty()) keyboard.hideSoftInputFromWindow(windowToken,0)
                        else {
                            requestFocus()
                            keyboard.restartInput(this@RustSurface)
                            keyboard.showSoftInput(this@RustSurface,InputMethodManager.SHOW_IMPLICIT)
                        }
                    }
                    removeCallbacks(redraw)
                    if (delay in 1L until 60000L) postDelayed(redraw,delay)
                }
            }
        })
        renderMode=RENDERMODE_WHEN_DIRTY
    }

    override fun onPause() {
        paused = true
        touchVelocity?.recycle()
        touchVelocity = null
        removeCallbacks(redraw)
        queueEvent { Rust.surface(0) }
        super.onPause()
    }

    override fun onResume() {
        animatePages = Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) > 0f
        paused = false
        super.onResume()
    }

    override fun onTouchEvent(event: MotionEvent): Boolean {
        val phase=when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> "down"
            MotionEvent.ACTION_MOVE -> "move"
            MotionEvent.ACTION_UP -> "up"
            MotionEvent.ACTION_CANCEL -> "cancel"
            else -> return true
        }
        if (phase=="down") {
            touchVelocity?.recycle()
            touchVelocity=VelocityTracker.obtain()
        }
        touchVelocity?.addMovement(event)
        var velocity=0f
        if (phase=="up") {
            touchVelocity?.let {
                it.computeCurrentVelocity(1000,touchSettings.scaledMaximumFlingVelocity.toFloat())
                if (kotlin.math.abs(it.yVelocity)>kotlin.math.abs(it.xVelocity)) velocity=it.yVelocity
            }
        }
        if (phase=="up" || phase=="cancel") {
            touchVelocity?.recycle()
            touchVelocity=null
        }
        services.event(phase,"x" to event.x,"y" to event.y,"velocityY" to velocity)
        if (phase=="up") performClick()
        return true
    }

    override fun performClick():Boolean { super.performClick(); return true }

    override fun dispatchHoverEvent(event: MotionEvent):Boolean =
        controls.dispatchHoverEvent(event) || super.dispatchHoverEvent(event)

    override fun onCheckIsTextEditor()=ime.isNotEmpty()

    private fun key(value:String,ctrl:Boolean=false) = services.event("key","text" to value,"ctrl" to ctrl)

    override fun onKeyPreIme(keyCode:Int,event:KeyEvent):Boolean {
        if (keyCode==KeyEvent.KEYCODE_BACK && event.action==KeyEvent.ACTION_UP && ime.isNotEmpty()) services.event("blur")
        return super.onKeyPreIme(keyCode,event)
    }

    override fun onKeyDown(code:Int,event:KeyEvent):Boolean {
        if (ime.isEmpty()) return super.onKeyDown(code,event)
        when {
            code==KeyEvent.KEYCODE_DEL -> key("Backspace")
            code==KeyEvent.KEYCODE_FORWARD_DEL -> key("Delete")
            code==KeyEvent.KEYCODE_ENTER && ime.startsWith("note:") -> key("Enter")
            code==KeyEvent.KEYCODE_ENTER || code==KeyEvent.KEYCODE_ESCAPE -> services.event("blur")
            code==KeyEvent.KEYCODE_DPAD_LEFT -> key("ArrowLeft")
            code==KeyEvent.KEYCODE_DPAD_RIGHT -> key("ArrowRight")
            code==KeyEvent.KEYCODE_A && event.isCtrlPressed -> key("A",true)
            code==KeyEvent.KEYCODE_V && event.isCtrlPressed -> {
                context.getSystemService(ClipboardManager::class.java).primaryClip?.getItemAt(0)?.text?.let {
                    services.event("paste","text" to it.toString())
                }
            }
            event.unicodeChar>=32 -> services.event("text","text" to String(Character.toChars(event.unicodeChar)))
            else -> return super.onKeyDown(code,event)
        }
        return true
    }

    override fun onCreateInputConnection(info: EditorInfo): InputConnection? {
        if (ime.isEmpty()) return null
        val kind=ime.substringBefore(':')
        info.inputType=when(kind) {
            "email" -> InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS
            "password" -> InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
            "decimal" -> InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_DECIMAL
            "note" -> InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE
            else -> InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
        }
        info.imeOptions=EditorInfo.IME_FLAG_NO_EXTRACT_UI or EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING or
            if (kind=="note") EditorInfo.IME_ACTION_NONE else EditorInfo.IME_ACTION_DONE
        if (kind=="note") {
            val initial = note ?: return null
            return NoteConnection(initial, info).also { noteConnection=it }
        }
        return object: BaseInputConnection(this,true) {
            private var composing: String? = null
            override fun setComposingText(text:CharSequence?, newCursorPosition:Int):Boolean {
                if (composing==null) services.event("compose")
                composing=text?.toString().orEmpty()
                services.event("preedit","text" to composing)
                return true
            }
            override fun commitText(text:CharSequence?, newCursorPosition:Int):Boolean {
                services.event(if (composing!=null) "commit" else "text","text" to text?.toString().orEmpty())
                if (composing!=null) services.event("end")
                composing=null
                return true
            }
            override fun finishComposingText():Boolean {
                composing?.let {commitText(it,1)}
                return true
            }
            override fun deleteSurroundingText(beforeLength:Int, afterLength:Int):Boolean {
                repeat(beforeLength.coerceIn(0,4096)){key("Backspace")}
                repeat(afterLength.coerceIn(0,4096)){key("Delete")}
                return true
            }
            override fun performEditorAction(actionCode:Int):Boolean {
                finishComposingText()
                services.event("blur")
                return true
            }
        }
    }

    // Let Android apply the entire IME edit, including corrections that replace an earlier word.
    private inner class NoteConnection(initial: JSONArray, info: EditorInfo) :
        BaseInputConnection(this@RustSurface, true) {
        private val owner = services.owner
        private val buffer = SpannableStringBuilder(initial.getString(0))
        private var depth = 0

        init {
            info.initialSelStart = Character.offsetByCodePoints(buffer, 0, initial.getInt(1))
            info.initialSelEnd = Character.offsetByCodePoints(buffer, 0, initial.getInt(2))
            Selection.setSelection(buffer, info.initialSelStart, info.initialSelEnd)
        }

        override fun getEditable() = buffer
        override fun beginBatchEdit(): Boolean { depth++; return true }
        override fun endBatchEdit(): Boolean {
            if (depth>0) depth--
            publish()
            return depth>0
        }

        override fun setSelection(start: Int, end: Int) =
            super.setSelection(start, end).also { publish() }

        private fun publish() {
            if (depth!=0 || this!==noteConnection || services.owner!=owner) return
            val start = Selection.getSelectionStart(buffer)
            val end = Selection.getSelectionEnd(buffer)
            if (start<0 || end<0) return
            val next = JSONArray().put(buffer.toString())
                .put(Character.codePointCount(buffer, 0, start))
                .put(Character.codePointCount(buffer, 0, end))
            if (next.toString()!=note?.toString()) {
                note = next
                services.event("noteEdit", "owner" to owner, "field" to ime,
                    "note" to next, "revision" to ++noteRevision)
            }
            keyboard.updateSelection(this@RustSurface, start, end,
                getComposingSpanStart(buffer), getComposingSpanEnd(buffer))
        }
    }

    // Expose the positions and descriptions of Rust widgets to TalkBack without a second UI.
    private inner class Controls(view:View):ExploreByTouchHelper(view) {
        private var nodes=JSONArray()
        fun update(items:JSONArray) {
            nodes=items
            invalidateRoot()
        }
        private fun bounds(id:Int):Rect {
            val r=nodes.getJSONArray(id).getJSONArray(0)
            return Rect(r.getInt(0),r.getInt(1),r.getInt(2),r.getInt(3))
        }

        override fun getVirtualViewAt(x:Float,y:Float):Int =
            (nodes.length()-1 downTo 0).firstOrNull { bounds(it).contains(x.toInt(),y.toInt()) } ?: INVALID_ID

        override fun getVisibleVirtualViews(ids:MutableList<Int>) {
            for (i in 0 until nodes.length()) ids.add(i)
        }

        override fun onPopulateNodeForHost(node: AccessibilityNodeInfoCompat) {
            super.onPopulateNodeForHost(node)
            node.isScrollable=true
            node.addAction(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD)
            node.addAction(AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD)
        }

        override fun onPopulateNodeForVirtualView(id:Int,node:AccessibilityNodeInfoCompat) {
            val data=nodes.optJSONArray(id)
            if (data==null) {
                node.text=""
                node.setBoundsInParent(Rect())
                return
            }
            val role=data.getString(1)
            val editable=role=="field" || role=="password"
            node.setBoundsInParent(bounds(id))
            node.className=when {
                editable -> "android.widget.EditText"
                role=="text" -> "android.widget.TextView"
                else -> "android.widget.Button"
            }
            node.isPassword=role=="password"
            node.text=data.getString(2)
            node.isSelected=role=="selected"
            node.isEditable=editable
            node.isClickable=role!="text"
            if (node.isClickable) node.addAction(AccessibilityNodeInfo.ACTION_CLICK)
            if (editable) node.addAction(AccessibilityNodeInfo.ACTION_SET_TEXT)
        }

        override fun onPerformActionForVirtualView(id:Int, action:Int, args:Bundle?):Boolean {
            if (id !in 0 until nodes.length()) return false
            if (action!=AccessibilityNodeInfo.ACTION_CLICK && action!=AccessibilityNodeInfo.ACTION_SET_TEXT) return false
            val rect=bounds(id)
            val x=rect.centerX()
            val y=rect.centerY()
            services.event("down","x" to x,"y" to y)
            postDelayed({
                services.event("up","x" to x,"y" to y)
                if (action==AccessibilityNodeInfo.ACTION_SET_TEXT) postDelayed({
                    key("A",true)
                    val replacement = args?.getCharSequence(
                        AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE)?.toString().orEmpty()
                    if (replacement.isEmpty()) key("Backspace")
                    else services.event("text", "text" to replacement)
                },80)
            },48)
            sendEventForVirtualView(id,AccessibilityEvent.TYPE_VIEW_CLICKED)
            return true
        }
    }

    override fun performAccessibilityAction(action:Int,arguments:Bundle?):Boolean {
        if (action==AccessibilityNodeInfo.ACTION_SCROLL_FORWARD || action==AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD) {
            services.event("scroll","dy" to height*(if(action==AccessibilityNodeInfo.ACTION_SCROLL_FORWARD) -0.75 else 0.75))
            return true
        }
        return super.performAccessibilityAction(action,arguments)
    }
}
