use super::*;

impl App {
    pub(super) fn actions(&mut self, ui: &mut Ui, k: &mut Kit) {
        let Some(g) = self.register.selected.as_ref() else {
            return;
        };
        k.title(ui, "Azioni voto");
        k.p.card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            k.heading(ui, &g.subject);
            k.grade_text(ui, &grade_label(g), g.value, 28.);
            k.body(ui, format!("{} · {}", short(&g.date), g.kind()));
            if !note(g).is_empty() {
                k.body(ui, note(g));
            }
        });
        if k.primary(ui, "Modifica") {
            let grade = self.register.selected.take();
            self.close();
            self.edit(grade);
        } else if k.danger(ui, "Elimina") {
            self.push(Panel::Remove);
        }
    }

    pub(super) fn editor(&mut self, ui: &mut Ui, k: &mut Kit) {
        let Some(editor) = &mut self.register.editor else {
            return;
        };
        let creating = editor.old.is_none();
        let close = ui
            .horizontal(|ui| {
                let width = ui.available_width() - 56.;
                ui.allocate_ui(vec2(width, 48.), |ui| {
                    ui.set_width(width);
                    k.title(
                        ui,
                        if creating {
                            "Nuovo voto"
                        } else {
                            "Modifica voto"
                        },
                    );
                });
                let (rect, hit) = ui.allocate_exact_size(vec2(48., 48.), Sense::click());
                k.press_fill(ui, rect, 14, &hit, k.p.soft, k.p.accent);
                let d = vec2(5., 5.);
                let c = rect.center();
                let stroke = egui::Stroke::new(1.7_f32, k.p.accent);
                ui.painter().line_segment([c - d, c + d], stroke);
                let d = vec2(-d.x, d.y);
                ui.painter().line_segment([c - d, c + d], stroke);
                k.node(ui, rect, "button", "Annulla");
                hit.clicked()
            })
            .inner;
        if close {
            self.back();
            return;
        }
        if creating && k.button(ui, "Importa da screenshot") {
            self.push(Panel::Screenshot);
            return;
        }
        let pick = k.button(ui, "Scegli materia");
        if !pick {
            k.field(
                ui,
                "subject",
                "Materia esistente o nuova",
                &mut editor.row.subject,
                "text",
            );
            let columns = ui.available_width() >= 310. && k.scale <= 1.15;
            let mut score_and_date = |score: &mut Ui, date: Option<&mut Ui>| {
                k.field(
                    score,
                    "score",
                    "Voto, es. 7+ o 6/7",
                    &mut editor.row.raw,
                    "grade",
                );
                k.field(
                    date.unwrap_or(score),
                    "date",
                    "Data AAAA-MM-GG",
                    &mut editor.row.day,
                    "date",
                );
            };
            if columns {
                ui.columns(2, |cols| {
                    let (left, right) = cols.split_at_mut(1);
                    score_and_date(&mut left[0], Some(&mut right[0]));
                });
            } else {
                score_and_date(ui, None);
            }
            if let Some(i) = k.segments(ui, &["−", "+", "½"], usize::MAX) {
                let suffix = ["−", "+", "½"][i];
                let base: String = editor
                    .row
                    .raw
                    .chars()
                    .take_while(char::is_ascii_digit)
                    .collect();
                if !base.is_empty() {
                    let new = format!("{base}{suffix}");
                    editor.row.raw = if editor.row.raw == new { base } else { new };
                }
            }
            ui.separator();
            k.sub(ui, "Tipo di prova");
            for pair in TYPES.chunks(2) {
                let selected = pair
                    .iter()
                    .position(|&s| s == editor.row.kind)
                    .unwrap_or(usize::MAX);
                if let Some(i) = k.segments(ui, pair, selected) {
                    editor.row.kind = pair[i].into();
                }
            }
            ui.push_id(&editor.id, |ui| {
                k.field(ui, "note", "Nota", &mut editor.note, "note");
            });
        }
        if pick {
            self.push(Panel::Pick(Pick::Subject));
            return;
        }
        let save = k.primary(ui, "Salva voto");
        let another = creating && k.button(ui, "Salva e aggiungi un altro");
        if save || another {
            editor.another = another;
            let change = Change::Save {
                old: editor.old.clone(),
                draft: editor.row.clone(),
                note: editor.note.clone(),
                id: editor.id.clone(),
                ts: editor.ts,
            };
            self.save(change);
        }
    }

    pub(super) fn screenshot(&mut self, ui: &mut Ui, k: &mut Kit) {
        if self.register.rows.is_empty() {
            k.notice_header(
                ui,
                7,
                k.p.accent,
                "Importa da screenshot",
                "Ritaglia lo screenshot intorno ai voti. La lettura avviene sul dispositivo.",
            );
            if k.primary(ui, "Scegli uno screenshot") {
                self.send(json!({"op":"scan"}));
            } else if k.button(ui, "Torna a Nuovo voto") {
                self.back();
            }
            return;
        }
        if k.button(ui, "‹  Torna a Nuovo voto") {
            self.back();
            return;
        }
        k.title(ui, "Rivedi i voti");
        let Some(model) = &self.register.model else {
            return;
        };
        if k.button(ui, "Scegli un altro screenshot") {
            self.send(json!({"op":"scan"}));
            return;
        }
        k.body(
            ui,
            "Controlla le date. Completa le righe con data vuota prima di importare.",
        );
        let mut exclude = None;
        let mut pick = None;
        for (i, row) in self.register.rows.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                k.p.card().show(ui, |ui| {
                    k.heading(ui, format!("Voto {}", i + 1));
                    k.field(ui, "subject", "Materia", &mut row.subject, "text");
                    k.field(ui, "raw", "Voto", &mut row.raw, "grade");
                    k.field(ui, "day", "Data (AAAA-MM-GG)", &mut row.day, "date");
                    if k.button(ui, &format!("Prova · {}", row.kind)) {
                        pick = Some(Pick::Ocr(i));
                    }
                    if k.danger(ui, "Escludi") {
                        exclude = Some(i);
                    }
                });
            });
        }
        if let Some(i) = exclude {
            self.register.rows.remove(i);
            return;
        }
        if let Some(pick) = pick {
            self.push(Panel::Pick(pick));
            return;
        }
        let duplicates = scan::duplicates(&model.book, &self.register.rows);
        let fresh = duplicates.iter().filter(|&&d| !d).count();
        if fresh != duplicates.len() {
            k.sub(
                ui,
                "I voti già presenti o ripetuti sono esclusi dall’importazione.",
            );
        }
        if fresh == 0 {
            self.scan_empty(ui, k, !self.register.rows.is_empty());
        } else if k.primary(ui, &format!("Importa ({fresh})")) {
            let ids = self
                .register
                .rows
                .iter()
                .map(|_| uuid::Uuid::new_v4().to_string())
                .collect();
            self.save(Change::Import {
                rows: self.register.rows.clone(),
                ids,
                ts: millis(),
            });
        }
    }

    pub(super) fn scan_empty(&mut self, ui: &mut Ui, k: &mut Kit, recognized: bool) {
        let p = k.p;
        let card = if matches!(self.stack.last(), Some(Panel::ScanEmpty(_))) {
            Frame::NONE
        } else {
            p.card()
        };
        card.show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            k.notice_header(
                ui,
                if recognized { 2 } else { 7 },
                if recognized { p.good } else { p.accent },
                "Nessun nuovo voto",
                if recognized {
                    "I voti riconosciuti sono già nel registro."
                } else {
                    "Ritaglia lo screenshot intorno ai voti e assicurati che le date siano leggibili."
                },
            );
            if k.primary(ui, "Scegli un altro screenshot") {
                if matches!(self.stack.last(), Some(Panel::ScanEmpty(_))) {
                    self.close();
                }
                self.send(json!({"op":"scan"}));
            } else if matches!(self.stack.last(), Some(Panel::ScanEmpty(_)))
                && k.button(ui, "Torna all’importazione")
            {
                self.close();
            }
        });
    }

    pub(super) fn update_notice(&mut self, ui: &mut Ui, k: &mut Kit) {
        k.notice_header(
            ui,
            8,
            k.p.accent,
            "Aggiornamento disponibile",
            &format!("È disponibile Registro Voti {}.", self.update),
        );
        if k.primary(ui, "Scarica su GitHub") {
            self.send(json!({"op":"link", "link":"update", "version":self.update}));
            self.back();
        } else if k.button(ui, "Più tardi") {
            self.back();
        }
    }

    pub(super) fn pick(&mut self, ui: &mut Ui, k: &mut Kit, pick: Pick) {
        if matches!(
            pick,
            Pick::Gradient | Pick::Size | Pick::Design | Pick::Volume
        ) {
            self.pick_appearance(ui, k, pick);
            return;
        }
        let Some(model) = self.register.model.clone() else {
            return;
        };
        let (title, mut options) = match pick {
            Pick::Gradient | Pick::Size | Pick::Design | Pick::Volume => unreachable!(),
            Pick::Type | Pick::Ocr(_) => ("Tipo di prova", TYPES.to_vec()),
            Pick::Unused => (
                "Rimuovi materia senza voti",
                model
                    .book
                    .subjects
                    .iter()
                    .filter(|n| model.report.subjects[*n].averages[0].is_none())
                    .map(String::as_str)
                    .collect(),
            ),
            _ => (
                "Scegli materia",
                model.book.subjects.iter().map(String::as_str).collect(),
            ),
        };
        if matches!(pick, Pick::Filter | Pick::Type) {
            options.insert(0, "Tutte");
        }
        k.title(ui, title);
        for (i, option) in options.into_iter().enumerate() {
            if !k.button(ui, option) {
                continue;
            }
            self.close();
            let r = &mut self.register;
            match pick {
                Pick::Subject => {
                    if let Some(editor) = &mut r.editor {
                        editor.row.subject = option.into();
                    }
                }
                Pick::Simulation => r.target_subject = option.into(),
                Pick::Filter => r.filter = if i == 0 { String::new() } else { option.into() },
                Pick::Type => r.filter_type = if i == 0 { String::new() } else { option.into() },
                Pick::Unused => self.save(Change::RemoveSubject {
                    name: option.into(),
                }),
                Pick::Ocr(i) => {
                    if let Some(row) = r.rows.get_mut(i) {
                        row.kind = option.into();
                    }
                }
                Pick::Gradient | Pick::Size | Pick::Design | Pick::Volume => unreachable!(),
            }
            return;
        }
    }

    fn pick_appearance(&mut self, ui: &mut Ui, k: &mut Kit, pick: Pick) {
        let (key, title, caption, icon): (_, _, _, _) = match pick {
            Pick::Gradient => ("Gradiente", "Gradiente", "Scegli i colori del registro.", 9),
            Pick::Design => (
                "Grafica",
                "Grafica",
                "Scegli l'aspetto del registro. Tema, testo e suoni restano a parte.",
                9,
            ),
            Pick::Volume => (
                "Volume",
                "Volume dei suoni",
                "Quanto forti suonano i pulsanti.",
                10,
            ),
            _ => (
                "Testo",
                "Dimensione del testo",
                "Scegli la dimensione più comoda da leggere.",
                10,
            ),
        };
        let options: Vec<(String, String, String)> = match pick {
            Pick::Gradient => GRADIENTS
                .iter()
                .map(|g| (g.to_string(), g.to_string(), String::new()))
                .collect(),
            Pick::Design => DESIGN_IDS
                .iter()
                .zip(DESIGN_INFO)
                .map(|(id, (name, note))| (id.to_string(), name.to_string(), note.to_string()))
                .collect(),
            Pick::Volume => ["Basso", "Medio", "Alto"]
                .iter()
                .map(|g| (g.to_string(), g.to_string(), String::new()))
                .collect(),
            _ => ["Standard", "Grande", "Molto grande"]
                .iter()
                .map(|g| (g.to_string(), g.to_string(), String::new()))
                .collect(),
        };
        let current = match pick {
            Pick::Gradient => self.gradient.clone(),
            Pick::Design => self.design.clone(),
            Pick::Volume => self.volume.clone(),
            _ => self.size.clone(),
        };
        let p = k.p;
        k.notice_header(ui, icon, p.accent, title, caption);
        for (i, (value, label, note)) in options.iter().enumerate() {
            let swatch = match pick {
                Pick::Gradient => Some(Palette::new(self.light, value)),
                Pick::Design => Some(Palette::design(value, self.light, &self.gradient)),
                _ => None,
            };
            let text = if pick == Pick::Size {
                [15., 17., 19.][i]
            } else {
                15.
            };
            if k.appearance_choice(ui, label, note, *value == current, swatch, text) {
                match pick {
                    Pick::Gradient => self.gradient = value.to_string(),
                    Pick::Design => self.design = value.to_string(),
                    Pick::Volume => self.volume = value.to_string(),
                    _ => self.size = value.to_string(),
                }
                self.appearance(key, value);
                self.close();
                return;
            }
        }
        if k.button(ui, "Annulla") {
            self.close();
        }
    }

    pub(super) fn confirm(&mut self, ui: &mut Ui, k: &mut Kit, panel: Panel) {
        let title = match panel {
            Panel::Discard => "Scartare la bozza?".into(),
            Panel::Remove => "Eliminare questo voto?".into(),
            Panel::EraseAccount => "Eliminare definitivamente account e voti?".into(),
            Panel::Clear => "Eliminare tutti i voti?".into(),
            Panel::Restore => format!(
                "Sostituire il registro con {} voti?",
                self.register
                    .backup
                    .as_ref()
                    .map(|b| b.grades.len())
                    .unwrap_or_default()
            ),
            _ => return,
        };
        k.title(ui, title);
        if panel == Panel::EraseAccount {
            if self.register.password_account {
                k.field(
                    ui,
                    "reauth",
                    "Password attuale",
                    &mut self.password,
                    "password",
                );
            } else {
                k.body(ui, "Conferma nuovamente il tuo account Google.");
            }
        }
        let yes = match panel {
            Panel::Discard => "Scarta",
            Panel::EraseAccount => "Elimina definitivamente",
            _ => "Conferma",
        };
        if k.danger(ui, yes) {
            match panel {
                Panel::Discard => {
                    self.register.editor = None;
                    self.close();
                    self.close();
                }
                Panel::Remove => {
                    if let Some(row) = self.register.selected.clone() {
                        self.save(Change::Delete { row });
                    }
                }
                Panel::Clear => self.save(Change::Clear),
                Panel::Restore => {
                    if let Some(book) = &self.register.backup {
                        self.busy = true;
                        self.send(json!({"op":"restore","book":book}));
                    }
                }
                Panel::EraseAccount => {
                    if self.register.password_account && self.password.is_empty() {
                        self.message("Inserisci la password attuale.");
                        return;
                    }
                    self.busy = true;
                    let password = std::mem::take(&mut self.password);
                    self.send(json!({"op":"erase","password":password}));
                }
                _ => {}
            }
        } else if k.button(
            ui,
            if panel == Panel::Discard {
                "Continua a scrivere"
            } else {
                "Annulla"
            },
        ) {
            self.back();
        }
    }
}
