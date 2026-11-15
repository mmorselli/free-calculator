# Calcolatrice autonoma

Apri **Calcolatrice.exe** con un doppio clic. È un programma Windows x64 autonomo: non richiede Microsoft Store, .NET o Rust installati.

L’interfaccia è stata aggiornata seguendo i riferimenti in `reference/newstyle/dark` e `reference/newstyle/light`. I due temi usano tasti arrotondati e separati, numeri su superfici neutre, comandi azzurri, operatori arancioni e schede per la cronologia. Il pulsante sole/luna nella barra superiore cambia il tema; nelle Impostazioni puoi anche scegliere quello di sistema.

Il menu laterale dà accesso alle sei modalità. Nella finestra compatta la cronologia si apre dal pulsante con l’orologio. Il menu espanso si sovrappone al contenuto per lasciare spazio al tastierino.

## Funzioni

- Base: aritmetica decimale, percentuali, parentesi, tastiera, copia/incolla e precedenza configurabile.
- Scientifica: trigonometria, DEG/RAD/GRAD, potenze, radici, logaritmi, fattoriale e 126 costanti.
- Programmatore: interi a 64 bit, DEC/HEX/OCT/BIN, logica, rotazioni, shift e pannello bit/ASCII.
- Finanziaria: tasse, ricarico, sconto, investimenti, rendite, prestiti, VAN e TIR.
- Conversioni: 340 unità in 26 categorie, ricerca e preferiti.
- Valute: tassi manuali oppure aggiornamento Frankfurter su richiesta, con cache e data.
- Memoria multipla, statistiche, cronologia e preferenze locali.

I dati vengono salvati in `calcolatrice-dati.json` accanto al programma: usa una cartella scrivibile. Non vengono fatte richieste di rete all’avvio. Invio calcola, Esc cancella, Backspace elimina una cifra; Ctrl+C e Ctrl+V copiano e incollano. Mem. apre i comandi della memoria.

## Lingue

In **Impostazioni → Lingua** puoi scegliere **Lingua di sistema**, **English** o **Italiano**. La scelta viene applicata subito e salvata. La lingua predefinita è quella di sistema; se non è disponibile una traduzione compatibile, viene usato l’inglese.

Le stringhe si trovano in `languages/en.json` e `languages/it.json`. Puoi personalizzare anche l’inglese e applicare le modifiche con **Ricarica file di lingua**. Le voci mancanti usano l’inglese; un inglese di riserva è incorporato nell’eseguibile. Distribuisci la cartella `languages` insieme al programma. Formato dei file e istruzioni per aggiungere altre lingue in [languages/README.md](languages/README.md).

## Verifica dell’aggiornamento — 15 novembre 2026

Compilazione riuscita, 20 test Rust e 44 controlli nell’eseguibile superati. I test coprono anche lingua di sistema, varianti regionali, scelta salvata, file mancanti o non validi e personalizzazione dell’inglese. I controlli nell’eseguibile includono 9 verifiche di interazione con eventi puntatore/tastiera instradati da egui.

Le 34 immagini reali in `../checks/i18n/` coprono tutte le modalità nei due temi e nelle due lingue, la finestra minima, la cronologia con dati di prova e le opzioni della lingua. Il controllo desktop nativo non era disponibile: non sono stati verificati clic a livello Windows. Dettagli in TESTING.md.

L’eseguibile consegnato è la build di sviluppo verificata, compilata con `cargo build --locked --offline`. La build release ottimizzata non è stata eseguita.

## Ricompilazione

Per modificare il sorgente servono Rust stabile, toolchain MSVC e Windows SDK:

```powershell
cargo build --locked
cargo test --locked
cargo build --release --locked
```

Il runtime C è collegato staticamente nella configurazione MSVC x64. Le icone sono incorporate: `assets/icon.ico` per Windows e `assets/icon.png` per la finestra. Non occorre distribuirle separatamente.

Per acquisire tutte le schermate e rieseguire i 44 controlli:

```powershell
.\Calcolatrice.exe --screenshot ..\checks\i18n\screenshot.png
```

La modalità screenshot usa uno stato isolato: non legge né modifica i dati personali, non si connette a Internet, salva immagini e report e poi esce. I calcoli di esempio compaiono soltanto nelle immagini di verifica della cronologia.
