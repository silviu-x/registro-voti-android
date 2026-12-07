package it.registrovoti.mobile

import java.io.ByteArrayInputStream
import java.time.LocalDate
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test

class BookTest {
    @Test fun repeatedSaveReusesItsIdButSeparateEqualGradesAreAllowed() {
        val date=LocalDate.parse("2026-10-12")
        val save=changeGrade(null,"Matematica",8.0 to "8",date,"Scritto","nota","attempt-1",1)
        val written=save(emptyBook())
        assertSame(written,save(written))
        val sameGrade=changeGrade(null,"Matematica",8.0 to "8",date,"Scritto","nota","attempt-2",1)
        val both=sameGrade(written)
        assertEquals(2,grades(both).size)
        val backedUp=readBackup(JSONObject(both).toString(),checkFields=true)
        assertEquals(grades(both).map { it["id"] },grades(backedUp).map { it["id"] })
        assertEquals(both["settings"],backedUp["settings"])
    }

    @Test fun aDraftKeepsTheOriginalAndOccupiesOnlyItsAccountSlot() {
        val drafts=Drafts()
        val previous=mapOf("id" to "a","label" to "8","note" to "originale")
        val draft=GradeDraft(previous,"Matematica")
        drafts.grades["one"]=draft
        draft.note="nuova nota"
        assertTrue(draft.dirty)
        assertSame(previous,draft.previous)
        assertNull(drafts.grades[null])
        assertNull(drafts.grades["two"])
        drafts.grades.remove("one")
        assertFalse(drafts.grades.containsKey("one"))
    }

    @Test fun boundedReadRejectsExcessEvenWithoutProviderMetadata() {
        assertArrayEquals(byteArrayOf(1,2),ByteArrayInputStream(byteArrayOf(1,2)).readBounded(2,"Troppo grande"))
        assertThrows(IllegalArgumentException::class.java) {
            ByteArrayInputStream(byteArrayOf(1,2,3)).readBounded(2,"Troppo grande")
        }
    }
}
