//! Testi dell'interfaccia in inglese e italiano. L'inglese è la lingua
//! principale per gli utenti internazionali; l'italiano è la lingua
//! originale dell'app. Ogni stringa visibile passa da qui: niente testi
//! scritti a mano nella UI.

use crate::core::Lang;

/// Tutte le stringhe dell'interfaccia. I campi con `{}` sono modelli da
/// completare con `format!` nel punto d'uso.
#[allow(dead_code)] // alcuni campi servono solo su Windows (dialogo file)
pub struct Strings {
    // Colonna sinistra
    pub kicker: &'static str,
    pub subtitle: [&'static str; 4],
    pub spec_range: &'static str,
    pub spec_measure: &'static str,
    pub spec_measure_value: &'static str,
    pub spec_file: &'static str,
    pub theme_label: &'static str,
    pub theme_light: &'static str,
    pub theme_dark: &'static str,
    pub language_label: &'static str,
    pub connected: &'static str,
    pub controller_not_detected: &'static str,
    pub warning: &'static [&'static str],
    // Area principale
    pub dead_zone_title: &'static str,
    pub resting_measurement: &'static str,
    pub five_seconds: &'static str,
    pub left_stick: &'static str,
    pub right_stick: &'static str,
    pub dead_zone_small: &'static str,
    /// Modello: percentuale a riposo, es. `at rest 12%`.
    pub at_rest: &'static str,
    pub at_rest_none: &'static str,
    pub measure_drift: &'static str,
    /// Modello: secondi rimanenti, es. `Measuring… 3s`.
    pub measuring: &'static str,
    pub measure_hint: &'static str,
    pub measuring_hint: &'static str,
    pub anti_dead_zone: &'static str,
    pub games_title: [&'static str; 2],
    pub add_game: &'static str,
    pub no_games_yet: &'static str,
    pub add_first_game: &'static str,
    pub status_active: &'static str,
    pub status_filter_not_found: &'static str,
    pub update: &'static str,
    pub remove: &'static str,
    pub folder: &'static str,
    // Risultato misura
    /// Modello: percentuali sinistra/destra a riposo.
    pub proposed_rest: &'static str,
    /// Modello: valori consigliati sinistra/destra.
    pub proposed_advice: &'static str,
    pub apply_values: &'static str,
    pub no_thanks: &'static str,
    // Messaggi (toast)
    pub imported_legacy: &'static str,
    /// Modello: elenco giochi migrati.
    pub imported_legacy_migrated: &'static str,
    pub pick_game_title: &'static str,
    pub pick_game_filter: &'static str,
    pub default_game_name: &'static str,
    /// Modello: nome gioco, architettura.
    pub filter_installed: &'static str,
    /// Modello: nome gioco.
    pub filter_installed_backed_up: &'static str,
    /// Modello: errore.
    pub install_failed: &'static str,
    pub preview_add_game: &'static str,
    /// Modello: nome gioco.
    pub game_updated: &'static str,
    /// Modello: errore.
    pub update_failed: &'static str,
    /// Modello: nome gioco.
    pub filter_removed: &'static str,
    /// Modello: nome gioco.
    pub filter_removed_restored: &'static str,
    /// Modello: errore.
    pub remove_failed: &'static str,
    pub connect_first: &'static str,
    pub values_applied: &'static str,
}

pub fn strings(lang: Lang) -> &'static Strings {
    match lang {
        Lang::En => &EN,
        Lang::It => &IT,
    }
}

const EN: Strings = Strings {
    kicker: "STICK CALIBRATION",
    subtitle: [
        "Stick calibration tool for",
        "Xbox 360 controllers: measure",
        "resting drift and apply the",
        "dead zone, game by game.",
    ],
    spec_range: "RANGE",
    spec_measure: "MEASURE",
    spec_measure_value: "5 SECONDS",
    spec_file: "FILE",
    theme_label: "THEME",
    theme_light: "LIGHT",
    theme_dark: "DARK",
    language_label: "LANGUAGE",
    connected: "CONNECTED",
    controller_not_detected: "CONTROLLER NOT DETECTED",
    warning: &[
        "Warning: do not use in online",
        "games with anti-cheat. The filter",
        "is a DLL in the game folder and",
        "could be mistaken for a cheat.",
    ],
    dead_zone_title: "Dead zone",
    resting_measurement: "RESTING MEASUREMENT ·",
    five_seconds: "5 SECONDS",
    left_stick: "LEFT STICK",
    right_stick: "RIGHT STICK",
    dead_zone_small: "dead zone",
    at_rest: "at rest {}%",
    at_rest_none: "at rest —",
    measure_drift: "Measure drift",
    measuring: "Measuring… {}s",
    measure_hint: "sticks still for 5 seconds: minimum dead zone suggested",
    measuring_hint: "don't touch the sticks…",
    anti_dead_zone: "Anti-dead zone",
    games_title: ["Calibrated", "games"],
    add_game: "+ Add game",
    no_games_yet: "No games yet.",
    add_first_game: "Add the first one that drifts.",
    status_active: "active",
    status_filter_not_found: "filter not found",
    update: "Update",
    remove: "Remove",
    folder: "Folder",
    proposed_rest: "At rest, the left stick reaches {}% and the right one {}%.",
    proposed_advice: "With a safety margin, I recommend {}% on the left and {}% on the right.",
    apply_values: "Apply these values",
    no_thanks: "No, thanks",
    imported_legacy: "Settings and games imported from the previous version.",
    imported_legacy_migrated: "Settings and games imported from the previous version. Files updated in: {}. Game folders now contain calibro.ini.",
    pick_game_title: "Choose the game executable",
    pick_game_filter: "Executables",
    default_game_name: "Game",
    filter_installed: "Filter installed in “{}” ({}). Launch it from any launcher.",
    filter_installed_backed_up: "Filter installed in “{}”. Existing files were set aside and will be restored if you remove it.",
    install_failed: "Could not write to the game folder: {}",
    preview_add_game: "Preview: open the app on Windows to add games.",
    game_updated: "“{}” updated with the current dead zone.",
    update_failed: "Could not update: {}",
    filter_removed: "Filter removed from “{}”.",
    filter_removed_restored: "Filter removed from “{}” and original files restored.",
    remove_failed: "Could not remove: {}",
    connect_first: "First connect the controller and press a button on the pad.",
    values_applied: "Values applied. Now add a game, or press “Update” on the ones already listed.",
};

const IT: Strings = Strings {
    kicker: "CALIBRAZIONE STICK",
    subtitle: [
        "Strumento di calibrazione per",
        "stick Xbox 360: misura il drift a",
        "riposo e applica la zona morta,",
        "gioco per gioco.",
    ],
    spec_range: "CAMPO",
    spec_measure: "MISURA",
    spec_measure_value: "5 SECONDI",
    spec_file: "FILE",
    theme_label: "TEMA",
    theme_light: "CHIARO",
    theme_dark: "SCURO",
    language_label: "LINGUA",
    connected: "COLLEGATO",
    controller_not_detected: "CONTROLLER NON RILEVATO",
    warning: &[
        "Attenzione: non usare nei giochi",
        "online con anti-cheat. Il filtro è una",
        "DLL nella cartella del gioco e",
        "potrebbe essere scambiato per un",
        "cheat.",
    ],
    dead_zone_title: "Zona morta",
    resting_measurement: "MISURA A RIPOSO ·",
    five_seconds: "5 SECONDI",
    left_stick: "STICK SINISTRO",
    right_stick: "STICK DESTRO",
    dead_zone_small: "zona morta",
    at_rest: "a riposo {}%",
    at_rest_none: "a riposo —",
    measure_drift: "Misura il drift",
    measuring: "Misuro… {}s",
    measure_hint: "stick fermi 5 secondi: propongo la zona morta minima",
    measuring_hint: "non toccare gli stick…",
    anti_dead_zone: "Anti-zona morta",
    games_title: ["Giochi", "calibrati"],
    add_game: "+ Aggiungi gioco",
    no_games_yet: "Nessun gioco ancora.",
    add_first_game: "Aggiungi il primo che ti drifta.",
    status_active: "attivo",
    status_filter_not_found: "filtro non trovato",
    update: "Aggiorna",
    remove: "Rimuovi",
    folder: "Cartella",
    proposed_rest: "A riposo lo stick sinistro arriva al {}% e il destro al {}%.",
    proposed_advice: "Con un margine di sicurezza ti consiglio {}% a sinistra e {}% a destra.",
    apply_values: "Applica questi valori",
    no_thanks: "No, grazie",
    imported_legacy: "Impostazioni e giochi importati dalla versione precedente.",
    imported_legacy_migrated: "Impostazioni e giochi importati dalla versione precedente. File aggiornati in: {}. Ora nelle cartelle c'è calibro.ini.",
    pick_game_title: "Scegli l'eseguibile del gioco",
    pick_game_filter: "Eseguibili",
    default_game_name: "Gioco",
    filter_installed: "Filtro installato in «{}» ({}). Puoi avviarlo da qualsiasi launcher.",
    filter_installed_backed_up: "Filtro installato in «{}». I file che c'erano già sono stati messi da parte e li ripristino se rimuovi.",
    install_failed: "Non sono riuscito a scrivere nella cartella del gioco: {}",
    preview_add_game: "Anteprima: apri l'app su Windows per aggiungere giochi.",
    game_updated: "«{}» aggiornato con la zona morta attuale.",
    update_failed: "Non sono riuscito ad aggiornare: {}",
    filter_removed: "Filtro rimosso da «{}».",
    filter_removed_restored: "Filtro rimosso da «{}» e file originali ripristinati.",
    remove_failed: "Non sono riuscito a rimuovere: {}",
    connect_first: "Prima collega il controller e premi un pulsante sul pad.",
    values_applied: "Valori applicati. Ora aggiungi un gioco o premi «Aggiorna» su quelli già in elenco.",
};

/// Completa un modello con un solo segnaposto `{}`.
pub fn fmt1(template: &str, a: impl std::fmt::Display) -> String {
    template.replacen("{}", &a.to_string(), 1)
}

/// Completa un modello con due segnaposti `{}`.
pub fn fmt2(template: &str, a: impl std::fmt::Display, b: impl std::fmt::Display) -> String {
    fmt1(&fmt1(template, a), b)
}
