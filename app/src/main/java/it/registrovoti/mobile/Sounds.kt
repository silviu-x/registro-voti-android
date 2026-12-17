package it.registrovoti.mobile

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import java.util.concurrent.Executors
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.pow
import kotlin.math.sin
import kotlin.random.Random
import org.json.JSONArray
import org.json.JSONObject

/** Button sounds, one style per graphic. They are synthesized from the recipes in assets/sounds.json, so there are no audio files. */
internal class Sounds(context: Context) {
    private val recipes = JSONObject(context.assets.open("sounds.json").bufferedReader().use { it.readText() })
    private val tracks = HashMap<String, AudioTrack>()
    private val worker = Executors.newSingleThreadExecutor()

    fun play(design: String, event: String, volume: String) {
        val style = STYLES[design] ?: "classica"
        val gain = when (volume) { "Basso" -> 0.35f; "Alto" -> 1f; else -> 0.7f }
        worker.execute {
            try {
                val key = "$style/$event"
                val track = tracks.getOrPut(key) { build(recipes.getJSONObject(style).getJSONArray(event)) }
                track.setVolume(gain)
                track.stop()
                track.reloadStaticData()
                track.play()
            } catch (_: Exception) {
                // A missing sound must never break the app.
            }
        }
    }

    fun release() {
        worker.execute { tracks.values.forEach { it.release() }; tracks.clear() }
        worker.shutdown()
    }

    private fun build(layers: JSONArray): AudioTrack {
        var seconds = 0.0
        for (i in 0 until layers.length()) {
            val l = layers.getJSONObject(i)
            seconds = maxOf(seconds, l.optDouble("at", 0.0) + l.getDouble("d") + 0.05)
        }
        val mix = FloatArray((seconds * RATE).toInt() + 1)
        for (i in 0 until layers.length()) {
            val l = layers.getJSONObject(i)
            if (l.getString("k") == "t") tone(l, mix) else noise(l, mix)
        }
        val pcm = ShortArray(mix.size) { (mix[it].coerceIn(-1f, 1f) * 0.8f * Short.MAX_VALUE).toInt().toShort() }
        val track = AudioTrack.Builder()
            .setAudioAttributes(AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_ASSISTANCE_SONIFICATION)
                .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build())
            .setAudioFormat(AudioFormat.Builder().setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                .setSampleRate(RATE).setChannelMask(AudioFormat.CHANNEL_OUT_MONO).build())
            .setBufferSizeInBytes(pcm.size * 2)
            .setTransferMode(AudioTrack.MODE_STATIC).build()
        track.write(pcm, 0, pcm.size)
        return track
    }

    /** Exponential ramp from 0.0001 up to v, then down to 0.0001, like the Web Audio recipes it came from. */
    private fun envelope(t: Double, d: Double, v: Double, attack: Double): Double {
        val low = 0.0001
        return if (t < attack) low * (v / low).pow(t / attack) else v * (low / v).pow((t - attack) / (d - attack).coerceAtLeast(1e-4))
    }

    private fun tone(l: JSONObject, mix: FloatArray) {
        val d = l.getDouble("d")
        val f0 = l.getDouble("f")
        val f1 = l.optDouble("to", f0)
        val v = l.optDouble("v", 0.5)
        val attack = l.optDouble("a", 0.004)
        val type = l.optString("type", "sine")
        val lp = if (l.has("lp")) Biquad.low(l.getDouble("lp"), 0.707) else null
        val start = (l.optDouble("at", 0.0) * RATE).toInt()
        var phase = 0.0
        for (n in 0 until (d * RATE).toInt()) {
            val t = n / RATE.toDouble()
            val f = f0 * (f1 / f0).pow(t / d)
            phase += f / RATE
            val p = phase - kotlin.math.floor(phase)
            var x = when (type) {
                "square" -> if (p < 0.5) 1.0 else -1.0
                "triangle" -> 4 * abs(p - 0.5) - 1
                "sawtooth" -> 2 * p - 1
                else -> sin(2 * PI * p)
            }
            if (lp != null) x = lp.next(x)
            val i = start + n
            if (i < mix.size) mix[i] += (x * envelope(t, d, v, attack)).toFloat()
        }
    }

    private fun noise(l: JSONObject, mix: FloatArray) {
        val d = l.getDouble("d")
        val f0 = l.getDouble("f")
        val f1 = l.optDouble("to", f0)
        val q = l.optDouble("q", 1.0)
        val v = l.optDouble("v", 0.4)
        val attack = l.optDouble("a", 0.003)
        val high = l.optString("ft", "bandpass") == "highpass"
        val start = (l.optDouble("at", 0.0) * RATE).toInt()
        val steps = 64
        var filter = Biquad.make(high, f0, q)
        val rnd = Random(l.hashCode())
        for (n in 0 until (d * RATE).toInt()) {
            val t = n / RATE.toDouble()
            if (f1 != f0 && n % (RATE / steps) == 0) filter = filter.retune(high, f0 * (f1 / f0).pow(t / d), q)
            val x = filter.next(rnd.nextDouble() * 2 - 1)
            val i = start + n
            if (i < mix.size) mix[i] += (x * envelope(t, d, v, attack)).toFloat()
        }
    }

    /** One RBJ biquad, enough for the low, band and high pass filters in the recipes. */
    private class Biquad(var b0: Double, var b1: Double, var b2: Double, var a1: Double, var a2: Double) {
        private var x1 = 0.0
        private var x2 = 0.0
        private var y1 = 0.0
        private var y2 = 0.0
        fun next(x: Double): Double {
            val y = b0 * x + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2
            x2 = x1; x1 = x; y2 = y1; y1 = y
            return y
        }
        fun retune(high: Boolean, f: Double, q: Double): Biquad {
            val n = make(high, f, q)
            b0 = n.b0; b1 = n.b1; b2 = n.b2; a1 = n.a1; a2 = n.a2
            return this
        }
        companion object {
            private fun coefficients(kind: Int, f: Double, q: Double): Biquad {
                val w = 2 * PI * f.coerceIn(20.0, RATE * 0.45) / RATE
                val alpha = sin(w) / (2 * q.coerceAtLeast(0.1))
                val c = cos(w)
                val a0 = 1 + alpha
                val (b0, b1, b2) = when (kind) {
                    0 -> Triple((1 - c) / 2, 1 - c, (1 - c) / 2)
                    1 -> Triple(alpha, 0.0, -alpha)
                    else -> Triple((1 + c) / 2, -(1 + c), (1 + c) / 2)
                }
                return Biquad(b0 / a0, b1 / a0, b2 / a0, -2 * c / a0, (1 - alpha) / a0)
            }
            fun low(f: Double, q: Double) = coefficients(0, f, q)
            fun make(high: Boolean, f: Double, q: Double) = coefficients(if (high) 2 else 1, f, q)
        }
    }

    private companion object {
        const val RATE = 22050
        val STYLES = mapOf("" to "classica", "01" to "quaderno", "02" to "lavagna", "03" to "pagella", "04" to "svizzero",
            "05" to "brutalista", "06" to "terminale", "07" to "aero", "08" to "bento", "09" to "riso",
            "10" to "cianotipia", "11" to "novanta")
    }
}
