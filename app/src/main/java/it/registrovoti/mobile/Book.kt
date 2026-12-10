package it.registrovoti.mobile

import java.time.LocalDate
import java.io.InputStream
import java.io.ByteArrayOutputStream
import java.util.UUID
import kotlin.math.abs

val defaults = listOf("Italiano","Storia","Inglese","Matematica","Informatica","Sistemi e reti","TPSIT","Telecomunicazioni","Scienze motorie")
val types = listOf("Scritto","Orale","Pratico","Laboratorio")

fun parseGrade(raw: String): Pair<Double, String>? {
    val s = raw.trim().replace(Regex("\\s+"), "").replace(',', '.').replace('−','-').replace('–','-')
    val slash = Regex("""(\d{1,2})/(\d{1,2})""").matchEntire(s)
    if (slash != null) {
        val (a,b) = slash.destructured
        val x = a.toInt()
        val y = b.toInt()
        val n = (x+y)/2.0
        return if (abs(x-y)==1 && n in 2.0..10.0) n to "${minOf(x,y)}/${maxOf(x,y)}" else null
    }
    val match = Regex("""(\d{1,2})(?:(\.\d{1,2})|([+½-]))?""").matchEntire(s) ?: return null
    val (whole,decimal,mark) = match.destructured
    val n = (whole+decimal).toDouble() + when(mark) { "+" -> 0.25; "-" -> -0.25; "½" -> 0.5; else -> 0.0 }
    val label = if (decimal.isNotEmpty() && n % 1 == 0.5) "${n.toInt()}½" else s.replace('.',',')
    return if (n in 2.0..10.0) n to label else null
}

fun grades(data: Map<String,Any>): List<Map<*,*>> =
    (data["grades"] as? List<*>)?.filterIsInstance<Map<*,*>>().orEmpty()

fun subjects(data: Map<String,Any>) =
    (data["subjects"] as? List<*>)?.filterIsInstance<String>() ?: defaults

typealias Data = Map<String,Any>
typealias Change = (Data) -> Data
typealias Commit = (Change, (String?) -> Unit) -> Unit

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

fun emptyBook():Data {
    val today = LocalDate.now()
    val end = today.year + if(today.monthValue>=9) 1 else 0
    return mapOf("v" to 1,"savedAt" to 0L,"demo" to false,"subjects" to defaults,"grades" to emptyList<Data>(),
        "settings" to mapOf("cutoff" to "$end-01-31","mode" to "subjects"))
}

// JSON and Firestore can return the same grade numbers with different JVM types.
private fun sameGradeRevision(current: Map<*, *>?, expected: Map<*, *>): Boolean {
    if (current == null || current.keys != expected.keys) return false
    return current.all { (key, value) ->
        val old = expected[key]
        when {
            key == "value" && value is Number && old is Number -> value.toDouble() == old.toDouble()
            key == "ts" && value is Number && old is Number -> value.toLong() == old.toLong()
            else -> value == old
        }
    }
}

fun changeGrade(old: Map<*,*>?, name:String, score:Pair<Double,String>, day:LocalDate, type:String, note:String,
    attemptId:String=UUID.randomUUID().toString(), createdAt:Long=System.currentTimeMillis()):Change {
    val id=old?.get("id") ?: attemptId
    return change@{ book ->
        val names=subjects(book).toMutableList()
        val canonical=names.firstOrNull { it.equals(name,true) } ?: name.also { names.add(it) }
        val original=grades(book)
        val entry=mapOf("id" to id,"subject" to canonical,"value" to score.first,"label" to score.second,
            "date" to day.toString(),"type" to type,"note" to note,"ts" to (old?.get("ts") ?: createdAt))
        val current=original.find { it["id"]==id }
        if (sameGradeRevision(current,entry)) return@change book
        require(old==null || sameGradeRevision(current,old)) { "Il voto è cambiato. Riaprilo." }
        val entries=original.filterNot { it["id"]==id || (book["demo"]==true && it["demo"]==true) }.toMutableList()
        require(names.size<=60 && entries.size<500) { "Limite di materie o voti raggiunto" }
        entries.add(entry)
        book+mapOf("subjects" to names,"grades" to entries,"demo" to false)
    }
}

internal fun removeGrade(row: Map<*, *>): Change = change@{ book ->
    val id = row["id"]
    require(id is String && id.isNotBlank()) { "Il voto non ha un identificativo valido." }
    val entries = grades(book)
    val matches = entries.filter { it["id"] == id }
    if (matches.isEmpty()) return@change book
    require(sameGradeRevision(matches.singleOrNull(), row)) { "Il voto è cambiato. Riaprilo." }
    book + ("grades" to entries.filterNot { it["id"] == id })
}

private fun unpack(value:Any):Any = when(value) {
    is org.json.JSONObject -> value.keys().asSequence().associateWith { unpack(value.get(it)) }
    is org.json.JSONArray -> (0 until value.length()).map { unpack(value.get(it)) }
    else -> value
}
fun readBackup(text:String, checkFields:Boolean=false):Data {
    val json=org.json.JSONObject(text)
    require(json.getInt("v")==1)
    val book=json.keys().asSequence().associateWith { unpack(json.get(it)) }
    val names=book["subjects"] as List<*>
    val entries=book["grades"] as List<*>
    require(names.size<=60 && names.all { it is String && it.isNotBlank() } && entries.size<=500 && book["demo"] is Boolean)
    val settings=book["settings"] as Map<*,*>
    LocalDate.parse(settings["cutoff"] as String)
    require(settings["mode"] in listOf("subjects","all"))
    val ids=mutableSetOf<String>()
    entries.forEach {
        val g=it as Map<*,*>
        require(ids.add(g["id"] as String) && g["subject"] in names && (g["value"] as Number).toDouble() in 2.0..10.0)
        LocalDate.parse(g["date"] as String)
        if(checkFields) {
            require(g["label"]==null || g["label"] is String)
            require(g["note"]==null || g["note"] is String)
            require(g["type"]==null || g["type"] is String)
        }
    }
    return book.filterKeys { it in emptyBook().keys }
}
