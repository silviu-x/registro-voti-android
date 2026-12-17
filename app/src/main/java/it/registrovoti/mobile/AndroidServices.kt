package it.registrovoti.mobile

import android.app.Application
import android.net.Uri
import android.os.SystemClock
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.google.firebase.auth.AuthCredential
import com.google.firebase.auth.EmailAuthProvider
import com.google.firebase.auth.FirebaseAuth
import com.google.firebase.auth.FirebaseUser
import com.google.firebase.firestore.FieldValue
import com.google.firebase.firestore.FirebaseFirestore
import com.google.firebase.firestore.FirebaseFirestoreException
import com.google.firebase.firestore.ListenerRegistration
import com.google.firebase.firestore.MetadataChanges
import com.google.firebase.firestore.Source
import java.time.LocalDate
import java.util.concurrent.ConcurrentLinkedQueue
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject

internal class AndroidServices(private val app: Application) : AndroidViewModel(app) {
    val session = SystemClock.elapsedRealtimeNanos()
    private val events = ConcurrentLinkedQueue<JSONObject>()
    var wake: (() -> Unit)? = null
    private val prefs = app.getSharedPreferences("registro-native", 0)
    private val appearance = app.getSharedPreferences("appearance", 0)
    private val auth by lazy { FirebaseAuth.getInstance() }
    private val store by lazy { FirebaseFirestore.getInstance() }
    private var listener: ListenerRegistration? = null
    private var current: Data? = null
    private var started = false
    private var closed = false
    private var pickerOwner: String? = null
    var owner = ""
        private set
    private val authListener = FirebaseAuth.AuthStateListener {
        if (it.currentUser != null || owner != "guest") switchTo(it.currentUser)
    }

    init {
        val accepted = prefs.getBoolean("privacy-v3", false)
        // New installs already start with the new graphics, only existing users get the news popup once.
        if (!accepted && !appearance.contains("DesignNews")) appearance.edit().putString("DesignNews", "seen").apply()
        @Suppress("DEPRECATION")
        val version = app.packageManager.getPackageInfo(app.packageName, 0).versionName.orEmpty()
        event("boot", "accepted" to accepted, "version" to version,
            "controller" to app.getString(R.string.privacy_controller), "today" to LocalDate.now().toString(),
            "theme" to appearance.getString("Tema","Scuro"), "gradient" to appearance.getString("Gradiente","Oceano"),
            "size" to appearance.getString("Testo","Standard"),
            "design" to appearance.getString("Grafica",""), "sound" to appearance.getString("Suoni","off"),
            "volume" to appearance.getString("Volume","Medio"),
            "designnews" to if (appearance.getString("DesignNews","") == "seen") "seen" else "new")
        if (accepted) start()
    }

    private fun start() {
        if (started) return
        started = true
        auth.addAuthStateListener(authListener)
        @Suppress("DEPRECATION")
        val version = app.packageManager.getPackageInfo(app.packageName,0).versionName.orEmpty()
        viewModelScope.launch { checkForUpdate(version)?.let { event("update", "version" to it) } }
    }

    fun event(name: String, vararg fields: Pair<String,Any?>) {
        if (closed) return
        events.add(JSONObject(mapOf("event" to name, *fields)))
        wake?.invoke()
    }

    fun drain(): String {
        if (events.isEmpty()) return "[]"
        val batch = JSONArray()
        while (true) batch.put(events.poll() ?: break)
        return batch.toString()
    }

    private fun result(key:String, kind:String="", error:String?=null, message:String?=null, added:Int=0) {
        if (key == owner) event("result", "owner" to key, "kind" to kind, "error" to error,
            "message" to message, "added" to added)
    }

    fun fail(key:String, message:String) = result(key, error=message)

    private fun guestBook():Data {
        val text = prefs.getString("guest",null) ?: app.resources.openRawResource(R.raw.registro_demo)
            .bufferedReader().use { it.readText() }
        return readBackup(text)
    }

    private fun switchTo(user: FirebaseUser?, guest: Boolean = false) {
        val key = if (guest) "guest" else user?.let { "user:" + it.uid }.orEmpty()
        if (owner == key || closed) return
        listener?.remove()
        listener = null
        owner = key
        current = null
        event("session", "owner" to key, "account" to user?.email.orEmpty(),
            "password" to (user?.providerData?.any { it.providerId == "password" } == true))
        if (guest) {
            viewModelScope.launch {
                val data = runCatching { withContext(Dispatchers.IO) { guestBook() } }.getOrNull()
                if (owner != key) return@launch
                current = data
                if (data == null) event("loadError", "owner" to key, "error" to "Impossibile leggere il registro locale. Conserva una copia prima di ripristinare un backup.")
                else event("book", "owner" to key, "book" to data)
            }
        } else if (user != null) {
            val ref = store.collection("users").document(user.uid)
            listener = ref.addSnapshotListener(MetadataChanges.INCLUDE) { doc, error ->
                if (key != owner) return@addSnapshotListener
                if (error != null || doc == null) {
                    event("loadError","owner" to key,"error" to "Impossibile sincronizzare il registro. Controlla la connessione e riprova.")
                    return@addSnapshotListener
                }
                val data = doc.data ?: emptyBook()
                val changed = current != data
                current = data
                event(if (changed) "book" else "sync", "owner" to key, "book" to data.takeIf { changed },
                    "cached" to doc.metadata.isFromCache, "pending" to doc.metadata.hasPendingWrites())
            }
        }
    }

    fun handle(action: JSONObject) {
        val key = action.getString("owner")
        if (key != owner || closed) return
        val op = action.getString("op")
        when (op) {
            "accept" -> {
                if (prefs.edit().putBoolean("privacy-v3",true).commit()) {
                    event("accepted")
                    start()
                } else fail(key,"Impossibile registrare la presa visione. Riprova.")
            }
            "appearance" -> appearance.edit().putString(action.getString("key"),action.getString("value")).apply()
            "guest" -> if (auth.currentUser == null) switchTo(null,guest=true)
            "logout" -> { auth.signOut(); switchTo(null) }
            "login", "create" -> {
                val email=action.getString("email")
                val password=action.getString("password")
                val task = if(op=="create") auth.createUserWithEmailAndPassword(email,password)
                    else auth.signInWithEmailAndPassword(email,password)
                task.addOnFailureListener { fail(key,it.localizedMessage ?: "Accesso fallito") }
            }
            "reset" -> auth.sendPasswordResetEmail(action.getString("email")).addOnCompleteListener {
                if (it.isSuccessful) result(key,message="Controlla la tua casella email")
                else fail(key,it.exception?.localizedMessage ?: "Invio non riuscito.")
            }
            "erase" -> {
                val email = auth.currentUser?.email ?: return fail(key,"Accedi nuovamente.")
                authenticate(key, EmailAuthProvider.getCredential(email,action.getString("password")), erase=true)
            }
            "restore", "commit" -> commit(key,action)
        }
    }

    fun authenticate(key:String, credential: AuthCredential, erase:Boolean) {
        if (owner != key || closed) return
        if (!erase) {
            auth.signInWithCredential(credential).addOnFailureListener { fail(key,it.localizedMessage ?: "Accesso fallito") }
            return
        }
        val user = auth.currentUser ?: return fail(key,"Accedi nuovamente.")
        if (key != "user:" + user.uid) return fail(key,"L’account è cambiato.")
        user.reauthenticate(credential).continueWithTask {
            if (!it.isSuccessful || owner != key || auth.currentUser?.uid != user.uid)
                throw it.exception ?: IllegalStateException("Accesso fallito")
            store.collection("users").document(user.uid).delete()
        }.addOnCompleteListener { deleted ->
            if (!deleted.isSuccessful) fail(key,deleted.exception?.localizedMessage ?: "Eliminazione fallita")
            else if (owner == key) user.delete().addOnCompleteListener {
                if (it.isSuccessful) switchTo(null)
                else fail(key,"Registro eliminato. Riprova per eliminare anche l’account.")
            }
        }
    }

    private fun commit(key:String, action: JSONObject) {
        val change = action.optJSONObject("change")
        val kind = change?.getString("kind") ?: "restore"
        val replaced = action.optJSONObject("book")?.let { readBackup(it.toString(),checkFields=true) }
        fun finish(added:Int) = result(key, when(kind) {
            "mode","cutoff","removeSubject","start" -> "setting"
            else -> kind
        },message=if(kind=="delete") "Voto eliminato" else null, added=added)
        if (key == "guest") {
            viewModelScope.launch {
                var added=0
                val saved=runCatching { withContext(Dispatchers.IO) {
                    val updated = replaced ?: applyChange(guestBook(),requireNotNull(change)) { added=it }
                    val next=updated+("savedAt" to System.currentTimeMillis())
                    check(prefs.edit().putString("guest",JSONObject(next).toString()).commit()) {
                        "Impossibile salvare il registro sul dispositivo."
                    }
                    next
                }}
                if (owner != key) return@launch
                saved.onSuccess {
                    current=it
                    event("book","owner" to key,"book" to it)
                    finish(added)
                }.onFailure { fail(key,it.localizedMessage ?: "Errore locale") }
            }
            return
        }
        val uid=auth.currentUser?.uid
        if (uid == null || key != "user:$uid") return fail(key,"Accedi nuovamente.")
        val ref=store.collection("users").document(uid)
        if (kind=="delete" && change!=null) {
            val data=current ?: return fail(key,"Registro non disponibile.")
            val id=change.getJSONObject("row").getString("id")
            if (applyChange(data,change) === data) return finish(0)
            // Firestore defers this exact revision, preserving other devices’ edits and the native offline queue.
            val target=grades(data).single {it["id"]==id}
            ref.update("grades",FieldValue.arrayRemove(target),"savedAt",System.currentTimeMillis())
                .addOnSuccessListener {
                    ref.get(Source.SERVER).addOnSuccessListener { confirmed ->
                        val message=if (grades(confirmed.data.orEmpty()).any { it["id"]==id })
                            "Il voto è cambiato su un altro dispositivo. Controllalo prima di eliminarlo."
                        else "Voto eliminato e sincronizzato"
                        event("notice","owner" to key,"message" to message)
                    }
                }
                .addOnFailureListener {
                    event("notice","owner" to key,"message" to "Impossibile sincronizzare l’eliminazione. Controlla il registro e riprova.")
                }
            result(key,"delete")
            return
        }
        store.runTransaction { tx ->
            val old=tx.get(ref).data ?: emptyBook()
            require((old["v"] as? Number)?.toInt()==1) { "Versione del registro non supportata." }
            var added=0
            val next=replaced ?: applyChange(old,requireNotNull(change)) { added=it }
            if (next !== old) tx.set(ref,next+("savedAt" to System.currentTimeMillis()))
            added
        }.addOnSuccessListener { finish(it) }.addOnFailureListener {
            val code=(it as? FirebaseFirestoreException)?.code
            fail(key,when (code) {
                FirebaseFirestoreException.Code.UNAVAILABLE, FirebaseFirestoreException.Code.DEADLINE_EXCEEDED ->
                    "Connessione interrotta. Riprova il salvataggio."
                else -> (it.cause as? IllegalArgumentException)?.message ?: it.localizedMessage ?: "Salvataggio fallito. Riprova."
            })
        }
    }

    fun picking() { pickerOwner=owner }

    fun file(op:String, uri:Uri?) {
        val key=pickerOwner
        pickerOwner=null
        if (uri==null || key!=owner || key.isNullOrEmpty()) return
        val data=current
        event("reading","owner" to key)
        viewModelScope.launch {
            val resolver=app.contentResolver
            try {
                when(op) {
                    "scan" -> {
                        val rows=withContext(Dispatchers.IO) {readScreenshot(resolver,uri,subjects(requireNotNull(data)))}
                        event("scan","owner" to key,"rows" to rows)
                    }
                    "open" -> {
                        val text=withContext(Dispatchers.IO) {
                            requireNotNull(resolver.openInputStream(uri)).use {
                                it.readBounded(2*1024*1024,"Il backup supera 2 MiB.").decodeToString(throwOnInvalidSequence=true)
                            }
                        }
                        event("backup","owner" to key,"text" to text)
                    }
                    "export" -> {
                        withContext(Dispatchers.IO) {
                            val text = if (data!=null) JSONObject(data).toString(2)
                                else if (key=="guest") prefs.getString("guest",null) else null
                            require(!text.isNullOrEmpty()) {"Registro non disponibile."}
                            requireNotNull(resolver.openOutputStream(uri,"wt")).bufferedWriter().use {it.write(text)}
                        }
                        result(key,message="Copia salvata")
                    }
                }
            } catch (e:Exception) {
                fail(key,(e as? IllegalArgumentException)?.message ?: if (op=="scan")
                    "Immagine non leggibile. Scegli uno screenshot PNG o JPEG." else "Operazione sul file non riuscita.")
            }
        }
    }

    override fun onCleared() {
        closed=true
        listener?.remove()
        if (started) auth.removeAuthStateListener(authListener)
        Rust.release(session)
    }
}
