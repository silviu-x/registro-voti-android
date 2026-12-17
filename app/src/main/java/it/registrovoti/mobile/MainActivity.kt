package it.registrovoti.mobile

import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.widget.FrameLayout
import androidx.activity.ComponentActivity
import androidx.activity.addCallback
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.credentials.CredentialManager
import androidx.credentials.CustomCredential
import androidx.credentials.GetCredentialRequest
import androidx.lifecycle.lifecycleScope
import com.google.android.libraries.identity.googleid.GetSignInWithGoogleOption
import com.google.android.libraries.identity.googleid.GoogleIdTokenCredential
import com.google.firebase.auth.GoogleAuthProvider
import kotlinx.coroutines.launch
import org.json.JSONObject
import java.time.LocalDate

class MainActivity : ComponentActivity() {
    private val services by viewModels<AndroidServices>()
    private lateinit var screen: RustSurface
    private val screenshot = registerForActivityResult(ActivityResultContracts.GetContent()) { services.file("scan", it) }
    private val open = registerForActivityResult(ActivityResultContracts.OpenDocument()) { services.file("open", it) }
    private val export = registerForActivityResult(ActivityResultContracts.CreateDocument("application/json")) {
        services.file("export", it)
    }

    @Suppress("DEPRECATION")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        WindowCompat.setDecorFitsSystemWindows(window, false)
        if (Build.VERSION.SDK_INT < 35) window.statusBarColor = Color.TRANSPARENT
        val root = FrameLayout(this)
        screen = RustSurface(this, services, ::command)
        services.wake = screen::requestRender
        root.addView(screen)
        ViewCompat.setOnApplyWindowInsetsListener(root) { view, insets ->
            val area = insets.getInsets(WindowInsetsCompat.Type.systemBars() or
                WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
            view.setPadding(area.left,0,area.right,area.bottom)
            screen.topInset = area.top
            screen.requestRender()
            insets
        }
        setContentView(root)
        applyTheme()
        onBackPressedDispatcher.addCallback(this) { services.event("back") }
    }

    private val sounds by lazy { Sounds(this) }

    /** Window background of each graphic as [light, dark], so the system bars match the app. */
    private val backgrounds = mapOf("" to (0xf4f7fc to 0x0b111d), "01" to (0xfbfcff to 0x101a33),
        "02" to (0xf6f7f4 to 0x1d2b28), "03" to (0xc8cfc7 to 0x0b1411), "04" to (0xf4f4f2 to 0x0c0c0c),
        "05" to (0xefeaff to 0x150f29), "06" to (0xece7d8 to 0x120d05), "07" to (0xcfeefc to 0x0b1d4d),
        "08" to (0xfaf8f4 to 0x13112a), "09" to (0xf5f3ee to 0x15131a), "10" to (0xf3f8ff to 0x0c4378),
        "11" to (0x00a0a0 to 0x003c3c))

    private fun applyTheme() {
        val prefs = getSharedPreferences("appearance",0)
        applyTheme(prefs.getString("Tema","Scuro") == "Chiaro", prefs.getString("Grafica","").orEmpty())
    }

    private fun applyTheme(light:Boolean, design:String) {
        val (lightBg, darkBg) = backgrounds[design] ?: backgrounds.getValue("")
        window.decorView.setBackgroundColor((if(light) lightBg else darkBg) or 0xff000000.toInt())
        WindowCompat.getInsetsController(window,window.decorView).apply {
            isAppearanceLightStatusBars=light
            isAppearanceLightNavigationBars=light
        }
    }

    private fun command(action: JSONObject) {
        val key=action.getString("owner")
        if (key!=services.owner) return
        val op=action.getString("op")
        try {
            when {
                op=="exit" -> finish()
                op=="sound" -> {
                    val prefs=getSharedPreferences("appearance",0)
                    sounds.play(prefs.getString("Grafica","").orEmpty(),action.getString("kind"),prefs.getString("Volume","Medio").orEmpty())
                }
                op=="link" -> {
                    val url=when(action.getString("link")) {
                        "firebase" -> "https://firebase.google.com/support/privacy"
                        "mlkit" -> "https://developers.google.com/ml-kit/terms"
                        "garante" -> "https://www.garanteprivacy.it/"
                        "update" -> "https://github.com/silviu-x/registro-voti-android/releases/tag/v"+Uri.encode(action.getString("version"))
                        else -> return
                    }
                    startActivity(Intent(Intent.ACTION_VIEW,Uri.parse(url)))
                }
                op=="google" || (op=="erase" && action.optString("password").isEmpty()) -> google(key,op=="erase")
                op=="scan" -> { services.picking(); screenshot.launch("image/*") }
                op=="open" -> { services.picking(); open.launch(arrayOf("application/json","text/plain","application/octet-stream")) }
                op=="export" -> { services.picking(); export.launch("registro-voti-${LocalDate.now()}.json") }
                else -> {
                    services.handle(action)
                    if (op=="appearance" && action.optString("key") in setOf("Tema","Grafica")) applyTheme()
                }
            }
        } catch (e:Exception) {
            services.fail(key,(e as? IllegalArgumentException)?.message ?: "Operazione non riuscita. Riprova.")
        }
    }

    private fun google(key:String, erase:Boolean) {
        lifecycleScope.launch {
            try {
                val option = GetSignInWithGoogleOption.Builder(getString(R.string.default_web_client_id)).build()
                val request = GetCredentialRequest.Builder().addCredentialOption(option).build()
                val result = CredentialManager.create(this@MainActivity).getCredential(this@MainActivity, request)
                val credential = result.credential
                require(credential is CustomCredential &&
                    credential.type == GoogleIdTokenCredential.TYPE_GOOGLE_ID_TOKEN_CREDENTIAL) {
                    "Credenziale Google non riconosciuta. Riprova."
                }
                val token = GoogleIdTokenCredential.createFrom(credential.data).idToken
                services.authenticate(key,GoogleAuthProvider.getCredential(token,null),erase)
            } catch (e:Exception) {
                services.fail(key,e.localizedMessage ?: "Accesso interrotto")
            }
        }
    }

    override fun onResume() {
        super.onResume()
        services.event("date","today" to LocalDate.now().toString())
        screen.onResume()
    }

    override fun onPause() {
        screen.onPause()
        super.onPause()
    }

    override fun onDestroy() {
        services.wake=null
        if (isFinishing) sounds.release()
        super.onDestroy()
    }
}
