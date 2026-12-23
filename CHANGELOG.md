# Novità

## Non ancora rilasciato

### Folia e Canvas
- Vengono analizzati tutti i thread di regione insieme, anche se il profilo contiene un «Server thread» fermo.
- Le attese degli scheduler di Folia e Canvas sono riconosciute: prima il tempo fermo contava come lavoro.
- Un profilo Folia senza i thread di regione (quello di `/spark profiler` senza opzioni) viene segnalato come incompleto,
  con il comando giusto, invece di risultare «server scarico».
- Senza i tempi dei singoli tick un server a regioni non è mai dichiarato scarico: viene indicato come controllare la
  regione lenta (`--region ~ ~` su Canvas, `/tps` su Folia).
- Leggere un chunk già in memoria (es. `getBlockAt` in un ciclo) non è più segnalato come caricamento sincrono: serve
  un'attesa o un caricamento reale sotto la ricerca.

### Diagnosi più precisa nell'indicare il difetto
- La causa principale, quando un punto del codice pesa almeno metà del problema, riporta anche plugin e metodo.
- Su un server scarico (meno di 25 ms per tick, TPS pieni) le percentuali alte non diventano più problemi gravi e non viene
  inventata una causa: viene detto quanto del tick è usato. Le chiamate bloccanti (database, HTTP, file) restano segnalate.
- Un singolo tick lento non basta più a dichiarare il server in lag. Oltre i 100 ms è segnalato come blocco isolato.
- Un plugin con una quota marginale di una categoria non viene più indicato come responsabile.
- Un evento che rimbalza tra plugin non viene più contato due volte, e le percentuali non superano quella del plugin.

### Analisi più veloce e più leggera
- WebAssembly più piccolo del 35% e analisi dei profili grandi circa un terzo più rapida, con molta meno memoria.
- Il report delle allocazioni è identico a ogni esecuzione (prima le righe a pari merito cambiavano ordine).
- Corretti due problemi di robustezza: profili con riferimenti ciclici non bloccano più l'analisi e la cache delle pagine del
  server non cresce più senza limite.

### Niente blocchi grigi sulle card toccate
- Su telefono, toccando una card delle tabelle (Tempo main thread, Plugin e le altre) non compaiono più blocchi grigi
  dietro il testo. Su desktop resta un velo neutro solo con il mouse.

### Niente più sfondo blu sui problemi della diagnosi
- Aprendo un problema lo sfondo della riga non diventa più blu: è un velo neutro, solo con il mouse, e segue gli angoli
  arrotondati. Su telefono non resta attaccato dopo il tocco.

### Diagnosi più leggibile su mobile
- Il badge di gravità è un chip piccolo accanto al valore, la barra colorata a sinistra è dritta e "Certezza bassa"
  è grigio invece di rosso.
- Il testo della soluzione ha un chevron e si legge per intero quando la card è aperta.
- Filtri più compatti con interruttore al posto della checkbox, barra in alto più bassa e meno contenitori annidati.

### Banner novità su mobile
- Su schermi stretti il banner delle novità è un riquadro ordinato: badge e chiusura in alto, testo a capo
  senza deformare gli elementi, link "Details" sotto il testo. Su desktop resta su una riga.
- Più spazio sotto i chip della home.

### Versione visibile e report sempre aggiornati
- In alto a destra la versione mostra anche il commit (per esempio `v1.0.0+ed4347a`), così si vede subito quale
  build è online.
- I report non restano più in cache nel browser per un'ora: dopo un aggiornamento del sito si vede subito la grafica
  nuova.

### Allineamento dei testi
- Il pulsante di scelta del file non esce più dai bordi su mobile e il badge BETA va a capo.
- Testo di badge, pulsante di chiusura e pulsanti centrato meglio nelle pillole, banner delle novità compreso.

### Grafica più sobria
- Rimosso l'effetto liquid glass con rifrazione: la barra in alto ha solo un vetro leggero, con sfondo pieno se il
  sistema riduce la trasparenza.
- Report: la causa principale è l'elemento dominante e il titolo è una riga; i rilievi hanno il bordo colorato per
  severità, l'impatto in evidenza, l'azione consigliata su due righe e non mostrano più il tag "Main thread".
- Navigazione su una sola riga, grigi neutri con un solo accento, numeri allineati, barre della tabella in grigio e
  sfondo senza sfumature.

### Analisi recenti
- Da computer l'elenco delle analisi recenti ora compare in fondo alla pagina iniziale.
- Passando il cursore su un'analisi non compare più la sottolineatura rossa sul titolo e sul dettaglio.

### Link di spark che il server non riesce a scaricare
- Se il server non riesce a scaricare un link di spark (per esempio un 404 che il browser non riceve),
  il sito lo scarica dal browser e lo carica da sé; se anche il browser fallisce, mostra l'errore originale.

### Affidabilità della diagnosi
- Il report dice quanto fidarsi della diagnosi: livello alta, media o bassa, con i motivi. Si basa sul
  numero di campioni, sulla durata, sul fatto che il server fosse davvero in lag, sulla quota di codice
  non attribuibile e su un controllo di copertura: il lavoro campionato del main thread viene confrontato
  con l'MSPT misurato nelle stesse finestre, e se non lo spiega il report lo dice.
- Ogni rilievo con un impatto mostra il margine d'errore statistico; quelli con certezza media o bassa
  sono segnalati accanto al titolo. L'affidabilità compare anche nel Markdown, nel terminale e nel JSON.

### Nuova grafica
- Sito e report ridisegnati da zero: intestazione a capsula, card arrotondate, accento corallo, tema
  scuro predefinito (segue la preferenza del sistema), tema chiaro e layout per telefono rivisti.
- Rimosso il punteggio di salute dal report e dall'anteprima della home: in cima restano la causa
  principale e il primo intervento. Il punteggio resta nell'esportazione Markdown e nel terminale.

### Diagnosi più leggibile
- La diagnosi mostra per impostazione predefinita solo ciò che consuma o stressa il server: i rilievi
  con almeno il 5% di consumo, quelli critici o alti, i picchi di lag e i problemi di JVM, memoria e
  mondo. L'elenco è ordinato per gravità: critici e picchi di lag in testa, poi Alto, Medio e Basso,
  ciascuno per consumo decrescente.
- Tolto il blocco «Panoramica» (TPS, MSPT, main thread: sono già nella riga di salute in cima) e la
  riga «Stack tipico» dalle card; dai metodi più pesanti e dai percorsi più caldi spariscono i
  frame interni della JVM e del sistema (`native.itable stub`, `libc.so.6`…).
- Rimossa la sezione «Metodi più costosi» (e «Metodi per tempo totale») da HTML, terminale e
  Markdown; resta «Percorsi più caldi», che nell'HTML ha ora una sezione propria.
- Il resto (consumo sotto il 5%, consigli di configurazione generici, comando per il prossimo profilo,
  note informative) sta in un blocco chiuso che si apre con «mostra anche ciò che pesa poco»; nel
  terminale e negli export si ottiene con `--all`.
- Vale per tutti i formati: HTML, terminale, Markdown e file .txt, che contiene solo le impostazioni
  legate a un consumo reale. La «Causa principale» è il consumo maggiore, non più il rilievo più grave.
- Una causa non compare più due o tre volte: il finding del plugin che ripete la stessa percentuale
  e lo stesso responsabile di una categoria viene fuso nella categoria, con il suo consiglio specifico.
- Tolti i consigli generici («aggiorna il plugin», «valuta un'alternativa») quando ne esiste uno
  specifico; al massimo 3 impostazioni elencate nella card, il resto nel file .txt.
- Accanto alla percentuale, una stima del recupero massimo in ms/tick.
- Pulsante «Espandi tutto / Comprimi tutto» sopra la lista: il testo segue lo stato reale delle card.

### Consigli di configurazione verificati sulla documentazione di Paper
- `sync-chunk-writes=false` non viene più consigliato su Paper: la documentazione dice che non ha
  effetto, a meno che sia attiva anche la system property `paper.enable-sync-chunk-writes`.
- Flag di Aikar allineati alla pagina attuale (G1NewSizePercent=30, G1MaxNewSizePercent=40,
  G1HeapRegionSize=8M, G1ReservePercent=20, InitiatingHeapOccupancyPercent=15); tolta la variante
  «per heap oltre 12 GB», che non è più nella documentazione. ZGC resta come alternativa, indicata
  come non documentata da Paper.
- Nuovi consigli presenti nella documentazione: `misc.update-pathfinding-on-block-update`,
  `entities.behavior.inactive-mob-goal-selector-throttle-rate`,
  `entities.behavior.zombies-target-turtle-eggs`, `chunks.flush-regions-on-save` e
  `chunk-system.io-threads`. Compaiono solo se la chiave esiste nel file del profilo, quindi non
  vengono proposti su versioni che non la conoscono.
- Ogni impostazione non documentata da Paper (activation range, tracking range, merge-radius e le
  altre di `spigot.yml`, Purpur, Pufferfish) è marcata «guida community» nel report e nel `.txt`.

### Rifinitura
- Corretto un blocco del server: con più richieste insieme (pagina e caratteri) alcune restavano in
  attesa e la pagina non finiva di caricarsi. Risposte più rapide sulle connessioni riutilizzate.
- Caratteri in due file invece di nove (meno della metà del peso).
- Su tablet e portatili piccoli le tabelle del report non fanno più scorrere la pagina di lato e
  l'onda della home non copre più il contatore.
- Su telefono: titolo della Diagnosi ordinato, comando di teletrasporto nella sezione Mondo leggibile.
- Pagina «Report non trovato» con il testo giusto (i report durano 30 giorni), icone del confronto
  heap nello stesso stile del resto del sito.
- Intestazioni di sicurezza sulle pagine e descrizione per i motori di ricerca nella pagina privacy.
- Meno falsi positivi nella diagnosi: il codice dei fork di Paper (`com.golem.paper`) e i frame
  nativi (`native`, `libjvm.so`, `libc.so.6`) non finiscono più in «codice non associato a un plugin».
- Il caricamento di chunk sincrono non è più «Alto» di default su un server sano quando costa meno
  di 0,1 ms/tick; resta «Alto» o «Critico» se il server è in lag.

### Ricerca su Google
- Titolo e descrizione della home pensati per la ricerca «spark analyzer», robots.txt, sitemap,
  anteprima per i link condivisi; i singoli report non vengono indicizzati.
- Il sito su GitHub Pages indica sparkanalyzer.me come sito principale.

### Privacy
- Avviso sui cookie e pagina «Cookie e privacy» con l'elenco di cookie e dati salvati nel browser.
- I caratteri sono serviti dal sito stesso: nessuna richiesta a Google Fonts.

### Grafica
- Nuovo stile da strumento tecnico: superfici piatte, angoli più squadrati e numeri in monospazio.
- La home mostra un esempio di report; il campo del link ha un prompt da terminale e l'analisi
  mostra i passaggi come righe di log.
- Nel report ogni sezione ha una barra del titolo a finestra.

### Home
- Nell'app sul server la home mostra quanti User hanno già usato il sito e quanti profili
  sono stati analizzati. Il conteggio è anonimo e resta dopo i riavvii.

### Heap dump
- Si possono aprire gli heap dump completi (`.hprof` di `/spark heapdump`, anche compressi `.hprof.gz`)
  da molti GB: il file viene letto a pezzi senza caricarlo tutto in memoria (circa 1,5 GB/s sul
  computer), con la percentuale di lettura; poi si ottengono lo stesso report e lo stesso confronto
  degli heap summary.
- Nell'app sul server l'upload dell'heap dump viene letto mentre arriva, e nessun upload o link
  ha più il limite di 512 MB.
- Heap summary analizzati più in fretta e confronto tra heap con risultato sempre uguale.

### Velocità
- Analisi dei profili fino a ~1,7× più veloce: hash veloce, cache per metodo e sorgente,
  meno allocazioni e selezione dei primi N invece di ordinare tutto.
- Flamegraph costruito durante l'analisi: generazione del report ~10× più veloce e pagina
  più leggera (es. da 1,0 a 0,4 MB su un profilo grande).
- Sul sito il modulo WebAssembly viene ottimizzato con `wasm-opt` e la schermata «Analisi in corso»
  viene mostrata prima di iniziare il calcolo.
- Ordine dei risultati stabile: a parità di tempo, stesso ordine a ogni analisi.
- Sul sito l'analisi gira in un Web Worker: la pagina resta reattiva anche con profili grandi.
- Caricamento degli heap dump sul server da 4 a 6 volte più veloce: il browser comprime il
  dump in gzip mentre lo invia, manda più pezzi alla volta e ricorda il limite del proxy
  (es. 1 GB da 79 a 19 s, 94 MB dietro un proxy da 1 MB da 43 a 7 s). Durante il
  caricamento viene mostrata anche la velocità.
- Sul server gli heap dump `.hprof` vengono letti direttamente nel browser con lo stesso
  modulo WebAssembly del sito: al server arriva solo il riepilogo (es. 94 MB → 18 KB),
  quindi anche un dump di vari GB è pronto in pochi secondi. Se il browser non lo
  supporta resta il caricamento compresso.
- Trasferimento verificato: il riepilogo viene compresso e controllato dal server prima
  dell'analisi, ogni pezzo porta la sua lunghezza (i pezzi arrivati a metà vengono
  reinviati) e a fine caricamento si controlla la dimensione totale. Se il riepilogo
  arriva danneggiato si ripiega da soli sul caricamento del dump.
- Caricamento più robusto con connessioni lente: i pezzi rifiutati dal proxy per timeout
  (HTTP 408) o persi per strada vengono reinviati, e la dimensione dei pezzi si adatta
  alla velocità della connessione.

### Privacy e sicurezza
- App sul server (`serve` raggiungibile da altri): ogni visitatore vede solo le proprie analisi,
  id dei report casuali e non indovinabili.

### Sito
- Sul server i report vengono salvati su disco (compressi) e restano disponibili anche dopo
  un riavvio o un aggiornamento: nessun limite di numero, quelli più vecchi di 30 giorni
  vengono eliminati da soli (controllo all'avvio e ogni ora). Cartella e giorni si
  cambiano con `--data-dir` e `--retention-days`; in memoria restano solo gli ultimi 30.
- Ottimizzato per iPhone Duo e altri pieghevoli: impaginazione verificata su schermo esterno
  e interno, in verticale e in orizzontale; in orizzontale con poca altezza il riquadro
  principale diventa compatto, zone di tocco da 44 px, rispetto delle aree sicure
  (Dynamic Island) e testo che non si ingrandisce da solo ruotando il telefono.
- Restyling grafico: sfondo con aloni leggeri, riquadro principale con bordo sfumato verde-blu
  e titolo più grande, area di caricamento in rilievo con pulsante «Analizza» blu, selettore
  delle modalità e barra laterale rifiniti, riquadri del report più morbidi. Tolta la sezione
  «Comandi spark» dalla barra laterale. Migliorati i contrasti del tema chiaro.
- Avviso «New» in home con link alle novità; icona del sito come file veri e logo per Google;
  descrizione sempre in inglese.
- Grafico senza la scritta «budget 50 ms».

## v1.0.0

Prima versione stabile di **Spark Resource Analyzer**.

### Analisi dei profili spark
- Link di spark (`spark.lucko.me/…`) o file `.sparkprofile`, `.sparkheap`, `.sparkhealth`.
- Diagnosi con gravità, impatto e cosa fare: plugin e metodo responsabili, da dove parte il lavoro
  (evento, comando, task) e cosa fa di pesante (database sincrono, chunk, entità, hopper…).
- Riassunto con punteggio di salute, causa principale e primo intervento.
- Lag spike per finestra con le categorie, i plugin e i metodi cresciuti; filtro per periodo
  (trascina sul grafico o «Solo i lag spike»).
- Flamegraph, albero delle chiamate espandibile con ricerca, metodi, entità, thread, mondo, macchina.
- Profili di allocazione e comando `/spark` consigliato quando il profilo non basta.
- Configurazioni da ottimizzare in un `.txt` scaricabile (`server.properties`, `bukkit.yml`,
  `spigot.yml`, Paper, Purpur), con le modifiche che cambiano il gameplay segnate.

### Memoria
- Heap summary: memoria per plugin e segnali di memory leak (dati di giocatori usciti,
  listener mai deregistrati, cache senza limite).
- Confronto tra due heap summary: verdetto per plugin, ritmo all'ora, stima di quando l'heap si
  riempie, classi Java attribuite al plugin che le riempie.

### Sito e app
- Sito web (l'analisi avviene nel browser) e app per Windows, Linux e macOS.
- Italiano e inglese, tema chiaro e scuro, consumi in % o in ms/tick.
- «Copia link» anche per i file caricati, anteprima nei link condivisi.
- Sicurezza: dati del profilo sanificati, app locale protetta da richieste di altri siti.

### Terminale
- `analyze` (HTML, Markdown, JSON, `--config`), `diff` per profili e heap, `tree`, `flame`.
