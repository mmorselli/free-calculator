# File di lingua

La cartella `languages` deve trovarsi accanto a `Calcolatrice.exe`. Sono inclusi `en.json` (inglese) e `it.json` (italiano), entrambi modificabili senza ricompilare l'applicazione.

In **Impostazioni → Lingua** puoi scegliere la lingua di sistema oppure una lingua specifica. La scelta viene salvata nelle preferenze e applicata subito. Alla prima apertura, anche con preferenze precedenti prive di questa opzione, viene usata la lingua di sistema.

Su Windows viene letta la prima lingua preferita dell'interfaccia. Si cerca prima il codice completo, poi la lingua principale: per esempio `it-IT` e `it-CH` usano `it.json` se non esiste un file specifico. Se non è disponibile una lingua compatibile, viene usato l'inglese.

## Personalizzare le stringhe

I file sono JSON in UTF-8. `name` è il nome mostrato nel selettore; `strings` contiene le coppie chiave/valore. Modifica i valori a destra, lasciando invariate le chiavi:

```json
{
  "name": "English",
  "strings": {
    "Settings": "Options",
    "Memory {0}": "Memory slot {0}"
  }
}
```

Anche `en.json` personalizza le stringhe: l'inglese incorporato nel programma è soltanto la base di ripiego. Per ogni voce mancante si usa prima il valore di `en.json`, poi quello inglese incorporato. L'applicazione funziona in inglese anche senza la cartella `languages`.

Mantieni i segnaposto come `{0}` e `{1}`: puoi cambiarne l'ordine, ma non eliminarli o rinominarli. Nei testi su più righe usa `\n`. Le voci vuote o con segnaposto errati vengono ignorate; un file JSON non valido viene ignorato per intero. Le Impostazioni mostrano eventuali problemi.

Dopo le modifiche, premi **Ricarica file di lingua** nelle Impostazioni oppure riavvia l'applicazione. Le formule, i simboli delle unità, i codici valuta e i dati inseriti dall'utente conservano il loro significato indipendentemente dalle etichette tradotte.

## Aggiungere una lingua

Copia `en.json`, assegna un codice lingua al nome del file (per esempio `fr.json` o `pt-BR.json`), modifica `name` e traduci i valori. Ricaricando i file, la nuova lingua compare automaticamente nel selettore. Le traduzioni possono essere parziali grazie al ripiego sull'inglese.

## Esecuzione dal sorgente

Dopo una compilazione, copia questa cartella accanto all'eseguibile generato (`target/debug/languages` oppure `target/release/languages`). Il percorso viene sempre risolto rispetto all'eseguibile, non alla cartella da cui lo avvii. Per distribuire l'applicazione includi `Calcolatrice.exe` e la cartella `languages`.
