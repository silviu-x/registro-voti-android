package it.registrovoti.mobile

import java.io.ByteArrayOutputStream
import java.io.InputStream
import java.time.LocalDate
import org.json.JSONArray
import org.json.JSONObject

typealias Data = Map<String,Any>

internal object Rust {
    init { System.loadLibrary("registro_android") }

    external fun surface(esVersion: Int)
    external fun frame(session: Long, width: Int, height: Int, density: Float, scale: Float, topInset: Int, time: Double, animatePages: Boolean, events: String): String
    external fun release(session: Long)
    private external fun execute(request: String, pixels: IntArray?): String

    fun call(op: String, vararg fields: Pair<String, Any?>, pixels: IntArray? = null): JSONObject {
        val request = JSONObject(mapOf("op" to op, *fields))
        val response = JSONObject(execute(request.toString(), pixels))
        require(!response.has("error")) { response.getString("error") }
        return response
    }
}

fun grades(data: Data): List<Map<*,*>> =
    (data["grades"] as? List<*>)?.filterIsInstance<Map<*,*>>().orEmpty()

fun subjects(data: Data) =
    (data["subjects"] as? List<*>)?.filterIsInstance<String>().orEmpty()

internal fun InputStream.readBounded(limit:Int,message:String):ByteArray {
    val output=ByteArrayOutputStream()
    val buffer=ByteArray(8192)
    while(true) {
        val count=read(buffer,0,minOf(buffer.size,limit-output.size()+1))
        if(count<0) return output.toByteArray()
        require(count<=limit-output.size()) { message }
        output.write(buffer,0,count)
    }
}

private fun unpack(value: Any, key: String = ""): Any = when (value) {
    is JSONObject -> value.data()
    is JSONArray -> List(value.length()) { unpack(value.get(it)) }
    is Number -> when (key) {
        "value" -> value.toDouble()
        "savedAt", "ts" -> value.toLong()
        else -> value
    }
    else -> value
}

private fun JSONObject.data(): Data = keys().asSequence().associateWith { unpack(get(it), it) }

fun emptyBook(): Data = Rust.call("empty", "today" to LocalDate.now().toString()).data()

fun readBackup(text: String, checkFields: Boolean = false): Data =
    Rust.call("backup", "text" to text, "strict" to checkFields).data()

internal fun applyChange(current: Data, change: JSONObject, added: (Int) -> Unit = {}): Data {
    val result = Rust.call("change", "book" to current, "change" to change)
    added(result.optInt("added"))
    return result.optJSONObject("book")?.data() ?: current
}
