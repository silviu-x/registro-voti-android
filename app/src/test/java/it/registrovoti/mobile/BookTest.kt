package it.registrovoti.mobile

import java.io.ByteArrayInputStream
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test

class BookTest {
    @Test fun repeatedSaveReusesItsIdButSeparateEqualGradesAreAllowed() {
        fun save(id:String) = JSONObject(mapOf("kind" to "save", "id" to id, "ts" to 1, "note" to "Città 📖",
            "draft" to mapOf("subject" to "Matematica", "raw" to "8", "day" to "2026-10-12", "type" to "Scritto")))
        val written=applyChange(emptyBook(),save("attempt-1"))
        assertSame(written,applyChange(written,save("attempt-1")))
        val both=applyChange(written,save("attempt-2"))
        assertEquals("Città 📖", grades(both).first()["note"])
        assertEquals(2,grades(both).size)
        val backedUp=readBackup(JSONObject(both).toString(),checkFields=true)
        assertEquals(grades(both).map { it["id"] },grades(backedUp).map { it["id"] })
        assertEquals(both["settings"],backedUp["settings"])
    }

    @Test fun mixedScreenshotAndWrongBufferLengthCrossTheRealNativeBoundary() {
        val image=mapOf("width" to 100,"height" to 100,"names" to listOf("Storia"),
            "words" to emptyList<String>(), "lines" to listOf(
                listOf("Storia 7+ Orale 30/11/26",0,10,90,25), listOf("8",0,30,18,42)))
        val rows=Rust.call("scan","image" to image,pixels=IntArray(2600)).getJSONArray("rows")
        assertEquals(2, rows.length())
        assertEquals("2026-11-30",rows.getJSONObject(0).getString("day"))
        assertEquals("",rows.getJSONObject(1).getString("day"))
        assertThrows(IllegalArgumentException::class.java) {
            Rust.call("scan","image" to image,pixels=IntArray(23))
        }
    }

    @Test fun boundedReadRejectsExcessEvenWithoutProviderMetadata() {
        assertArrayEquals(byteArrayOf(1,2),ByteArrayInputStream(byteArrayOf(1,2)).readBounded(2,"Troppo grande"))
        assertThrows(IllegalArgumentException::class.java) {
            ByteArrayInputStream(byteArrayOf(1,2,3)).readBounded(2,"Troppo grande")
        }
    }

    @Test fun deletingOneGradeKeepsAnIdenticalGradeWithAnotherIdAndSurvivesBackup() {
        val first = mapOf("id" to "a", "subject" to "Matematica", "value" to 8.0, "date" to "2026-10-12")
        val second = first + ("id" to "b")
        val book = emptyBook() + ("grades" to listOf(first, second))
        fun delete(book: Data) = applyChange(book, JSONObject(mapOf("kind" to "delete", "row" to first)))
        val updated = delete(book)
        assertEquals(listOf(second), grades(updated))
        assertSame(updated, delete(updated))
        assertEquals(listOf("b"), grades(readBackup(JSONObject(updated).toString(), checkFields=true)).map { it["id"] })
        val persisted = book + ("grades" to listOf(first + ("value" to 8), second))
        assertEquals(listOf(second), grades(delete(persisted)))
        val changed = first + ("value" to 9.0)
        assertThrows(IllegalArgumentException::class.java) {
            delete(book + ("grades" to listOf(changed, second)))
        }
    }
}
