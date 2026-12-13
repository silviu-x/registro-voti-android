# Registro Voti per Android

**Che voto mi serve nella prossima verifica per arrivare alla media del 7?** Registro Voti è un’app per studenti che raccoglie i voti per materia, mostra come cambia la media durante il quadrimestre e ti aiuta a fissare un obiettivo per le prossime prove.

## Cosa puoi fare

- **Segui una materia nel tempo.** Inserisci, modifica o elimina i voti. Nel grafico puoi selezionare una prova per leggere la data, il voto e la media che avevi in quel momento.
- **Calcola che voto ti serve.** Scegli una materia e la media che vuoi raggiungere. Il simulatore calcola il voto necessario e mostra come cambia il risultato se hai ancora più prove a disposizione.
- **Organizza il registro.** Aggiungi le tue materie e imposta la data di fine del primo quadrimestre per consultare i voti del periodo che ti interessa.
- **Scegli dove salvare i dati.** Il registro ospite funziona in locale. Con lo stesso account Firebase puoi ritrovare i voti anche sul sito. Puoi eliminare un voto già visibile anche offline. Android conserva la richiesta e la sincronizza per lo stesso account quando Firestore torna raggiungibile. Dalle impostazioni puoi esportare e importare un backup JSON.

## Installazione

Serve **Android 8.0 o successivo**. Apri la sezione [Releases](https://github.com/silviu-x/registro-voti-android/releases/latest), scarica il file APK dagli **Assets** e aprilo sul telefono.

Questo ramo contiene l’anteprima **3.0.8-rust-preview**. Usa lo stesso identificativo e lo stesso formato dei dati della 3.0.8. Prima di provare l’anteprima, esporta un JSON dalle impostazioni e verifica che le modifiche in attesa siano state sincronizzate. L’installazione sopra la 3.0.8 richiede la stessa firma. Disinstallando l’app si perdono i dati ospite e le modifiche locali in attesa.

Dalla **3.0.7**, l’app controlla all’apertura se su GitHub è disponibile una release stabile più recente. Funziona anche in modalità ospite. L’avviso apre la pagina da cui scaricare l’APK. Se hai una versione precedente, scarica manualmente la 3.0.7 o una versione successiva per iniziare a ricevere gli avvisi.

**Se aggiorni dalla versione con WebView**, sincronizza i voti oppure esporta un backup JSON prima di installare la 2.1.6. Il nuovo registro ospite usa un archivio locale separato. Dopo l’aggiornamento accedi allo stesso account per recuperare i voti sincronizzati oppure importa il backup dalle impostazioni.

## Compilare dai sorgenti

L’interfaccia è disegnata in **Rust** con egui e OpenGL ES. In `core/src/ui/` si trovano le schermate, la navigazione e le bozze. `book.rs` applica le modifiche al registro v1, `report.rs` calcola le medie e le simulazioni, `scan.rs` e `badges.rs` ricostruiscono le righe degli screenshot. La libreria viene caricata tramite JNI.

Kotlin gestisce il ciclo di vita, la tastiera Android, l’accessibilità, le finestre di sistema e l’accesso ai file. `AndroidServices.kt` collega Rust a Firebase Authentication, Firestore e all’archivio ospite. Il riconoscimento del testo usa ML Kit sul dispositivo. I dati passano al registro solo dopo la verifica delle date e la conferma dell’importazione.

1. Apri in Android Studio la cartella che contiene `settings.gradle.kts`. Usa JDK 17, Android SDK 35 e NDK `28.2.13676358` da SDK Manager.
2. Configura in Firebase l’app Android con identificativo `it.registrovoti.mobile` e inserisci il relativo `google-services.json` nella cartella `app/`. Per utilizzare l’accesso Google, registra anche l’impronta SHA-1 della firma usata.
3. Installa Rust stabile tramite rustup e rendi `cargo` disponibile nel PATH di Gradle. Su Windows servono anche gli strumenti di compilazione C++ di Visual Studio per i test sul PC. Dalla radice del progetto esegui in PowerShell

   ```powershell
   rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
   .\gradlew.bat :app:assembleDebug
   ```

   Su macOS o Linux usa `bash gradlew :app:assembleDebug`.

Gradle compila automaticamente le quattro librerie native con le dipendenze di `core/Cargo.lock`. L’APK di prova è in `app/build/outputs/apk/debug/app-debug.apk`.

Per un APK release più piccolo sui dispositivi ARM64, esegui `./gradlew.bat :app:assembleRelease -PcompactArm64=true`. Esegui lo stesso comando senza la proprietà per includere anche ARM a 32 bit, x86 e x86_64. Le build release comprimono le librerie native nell’APK. Android le estrae durante l’installazione. Il modello OCR è incluso in entrambi i pacchetti e funziona offline.

## Verifiche

```powershell
cargo test --locked --manifest-path core/Cargo.toml
cargo clippy --locked --manifest-path core/Cargo.toml --all-targets --target x86_64-linux-android -- -D warnings
.\gradlew.bat :app:testDebugUnitTest :app:lintDebug
```

I test Rust coprono il registro, le medie, la simulazione, il riconoscimento, le bozze separate per utente, il doppio salvataggio e le schermate con testo grande. I test JVM caricano la libreria Rust compilata per il computer e verificano il passaggio dei dati tramite JNI.

Su un dispositivo di prova controlla anche la rotazione con una bozza e con un’anteprima OCR, il ripristino JSON, il cambio di account e il salvataggio senza rete. Le bozze restano in memoria durante la rotazione e il cambio di sessione. Chiudendo definitivamente l’app o terminandone il processo si perdono le bozze non salvate.
