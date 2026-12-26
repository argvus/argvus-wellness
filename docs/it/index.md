---
title: ARGVUS Wellness
description: Promemoria privati e locali per le pause degli occhi, l’acqua e il movimento, in una finestra o nel terminale.
---

# ARGVUS Wellness

ARGVUS Wellness ti ricorda di riposare gli occhi, bere acqua e muoverti. Funziona solo sul tuo computer. Non ha accesso alla rete e non invia telemetria. I tempi predefiniti sono punti di partenza, non un consiglio medico.

ARGVUS Wellness funziona anche senza il desktop ARGVUS. Con il desktop ARGVUS, i suoi colori arrivano dal tema attivo, e `argvus wellness` esegue gli stessi comandi.

```bash
argvus-wellness            # finestra, o l’interfaccia del terminale se non c’è uno schermo disponibile
argvus-wellness --gui      # finestra
argvus-wellness --tui      # interfaccia del terminale
argvus-wellness status     # timer e acqua di oggi
```

## Promemoria

Ci sono tre promemoria:

- **Cura degli occhi**: ogni 20 minuti, una pausa di 20 secondi. Guarda qualcosa di lontano.
- **Idratazione**: ogni 45 minuti. Bevi un bicchiere (250 ml). Non ha una pausa.
- **Movimento**: ogni 60 minuti, una pausa di 2 minuti. Alzati e muoviti.

Ogni promemoria ha il proprio conto alla rovescia. Sullo schermo c’è un solo promemoria alla volta, e tra due promemoria passa un minuto. Un promemoria torna a contare solo dopo che è stato risposto o è scaduto.

Rispondi a un promemoria con **Fatto**, **Rimanda** o **Salta**. Cura degli occhi e Movimento hanno anche **Inizia pausa**. Per l’acqua, **Fatto** registra un bicchiere. Un promemoria a cui nessuno risponde entro due minuti conta come senza risposta.

## Come appaiono i promemoria

L’impostazione **Come appaiono i promemoria** sceglie lo stile:

- **Notifica**: i promemoria sono notifiche del desktop, con le stesse risposte come pulsanti. Le pause si aprono comunque come scheda, perché una pausa ha bisogno di un conto alla rovescia.
- **Scheda sullo schermo** (predefinito): una scheda mobile con le risposte.
- **Pausa a schermo intero**: Cura degli occhi e Movimento aprono subito una pausa a schermo intero. Idratazione usa la scheda.

Se una scheda non riesce ad aprirsi, viene usata una notifica del desktop. Premi **Esc** o chiudi la scheda per saltarla.

## Pause e assenza

Se il computer va in sospensione per 5 minuti o più, Cura degli occhi e Movimento ricominciano il conto alla rovescia, perché non eri davanti allo schermo. Lo stesso accade se il servizio è stato fermato per 5 minuti o più dopo la scadenza di un promemoria. Idratazione non viene azzerata.

## Finestra

La finestra si apre con `argvus-wellness` quando è disponibile uno schermo, oppure con `argvus-wellness --gui`. Riavviarla porta in primo piano la finestra già aperta.

La finestra ha cinque pagine: **Panoramica**, **Cura degli occhi**, **Idratazione**, **Movimento** e **Impostazioni**. La panoramica mostra i prossimi promemoria, l’acqua di oggi e le azioni rapide. La pagina Idratazione aggiunge un bicchiere o un’altra quantità, e modifica o rimuove le voci del giorno.

| Tasto | Azione |
|---|---|
| Ctrl+1 a Ctrl+5 | Cambia pagina |
| Tab | Passa tra i controlli |
| Invio | Seleziona |
| Ctrl+P | Sospende o riprende i promemoria |
| F5 | Aggiorna |
| Esc | Chiude una finestra di dialogo, o chiude la finestra |

## Interfaccia del terminale

`argvus-wellness --tui` apre l’interfaccia del terminale. Ha le stesse pagine e le stesse azioni della finestra.

| Tasto | Azione |
|---|---|
| Tab, Maiusc+Tab, da 1 a 5 | Cambia pagina |
| Su, Giù, j, k | Muoviti |
| Sinistra, Destra, h, l | Cambia un’impostazione |
| Invio, Spazio | Seleziona |
| P | Sospende o riprende i promemoria |
| Canc, D | Rimuove la voce d’acqua selezionata |
| F5 | Aggiorna |
| ? o F1 | Mostra i tasti |
| Q, Esc | Esce da una pagina; Esc torna indietro sulle altre schermate |
| Ctrl+C | Esce |

Se viene avviata fuori da un terminale, per esempio dal menu delle applicazioni, si apre in una finestra di terminale tramite `argvus tui-terminal`. Serve il pacchetto `argvus`.

## Scegliere l’interfaccia

`argvus-wellness` senza opzioni sceglie l’interfaccia in quest’ordine:

1. L’opzione `--gui` o `--tui`.
2. Senza schermo (`WAYLAND_DISPLAY` o `DISPLAY`), l’interfaccia del terminale.
3. Con ARGVUS installato, la scelta nel Centro di controllo ARGVUS: Aspetto → Stile delle applicazioni → Interfacce delle applicazioni.
4. Altrimenti, la finestra.

## Pausa e non disturbare

**Sospendi** ferma tutti i promemoria e blocca i conti alla rovescia. Usa **Sospendi per 1 ora** nelle azioni rapide, oppure esegui `argvus-wellness pause --duration 30m`. Senza durata, la pausa dura finché non riprendi. Esegui `argvus-wellness resume` per terminarla.

Con **Attendi durante non disturbare** attivo (predefinito), i promemoria attendono finché la modalità non disturbare è attiva. ARGVUS Wellness riconosce la modalità non disturbare solo in Dunst. Con un altro server di notifiche, presume che la modalità non disturbare sia disattivata.

## Icona della barra delle applicazioni

L’icona della barra è disattivata per impostazione predefinita. Attivala in Control Center → Aspetto → Barra delle applicazioni → Icone → Moduli opzionali → ARGVUS Wellness (`/taskbar/icons/wellness_enabled`). L’opzione compare solo se è installato il pacchetto opzionale `argvus-wellness`.

L’icona usa i colori del tema: normale mentre i promemoria sono attivi, colore di accento mentre un promemoria è sullo schermo, colore della pausa in pausa e colore attenuato quando il servizio è fermo. Il suggerimento mostra il prossimo promemoria e il suo orario, il promemoria sullo schermo (o lo stato di pausa o arresto) e l’acqua di oggi. Il clic sinistro apre ARGVUS Wellness nell’interfaccia scelta. Il clic destro mette in pausa o riprende i promemoria e avvia il servizio se è fermo. Leggere lo stato per l’icona non avvia mai il servizio.

## Avvia con la sessione

L’avvio automatico è disattivato per impostazione predefinita. La prima volta che si apre un’interfaccia chiede: **Avviare i promemoria con la sessione?** Scegli **Non ora** per lasciarlo disattivato.

L’impostazione **Avvia con la sessione** attiva il servizio utente di systemd `argvus-wellness.service`. Senza di essa, il servizio parte comunque quando un’interfaccia o la riga di comando ne hanno bisogno.

## Impostazioni

Le impostazioni sono salvate in `config.toml`. Modificale nella pagina Impostazioni della finestra o dell’interfaccia del terminale. Una chiave non scritta usa il valore predefinito. Se il file non è valido, o un valore è fuori dall’intervallo, si usano i valori predefiniti e il file viene conservato.

**Cancella cronologia** (Impostazioni, Dati) rimuove ogni voce d’acqua e ogni promemoria a cui si è risposto. Le impostazioni restano.

| Impostazione | Chiave | Predefinito | Valori ammessi |
|---|---|---|---|
| Come appaiono i promemoria | `delivery` | `overlay` | `gentle`, `overlay`, `immersive` |
| Durata del rinvio | `snooze_minutes` | 5 | da 1 a 120 minuti |
| Attendi durante non disturbare | `respect_do_not_disturb` | `true` | `true`, `false` |
| Cura degli occhi | `eye.enabled`, `eye.interval_minutes`, `eye.break_seconds` | `true`, 20, 20 | intervallo da 1 a 480 minuti; pausa da 5 a 3600 secondi |
| Idratazione | `hydration.enabled`, `hydration.interval_minutes`, `hydration.glass_ml`, `hydration.goal_ml` | `true`, 45, 250, 0 | intervallo da 1 a 480 minuti; bicchiere da 10 a 5000 ml; obiettivo 0 (nessun obiettivo) fino a 20000 ml |
| Movimento | `movement.enabled`, `movement.interval_minutes`, `movement.break_seconds` | `true`, 60, 120 | intervallo da 1 a 480 minuti; pausa da 5 a 3600 secondi |

## Dove sono i tuoi dati

| Dati | Posizione |
|---|---|
| Impostazioni | `~/.config/argvus/wellness/config.toml` |
| Cronologia: risposte e acqua | `~/.local/share/argvus/wellness/wellness.db` |
| Timer: quando scade ogni promemoria | `~/.local/state/argvus/wellness/timers.json` |

Le cartelle appartengono al tuo utente. I dati non lasciano mai il tuo computer. Le variabili `XDG_CONFIG_HOME`, `XDG_DATA_HOME` e `XDG_STATE_HOME` cambiano queste cartelle quando contengono percorsi assoluti.

## Riferimento della riga di comando

Le durate si scrivono per esempio `90s`, `25m` o `1h30m`. La più lunga è di 24 ore. `--day` accetta una data nel formato `AAAA-MM-GG`. Esegui `argvus-wellness --help` per l’elenco completo.

| Comando | Scopo |
|---|---|
| `argvus-wellness status [--json \| --taskbar] [--follow]` | Timer e acqua di oggi. Non avvia il servizio. Con `--taskbar`, una riga JSON con `text`, `tooltip` e `class` (`running`, `reminder`, `paused` o `stopped`) per l’icona della barra; non si combina con `--json`. |
| `argvus-wellness done` | Segna come fatto il promemoria sullo schermo. Per l’acqua, registra un bicchiere. |
| `argvus-wellness snooze [--duration DURATA]` | Ripropone più tardi il promemoria sullo schermo. Senza durata, usa il ritardo configurato. |
| `argvus-wellness skip` | Salta il promemoria sullo schermo. |
| `argvus-wellness pause [--duration DURATA \| --toggle]` | Ferma i promemoria fino a `resume`, o per un periodo. Con `--toggle`, mette in pausa i promemoria attivi o li riprende se sono in pausa; un servizio fermo viene solo avviato, con i promemoria attivi. Non si combina con `--duration`. |
| `argvus-wellness resume` | Riprende dopo una pausa. |
| `argvus-wellness break start eye\|movement` | Avvia subito una pausa. |
| `argvus-wellness hydration add [ML]` | Registra acqua. Senza quantità, un bicchiere. |
| `argvus-wellness hydration list [--json]` | Elenca le voci d’acqua di oggi. |
| `argvus-wellness hydration edit ID ML` | Cambia la quantità di una voce. |
| `argvus-wellness hydration remove ID` | Rimuove una voce. |
| `argvus-wellness stats [--today \| --day AAAA-MM-GG] [--json]` | Mostra ciò che è stato fatto in un giorno. |
| `argvus-wellness completions SHELL` | Stampa lo script di completamento di una shell. |

## Codici di uscita

| Codice | Significato |
|---|---|
| 0 | Successo |
| 1 | Errore |
| 2 | Uso non corretto |
| 3 | Il servizio non è disponibile |
| 4 | Nulla da fare: nessun promemoria è sullo schermo, oppure il promemoria aveva già avuto risposta o non esiste più |

## Non ancora incluso

Timer Pomodoro, rilevamento di inattività e di schermo intero, suoni, profili, tempo di utilizzo dello schermo, esercizi di respirazione e un promemoria per il battito di ciglia non sono inclusi in questa versione.
