# Verifiche — 15 novembre 2026

## Gestione delle lingue

- Compilazione: `cargo build --locked --offline`, riuscita senza avvisi.
- Test Rust: `cargo test --locked --offline`, 20 superati. I 10 test di localizzazione coprono selezione di sistema e manuale, varianti regionali, ripiego inglese, personalizzazione di `en.json`, file non validi, segnaposto, ricaricamento, UTF-8 con BOM, copertura dei cataloghi e compatibilità delle preferenze precedenti.
- Cataloghi inglese e italiano: 805 voci ciascuno, comprese interfaccia, guida, errori, finanza, nomi delle unità e costanti. Stesse chiavi e segnaposto compatibili.
- Controlli nell’eseguibile: 44 superati, nessun fallimento. Rapporto: `../checks/i18n/screenshot.checks.json`.
- Acquisizioni reali: 34 immagini in `../checks/i18n/`, con tutte le modalità in inglese e italiano nei due temi, dimensioni compatte, cronologia e selettore della lingua. Controllate visivamente le schermate principali, finanza, unità e Impostazioni.
- La modalità di verifica usa uno stato isolato; il file personale `calcolatrice-dati.json` è rimasto invariato.
- Eseguibile distribuito: copia della build di sviluppo verificata; hash in `build-info.json`. La build release non è stata eseguita.

La rilevazione della lingua usa le API Windows. I casi di selezione e ripiego sono testati con codici di lingua forniti ai test; non è stata modificata la lingua del sistema operativo. Restano validi i limiti delle verifiche native e dei cambi online descritti sotto.

## Nuovo stile chiaro e scuro

- Compilazione: `cargo build --locked --offline`, riuscita senza avvisi.
- Test Rust: `cargo test --locked --offline`, 10 test superati.
- Controlli nell’eseguibile: 44 superati, nessun fallimento. Ai 35 controlli precedenti si aggiungono 9 verifiche dell’interfaccia tramite eventi egui: clic sui tasti 7 + 3 =, richiamo dalla cronologia, passaggio scuro/chiaro e ritorno, navigazione alla scientifica e ritorno, calcolo da tastiera, tastierino compatto e apertura del menu compatto.
- Immagini reali in `../checks/newstyle/`: sei modalità in entrambi i temi, base a 460 × 600 punti logici e cronologia con dati di esempio. Totale: 16 acquisizioni dall’applicazione. Il rapporto è `screenshot.checks.json`.
- Corrette spaziature dei controlli nei due temi, ultima riga del tastierino Programmatore e accesso a costanti/memoria senza pannello laterale visibile.
- `Calcolatrice.exe` è la copia della build di sviluppo verificata; hash in `build-info.json`. La build release non è stata eseguita.

Il controllo desktop ha restituito «Computer Use native pipe is unavailable». Le interazioni sono verificate nel sistema di eventi egui, non tramite input nativo Windows. Restano esclusi cambi online, equivalenza completa con l’app originale e salvataggio/riapertura tra processi. Lo stato personale non è stato utilizzato né modificato dalle verifiche.

Il confronto del 97% riportato nello storico riguarda la precedente grafica e il precedente riferimento; non si applica al nuovo stile.

# Storico — 14 novembre 2026

## Eseguito

- Compilazione Rust tramite rebuild_check: riuscita; eseguibile Windows x64 avviato.
- Acquisizione reale delle sei modalità: base, scientifica, programmatore, finanziaria, unità e valute; immagini ispezionate. Corretto il display che nascondeva i tasti, adattate le righe dei tastierini e sostituite le icone mancanti.
- Confronto diretto dell'immagine originale reference/picture-1.png con la schermata base aggiornata: rebuild_check circa 97%; confronto pixel sull'area comune: layout 98,45%, dettaglio 95,02%. Evidenza ev_f4f7a13c133d2140de99ad8686f1bb8c5e106643b0fdc051d80827628823cca7. Il riferimento contiene una cronologia personale; l'app parte con una cronologia vuota.
- 35 controlli nell'eseguibile compilato, attivati da --screenshot: tutti passati. Coprono le azioni del tastierino, cambio segno durante la digitazione, continuazione dopo uguale, nuova cifra dopo uguale, CE, memoria, precisione decimale, interi oltre 2^53, overflow 64 bit, negazione/quadrato interi, precedenza, parentesi, percentuali, sin(30), combinazioni, input non valido, conversione Celsius/Fahrenheit, prestito a tasso zero, valore futuro, TIR e serializzazione dei dati.
- Importazioni PE verificate: librerie di sistema Windows/OpenGL, nessuna directory CLR/.NET e nessuna dipendenza da runtime VC redistribuibile.
- Tabelle dati: 340 unità in 26 gruppi e 126 costanti; verifica statica precedente conservata in verification.json.

## Limiti

Questi controlli esercitano azioni dell'app e motore, ma non sono un collaudo automatico dei clic del mouse e non dimostrano l'equivalenza completa con l'originale. Sono ancora da confrontare i casi limite di Gamma, finanza non lineare e sequenze di percentuali. Cambi online e salvataggio/riapertura tra processi non sono stati provati. Il controllo mechanics di rebuild_check rimane esplicitamente incompleto.

La verifica iniziale ha usato la compilazione integrata disponibile. Dopo l'aggiornamento dell'icona, la compilazione diretta con `cargo build --locked` è riuscita. `cargo test` e `cargo build --release` non sono stati eseguiti. Calcolatrice.exe è una copia byte per byte della build di sviluppo effettivamente verificata.

Le immagini e il report aggiornati sono in shots/. Non sono immagini simulate.

## Aggiornamento icona

Il 14 novembre 2026 sono stati incorporati i file forniti `reference/icon.ico` (risorsa dell'eseguibile Windows) e `reference/icon.png` (icona della finestra). Le copie in `assets/` sono identiche agli originali. L'icona estratta da `Calcolatrice.exe` corrisponde all'ICO fornito: 32 × 32 pixel, nessun pixel differente. Avvio e tutti i 35 controlli nell'eseguibile ricompilato riusciti; immagini e report di questa verifica sono in `../checks/icon-update/`. Hash e dimensioni del nuovo eseguibile sono in `build-info.json`.
