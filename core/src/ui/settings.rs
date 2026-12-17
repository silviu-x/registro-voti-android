use super::*;
use crate::book::Mode;

impl App {
    pub(super) fn privacy(&mut self, ui: &mut Ui, k: &mut Kit, first: bool) {
        k.logo(ui);
        k.title(ui, "Privacy e copyright");
        k.p.card().show(ui,|ui|{
            k.body(ui,"In modalità ospite il registro resta su questo dispositivo. Con un account, Firebase gestisce l’accesso e sincronizza voti e materie nel tuo documento privato.");
            k.body(ui,"Puoi correggere i dati, scaricarne una copia o eliminare l’account dalle impostazioni. I file esportati e le copie su altri dispositivi vanno eliminati separatamente.");
            k.body(ui,&self.controller);
            k.body(ui,"Se sei minorenne, puoi tenere il tuo registro come ospite. Per importare uno screenshot ritaglia solo i tuoi voti ed evita nomi o dati di altre persone.");
            if k.button(ui,"Conservazione, diritti e fornitori") {self.privacy_details = !self.privacy_details;}
            if self.privacy_details {
                k.body(ui,"Il registro usa la memoria del dispositivo per i dati locali e le preferenze. I servizi di accesso e sincronizzazione ricevono dati tecnici di connessione, come l’indirizzo IP. Il registro non include pubblicità o strumenti di analisi del pubblico.");
                k.body(ui,"Per accesso e sincronizzazione, la base giuridica indicata è l’esecuzione del servizio richiesto (art. 6, par. 1, lett. b GDPR). Firebase Authentication tratta identificativo ed email. Firestore conserva materie, voti, date, tipo di prova, note e impostazioni. I dati del registro restano nel cloud fino alla cancellazione.");
                k.body(ui,"Gli screenshot sono letti sul dispositivo con Google ML Kit. Solo i voti confermati entrano nel registro. ML Kit può inviare a Google metriche tecniche di utilizzo e prestazioni.");
                k.body(ui,"All’apertura, l’app controlla le release pubbliche su GitHub. GitHub riceve dati tecnici di connessione come l’indirizzo IP. La richiesta non include account, voti o altri dati del registro.");
                k.body(ui,"Puoi chiedere accesso, rettifica, cancellazione, limitazione e, quando applicabile, portabilità dei dati. Puoi presentare un reclamo al Garante.");
                k.body(ui,"I fornitori possono trattare dati anche fuori dallo Spazio economico europeo. Consulta le informazioni di Google su localizzazione e garanzie per i trasferimenti.");
                for (title,link) in [("Privacy e trattamento dei dati in Firebase","firebase"),
                    ("Privacy di ML Kit","mlkit"),("Garante Privacy","garante")] {
                    if k.button(ui,title){self.send(json!({"op":"link","link":link}));}
                }
            }
            k.sub(ui,"© Registro Voti. I contenuti inseriti restano dei rispettivi autori.");
        });
        if k.primary(ui, "Ho letto") {
            self.privacy_details = false;
            if first {
                self.busy = true;
                self.send(json!({"op":"accept"}));
            } else {
                self.back();
            }
        }
    }

    pub(super) fn login(&mut self, ui: &mut Ui, k: &mut Kit) {
        ui.add_space(12.);
        k.logo(ui);
        k.title(ui, "Registro Voti");
        k.sub(ui, "Voti, medie e obiettivi in un unico registro.");
        ui.add_space(8.);
        k.p.card().show(ui,|ui|{
            if let Some(i)=k.segments(ui,&["Accedi","Registrati"],usize::from(self.signing_up)){
                self.signing_up=i==1;
                self.password.clear();
            }
            k.field(ui,"email","Email",&mut self.email,"email");
            k.field(ui,"password","Password",&mut self.password,"password");
            if k.primary(ui,if self.signing_up {"Crea account"}else{"Accedi con email"}) {
                if self.email.trim().is_empty() || self.password.is_empty(){self.message("Inserisci email e password.");return;}
                self.busy=true;
                let password=std::mem::take(&mut self.password);
                self.send(json!({"op":if self.signing_up {"create"}else{"login"},"email":self.email.trim(),"password":password}));
            }
            if !self.signing_up && k.button(ui,"Recupera password"){
                if self.email.trim().is_empty(){self.message("Inserisci prima la tua email.");return;}
                self.busy=true;
                self.send(json!({"op":"reset","email":self.email.trim()}));
            }
        });
        if k.button(ui, "Continua con Google") {
            self.busy = true;
            self.send(json!({"op":"google"}));
        }
        if k.button(ui, "Continua come ospite") {
            self.busy = true;
            self.send(json!({"op":"guest"}));
        }
        if k.button(ui, "Come vengono usati i tuoi dati") {
            self.push(Panel::Privacy);
        }
    }

    pub(super) fn appearance(&mut self, key: &str, value: &str) {
        self.send(json!({"op":"appearance","key":key,"value":value}));
    }

    pub(super) fn backup_controls(&mut self, ui: &mut Ui, k: &mut Kit) {
        if k.button(ui, "Scarica una copia JSON") {
            self.send(json!({"op":"export"}));
        }
        if k.button(ui, "Carica da un file") {
            self.send(json!({"op":"open"}));
        }
    }

    pub(super) fn settings(&mut self, ui: &mut Ui, k: &mut Kit, m: &Model) {
        k.p.card().show(ui, |ui| {
            k.heading(ui, "Registro scolastico");
            k.sub(ui, "Fine primo quadrimestre");
            if k.button(
                ui,
                &format!("Scegli data · {}", short(&m.book.settings.cutoff)),
            ) {
                self.open_cutoff_calendar(&m.book.settings.cutoff);
            }
            k.sub(ui, "Media generale");
            let all = m.book.settings.mode == Mode::All;
            if let Some(i) = k.segments(ui, &["Per materia", "Tutti i voti"], usize::from(all)) {
                if (i == 1) != all {
                    self.save(Change::Mode {
                        mode: if i == 0 { Mode::Subjects } else { Mode::All },
                    });
                }
            }
            k.field(
                ui,
                "new_subject",
                "Nuova materia",
                &mut self.register.new_subject,
                "text",
            );
            if k.button(ui, "Aggiungi materia") {
                self.save(Change::AddSubject {
                    name: self.register.new_subject.clone(),
                });
            }
            if m.report.subjects.values().any(|s| s.averages[0].is_none())
                && k.button(ui, "Rimuovi materia senza voti")
            {
                self.push(Panel::Pick(Pick::Unused));
            }
        });
        k.p.card().show(ui, |ui| {
            k.heading(ui, "Aspetto");
            if let Some(i) = k.segments(ui, &["Scuro", "Chiaro"], usize::from(self.light)) {
                self.light = i == 1;
                self.appearance("Tema", if self.light { "Chiaro" } else { "Scuro" });
            }
            let n = DESIGN_IDS
                .iter()
                .position(|d| *d == self.design)
                .unwrap_or(0);
            if k.button(ui, &format!("Grafica · {}", DESIGN_INFO[n].0)) {
                self.push(Panel::Pick(Pick::Design));
            }
            if n == 0 && k.button(ui, &format!("Gradiente · {}", self.gradient)) {
                self.push(Panel::Pick(Pick::Gradient));
            }
            if k.button(ui, &format!("Testo · {}", self.size)) {
                self.push(Panel::Pick(Pick::Size));
            }
            k.sub(ui, "Suoni dei pulsanti");
            if let Some(i) = k.segments(ui, &["Spenti", "Accesi"], usize::from(self.sound)) {
                self.sound = i == 1;
                self.appearance("Suoni", if self.sound { "on" } else { "off" });
            }
            if self.sound && k.button(ui, &format!("Volume · {}", self.volume)) {
                self.push(Panel::Pick(Pick::Volume));
            }
        });
        k.p.card().show(ui, |ui| {
            k.heading(ui, "Backup e dati");
            self.backup_controls(ui, k);
            if k.danger(ui, "Elimina tutti i voti") {
                self.push(Panel::Clear);
            }
        });
        k.p.card().show(ui, |ui| {
            k.heading(ui, "Account");
            let guest = self.register.owner == "guest";
            k.body(
                ui,
                if guest {
                    "Ospite"
                } else {
                    &self.register.account
                },
            );
            if k.button(ui, "Privacy e copyright") {
                self.push(Panel::Privacy);
            }
            if k.primary(
                ui,
                if guest {
                    "Accedi"
                } else {
                    "Esci dall’account"
                },
            ) {
                self.send(json!({"op":"logout"}));
            }
            if !guest && k.danger(ui, "Elimina account e dati") {
                self.password.clear();
                self.push(Panel::EraseAccount);
            }
        });
        k.sub(ui, format!("Registro Voti {} · Silviu", self.version));
    }
}
