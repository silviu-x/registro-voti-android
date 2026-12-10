package it.registrovoti.mobile

import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONException
import org.json.JSONObject
import java.io.IOException
import java.net.URL
import javax.net.ssl.HttpsURLConnection

private const val REPOSITORY = "silviu-x/registro-voti-android"
private val stableVersion = Regex("""[0-9]+\.[0-9]+\.[0-9]+""")

private fun versionParts(version: String): List<Int>? {
    if (!stableVersion.matches(version)) return null
    return version.split('.').map { it.toIntOrNull() ?: return null }
}

internal fun newerRelease(release: JSONObject, installedVersion: String): String? {
    if (release.optBoolean("draft", true) || release.optBoolean("prerelease", true)) return null
    val tag = release.optString("tag_name")
    if (!tag.startsWith('v')) return null
    val version = tag.drop(1)
    val installed = versionParts(installedVersion) ?: return null
    val available = versionParts(version) ?: return null
    val difference = available.zip(installed).firstOrNull { (remote, local) -> remote != local }
    if (difference == null || difference.first < difference.second) return null

    val assets = release.optJSONArray("assets") ?: return null
    return version.takeIf {
        (0 until assets.length()).any { index ->
            val asset = assets.optJSONObject(index)
            asset?.optString("name") == "registro-$version.apk" && asset.optString("state") == "uploaded"
        }
    }
}

private suspend fun checkForUpdate(installedVersion: String): String? = withContext(Dispatchers.IO) {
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
    } finally {
        connection.disconnect()
    }
}

@Composable
internal fun UpdateNotice(canShow: Boolean) {
    val context = LocalContext.current
    val links = LocalUriHandler.current
    var checked by rememberSaveable { mutableStateOf(false) }
    var available by rememberSaveable { mutableStateOf<String?>(null) }
    var linkFailed by rememberSaveable { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        if (!checked) {
            val installed = context.packageManager.getPackageInfo(context.packageName, 0).versionName
            available = installed?.let { checkForUpdate(it) }
            checked = true
        }
    }
    val version = available ?: return
    if (!canShow) return
    AlertDialog(
        onDismissRequest = { available = null },
        title = { Text("Aggiornamento disponibile") },
        text = {
            Text(if (linkFailed) "Non riesco ad aprire il browser. Puoi scaricare l’APK dalle release del progetto su GitHub."
            else "Registro Voti $version è disponibile. Apri GitHub per scaricare l’aggiornamento.")
        },
        confirmButton = {
            TextButton(onClick = {
                try {
                    links.openUri("https://github.com/$REPOSITORY/releases/tag/v$version")
                    available = null
                } catch (_: IllegalArgumentException) {
                    linkFailed = true
                }
            }) { Text("Apri GitHub") }
        },
        dismissButton = { TextButton(onClick = { available = null }) { Text("Più tardi") } }
    )
}
