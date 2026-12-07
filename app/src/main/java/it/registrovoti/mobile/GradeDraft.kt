package it.registrovoti.mobile

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel
import java.time.LocalDate
import java.util.UUID

internal class Drafts : ViewModel() {
    val grades = mutableStateMapOf<String?, GradeDraft>()
}

internal class GradeDraft(val previous: Map<*, *>?, subject: String) {
    val id = UUID.randomUUID().toString()
    val createdAt = System.currentTimeMillis()
    private val initial = listOf(
        previous?.get("subject")?.toString() ?: subject,
        (previous?.get("label") ?: previous?.get("value"))?.toString().orEmpty(),
        previous?.get("date")?.toString() ?: LocalDate.now().toString(),
        previous?.get("type")?.toString() ?: types.first(),
        previous?.get("note")?.toString().orEmpty()
    )
    var name by mutableStateOf(initial[0])
    var raw by mutableStateOf(initial[1])
    var date by mutableStateOf(initial[2])
    var type by mutableStateOf(initial[3])
    var note by mutableStateOf(initial[4])
    var another by mutableStateOf(false)
    var saving by mutableStateOf(false)
    var discard by mutableStateOf(false)
    var message by mutableStateOf("")
    val dirty get() = initial != listOf(name, raw, date, type, note)
}
