package it.registrovoti.mobile

import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class UpdateNoticeTest {
    private fun release(tag: String) = JSONObject()
        .put("tag_name", tag)
        .put("draft", false)
        .put("prerelease", false)
        .put("assets", JSONArray().put(JSONObject()
            .put("name", "registro-${tag.removePrefix("v")}.apk")
            .put("state", "uploaded")))

    @Test fun comparesVersionNumbersInOrder() {
        assertEquals("3.0.10", newerRelease(release("v3.0.10"), "3.0.7"))
        assertEquals("3.0.9", newerRelease(release("v3.0.9"), "3.0.8-rust-preview"))
        assertNull(newerRelease(release("v3.0.8"), "3.0.8-rust-preview"))
        assertEquals("4.0.0", newerRelease(release("v4.0.0"), "3.12.20"))
        assertNull(newerRelease(release("v3.0.7"), "3.0.7"))
        assertNull(newerRelease(release("v3.0.6"), "3.0.7"))
    }

    @Test fun ignoresDraftsPreviewsInvalidTagsAndMissingApks() {
        assertNull(newerRelease(release("v3.0.8").put("draft", true), "3.0.7"))
        assertNull(newerRelease(release("v3.0.8").put("prerelease", true), "3.0.7"))
        assertNull(newerRelease(release("v3.0.8-alpha"), "3.0.7"))
        assertNull(newerRelease(release("v3.0.8/"), "3.0.7"))
        assertNull(newerRelease(release("v3.0.8").put("assets", JSONArray()), "3.0.7"))
    }
}
