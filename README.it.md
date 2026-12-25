<div align="center">

<img src="docs/icon.png" width="128" alt="Icona di Calibro">

# CALIBRO.

**Lo stick smette di muoversi da solo.**

Misura il drift del controller, imposta la zona morta e applicala gioco per gioco — con un solo eseguibile portatile da ~3 MB, senza installazione, senza driver e senza processi in background.

[English](README.md) · **Italiano**

</div>

![Calibro, tema chiaro](docs/screenshot-light.png)

![Calibro, tema scuro](docs/screenshot-dark.png)

## Il problema

Con gli anni gli stick analogici si consumano: a riposo non tornano più esattamente al centro e il personaggio o la telecamera si muovono da soli. È il *drift*. Windows e il driver del controller Xbox 360 non offrono nessuna regolazione della zona morta, e molti giochi non la prevedono: o cambi controller, o convivi col drift.

Calibro misura quanto derivano davvero i tuoi stick e applica la zona morta minima che cancella il problema, gioco per gioco. Funziona con qualsiasi launcher (Steam, Aster, avvio diretto), perché il filtro vive nella cartella del gioco, non in un programma sempre acceso.

## Download

Scarica `Calibro-Windows.zip` dall'ultima [release](../../releases/latest), estrailo e avvia `Calibro.exe`. Non serve installare niente e non serve scaricare altro: il filtro è già dentro l'eseguibile.

> Se Windows mostra «Windows ha protetto il PC» (SmartScreen) perché l'app non è firmata con un certificato a pagamento: **Ulteriori informazioni → Esegui comunque**.

## Come si usa

1. **Collega il controller** e premi un pulsante sul pad: Calibro lo rileva e mostra gli stick in tempo reale, con il cerchio della zona morta e la lettura «a riposo» in percentuale.
2. **Premi «Misura il drift»** e lascia gli stick fermi per 5 secondi. Calibro campiona la posizione a riposo e propone la zona morta minima che cancella il drift, con un piccolo margine di sicurezza. Applicala con un clic, oppure regola gli slider a mano (0–40% per stick, più anti-zona morta opzionale).
3. **Premi «+ Aggiungi gioco»** e scegli il file `.exe` del gioco che drifta. Calibro rileva da solo se il gioco è a 32 o 64 bit e installa il filtro nella sua cartella. Da quel momento il gioco riceve la zona morta impostata.
4. Quando cambi i valori, premi **«Aggiorna»** sui giochi in elenco. Con **«Rimuovi»** il filtro sparisce e gli eventuali file originali messi da parte vengono ripristinati esattamente com'erano.

L'interfaccia è in **inglese e italiano**: cambi lingua quando vuoi con l'interruttore **EN | IT** nella colonna sinistra (accanto a quello del tema chiaro/scuro). Al primo avvio Calibro segue la lingua di Windows — italiano su Windows in italiano, inglese ovunque altro — e ricorda la tua scelta. Impostazioni, tema, lingua e lista giochi stanno in `%APPDATA%\Calibro\calibro.json`. Nelle cartelle dei giochi trovi `calibro.ini` con i valori applicati: puoi anche modificarlo a mano (valori in millesimi, `150` = 15%).

## Come funziona

Calibro è scritto in **Rust** (interfaccia [egui](https://github.com/emilk/egui), lettura controller con [gilrs](https://gitlab.com/gilrs-project/gilrs)) ed è un unico eseguibile portatile: niente Electron, niente WebView, niente cartelle piene di DLL.

Il filtro applicato ai giochi è un wrapper XInput di terze parti con licenza MIT (attribuzione completa in [LICENSES.txt](LICENSES.txt)): le sue DLL (`xinput1_3.dll`, `xinput1_4.dll`, `xinput9_1_0.dll`, a 32 e 64 bit) sono incorporate nell'eseguibile e scritte nella cartella del gioco solo quando lo aggiungi. L'unica modifica rispetto all'originale è il nome del file di configurazione, cambiato in `calibro.ini` con una patch binaria della stringa nelle DLL (stessa lunghezza, checksum PE ricalcolato).

Calibro non tocca mai file che non ha messo lui: se nella cartella del gioco esiste già una DLL o un INI con lo stesso nome, viene messo da parte con suffisso `.calibro-backup` e ripristinato alla rimozione.

## Compatibilità e limiti

- **Windows 10/11**, controller XInput (nato per l'**Xbox 360 wireless con dongle**, funziona con gli altri pad XInput).
- Giochi che usano **XInput** e caricano le DLL dalla propria cartella (la stragrande maggioranza). Giochi DirectInput/GameInput o che forzano XInput da System32 non vengono filtrati.
- Il filtro potrebbe richiedere i runtime Visual C++ 2015 di Microsoft, di solito già presenti su Windows 10/11.
- La zona morta è per gioco: se aggiungi un gioco nuovo, ricordati di aggiungerlo anche in Calibro.

> ⚠️ **Non usarlo nei giochi online con anti-cheat.** Il filtro è una DLL nella cartella del gioco e potrebbe essere scambiato per un cheat, con rischio di ban. Usalo nei giochi single player.

## Build da sorgenti

Serve [Rust](https://www.rust-lang.org/tools/install) stabile.

```powershell
cargo build --release
# eseguibile in target\release\Calibro.exe
cargo test --release
```

Su Linux si può cross-compilare per Windows con il target `x86_64-pc-windows-gnu` e mingw-w64:

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

L'icona è generata da `make_icon.py` (Pillow) in `assets/calibro.ico`, multi-risoluzione 16–256 px, e incorporata nell'eseguibile da `build.rs`.

## Licenza

Codice di Calibro: [MIT](LICENSE). Il filtro XInput incorporato è software di terze parti con licenza MIT: vedi [LICENSES.txt](LICENSES.txt). Font Archivo e IBM Plex Mono: SIL Open Font License 1.1.
