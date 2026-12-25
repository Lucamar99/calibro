//! Logica file di Calibro, portata 1:1 dalla versione Electron (lib/core.js):
//! installazione/aggiornamento/rimozione del filtro XInput nelle cartelle
//! gioco, backup e ripristino dei file preesistenti, migrazione dai nomi
//! della versione precedente. Le DLL filtro (patchate per leggere
//! calibro.ini) sono incorporate nell'eseguibile.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const DLL_NAMES: [&str; 3] = ["xinput1_3.dll", "xinput1_4.dll", "xinput9_1_0.dll"];
pub const INI_NAME: &str = "calibro.ini";
const BACKUP_SUFFIX: &str = ".calibro-backup";
// Nomi della versione precedente dell'app: servono solo per la migrazione
// (riconoscere e ripulire i file già installati nei giochi di Luca).
const LEGACY_INI_NAME: &str = "Durazno.ini";
const LEGACY_BACKUP_SUFFIX: &str = ".centrostick-backup";
// Backup di un Durazno.ini preesistente non nostro: conservato con nome
// neutro, ripristinato col nome originale solo se Luca rimuove il filtro.
const LEGACY_INI_BACKUP: &str = "calibro.ini.calibro-backup-legacy";
// Hash SHA-256 delle DLL installate dalla versione precedente (prima della
// patch che le fa leggere calibro.ini): così le riconosciamo come nostre e
// le sostituiamo senza metterle da parte come file estranei.
const LEGACY_DLL_HASHES: [&str; 6] = [
    "1b1a0306fe5159922cc1637606d5da450daf2a471bae88c570167e43f8dd3d78", // x64 xinput1_3
    "2f8757023f7e1719d3da414f689fc927f8abaac5c5ad77f50acb457cad9a4398", // x64 xinput1_4
    "82524fa8e3b3bceec3e6a156cc9f95d5886c72154885a2311e3649e8b11f8f17", // x64 xinput9_1_0
    "1176fbb7e034177b02183cdf0effb2317da2ba552dccc9b30c670b14792b3700", // x86 xinput1_3
    "d07ec52d5833d4935225e846a8cfb704601f118d48132779691ab2bfab016743", // x86 xinput1_4
    "ffc24c44dbf1f23e101d461e867408e11fcd6501af09097543aaa6d01fa83ee4", // x86 xinput9_1_0
];

/// DLL filtro incorporate: [arch][dll], stesso ordine di DLL_NAMES.
pub fn embedded_dll(arch: &str, index: usize) -> &'static [u8] {
    match (arch, index) {
        ("x86", 0) => include_bytes!("../assets/filtro/x86/xinput1_3.dll"),
        ("x86", 1) => include_bytes!("../assets/filtro/x86/xinput1_4.dll"),
        ("x86", _) => include_bytes!("../assets/filtro/x86/xinput9_1_0.dll"),
        (_, 0) => include_bytes!("../assets/filtro/x64/xinput1_3.dll"),
        (_, 1) => include_bytes!("../assets/filtro/x64/xinput1_4.dll"),
        (_, _) => include_bytes!("../assets/filtro/x64/xinput9_1_0.dll"),
    }
}

/// Lingua dell'interfaccia. L'inglese è la lingua principale per gli
/// utenti internazionali; l'italiano è la lingua originale dell'app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lang {
    #[serde(rename = "en")]
    En,
    #[serde(rename = "it")]
    It,
}

/// Sceglie la lingua all'avvio:
/// - scelta già salvata: vince sempre;
/// - impostazioni esistenti senza campo lingua (file v1.0.0, quando
///   l'app era solo in italiano): resta italiano, nessun cambio a
///   sorpresa per chi la usava già;
/// - installazione nuova: italiano solo se il sistema è italiano,
///   altrimenti inglese.
pub fn resolve_language(
    stored: Option<Lang>,
    had_existing_settings: bool,
    system_is_italian: bool,
) -> Lang {
    if let Some(lang) = stored {
        return lang;
    }
    if had_existing_settings || system_is_italian {
        Lang::It
    } else {
        Lang::En
    }
}

/// True se la lingua dell'interfaccia di Windows è l'italiano. Chiamata
/// diretta a kernel32, nessuna dipendenza aggiuntiva.
#[cfg(windows)]
pub fn system_is_italian() -> bool {
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // LANGID: i 10 bit bassi sono la lingua primaria; italiano = 0x10.
    let langid = unsafe { GetUserDefaultUILanguage() };
    langid & 0x3ff == 0x10
}

/// Fuori da Windows (sviluppo/test): si guarda la locale dell'ambiente.
#[cfg(not(windows))]
pub fn system_is_italian() -> bool {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(var) {
            if !v.is_empty() {
                return v.to_lowercase().starts_with("it");
            }
        }
    }
    false
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub left: f64,
    pub right: f64,
    #[serde(default)]
    pub anti: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { left: 15.0, right: 15.0, anti: 0.0 }
    }
}

impl Settings {
    pub fn clamped(self) -> Settings {
        Settings {
            left: clamp(self.left, 0.0, 40.0),
            right: clamp(self.right, 0.0, 40.0),
            anti: clamp(self.anti, 0.0, 40.0),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game {
    pub name: String,
    pub exe: String,
    pub dir: String,
    pub arch: String,
    #[serde(default)]
    pub settings: Option<Settings>,
    #[serde(default, rename = "updatedAt")]
    pub updated_at: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct State {
    pub settings: Settings,
    pub games: Vec<Game>,
    /// Tema scuro dell'interfaccia. Campo aggiuntivo: i file calibro.json
    /// precedenti (senza questo campo) si caricano con tema chiaro.
    #[serde(default, rename = "darkMode")]
    pub dark_mode: bool,
    /// Lingua dell'interfaccia ("en"/"it"). Campo opzionale: i file
    /// calibro.json v1.0.0 senza questo campo si caricano senza perdere
    /// giochi, valori e tema, e restano in italiano (vedi
    /// `resolve_language`). `load_state` lo valorizza sempre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<Lang>,
}

impl Default for State {
    fn default() -> Self {
        State { settings: Settings::default(), games: Vec::new(), dark_mode: false, language: None }
    }
}

pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if !v.is_finite() {
        return lo;
    }
    v.min(hi).max(lo)
}

/// INI del filtro: valori in millesimi (200 = 20%), sezioni [Controller0..3].
pub fn build_ini(settings: &Settings) -> String {
    let l = (clamp(settings.left, 0.0, 40.0) * 10.0).round() as i64;
    let r = (clamp(settings.right, 0.0, 40.0) * 10.0).round() as i64;
    let anti = (clamp(settings.anti, 0.0, 40.0) * 10.0).round() as i64;
    let mut out = String::from("; Generated by Calibro / Generato da Calibro - dead zone / zona morta, Xbox 360 controller\n");
    for i in 0..4 {
        out += &format!("[Controller{i}]\n");
        out += &format!("L_Deadzone={l}\n");
        out += &format!("L_AntiDeadzone={anti}\n");
        out += "L_LinearDZ=1\n";
        out += &format!("L_LinearADZ={}\n", if anti > 0 { 1 } else { 0 });
        out += &format!("R_Deadzone={r}\n");
        out += &format!("R_AntiDeadzone={anti}\n");
        out += "R_LinearDZ=1\n";
        out += &format!("R_LinearADZ={}\n", if anti > 0 { 1 } else { 0 });
    }
    out
}

/// Architettura PE: "x64", "x86" o None.
pub fn detect_arch(buf: &[u8]) -> Option<&'static str> {
    if buf.len() < 0x40 {
        return None;
    }
    if buf[0] != 0x4d || buf[1] != 0x5a {
        return None; // MZ
    }
    let pe_off = u32::from_le_bytes(buf[0x3c..0x40].try_into().ok()?) as usize;
    if pe_off + 6 > buf.len() {
        return None;
    }
    if &buf[pe_off..pe_off + 4] != b"PE\0\0" {
        return None;
    }
    let machine = u16::from_le_bytes(buf[pe_off + 4..pe_off + 6].try_into().ok()?);
    match machine {
        0x8664 => Some("x64"),
        0x14c => Some("x86"),
        _ => None,
    }
}

pub fn detect_arch_of_file(file: &Path) -> Option<&'static str> {
    use std::io::Read;
    let mut f = fs::File::open(file).ok()?;
    let mut head = vec![0u8; 65536];
    let n = f.read(&mut head).ok()?;
    detect_arch(&head[..n])
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn is_legacy_dll(file: &Path) -> bool {
    match fs::read(file) {
        Ok(bytes) => LEGACY_DLL_HASHES.contains(&sha256_hex(&bytes).as_str()),
        Err(_) => false,
    }
}

fn ini_is_ours(file: &Path) -> bool {
    match fs::read_to_string(file) {
        Ok(text) => text.contains("Generato da Calibro") || text.contains("Centro Stick"),
        Err(_) => false,
    }
}

/// Rinomina i backup della versione precedente col suffisso nuovo, senza mai
/// sovrascrivere o cancellare un backup esistente.
fn normalize_backups(game_dir: &Path) {
    for name in DLL_NAMES {
        let legacy = game_dir.join(format!("{name}{LEGACY_BACKUP_SUFFIX}"));
        let current = game_dir.join(format!("{name}{BACKUP_SUFFIX}"));
        if legacy.exists() && !current.exists() {
            let _ = fs::rename(&legacy, &current);
        }
    }
    let legacy_ini_backup = game_dir.join(format!("{LEGACY_INI_NAME}{LEGACY_BACKUP_SUFFIX}"));
    let current_legacy_ini_backup = game_dir.join(LEGACY_INI_BACKUP);
    if legacy_ini_backup.exists() && !current_legacy_ini_backup.exists() {
        let _ = fs::rename(&legacy_ini_backup, &current_legacy_ini_backup);
    }
}

#[derive(Default, Debug)]
pub struct InstallReport {
    pub installed: Vec<String>,
    pub backed_up: Vec<String>,
    pub kept_foreign: Vec<String>,
}

/// Installa/aggiorna il filtro in una cartella gioco e migra i file della
/// versione precedente: le DLL vecchie (nostre, riconosciute via hash)
/// vengono sostituite con quelle patchate, il vecchio INI nostro viene
/// rimosso e sostituito da calibro.ini con i valori passati in settings.
/// Un vecchio INI non nostro viene conservato come backup con nome neutro.
pub fn install_game(game_dir: &Path, arch: &str, settings: &Settings) -> io::Result<InstallReport> {
    let mut report = InstallReport::default();
    normalize_backups(game_dir);
    for (i, name) in DLL_NAMES.iter().enumerate() {
        let src = embedded_dll(arch, i);
        let dst = game_dir.join(name);
        let backup = game_dir.join(format!("{name}{BACKUP_SUFFIX}"));
        if dst.exists() {
            let same = fs::read(&dst).map(|b| b == src).unwrap_or(false);
            if same {
                report.installed.push(name.to_string());
                continue;
            }
            if !is_legacy_dll(&dst) && !backup.exists() {
                // File estraneo: mettilo da parte, lo ripristiniamo alla rimozione.
                fs::rename(&dst, &backup)?;
                report.backed_up.push(name.to_string());
            }
            // Se è la nostra DLL vecchia, o un backup esiste già, sostituiamo
            // senza toccare il backup: è l'originale da ripristinare.
        }
        fs::write(&dst, src)?;
        report.installed.push(name.to_string());
    }
    // Vecchio INI della versione precedente.
    let legacy_ini = game_dir.join(LEGACY_INI_NAME);
    if legacy_ini.exists() {
        if ini_is_ours(&legacy_ini) {
            fs::remove_file(&legacy_ini)?;
        } else if !game_dir.join(LEGACY_INI_BACKUP).exists() {
            fs::rename(&legacy_ini, game_dir.join(LEGACY_INI_BACKUP))?;
            report.backed_up.push(LEGACY_INI_NAME.to_string());
        } else {
            report.kept_foreign.push(LEGACY_INI_NAME.to_string());
        }
    }
    let ini_path = game_dir.join(INI_NAME);
    let ini_backup = game_dir.join(format!("{INI_NAME}{BACKUP_SUFFIX}"));
    if ini_path.exists() && !ini_is_ours(&ini_path) && !ini_backup.exists() {
        fs::rename(&ini_path, &ini_backup)?;
        report.backed_up.push(INI_NAME.to_string());
    }
    fs::write(&ini_path, build_ini(settings))?;
    report.installed.push(INI_NAME.to_string());
    Ok(report)
}

#[derive(Default, Debug)]
pub struct RemoveReport {
    pub removed: Vec<String>,
    pub restored: Vec<String>,
}

/// Rimuove solo ciò che l'app ha messo; ripristina i backup. Un INI originale
/// preesistente della versione precedente torna col suo nome originale:
/// rimozione = ritorno allo stato di prima.
pub fn remove_game(game_dir: &Path, arch: &str) -> io::Result<RemoveReport> {
    let mut report = RemoveReport::default();
    normalize_backups(game_dir);
    for (i, name) in DLL_NAMES.iter().enumerate() {
        let dst = game_dir.join(name);
        let backup = game_dir.join(format!("{name}{BACKUP_SUFFIX}"));
        if backup.exists() {
            if dst.exists() {
                fs::remove_file(&dst)?;
            }
            fs::rename(&backup, &dst)?;
            report.restored.push(name.to_string());
        } else if dst.exists() {
            let ours = is_legacy_dll(&dst)
                || fs::read(&dst).map(|b| b == embedded_dll(arch, i)).unwrap_or(false);
            if ours {
                fs::remove_file(&dst)?;
                report.removed.push(name.to_string());
            }
        }
    }
    let ini_path = game_dir.join(INI_NAME);
    let ini_backup = game_dir.join(format!("{INI_NAME}{BACKUP_SUFFIX}"));
    let legacy_ini_backup = game_dir.join(LEGACY_INI_BACKUP);
    if ini_backup.exists() {
        if ini_path.exists() {
            fs::remove_file(&ini_path)?;
        }
        fs::rename(&ini_backup, &ini_path)?;
        report.restored.push(INI_NAME.to_string());
    } else if ini_path.exists() && ini_is_ours(&ini_path) {
        fs::remove_file(&ini_path)?;
        report.removed.push(INI_NAME.to_string());
    }
    if legacy_ini_backup.exists() {
        let legacy_ini = game_dir.join(LEGACY_INI_NAME);
        if !legacy_ini.exists() {
            fs::rename(&legacy_ini_backup, &legacy_ini)?;
            report.restored.push(LEGACY_INI_NAME.to_string());
        }
    } else {
        let legacy_ini = game_dir.join(LEGACY_INI_NAME);
        if legacy_ini.exists() && ini_is_ours(&legacy_ini) {
            fs::remove_file(&legacy_ini)?;
            report.removed.push(LEGACY_INI_NAME.to_string());
        }
    }
    Ok(report)
}

#[derive(Clone, Debug)]
pub struct GameStatus {
    pub ini: bool,
    pub legacy_ini: bool,
    pub dlls: Vec<String>,
    pub ok: bool,
    pub missing: bool,
}

pub fn game_status(game_dir: &Path) -> GameStatus {
    if !game_dir.exists() {
        return GameStatus { ini: false, legacy_ini: false, dlls: vec![], ok: false, missing: true };
    }
    let ini = game_dir.join(INI_NAME).exists();
    let dlls: Vec<String> = DLL_NAMES
        .iter()
        .filter(|n| game_dir.join(n).exists())
        .map(|n| n.to_string())
        .collect();
    GameStatus {
        ini,
        legacy_ini: game_dir.join(LEGACY_INI_NAME).exists(),
        ok: ini && dlls.len() == DLL_NAMES.len(),
        dlls,
        missing: false,
    }
}

/// Cartella dati: stessa della versione Electron (%APPDATA%\Calibro), così
/// impostazioni e giochi di Luca si mantengono.
pub fn data_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.is_empty() {
            return PathBuf::from(appdata).join("Calibro");
        }
    }
    // Fallback non-Windows (test/sviluppo).
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".calibro")
}

fn legacy_data_file() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.is_empty() {
            return PathBuf::from(appdata).join("Centro Stick").join("centrostick.json");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".centrostick").join("centrostick.json")
}

pub struct LoadedState {
    pub state: State,
    /// true se importato dai dati della versione precedente.
    pub imported_legacy: bool,
    /// Giochi i cui file sono stati migrati ai nomi nuovi all'avvio.
    pub migrated_games: Vec<String>,
}

pub fn load_state() -> LoadedState {
    let state_file = data_dir().join("calibro.json");
    let mut imported_legacy = false;
    let mut state: Option<State> = fs::read_to_string(&state_file)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok());
    if state.is_none() {
        // Migrazione dalla versione precedente dell'app.
        if let Some(legacy) = fs::read_to_string(legacy_data_file())
            .ok()
            .and_then(|raw| serde_json::from_str::<State>(&raw).ok())
        {
            state = Some(legacy);
            imported_legacy = true;
        }
    }
    // Impostazioni già esistenti (calibro.json o import legacy) senza
    // campo lingua = utente v1.0.0: resta in italiano.
    let had_existing_settings = state.is_some();
    let mut state = state.unwrap_or_default();
    state.language = Some(resolve_language(
        state.language,
        had_existing_settings,
        system_is_italian(),
    ));
    state.settings = state.settings.clamped();
    // Per ogni gioco già gestito che ha ancora i file della versione
    // precedente, sostituisci DLL e INI mantenendo i valori del gioco.
    let mut migrated_games = Vec::new();
    for g in &state.games {
        let dir = PathBuf::from(&g.dir);
        if !dir.exists() {
            continue;
        }
        if !game_status(&dir).legacy_ini {
            continue;
        }
        let settings = g.settings.unwrap_or(state.settings);
        if install_game(&dir, &g.arch, &settings).is_ok() {
            migrated_games.push(g.name.clone());
        }
    }
    let loaded = LoadedState { state, imported_legacy, migrated_games };
    save_state(&loaded.state);
    loaded
}

pub fn save_state(state: &State) {
    let dir = data_dir();
    if fs::create_dir_all(&dir).is_ok() {
        if let Ok(raw) = serde_json::to_string_pretty(state) {
            let _ = fs::write(dir.join("calibro.json"), raw);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    fn temp_dir(tag: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("calibro-test-{}-{tag}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn settings() -> Settings {
        Settings { left: 15.0, right: 17.0, anti: 0.0 }
    }

    #[test]
    fn ini_valori_e_clamp() {
        let ini = build_ini(&Settings { left: 15.0, right: 99.0, anti: 5.0 });
        assert!(ini.contains("L_Deadzone=150"));
        assert!(ini.contains("R_Deadzone=400")); // clamp a 40%
        assert!(ini.contains("L_AntiDeadzone=50"));
        assert!(ini.contains("L_LinearADZ=1"));
        assert_eq!(ini.matches("[Controller").count(), 4);
        assert!(!ini.to_lowercase().contains("durazno"));
    }

    #[test]
    fn dll_incorporate_patchate() {
        for arch in ["x64", "x86"] {
            for i in 0..3 {
                let dll = embedded_dll(arch, i);
                assert_eq!(detect_arch(dll), Some(arch));
                let text = String::from_utf8_lossy(dll);
                assert!(text.contains(".\\calibro.ini"), "{arch} {i}");
                assert!(!text.contains("durazno.ini"), "{arch} {i}");
            }
        }
    }

    #[test]
    fn pe_detection() {
        assert_eq!(detect_arch(b"niente"), None);
        assert_eq!(detect_arch(&[0u8; 128]), None);
    }

    #[test]
    fn installazione_pulita_e_rimozione() {
        let dir = temp_dir("clean");
        let r = install_game(&dir, "x64", &settings()).unwrap();
        assert_eq!(r.installed.len(), 4);
        assert!(r.backed_up.is_empty());
        assert!(game_status(&dir).ok);
        let ini = fs::read_to_string(dir.join(INI_NAME)).unwrap();
        assert!(ini.contains("R_Deadzone=170"));
        let r = remove_game(&dir, "x64").unwrap();
        assert_eq!(r.removed.len(), 4);
        assert!(fs::read_dir(&dir).unwrap().next().is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn file_estranei_backup_e_ripristino() {
        let dir = temp_dir("foreign");
        fs::write(dir.join("xinput1_3.dll"), b"dll originale del gioco").unwrap();
        fs::write(dir.join(INI_NAME), b"config estranea").unwrap();
        let r = install_game(&dir, "x86", &settings()).unwrap();
        assert!(r.backed_up.contains(&"xinput1_3.dll".to_string()));
        assert!(r.backed_up.contains(&INI_NAME.to_string()));
        assert_eq!(
            fs::read(dir.join("xinput1_3.dll.calibro-backup")).unwrap(),
            b"dll originale del gioco"
        );
        let r = remove_game(&dir, "x86").unwrap();
        assert!(r.restored.contains(&"xinput1_3.dll".to_string()));
        assert_eq!(fs::read(dir.join("xinput1_3.dll")).unwrap(), b"dll originale del gioco");
        assert_eq!(fs::read(dir.join(INI_NAME)).unwrap(), b"config estranea");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrazione_legacy_dll_e_ini_nostri() {
        // Simula il caso Luca: DLL vecchie vere (backup Electron) + INI nostro.
        let dir = temp_dir("legacy");
        let legacy_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../app-centrostick-backup/assets/durazno/x64");
        if !legacy_root.exists() {
            return; // sorgenti vecchie non presenti: test non applicabile
        }
        for name in DLL_NAMES {
            fs::copy(legacy_root.join(name), dir.join(name)).unwrap();
        }
        fs::write(dir.join(LEGACY_INI_NAME), "; Generato da Centro Stick\n").unwrap();
        let r = install_game(&dir, "x64", &settings()).unwrap();
        assert!(r.backed_up.is_empty(), "le DLL vecchie nostre non vanno messe da parte");
        assert!(!dir.join(LEGACY_INI_NAME).exists());
        assert!(dir.join(INI_NAME).exists());
        for (i, name) in DLL_NAMES.iter().enumerate() {
            assert_eq!(fs::read(dir.join(name)).unwrap(), embedded_dll("x64", i));
            assert!(!dir.join(format!("{name}{BACKUP_SUFFIX}")).exists());
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrazione_ini_legacy_estraneo_conservato() {
        let dir = temp_dir("legacy-foreign");
        fs::write(dir.join(LEGACY_INI_NAME), b"config originale utente").unwrap();
        let r = install_game(&dir, "x64", &settings()).unwrap();
        assert!(r.backed_up.contains(&LEGACY_INI_NAME.to_string()));
        assert!(!dir.join(LEGACY_INI_NAME).exists());
        assert_eq!(fs::read(dir.join(LEGACY_INI_BACKUP)).unwrap(), b"config originale utente");
        // Rimozione: torna col nome originale.
        let r = remove_game(&dir, "x64").unwrap();
        assert!(r.restored.contains(&LEGACY_INI_NAME.to_string()));
        assert_eq!(fs::read(dir.join(LEGACY_INI_NAME)).unwrap(), b"config originale utente");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn stato_json_compatibile_electron() {
        let raw = r#"{"settings":{"left":15,"right":17,"anti":0},
            "games":[{"name":"Dark Souls II","exe":"C:\\Giochi\\DS2\\DarkSoulsII.exe",
            "dir":"C:\\Giochi\\DS2","arch":"x64",
            "settings":{"left":15,"right":17,"anti":0},"updatedAt":1766570000000}]}"#;
        let state: State = serde_json::from_str(raw).unwrap();
        assert_eq!(state.games[0].name, "Dark Souls II");
        assert_eq!(state.games[0].updated_at, Some(1766570000000));
        assert!(!state.dark_mode); // file vecchio senza darkMode: tema chiaro
        let out = serde_json::to_string(&state).unwrap();
        assert!(out.contains("\"updatedAt\""));
        let mut dark = state.clone();
        dark.dark_mode = true;
        let raw = serde_json::to_string(&dark).unwrap();
        assert!(raw.contains("\"darkMode\":true"));
        assert!(serde_json::from_str::<State>(&raw).unwrap().dark_mode);
    }

    #[test]
    fn lingua_default_e_persistenza() {
        // Scelta salvata: vince sempre.
        assert_eq!(resolve_language(Some(Lang::En), true, true), Lang::En);
        assert_eq!(resolve_language(Some(Lang::It), false, false), Lang::It);
        // Impostazioni v1.0.0 senza lingua: italiano, anche su Windows
        // in inglese (niente cambio a sorpresa per chi la usava già).
        assert_eq!(resolve_language(None, true, false), Lang::It);
        // Installazione nuova: italiano solo con sistema italiano,
        // altrimenti inglese per gli utenti internazionali.
        assert_eq!(resolve_language(None, false, true), Lang::It);
        assert_eq!(resolve_language(None, false, false), Lang::En);
    }

    #[test]
    fn stato_v100_senza_lingua_si_carica_intero() {
        // File scritto dalla v1.0.0: niente campo lingua.
        let raw = r#"{"settings":{"left":15,"right":17,"anti":0},
            "games":[{"name":"Dark Souls II","exe":"C:\\Giochi\\DS2\\DarkSoulsII.exe",
            "dir":"C:\\Giochi\\DS2","arch":"x64",
            "settings":{"left":15,"right":17,"anti":0},"updatedAt":1766570000000}],
            "darkMode":true}"#;
        let mut state: State = serde_json::from_str(raw).unwrap();
        assert_eq!(state.language, None);
        assert!(state.dark_mode);
        assert_eq!(state.games.len(), 1);
        assert_eq!(state.settings.left, 15.0);
        // Risoluzione come in load_state con impostazioni esistenti.
        state.language = Some(resolve_language(state.language, true, false));
        assert_eq!(state.language, Some(Lang::It));
        // La scelta viene salvata e ricaricata.
        let out = serde_json::to_string(&state).unwrap();
        assert!(out.contains(r#""language":"it""#));
        assert_eq!(serde_json::from_str::<State>(&out).unwrap().language, Some(Lang::It));
        state.language = Some(Lang::En);
        let out = serde_json::to_string(&state).unwrap();
        assert!(out.contains(r#""language":"en""#));
        assert_eq!(serde_json::from_str::<State>(&out).unwrap().language, Some(Lang::En));
    }
}
