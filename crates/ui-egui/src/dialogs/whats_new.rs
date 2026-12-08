//! OfficinaPDF: Help ▸ What's new. What each OfficinaPDF version brought, newest first. The notes
//! are written in Italian only, like the fork they describe; add a row to [`RELEASES`] with every
//! version (`aggiorna-da-pdfcraft.ps1` adds one by itself).
//!
//! Above the notes, Help ▸ Check for updates: whether GitHub has a newer OfficinaPDF, and the
//! button that downloads it, with a progress bar, and installs it (`update`).
//!
//! A movable window beside the dialog host (`dialogs::host::windows`), open while
//! `PdfCraftApp::whats_new_open` is set.

use egui::RichText;

use crate::PdfCraftApp;

#[cfg(not(target_arch = "wasm32"))]
mod update;

/// The lists scroll inside this height.
const LIST_HEIGHT: f32 = 420.0;

/// One OfficinaPDF version: its number, its date and what it brought.
pub struct Release {
    pub version: &'static str,
    pub date: &'static str,
    pub notes: &'static [&'static str],
}

pub const RELEASES: &[Release] = &[
    Release {
        version: "0.11.1",
        date: "dicembre 2026",
        notes: &["Tradotte in italiano circa 2450 scritte arrivate con la nuova grafica (schermata iniziale, menu, finestre e controlli)."],
    },
    Release {
        version: "0.11.0",
        date: "dicembre 2026",
        notes: &["Aggiornamento a PdfCraft 0.23.1: 1700 modifiche tra correzioni e novità, con la nuova grafica di PdfCraft."],
    },
    Release { version: "0.10.2", date: "novembre 2026", notes: &["Dopo un aggiornamento il file scaricato viene cancellato da solo."] },
    Release {
        version: "0.10.1",
        date: "novembre 2026",
        notes: &["Corretto l'aggiornamento automatico: ora la nuova versione si installa davvero alla chiusura."],
    },
    Release { version: "0.10.0", date: "novembre 2026", notes: &["Aggiornamento a PdfCraft 0.22.0: 3 modifiche tra correzioni e novità."] },
    Release { version: "0.9.0", date: "novembre 2026", notes: &["Aggiornamento a PdfCraft 0.21.1: 182 modifiche tra correzioni e novità."] },
    Release { version: "0.8.0", date: "novembre 2026", notes: &["Aggiornamento a PdfCraft 0.21.1: 41 modifiche tra correzioni e novità."] },
    Release { version: "0.7.0", date: "novembre 2026", notes: &["Aggiornamento a PdfCraft 0.21.1: 9 modifiche tra correzioni e novità."] },
    Release { version: "0.6.0", date: "novembre 2026", notes: &["Aggiornamento a PdfCraft 0.21.1: 13 modifiche tra correzioni e novità."] },
    Release {
        version: "0.5.0",
        date: "novembre 2026",
        notes: &[
            "Aggiornamenti direttamente dal codice open source di PdfCraft: Aiuto > Verifica aggiornamenti controlla se ci sono novità e, con \"Aggiorna ora\", prepara e installa da solo la nuova versione di OfficinaPDF. Il controllo si fa anche all'avvio (si può spegnere nelle Preferenze) e, dopo aver proposto un aggiornamento, non lo ripropone per una settimana.",
            "Base aggiornata da PdfCraft 0.16 a PdfCraft 0.21.1: 2636 modifiche, tra cui circa 400 correzioni.",
            "Vista divisa: due riquadri affiancati, con lo stesso documento o con due documenti diversi.",
            "Pagina iniziale: puoi fissare gli strumenti che usi di più.",
            "Stampa: formati di carta personalizzati, ricordati per ogni stampante, e stampa di un'area selezionata.",
            "OCR: può usare anche Tesseract, se è installato sul computer. La correzione degli accenti italiani resta per il motore incorporato.",
            "Segnalibri da esportare, importare e copiare; ricerca degli IBAN in Cerca e oscura; barra degli strumenti rapidi personalizzabile.",
            "Nel menu del tasto destro dei PDF: \"Unisci file con OfficinaPDF\".",
            "Traduzione italiana: ora viene dai cataloghi di PdfCraft, più completi, con le frasi proprie di OfficinaPDF.",
        ],
    },
    Release {
        version: "0.4.0",
        date: "novembre 2026",
        notes: &[
            "La versione è scritta accanto al titolo nella pagina iniziale e nel titolo della finestra.",
            "Nuovo sottotitolo della pagina iniziale: \"La tua officina per i PDF: ogni attrezzo a portata di mano.\"",
            "OCR: gli accenti italiani vengono ricostruiti quando la parola giusta è una sola (\"citt?\" e \"citta\" diventano \"città\"). Le parole ambigue, come \"gi?\" (già o giù), restano come lette.",
            "Questa finestra: Aiuto > Novità.",
            "Versione portatile: uno zip da estrarre dove vuoi, anche su una chiavetta USB, con le impostazioni nella cartella del programma.",
            "Script per recuperare da solo gli aggiornamenti di PdfCraft.",
            "Ultime correzioni di PdfCraft.",
        ],
    },
    Release {
        version: "0.3.0",
        date: "novembre 2026",
        notes: &[
            "Installer in italiano (.msi): menu Start, collegamento sul desktop, \"Apri con\" e App predefinite di Windows.",
            "Nel menu del tasto destro: \"Modifica con OfficinaPDF\" sui PDF e \"Crea PDF con OfficinaPDF…\" sulle immagini.",
        ],
    },
    Release {
        version: "0.2.0",
        date: "novembre 2026",
        notes: &[
            "OCR: rende ricercabili e selezionabili le pagine scansionate.",
            "Interfaccia italiana completa.",
            "Correzioni di PdfCraft: salvataggio completo dopo aver eliminato pagine, ombre facoltative ai bordi delle pagine, opzione --two-paged.",
        ],
    },
    Release {
        version: "0.1.0",
        date: "ottobre 2026",
        notes: &[
            "Prima versione di OfficinaPDF, basata su PdfCraft 0.16.1: nuovo nome e nuovo logo.",
            "Impostazioni e file recenti separati da PdfCraft; nessun controllo automatico degli aggiornamenti di PdfCraft.",
        ],
    },
];

impl PdfCraftApp {
    /// The desktop app turns on the updates from OfficinaPDF's releases: Help ▸ Check for updates,
    /// and the check at start (which the preference "Check for updates when OfficinaPDF starts" can
    /// still turn off). Tests never call this, so they never reach the network.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_source_update_check(&mut self) {
        update::enable();
    }

    /// Help ▸ What's new (`help.whats_new`).
    pub(crate) fn open_whats_new(&mut self) {
        self.whats_new_open = true;
    }
}

/// Help ▸ Check for updates: ask whether there is a newer OfficinaPDF and show the answer.
pub(crate) fn check_for_updates(app: &mut PdfCraftApp) {
    #[cfg(not(target_arch = "wasm32"))]
    if update::enabled() {
        update::check_now();
        app.open_whats_new();
        return;
    }
    // Not the desktop app (a test, the web build): the framework's own check, which asks only the
    // source it was given.
    app.check_for_updates();
}

/// The program is exiting: an update that was asked to install now starts its installer.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn finish_on_exit() {
    update::on_exit();
}

/// Each pass: the check at start, which opens the window when a newer version exists, then the
/// window itself.
pub(crate) fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    poll(app, &ctx);
    if !app.whats_new_open {
        return;
    }
    let mut open = true;
    egui::Window::new(tl!("What's new")).open(&mut open).collapsible(false).resizable(false).default_width(560.0).show(&ctx, content);
    if !open {
        app.whats_new_open = false;
    }
}

/// The check at start and what the update asks of the program.
fn poll(app: &mut PdfCraftApp, ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let settings = crate::settings::resolution().dir.clone();
        if update::poll(app.update_check_at_start, settings.as_deref()) {
            app.open_whats_new();
        }
        // "Riavvia e installa": the normal way of closing, which asks about unsaved documents.
        if update::take_quit_request() {
            app.request_quit(ctx);
        }
        // The answers come from another thread: look again soon, even with no input.
        if matches!(update::status(), update::Status::Checking | update::Status::Downloading { .. }) {
            ctx.request_repaint_after(std::time::Duration::from_millis(300));
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (app, ctx);
}

/// The update panel: what the check found, and the button for what can be done next.
#[cfg(not(target_arch = "wasm32"))]
fn update_ui(ui: &mut egui::Ui) {
    use update::Status;
    let status = update::status();
    let muted = ui.visuals().weak_text_color();
    egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new("Aggiornamenti").strong().size(15.0));
        ui.add_space(4.0);
        let (text, button) = match &status {
            Status::Idle => ("OfficinaPDF controlla da solo se esiste una versione più nuova.".to_owned(), Some("Verifica aggiornamenti")),
            Status::Checking => ("Cerco una versione più nuova…".to_owned(), None),
            Status::UpToDate => (format!("OfficinaPDF {} è la versione più recente.", env!("CARGO_PKG_VERSION")), Some("Verifica di nuovo")),
            Status::Available(version) => (
                format!("È disponibile OfficinaPDF {version}. \"Aggiorna ora\" la scarica: poi OfficinaPDF si chiude e si riapre aggiornato."),
                Some("Aggiorna ora"),
            ),
            Status::Downloading { done, total } => {
                let fraction = if *total > 0 { (*done as f32 / *total as f32).clamp(0.0, 1.0) } else { 0.0 };
                ui.add(egui::ProgressBar::new(fraction).text("OfficinaPDF in aggiornamento…").animate(true));
                ("Scarico la nuova versione: puoi continuare a lavorare.".to_owned(), None)
            }
            Status::Ready(version) => (
                format!("OfficinaPDF {version} è pronta. Per finire OfficinaPDF si chiude e si riapre aggiornato (ti chiede prima di salvare i documenti aperti)."),
                Some("Riavvia e installa"),
            ),
            Status::Installing => ("OfficinaPDF si sta chiudendo per installare l'aggiornamento…".to_owned(), None),
            Status::Failed(why) => (format!("Non riesco ad aggiornare: {why}."), Some("Riprova")),
        };
        ui.horizontal_wrapped(|ui| {
            if status == Status::Checking {
                ui.spinner();
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
            }
            ui.label(RichText::new(text).color(muted));
        });
        if let Some(label) = button {
            ui.add_space(8.0);
            let primary = matches!(status, Status::Available(_) | Status::Ready(_));
            let button = if primary { egui::Button::new(RichText::new(label).strong()).fill(ui.visuals().selection.bg_fill) } else { egui::Button::new(label) };
            if ui.add(button).clicked() {
                match status {
                    Status::Available(_) => update::start(),
                    Status::Ready(_) => update::install_now(),
                    _ => update::check_now(),
                }
            }
        }
    });
    ui.add_space(12.0);
}

/// The window's content.
fn content(ui: &mut egui::Ui) {
    let muted = ui.visuals().weak_text_color();
    #[cfg(not(target_arch = "wasm32"))]
    update_ui(ui);
    egui::ScrollArea::vertical().max_height(LIST_HEIGHT).auto_shrink([false, true]).show(ui, |ui| {
        for release in RELEASES {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("OfficinaPDF {}", release.version)).strong().size(15.0));
                ui.label(RichText::new(release.date).color(muted));
            });
            for note in release.notes {
                ui.horizontal_wrapped(|ui| {
                    ui.label("•");
                    ui.label(*note);
                });
            }
            ui.add_space(10.0);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The newest notes belong to the version being built, so a release can't ship with last
    /// version's list on top.
    #[test]
    fn the_newest_notes_are_for_this_version() {
        assert_eq!(RELEASES.first().map(|r| r.version), Some(env!("CARGO_PKG_VERSION")));
    }
}
