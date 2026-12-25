//! Calibro in Rust: unico eseguibile portatile, interfaccia Misto A
//! (editoriale-tecnica: colonna CALI/BRO., griglia millimetrata, arancio
//! segnale, scale graduate) disegnata con egui. Interfaccia bilingue
//! inglese/italiano: i testi stanno in `i18n.rs`.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod core;
mod i18n;

use core::{Game, Lang, Settings, State};
use i18n::{fmt1, fmt2, strings, Strings};
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect,
    Response, Sense, Stroke, StrokeKind, Vec2,
};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Palette Misto A, variante chiara e scura. La scura è la stessa pagina
/// editoriale-tecnica stampata in negativo: grafite caldo, griglia
/// millimetrata scura, inchiostro chiaro, arancio segnale invariato.
#[derive(Clone, Copy)]
struct Palette {
    paper: Color32,
    grid: Color32,
    ink: Color32,
    muted: Color32,
    tick: Color32,
    orange: Color32,
    orange_hover: Color32,
    orange_pressed: Color32,
    green: Color32,
    surface: Color32,
    well: Color32,
    cross: Color32,
    track: Color32,
    cap: Color32,
    on_accent: Color32,
    button_bg: Color32,
    button_hover: Color32,
    button_text: Color32,
    shadow: Color32,
    danger: Color32,
}

const LIGHT: Palette = Palette {
    paper: Color32::from_rgb(247, 248, 246),
    grid: Color32::from_rgb(222, 227, 222),
    ink: Color32::from_rgb(16, 18, 22),
    muted: Color32::from_rgb(90, 98, 92),
    tick: Color32::from_rgb(154, 163, 157),
    orange: Color32::from_rgb(255, 77, 0),
    orange_hover: Color32::from_rgb(232, 64, 0),
    orange_pressed: Color32::from_rgb(204, 55, 0),
    green: Color32::from_rgb(23, 160, 74),
    surface: Color32::WHITE,
    well: Color32::from_rgb(252, 253, 252),
    cross: Color32::from_rgb(196, 203, 198),
    track: Color32::from_rgb(214, 219, 214),
    cap: Color32::from_rgb(16, 18, 22),
    on_accent: Color32::WHITE,
    button_bg: Color32::from_rgb(16, 18, 22),
    button_hover: Color32::from_rgb(38, 41, 47),
    button_text: Color32::WHITE,
    shadow: Color32::from_rgb(16, 18, 22),
    danger: Color32::from_rgb(190, 30, 30),
};

const DARK: Palette = Palette {
    paper: Color32::from_rgb(23, 22, 21),
    grid: Color32::from_rgb(43, 42, 40),
    ink: Color32::from_rgb(242, 239, 233),
    muted: Color32::from_rgb(168, 164, 156),
    tick: Color32::from_rgb(116, 112, 105),
    orange: Color32::from_rgb(255, 92, 26),
    orange_hover: Color32::from_rgb(255, 112, 51),
    orange_pressed: Color32::from_rgb(232, 72, 8),
    green: Color32::from_rgb(52, 199, 110),
    surface: Color32::from_rgb(34, 33, 31),
    well: Color32::from_rgb(35, 34, 32),
    cross: Color32::from_rgb(74, 72, 68),
    track: Color32::from_rgb(66, 64, 60),
    cap: Color32::from_rgb(242, 239, 233),
    on_accent: Color32::WHITE,
    button_bg: Color32::from_rgb(242, 239, 233),
    button_hover: Color32::from_rgb(255, 92, 26),
    button_text: Color32::from_rgb(23, 22, 21),
    shadow: Color32::BLACK,
    danger: Color32::from_rgb(255, 105, 97),
};

/// Manina su tutto ciò che è cliccabile: senza, egui lascia la freccetta.
fn clickable(resp: Response) -> Response {
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

fn font(size: f32, family: &str) -> FontId {
    FontId::new(size, FontFamily::Name(family.into()))
}

struct PadReading {
    name: String,
    axes: [f32; 4], // lx, ly (giù positivo, come Electron), rx, ry
}

#[cfg(windows)]
struct PadSource {
    gilrs: Option<gilrs::Gilrs>,
}

#[cfg(windows)]
impl PadSource {
    fn new() -> Self {
        PadSource { gilrs: gilrs::Gilrs::new().ok() }
    }
    fn read(&mut self) -> Option<PadReading> {
        let gilrs = self.gilrs.as_mut()?;
        while gilrs.next_event().is_some() {}
        for (_id, pad) in gilrs.gamepads() {
            if !pad.is_connected() {
                continue;
            }
            let axis = |a: gilrs::Axis| pad.axis_data(a).map(|d| d.value()).unwrap_or(0.0);
            return Some(PadReading {
                name: pad.name().to_string(),
                axes: [
                    axis(gilrs::Axis::LeftStickX),
                    -axis(gilrs::Axis::LeftStickY), // gilrs: su positivo
                    axis(gilrs::Axis::RightStickX),
                    -axis(gilrs::Axis::RightStickY),
                ],
            });
        }
        None
    }
}

#[cfg(not(windows))]
struct PadSource {
    start: Instant,
}

#[cfg(not(windows))]
impl PadSource {
    fn new() -> Self {
        PadSource { start: Instant::now() }
    }
    // Fuori da Windows (sviluppo/anteprima): pad simulato in drift.
    fn read(&mut self) -> Option<PadReading> {
        let t = self.start.elapsed().as_secs_f32();
        Some(PadReading {
            name: std::env::var("CALIBRO_DEMO_PAD").unwrap_or_else(|_| "Xbox 360".into()),
            axes: [
                0.11 + (t * 1.7).sin() * 0.012,
                -0.07 + (t * 1.3).cos() * 0.01,
                -0.05,
                0.13 + t.sin() * 0.012,
            ],
        })
    }
}


/// Nome controller pulito per il riquadro stato: i dongle si annunciano con
/// nomi lunghi («Ricevitore wireless Xbox 360 per Windows»): se c'è «Xbox»,
/// si parte da lì; via parentesi e suffissi «per Windows»/«for Windows».
fn clean_pad_name(raw: &str) -> String {
    let mut name = raw.trim().to_string();
    if let Some(pos) = name.find('(') {
        name.truncate(pos);
    }
    let upper = name.to_uppercase();
    if let Some(pos) = upper.find("XBOX") {
        name = name[pos..].to_string();
    }
    for suffix in [" per Windows", " for Windows", " per windows", " for windows"] {
        if let Some(stripped) = name.strip_suffix(suffix) {
            name = stripped.to_string();
        }
    }
    let name = name.trim().trim_end_matches(['-', '·', ',']).trim().to_string();
    if name.is_empty() { "CONTROLLER".to_string() } else { name.to_uppercase() }
}

struct Measuring {
    max_l: f32,
    max_r: f32,
    until: Instant,
}

struct CalibroApp {
    state: State,
    pad: PadSource,
    shown: [[f32; 2]; 2],
    measuring: Option<Measuring>,
    proposed: Option<(f64, f64, f32, f32)>, // left, right, mag_l, mag_r
    toast: Option<(String, Instant)>,
    games_page: usize,
    last_save: Instant,
    demo_games: bool,
}

impl CalibroApp {
    fn new() -> Self {
        let loaded = core::load_state();
        let mut app = CalibroApp {
            state: loaded.state,
            pad: PadSource::new(),
            shown: [[0.0; 2]; 2],
            measuring: None,
            proposed: None,
            toast: None,
            games_page: 0,
            last_save: Instant::now(),
            demo_games: false,
        };
        #[cfg(not(windows))]
        if app.state.games.is_empty() {
            // Anteprima sviluppo: giochi di esempio come nel mockup.
            app.demo_games = true;
            for name in ["Dark Souls II", "Resident Evil 0"] {
                app.state.games.push(Game {
                    name: name.into(),
                    exe: format!("C:\\Giochi\\{name}\\game.exe"),
                    dir: format!("C:\\Giochi\\{name}"),
                    arch: "x64".into(),
                    settings: Some(Settings { left: 15.0, right: 17.0, anti: 0.0 }),
                    updated_at: None,
                });
            }
            app.state.settings = Settings { left: 15.0, right: 17.0, anti: 0.0 };
            // Stati demo per gli screenshot di verifica.
            if std::env::var("CALIBRO_DEMO_EMPTY").is_ok() {
                app.state.games.clear();
            }
            if std::env::var("CALIBRO_DEMO_MISSING").is_ok() {
                app.demo_games = false; // stato reale: cartelle inesistenti
            }
            if std::env::var("CALIBRO_DEMO_PROPOSED").is_ok() {
                app.proposed = Some((17.0, 19.0, 0.14, 0.155));
            }
        }
        if loaded.imported_legacy || !loaded.migrated_games.is_empty() {
            let t = app.t();
            let msg = if loaded.migrated_games.is_empty() {
                t.imported_legacy.to_string()
            } else {
                fmt1(t.imported_legacy_migrated, loaded.migrated_games.join(", "))
            };
            app.toast(msg);
        }
        app
    }

    fn lang(&self) -> Lang {
        // load_state valorizza sempre la lingua; En è il ripiego sicuro.
        self.state.language.unwrap_or(Lang::En)
    }

    fn t(&self) -> &'static Strings {
        strings(self.lang())
    }

    fn palette(&self) -> Palette {
        if self.state.dark_mode { DARK } else { LIGHT }
    }

    fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    fn save(&mut self) {
        if !self.demo_games {
            core::save_state(&self.state);
        }
        self.last_save = Instant::now();
    }

    fn save_throttled(&mut self) {
        if self.last_save.elapsed() > Duration::from_millis(300) {
            self.save();
        }
    }

    fn add_game(&mut self) {
        #[cfg(windows)]
        {
            let picked = rfd::FileDialog::new()
                .set_title(self.t().pick_game_title)
                .add_filter(self.t().pick_game_filter, &["exe"])
                .pick_file();
            let Some(exe) = picked else { return };
            let dir = exe.parent().map(|p| p.to_path_buf()).unwrap_or_default();
            let arch = core::detect_arch_of_file(&exe).unwrap_or("x64").to_string();
            let name = exe
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| self.t().default_game_name.into());
            match core::install_game(&dir, &arch, &self.state.settings) {
                Ok(report) => {
                    let entry = Game {
                        name: name.clone(),
                        exe: exe.to_string_lossy().to_string(),
                        dir: dir.to_string_lossy().to_string(),
                        arch: arch.clone(),
                        settings: Some(self.state.settings),
                        updated_at: Some(now_millis()),
                    };
                    if let Some(existing) = self
                        .state
                        .games
                        .iter_mut()
                        .find(|g| g.dir.eq_ignore_ascii_case(&entry.dir))
                    {
                        *existing = entry;
                    } else {
                        self.state.games.push(entry);
                    }
                    self.save();
                    if report.backed_up.is_empty() {
                        self.toast(fmt2(self.t().filter_installed, &name, &arch));
                    } else {
                        self.toast(fmt1(self.t().filter_installed_backed_up, &name));
                    }
                }
                Err(e) => {
                    self.toast(fmt1(self.t().install_failed, &e))
                }
            }
        }
        #[cfg(not(windows))]
        self.toast(self.t().preview_add_game);
    }

    fn update_game(&mut self, index: usize) {
        let (dir, arch, name) = {
            let g = &self.state.games[index];
            (PathBuf::from(&g.dir), g.arch.clone(), g.name.clone())
        };
        match core::install_game(&dir, &arch, &self.state.settings) {
            Ok(_) => {
                self.state.games[index].settings = Some(self.state.settings);
                self.state.games[index].updated_at = Some(now_millis());
                self.save();
                self.toast(fmt1(self.t().game_updated, &name));
            }
            Err(e) => self.toast(fmt1(self.t().update_failed, &e)),
        }
    }

    fn remove_game(&mut self, index: usize) {
        let (dir, arch, name) = {
            let g = &self.state.games[index];
            (PathBuf::from(&g.dir), g.arch.clone(), g.name.clone())
        };
        match core::remove_game(&dir, &arch) {
            Ok(report) => {
                self.state.games.remove(index);
                self.save();
                if report.restored.is_empty() {
                    self.toast(fmt1(self.t().filter_removed, &name));
                } else {
                    self.toast(fmt1(self.t().filter_removed_restored, &name));
                }
            }
            Err(e) => self.toast(fmt1(self.t().remove_failed, &e)),
        }
    }
}

fn now_millis() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Trasformazione coordinate di progetto (1280×800) -> finestra.
struct Layout {
    origin: Pos2,
    s: f32,
}

impl Layout {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        Pos2::new(self.origin.x + x * self.s, self.origin.y + y * self.s)
    }
    fn r(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.p(x, y), Vec2::new(w * self.s, h * self.s))
    }
    fn f(&self, size: f32) -> f32 {
        size * self.s
    }
}

fn text(painter: &egui::Painter, pos: Pos2, anchor: Align2, s: &str, f: FontId, color: Color32) {
    painter.text(pos, anchor, s, f, color);
}

impl eframe::App for CalibroApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint();
        // Anteprima sviluppo (mai su Windows): CALIBRO_SHOT=/path.ppm
        // cattura un fotogramma e chiude, per gli screenshot del README.
        #[cfg(not(windows))]
        if let Ok(path) = std::env::var("CALIBRO_SHOT") {
            use std::sync::atomic::{AtomicU32, Ordering};
            static FRAMES: AtomicU32 = AtomicU32::new(0);
            let n = FRAMES.fetch_add(1, Ordering::SeqCst);
            if n == 40 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
            let shot = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(image) = shot {
                let [w, h] = image.size;
                let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
                for px in &image.pixels {
                    ppm.extend_from_slice(&[px.r(), px.g(), px.b()]);
                }
                let _ = std::fs::write(&path, ppm);
                std::process::exit(0);
            }
        }
        ctx.set_visuals(if self.state.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });
        let th = self.palette();
        let reading = self.pad.read();
        let axes = reading.as_ref().map(|r| r.axes).unwrap_or([0.0; 4]);
        for (k, i) in [(0usize, 0usize), (1, 2)] {
            self.shown[k][0] += (axes[i] - self.shown[k][0]) * 0.35;
            self.shown[k][1] += (axes[i + 1] - self.shown[k][1]) * 0.35;
        }
        // Misura drift in corso.
        if let Some(m) = &mut self.measuring {
            if reading.is_some() {
                m.max_l = m.max_l.max((axes[0].powi(2) + axes[1].powi(2)).sqrt());
                m.max_r = m.max_r.max((axes[2].powi(2) + axes[3].powi(2)).sqrt());
            }
            if Instant::now() >= m.until {
                let m = self.measuring.take().unwrap();
                let need = |v: f32| ((v * 100.0).ceil() + 3.0).clamp(3.0, 40.0) as f64;
                self.proposed = Some((need(m.max_l), need(m.max_r), m.max_l, m.max_r));
            }
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(th.paper))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                let s = (full.width() / 1280.0).min(full.height() / 800.0);
                let origin = Pos2::new(
                    full.center().x - 640.0 * s,
                    full.center().y - 400.0 * s,
                );
                let lay = Layout { origin, s };
                let painter = ui.painter().clone();

                // Griglia millimetrata su tutta la pagina.
                let step = 28.0 * s;
                let mut gx = full.left();
                while gx < full.right() {
                    painter.line_segment(
                        [Pos2::new(gx, full.top()), Pos2::new(gx, full.bottom())],
                        Stroke::new(1.0_f32, th.grid),
                    );
                    gx += step;
                }
                let mut gy = full.top();
                while gy < full.bottom() {
                    painter.line_segment(
                        [Pos2::new(full.left(), gy), Pos2::new(full.right(), gy)],
                        Stroke::new(1.0_f32, th.grid),
                    );
                    gy += step;
                }

                self.draw_aside(ui, &painter, &lay, th, reading.as_ref());
                self.draw_main(ui, &painter, &lay, th, reading.as_ref(), axes);
                self.draw_overlays(ui, &painter, &lay, th);
            });
    }
}

/// Riga toggle editoriale: etichetta a sinistra, due caselle affiancate.
/// Restituisce il nuovo valore se l'utente ha cliccato l'altra casella.
fn toggle_row<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    lay: &Layout,
    th: Palette,
    y: f32,
    label: &str,
    options: [(&str, T); 2],
    current: T,
    id: &'static str,
) -> Option<T> {
    text(painter, lay.p(44.0, y + 17.0), Align2::LEFT_CENTER, label, font(lay.f(14.0), "Archivo600"), th.muted);
    let mut chosen = None;
    for (i, (opt_label, value)) in options.iter().enumerate() {
        let rect = lay.r(128.0 + i as f32 * 92.0, y, 88.0, 34.0);
        let resp = clickable(ui.interact(rect, egui::Id::new((id, i)), Sense::click()));
        let selected = current == *value;
        if selected {
            painter.rect_filled(rect, 0.0, th.button_bg);
        } else if resp.hovered() {
            painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(th.orange.r(), th.orange.g(), th.orange.b(), 28));
        }
        painter.rect_stroke(rect, 0.0, Stroke::new(lay.f(1.5), th.ink), StrokeKind::Inside);
        let color = if selected { th.button_text } else if resp.hovered() { th.orange } else { th.ink };
        text(painter, rect.center(), Align2::CENTER_CENTER, opt_label, font(lay.f(14.0), "Archivo800"), color);
        if resp.clicked() && !selected {
            chosen = Some(*value);
        }
    }
    chosen
}

impl CalibroApp {
    fn draw_aside(&mut self, ui: &mut egui::Ui, painter: &egui::Painter, lay: &Layout, th: Palette, reading: Option<&PadReading>) {
        let t = self.t();
        // Filetto verticale colonna.
        painter.line_segment(
            [lay.p(350.0, 0.0), lay.p(350.0, 800.0)],
            Stroke::new(lay.f(2.5), th.ink),
        );
        text(painter, lay.p(44.0, 58.0), Align2::LEFT_CENTER, t.kicker, font(lay.f(15.0), "Archivo600"), th.ink);
        text(painter, lay.p(268.0, 58.0), Align2::LEFT_CENTER, "N.01", font(lay.f(15.0), "Archivo800"), th.orange);
        text(painter, lay.p(40.0, 140.0), Align2::LEFT_CENTER, "CALI", font(lay.f(96.0), "Archivo800"), th.ink);
        text(painter, lay.p(40.0, 232.0), Align2::LEFT_CENTER, "BRO", font(lay.f(96.0), "Archivo800"), th.ink);
        painter.rect_filled(lay.r(262.0, 252.0, 22.0, 22.0), 0.0, th.orange);
        // Sottotitolo a capo manuale.
        let sub = t.subtitle;
        for (i, line) in sub.iter().enumerate() {
            text(painter, lay.p(44.0, 322.0 + i as f32 * 27.0), Align2::LEFT_CENTER, line, font(lay.f(19.0), "Archivo"), th.ink);
        }
        // Scheda tecnica.
        let spec = [(t.spec_range, "0–40%"), (t.spec_measure, t.spec_measure_value), (t.spec_file, "calibro.ini")];
        for (i, (k, v)) in spec.iter().enumerate() {
            let y = 452.0 + i as f32 * 38.0;
            painter.line_segment([lay.p(44.0, y - 20.0), lay.p(306.0, y - 20.0)], Stroke::new(1.0_f32, th.tick));
            text(painter, lay.p(44.0, y), Align2::LEFT_CENTER, k, font(lay.f(14.0), "Archivo600"), th.muted);
            let fam = if *k == "FILE" { "PlexMono" } else { "Archivo800" };
            text(painter, lay.p(306.0, y), Align2::RIGHT_CENTER, v, font(lay.f(16.0), fam), th.ink);
        }
        painter.line_segment([lay.p(44.0, 548.0), lay.p(306.0, 548.0)], Stroke::new(1.0_f32, th.tick));
        // Toggle editoriali: THEME LIGHT | DARK, LANGUAGE EN | IT
        // (TEMA CHIARO | SCURO, LINGUA EN | IT in italiano).
        let dark = self.state.dark_mode;
        if let Some(is_dark) = toggle_row(
            ui, painter, lay, th, 560.0, t.theme_label,
            [(t.theme_light, false), (t.theme_dark, true)], dark, "theme",
        ) {
            self.state.dark_mode = is_dark;
            self.save();
        }
        let lang = self.lang();
        if let Some(new_lang) = toggle_row(
            ui, painter, lay, th, 602.0, t.language_label,
            [("EN", Lang::En), ("IT", Lang::It)], lang, "language",
        ) {
            self.state.language = Some(new_lang);
            self.save();
        }
        // Stato controller.
        let status_rect = lay.r(44.0, 648.0, 262.0, 44.0);
        painter.rect_filled(status_rect, 0.0, th.surface);
        painter.rect_stroke(status_rect, 0.0, Stroke::new(lay.f(2.0), th.ink), StrokeKind::Inside);
        let (dot, label) = match reading {
            Some(r) => (th.green, format!("{} · {}", clean_pad_name(&r.name), t.connected)),
            None => (th.orange, t.controller_not_detected.to_string()),
        };
        painter.circle_filled(lay.p(68.0, 670.0), lay.f(6.0), dot);
        // Il testo deve stare sempre nel riquadro (x 86..294 di progetto):
        // prima riduci il font, poi accorcia il nome tenendo lo stato
        // («· CONNECTED» / «· COLLEGATO»).
        let max_w = lay.f(208.0);
        let mut size = 14.5_f32;
        let mut label = label;
        loop {
            let galley = painter.layout_no_wrap(label.clone(), font(lay.f(size), "PlexMono"), th.ink);
            if galley.size().x <= max_w {
                break;
            }
            if size > 11.0 {
                size -= 0.5;
            } else if let Some((name, _)) = label.rsplit_once(&format!(" · {}", t.connected)) {
                let shorter: String = name.chars().take(name.chars().count().saturating_sub(2)).collect();
                label = format!("{}… · {}", shorter.trim_end(), t.connected);
            } else {
                label = label.chars().take(label.chars().count().saturating_sub(2)).collect();
            }
        }
        text(painter, lay.p(86.0, 670.0), Align2::LEFT_CENTER, &label, font(lay.f(size), "PlexMono"), th.ink);
        for (i, line) in t.warning.iter().enumerate() {
            text(painter, lay.p(44.0, 714.0 + i as f32 * 19.0), Align2::LEFT_CENTER, line, font(lay.f(14.5), "Archivo"), th.muted);
        }
        // Versione, discreta in fondo alla colonna.
        text(painter, lay.p(306.0, 788.0), Align2::RIGHT_CENTER, concat!("v", env!("CARGO_PKG_VERSION")), font(lay.f(13.0), "PlexMono"), th.muted);
    }

    fn draw_main(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        lay: &Layout,
        th: Palette,
        reading: Option<&PadReading>,
        axes: [f32; 4],
    ) {
        let t = self.t();
        text(painter, lay.p(390.0, 62.0), Align2::LEFT_CENTER, t.dead_zone_title, font(lay.f(34.0), "Archivo800"), th.ink);
        text(painter, lay.p(1130.0, 62.0), Align2::RIGHT_CENTER, t.resting_measurement, font(lay.f(15.0), "PlexMono"), th.muted);
        text(painter, lay.p(1240.0, 62.0), Align2::RIGHT_CENTER, t.five_seconds, font(lay.f(15.0), "PlexMono"), th.orange);
        painter.line_segment([lay.p(390.0, 92.0), lay.p(1240.0, 92.0)], Stroke::new(lay.f(3.0), th.ink));

        let settings = self.state.settings;
        let mut changed = false;
        // (etichetta, numero, centro x, valore, indice shown, mag)
        let sticks = [
            (t.left_stick, "01", 565.0, settings.left, 0usize, (axes[0].powi(2) + axes[1].powi(2)).sqrt()),
            (t.right_stick, "02", 1045.0, settings.right, 1usize, (axes[2].powi(2) + axes[3].powi(2)).sqrt()),
        ];
        let mut new_values = [settings.left, settings.right];
        for (idx, (label, num, cx, value, shown_idx, mag)) in sticks.iter().enumerate() {
            text(painter, lay.p(cx - 175.0, 122.0), Align2::LEFT_CENTER, label, font(lay.f(15.0), "Archivo800"), th.ink);
            text(painter, lay.p(cx + 175.0, 122.0), Align2::RIGHT_CENTER, num, font(lay.f(15.0), "PlexMono"), th.orange);
            self.draw_well(painter, lay, *cx, 282.0, 128.0, self.shown[*shown_idx], *value, reading.is_some(), th);
            // Numero grande + lettura a riposo.
            text(painter, lay.p(cx - 175.0, 452.0), Align2::LEFT_CENTER, &format!("{}", *value as i64), font(lay.f(58.0), "PlexMono"), th.ink);
            text(painter, lay.p(cx - 88.0, 464.0), Align2::LEFT_CENTER, "%", font(lay.f(26.0), "PlexMono"), th.orange);
            text(painter, lay.p(cx - 52.0, 440.0), Align2::LEFT_CENTER, t.dead_zone_small, font(lay.f(17.0), "Archivo600"), th.ink);
            let rest = if reading.is_some() {
                fmt1(t.at_rest, (mag * 100.0).round() as i64)
            } else {
                t.at_rest_none.to_string()
            };
            text(painter, lay.p(cx - 52.0, 466.0), Align2::LEFT_CENTER, &rest, font(lay.f(16.0), "Archivo"), th.muted);
            if let Some(v) = slider(ui, painter, lay, th, cx - 175.0, 505.0, 350.0, *value) {
                new_values[idx] = v;
                changed = true;
            }
            scale(painter, lay, th, cx - 175.0, 528.0, 350.0, &["0", "10", "20", "30", "40%"]);
        }
        if changed {
            self.state.settings.left = new_values[0];
            self.state.settings.right = new_values[1];
            self.save_throttled();
        }

        painter.line_segment([lay.p(390.0, 560.0), lay.p(1240.0, 560.0)], Stroke::new(lay.f(3.0), th.ink));

        // Pulsante Misura il drift con ombra dura.
        let btn = lay.r(390.0, 584.0, 420.0, 74.0);
        let resp = clickable(ui.interact(btn, egui::Id::new("measure"), Sense::click()));
        let measuring = self.measuring.is_some();
        let bg = if measuring || resp.is_pointer_button_down_on() {
            th.orange_pressed
        } else if resp.hovered() {
            th.orange_hover
        } else {
            th.orange
        };
        // Ombra dura editoriale: cresce in hover, il pulsante affonda da premuto.
        let (shadow_off, btn_draw) = if resp.is_pointer_button_down_on() {
            (Vec2::new(lay.f(3.0), lay.f(3.0)), btn.translate(Vec2::new(lay.f(3.0), lay.f(3.0))))
        } else if resp.hovered() {
            (Vec2::new(lay.f(11.0), lay.f(11.0)), btn.translate(Vec2::new(-lay.f(2.0), -lay.f(2.0))))
        } else {
            (Vec2::new(lay.f(8.0), lay.f(8.0)), btn)
        };
        painter.rect_filled(btn.translate(shadow_off), 0.0, th.shadow);
        painter.rect_filled(btn_draw, 0.0, bg);
        let label = match &self.measuring {
            Some(m) => {
                let left = m.until.saturating_duration_since(Instant::now()).as_secs_f32().ceil() as i64;
                fmt1(t.measuring, left)
            }
            None => t.measure_drift.to_string(),
        };
        text(painter, btn_draw.center() + Vec2::new(0.0, -lay.f(11.0)), Align2::CENTER_CENTER, &label, font(lay.f(24.0), "Archivo800"), th.on_accent);
        let hint = if measuring { t.measuring_hint } else { t.measure_hint };
        text(painter, btn_draw.center() + Vec2::new(0.0, lay.f(19.0)), Align2::CENTER_CENTER, hint, font(lay.f(14.5), "Archivo"), th.on_accent);
        if resp.clicked() && !measuring {
            if reading.is_none() {
                self.toast(self.t().connect_first);
            } else {
                self.measuring = Some(Measuring {
                    max_l: 0.0,
                    max_r: 0.0,
                    until: Instant::now() + Duration::from_secs(5),
                });
                self.proposed = None;
            }
        }

        // Anti-zona morta.
        text(painter, lay.p(850.0, 596.0), Align2::LEFT_CENTER, t.anti_dead_zone, font(lay.f(18.0), "Archivo800"), th.ink);
        text(painter, lay.p(1240.0, 596.0), Align2::RIGHT_CENTER, &format!("{}%", settings.anti as i64), font(lay.f(17.0), "PlexMono"), th.ink);
        if let Some(v) = slider(ui, painter, lay, th, 864.0, 628.0, 362.0, settings.anti) {
            self.state.settings.anti = v;
            self.save_throttled();
        }
        scale(painter, lay, th, 864.0, 650.0, 362.0, &["0", "20", "40%"]);

        self.draw_games(ui, painter, lay, th);
    }

    fn draw_well(
        &self,
        painter: &egui::Painter,
        lay: &Layout,
        cx: f32,
        cy: f32,
        r: f32,
        shown: [f32; 2],
        dz_pct: f64,
        active: bool,
        th: Palette,
    ) {
        let center = lay.p(cx, cy);
        let radius = lay.f(r);
        painter.circle_filled(center, radius, th.well);
        painter.circle_stroke(center, radius, Stroke::new(lay.f(2.5), th.ink));
        // Tacche da strumento.
        for i in 0..30 {
            let a = i as f32 / 30.0 * std::f32::consts::TAU;
            let (sin, cos) = a.sin_cos();
            painter.line_segment(
                [
                    center + Vec2::new(cos * (radius - lay.f(8.0)), sin * (radius - lay.f(8.0))),
                    center + Vec2::new(cos * (radius - lay.f(15.0)), sin * (radius - lay.f(15.0))),
                ],
                Stroke::new(lay.f(2.0), th.tick),
            );
        }
        // Croce centrale.
        let cross = th.cross;
        painter.line_segment(
            [center + Vec2::new(0.0, -radius + lay.f(16.0)), center + Vec2::new(0.0, radius - lay.f(16.0))],
            Stroke::new(lay.f(1.5), cross),
        );
        painter.line_segment(
            [center + Vec2::new(-radius + lay.f(16.0), 0.0), center + Vec2::new(radius - lay.f(16.0), 0.0)],
            Stroke::new(lay.f(1.5), cross),
        );
        // Cerchio zona morta e cappuccio in scala 2x (come nel mockup scelto):
        // il cappuccio attraversa il cerchio quando supera la zona morta.
        let dz_r = (radius * (dz_pct as f32 / 50.0)).max(lay.f(2.0));
        painter.circle_filled(center, dz_r, Color32::from_rgba_unmultiplied(th.orange.r(), th.orange.g(), th.orange.b(), 26));
        let segments = 48;
        for i in 0..segments {
            if i % 2 == 1 {
                continue;
            }
            let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
            painter.line_segment(
                [
                    center + Vec2::new(a0.cos() * dz_r, a0.sin() * dz_r),
                    center + Vec2::new(a1.cos() * dz_r, a1.sin() * dz_r),
                ],
                Stroke::new(lay.f(2.0), th.orange),
            );
        }
        let mut off = Vec2::new(shown[0] * radius * 2.0, shown[1] * radius * 2.0);
        let max_off = radius - lay.f(30.0);
        if off.length() > max_off {
            off = off.normalized() * max_off;
        }
        let cap = center + off;
        let mag = (shown[0].powi(2) + shown[1].powi(2)).sqrt();
        if active && mag > dz_pct as f32 / 100.0 {
            painter.circle_stroke(cap, lay.f(32.0), Stroke::new(lay.f(2.0), Color32::from_rgba_unmultiplied(th.orange.r(), th.orange.g(), th.orange.b(), 150)));
        }
        painter.circle_filled(cap, lay.f(28.0), th.cap);
        painter.circle_filled(cap, lay.f(4.5), th.orange);
    }

    fn draw_games(&mut self, ui: &mut egui::Ui, painter: &egui::Painter, lay: &Layout, th: Palette) {
        let t = self.t();
        painter.line_segment([lay.p(390.0, 692.0), lay.p(1240.0, 692.0)], Stroke::new(1.0_f32, th.tick));
        text(painter, lay.p(390.0, 726.0), Align2::LEFT_CENTER, t.games_title[0], font(lay.f(22.0), "Archivo800"), th.ink);
        text(painter, lay.p(390.0, 754.0), Align2::LEFT_CENTER, t.games_title[1], font(lay.f(22.0), "Archivo800"), th.ink);

        // Pulsante aggiungi.
        let add_rect = lay.r(1060.0, 716.0, 180.0, 52.0);
        let add_resp = clickable(ui.interact(add_rect, egui::Id::new("add-game"), Sense::click()));
        let add_bg = if add_resp.is_pointer_button_down_on() {
            th.orange_pressed
        } else if add_resp.hovered() {
            th.button_hover
        } else {
            th.button_bg
        };
        painter.rect_filled(add_rect, 0.0, add_bg);
        let add_text = if add_resp.hovered() || add_resp.is_pointer_button_down_on() {
            th.on_accent
        } else {
            th.button_text
        };
        text(painter, add_rect.center(), Align2::CENTER_CENTER, t.add_game, font(lay.f(17.0), "Archivo800"), add_text);
        if add_resp.clicked() {
            self.add_game();
        }

        if self.state.games.is_empty() {
            text(painter, lay.p(540.0, 730.0), Align2::LEFT_CENTER, t.no_games_yet, font(lay.f(17.0), "Archivo"), th.muted);
            text(painter, lay.p(540.0, 754.0), Align2::LEFT_CENTER, t.add_first_game, font(lay.f(17.0), "Archivo"), th.muted);
            return;
        }

        let per_page = 2usize;
        let pages = (self.state.games.len() + per_page - 1) / per_page;
        if self.games_page >= pages {
            self.games_page = pages - 1;
        }
        let start = self.games_page * per_page;
        let mut action: Option<(usize, &'static str)> = None;
        for slot in 0..per_page {
            let Some(index) = start.checked_add(slot).filter(|i| *i < self.state.games.len()) else {
                break;
            };
            let g = &self.state.games[index];
            let x = 540.0 + slot as f32 * 255.0;
            let status = if self.demo_games {
                core::GameStatus { ini: true, legacy_ini: false, dlls: vec![], ok: true, missing: false }
            } else {
                core::game_status(&PathBuf::from(&g.dir))
            };
            let name: String = g.name.chars().take(24).collect();
            text(painter, lay.p(x, 722.0), Align2::LEFT_CENTER, &name, font(lay.f(18.0), "Archivo800"), th.ink);
            let gs = g.settings.unwrap_or(self.state.settings);
            let mut meta = format!("L {}% · R {}%", gs.left as i64, gs.right as i64);
            if gs.anti > 0.0 {
                meta += &format!(" · anti {}%", gs.anti as i64);
            }
            meta += " · ";
            meta += if status.ok { t.status_active } else { t.status_filter_not_found };
            meta += &format!("  {}", g.arch);
            let meta_color = if status.ok { th.orange } else { th.danger };
            // La riga meta deve stare nella sua colonna in entrambe le
            // lingue: riduci il font finché ci sta.
            let mut meta_size = 14.0_f32;
            while meta_size > 10.5
                && painter.layout_no_wrap(meta.clone(), font(lay.f(meta_size), "PlexMono"), meta_color).size().x > lay.f(248.0)
            {
                meta_size -= 0.5;
            }
            text(painter, lay.p(x, 746.0), Align2::LEFT_CENTER, &meta, font(lay.f(meta_size), "PlexMono"), meta_color);
            for (j, (label, act)) in [(t.update, "update"), (t.remove, "remove"), (t.folder, "folder")]
                .iter()
                .enumerate()
            {
                let bx = x + j as f32 * 82.0;
                let rect = lay.r(bx, 758.0, 78.0, 24.0);
                let resp = clickable(ui.interact(rect, egui::Id::new(("game", index, act)), Sense::click()));
                let color = if resp.is_pointer_button_down_on() {
                    th.orange_pressed
                } else if resp.hovered() {
                    th.orange
                } else {
                    th.ink
                };
                text(painter, lay.p(bx, 770.0), Align2::LEFT_CENTER, label, font(lay.f(15.0), "Archivo600"), color);
                painter.line_segment(
                    [lay.p(bx, 781.0), lay.p(bx + 62.0, 781.0)],
                    Stroke::new(if resp.hovered() { lay.f(2.5) } else { 1.0 }, color),
                );
                if resp.clicked() {
                    action = Some((index, act));
                }
            }
        }
        if pages > 1 {
            let label = format!("‹ {}/{} ›", self.games_page + 1, pages);
            let rect = lay.r(470.0, 716.0, 64.0, 40.0);
            let resp = clickable(ui.interact(rect, egui::Id::new("games-page"), Sense::click()));
            let color = if resp.hovered() { th.orange } else { th.muted };
            text(painter, rect.center(), Align2::CENTER_CENTER, &label, font(lay.f(15.0), "PlexMono"), color);
            if resp.clicked() {
                self.games_page = (self.games_page + 1) % pages;
            }
        }
        if let Some((index, act)) = action {
            match act {
                "update" => self.update_game(index),
                "remove" => self.remove_game(index),
                _ => {
                    let dir = self.state.games[index].dir.clone();
                    open_folder(&dir);
                }
            }
        }
    }

    fn draw_overlays(&mut self, ui: &mut egui::Ui, painter: &egui::Painter, lay: &Layout, th: Palette) {
        let t = self.t();
        // Risultato misura.
        if let Some((left, right, mag_l, mag_r)) = self.proposed {
            let card = lay.r(390.0, 560.0, 850.0, 118.0);
            painter.rect_filled(card.translate(Vec2::new(lay.f(8.0), lay.f(8.0))), 0.0, th.shadow);
            painter.rect_filled(card, 0.0, th.surface);
            painter.rect_stroke(card, 0.0, Stroke::new(lay.f(2.0), th.ink), StrokeKind::Inside);
            let msg = fmt2(
                t.proposed_rest,
                (mag_l * 100.0).round() as i64,
                (mag_r * 100.0).round() as i64,
            );
            let msg2 = fmt2(t.proposed_advice, left as i64, right as i64);
            text(painter, lay.p(420.0, 592.0), Align2::LEFT_CENTER, &msg, font(lay.f(19.0), "Archivo"), th.ink);
            text(painter, lay.p(420.0, 620.0), Align2::LEFT_CENTER, &msg2, font(lay.f(19.0), "Archivo600"), th.ink);
            let apply_rect = lay.r(420.0, 636.0, 220.0, 34.0);
            let apply = clickable(ui.interact(apply_rect, egui::Id::new("apply-measure"), Sense::click()));
            let apply_bg = if apply.is_pointer_button_down_on() {
                th.orange_pressed
            } else if apply.hovered() {
                th.orange_hover
            } else {
                th.orange
            };
            painter.rect_filled(apply_rect, 0.0, apply_bg);
            text(painter, apply_rect.center(), Align2::CENTER_CENTER, t.apply_values, font(lay.f(16.0), "Archivo800"), th.on_accent);
            let dismiss_rect = lay.r(656.0, 636.0, 130.0, 34.0);
            let dismiss = clickable(ui.interact(dismiss_rect, egui::Id::new("dismiss-measure"), Sense::click()));
            if dismiss.hovered() {
                painter.rect_filled(dismiss_rect, 0.0, Color32::from_rgba_unmultiplied(th.orange.r(), th.orange.g(), th.orange.b(), 28));
            }
            let dismiss_color = if dismiss.hovered() { th.orange } else { th.ink };
            painter.rect_stroke(dismiss_rect, 0.0, Stroke::new(lay.f(1.5), dismiss_color), StrokeKind::Inside);
            text(painter, dismiss_rect.center(), Align2::CENTER_CENTER, t.no_thanks, font(lay.f(16.0), "Archivo600"), dismiss_color);
            if apply.clicked() {
                self.state.settings.left = left;
                self.state.settings.right = right;
                self.proposed = None;
                self.save();
                self.toast(self.t().values_applied);
            } else if dismiss.clicked() {
                self.proposed = None;
            }
        }
        // Toast.
        if let Some((msg, since)) = &self.toast {
            if since.elapsed() < Duration::from_millis(4600) {
                let msg = msg.clone();
                let text_w = painter
                    .layout_no_wrap(msg.clone(), font(lay.f(15.5), "Archivo600"), th.paper)
                    .size()
                    .x
                    / lay.s;
                let width = (text_w + 48.0).min(1180.0);
                let rect = lay.r(640.0 - width / 2.0, 736.0, width, 44.0);
                painter.rect_filled(rect, lay.f(6.0), th.ink);
                text(painter, rect.center(), Align2::CENTER_CENTER, &msg, font(lay.f(15.5), "Archivo600"), th.paper);
            } else {
                self.toast = None;
            }
        }
    }
}

/// Slider 0–40 stile strumento: binario, riempimento arancio, maniglia anello.
fn slider(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    lay: &Layout,
    th: Palette,
    x: f32,
    y: f32,
    w: f32,
    value: f64,
) -> Option<f64> {
    let rect = lay.r(x - 12.0, y - 14.0, w + 24.0, 28.0);
    let resp = ui
        .interact(rect, egui::Id::new(("slider", x as i32, y as i32)), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::Grab);
    if resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    }
    let mut new_value = None;
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - lay.p(x, y).x) / (w * lay.s)).clamp(0.0, 1.0);
            new_value = Some((t * 40.0).round() as f64);
        }
    }
    let shown = new_value.unwrap_or(value);
    let y_pos = lay.p(x, y).y;
    let x0 = lay.p(x, y).x;
    let x1 = lay.p(x + w, y).x;
    let hx = x0 + (shown as f32 / 40.0) * (x1 - x0);
    let active = resp.hovered() || resp.dragged();
    let handle_r = if resp.dragged() { 13.0 } else if resp.hovered() { 12.0 } else { 11.0 };
    let handle_ring = if active { th.orange } else { th.ink };
    painter.line_segment([Pos2::new(x0, y_pos), Pos2::new(x1, y_pos)], Stroke::new(lay.f(if active { 5.0 } else { 4.0 }), th.track));
    painter.line_segment([Pos2::new(x0, y_pos), Pos2::new(hx, y_pos)], Stroke::new(lay.f(4.0), th.orange));
    painter.circle_filled(Pos2::new(hx, y_pos), lay.f(handle_r), th.surface);
    painter.circle_stroke(Pos2::new(hx, y_pos), lay.f(handle_r), Stroke::new(lay.f(3.0), handle_ring));
    new_value.filter(|v| *v != value)
}

fn scale(painter: &egui::Painter, lay: &Layout, th: Palette, x: f32, y: f32, w: f32, labels: &[&str]) {
    for (i, label) in labels.iter().enumerate() {
        let t = i as f32 / (labels.len() - 1) as f32;
        let align = if i == 0 {
            Align2::LEFT_CENTER
        } else if i == labels.len() - 1 {
            Align2::RIGHT_CENTER
        } else {
            Align2::CENTER_CENTER
        };
        text(painter, lay.p(x + t * w, y), align, label, font(lay.f(13.0), "PlexMono"), th.muted);
    }
}

fn open_folder(dir: &str) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
    }
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::empty();
    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.to_string(), FontData::from_static(bytes).into());
        fonts.families.insert(FontFamily::Name(name.into()), vec![name.to_string()]);
    };
    add("Archivo", include_bytes!("../assets/fonts/Archivo-400.ttf"));
    add("Archivo600", include_bytes!("../assets/fonts/Archivo-600.ttf"));
    add("Archivo800", include_bytes!("../assets/fonts/Archivo-800.ttf"));
    add("PlexMono", include_bytes!("../assets/fonts/IBMPlexMono-600.ttf"));
    fonts.families.insert(FontFamily::Proportional, vec!["Archivo".to_string()]);
    fonts.families.insert(FontFamily::Monospace, vec!["PlexMono".to_string()]);
    ctx.set_fonts(fonts);
}

fn main() -> eframe::Result {
    let icon = egui::IconData {
        rgba: include_bytes!("../assets/calibro-icon-256.rgba").to_vec(),
        width: 256,
        height: 256,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Calibro")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([1100.0, 720.0])
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "Calibro",
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            Ok(Box::new(CalibroApp::new()))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::clean_pad_name;

    #[test]
    fn nome_controller_lungo_dongle() {
        assert_eq!(
            clean_pad_name("Ricevitore wireless Xbox 360 per Windows"),
            "XBOX 360"
        );
        assert_eq!(
            clean_pad_name("Xbox 360 Wireless Receiver for Windows"),
            "XBOX 360 WIRELESS RECEIVER"
        );
        assert_eq!(clean_pad_name("Xbox 360 Controller"), "XBOX 360 CONTROLLER");
        assert_eq!(clean_pad_name("Wireless Controller (STANDARD GAMEPAD)"), "WIRELESS CONTROLLER");
        assert_eq!(clean_pad_name(""), "CONTROLLER");
    }
}
