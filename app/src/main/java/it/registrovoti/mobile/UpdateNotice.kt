package it.registrovoti.mobile

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONException
import org.json.JSONObject
import java.io.IOException
import java.net.URL
import javax.net.ssl.HttpsURLConnection

private const val REPOSITORY = "silviu-x/registro-voti-android"

internal fun newerRelease(release: JSONObject, installedVersion: String): String? =
    Rust.call("update", "release" to release, "installed" to installedVersion)
        .let { if (it.isNull("version")) null else it.getString("version") }

internal suspend fun checkForUpdate(installedVersion: String): String? = withContext(Dispatchers.IO) {
    val connection = URL("https://api.github.com/repos/$REPOSITORY/releases/latest")
        .openConnection() as HttpsURLConnection
    try {
        connection.connectTimeout = 4000
        connection.readTimeout = 4000
        connection.instanceFollowRedirects = false
        connection.setRequestProperty("Accept", "application/vnd.github+json")
        connection.setRequestProperty("User-Agent", "RegistroVoti-Android")
        if (connection.responseCode != 200) return@withContext null
        val response = connection.inputStream.bufferedReader(Charsets.UTF_8).use { reader ->
            val body = StringBuilder()
            val buffer = CharArray(4096)
            while (true) {
                val count = reader.read(buffer)
                if (count < 0) break
                if (body.length + count > 128 * 1024) return@withContext null
                body.append(buffer, 0, count)
            }
            body.toString()
        }
        newerRelease(JSONObject(response), installedVersion)
    } catch (_: IOException) {
        null
    } catch (_: JSONException) {
        null
    } catch (_: IllegalArgumentException) {
        null
    } finally {
        connection.disconnect()
    }
}
