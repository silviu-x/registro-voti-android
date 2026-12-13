package it.registrovoti.mobile

import android.content.ContentResolver
import android.graphics.BitmapFactory
import android.graphics.Rect
import android.net.Uri
import com.google.android.gms.tasks.Tasks
import com.google.mlkit.vision.common.InputImage
import com.google.mlkit.vision.text.TextRecognition
import com.google.mlkit.vision.text.latin.TextRecognizerOptions
import org.json.JSONArray

// Called on a worker thread. Neither the bitmap nor the recognized text is sent to Firebase.
internal fun readScreenshot(resolver: ContentResolver, uri: Uri, names: List<String>): JSONArray {
    val bytes = requireNotNull(resolver.openInputStream(uri)) { "Immagine non leggibile." }.use {
        it.readBounded(16 * 1024 * 1024, "Lo screenshot supera 16 MiB.")
    }
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
    require(bounds.outWidth > 0 && bounds.outHeight > 0) { "Immagine non leggibile." }
    require(bounds.outWidth.toLong() * bounds.outHeight <= 40_000_000L) {
        "Lo screenshot supera 40 megapixel. Ritaglialo e riprova."
    }
    val options = BitmapFactory.Options().apply {
        inSampleSize = 1
        while (maxOf(bounds.outWidth,bounds.outHeight) > 4096 * inSampleSize) inSampleSize *= 2
    }
    val bitmap = requireNotNull(BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options)) {
        "Immagine non leggibile."
    }
    try {
        val width = bitmap.width
        val height = bitmap.height
        require(width in 1..4096 && height in 1..4096) { "Dimensioni dello screenshot non valide." }
        val text = TextRecognition.getClient(TextRecognizerOptions.DEFAULT_OPTIONS).use { reader ->
            Tasks.await(reader.process(InputImage.fromBitmap(bitmap, 0)))
        }
        val stride = (width * 26 / 100).coerceAtLeast(1)
        val pixels = IntArray(stride * height)
        bitmap.getPixels(pixels, 0, stride, 0, 0, stride, height)
        fun word(raw: String, box: Rect?) = box?.let { listOf(raw, it.left, it.top, it.right, it.bottom) }
        val lines = text.textBlocks.flatMap { it.lines }
        val image = mapOf(
            "width" to width, "height" to height, "names" to names,
            "lines" to lines.mapNotNull { word(it.text, it.boundingBox) },
            "words" to lines.flatMap { it.elements }.mapNotNull { word(it.text, it.boundingBox) }
        )
        return Rust.call("scan", "image" to image, pixels = pixels).getJSONArray("rows")
    } finally {
        bitmap.recycle()
    }
}
