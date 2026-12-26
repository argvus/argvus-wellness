---
title: ARGVUS Wellness
description: Private, lokale Erinnerungen an Augenpausen, Wasser und Bewegung, im Fenster oder im Terminal.
---

# ARGVUS Wellness

ARGVUS Wellness erinnert dich daran, deine Augen zu entspannen, Wasser zu trinken und dich zu bewegen. Es läuft nur auf deinem Computer. Es hat keinen Netzwerkzugriff und sendet keine Telemetrie. Die Standardzeiten sind Ausgangswerte, keine medizinische Empfehlung.

ARGVUS Wellness funktioniert auch ohne den ARGVUS-Desktop. Mit dem ARGVUS-Desktop kommen seine Farben aus dem aktiven Design, und `argvus wellness` führt dieselben Befehle aus.

```bash
argvus-wellness            # Fenster, oder die Terminal-Oberfläche, wenn kein Bildschirm verfügbar ist
argvus-wellness --gui      # Fenster
argvus-wellness --tui      # Terminal-Oberfläche
argvus-wellness status     # Timer und Wasser von heute
```

## Erinnerungen

Es gibt drei Erinnerungen:

- **Augenpflege**: alle 20 Minuten, eine Pause von 20 Sekunden. Schau in die Ferne.
- **Trinken**: alle 45 Minuten. Trinke ein Glas (250 ml). Es gibt keine Pause.
- **Bewegung**: alle 60 Minuten, eine Pause von 2 Minuten. Steh auf und beweg dich.

Jede Erinnerung hat ihren eigenen Countdown. Auf dem Bildschirm ist immer nur eine Erinnerung zu sehen, und zwischen zwei Erinnerungen liegt eine Minute. Eine Erinnerung zählt erst wieder, wenn sie beantwortet wurde oder abgelaufen ist.

Antworte auf eine Erinnerung mit **Erledigt**, **Verschieben** oder **Überspringen**. Augenpflege und Bewegung haben außerdem **Pause beginnen**. Bei Wasser erfasst **Erledigt** ein Glas. Eine Erinnerung, auf die innerhalb von zwei Minuten niemand antwortet, zählt als unbeantwortet.

## Darstellung der Erinnerungen

Die Einstellung **Darstellung der Erinnerungen** wählt die Art der Anzeige:

- **Benachrichtigung**: Erinnerungen erscheinen als Desktop-Benachrichtigungen mit denselben Antworten als Schaltflächen. Pausen öffnen sich trotzdem als Karte, weil eine Pause einen Countdown braucht.
- **Karte auf dem Bildschirm** (Standard): eine schwebende Karte mit den Antworten.
- **Pause im Vollbild**: Augenpflege und Bewegung öffnen sofort eine Pause im Vollbild. Trinken nutzt die Karte.

Wenn sich eine Karte nicht öffnen kann, wird stattdessen eine Desktop-Benachrichtigung verwendet. Drücke **Escape** oder schließe die Karte, um sie zu überspringen.

## Pausen und Zeit ohne Computer

Schläft der Computer 5 Minuten oder länger, beginnen Augenpflege und Bewegung ihren Countdown neu, weil du nicht am Bildschirm warst. Dasselbe passiert, wenn der Dienst 5 Minuten oder länger angehalten war, nachdem eine Erinnerung fällig war. Trinken wird nicht zurückgesetzt.

## Fenster

Das Fenster öffnet sich mit `argvus-wellness`, wenn ein Bildschirm verfügbar ist, oder mit `argvus-wellness --gui`. Ein erneuter Start holt das offene Fenster nach vorn.

Das Fenster hat fünf Seiten: **Übersicht**, **Augenpflege**, **Trinken**, **Bewegung** und **Einstellungen**. Die Übersicht zeigt die nächsten Erinnerungen, das Wasser von heute und Schnellaktionen. Auf der Seite Trinken fügst du ein Glas oder eine andere Menge hinzu und bearbeitest oder entfernst die Einträge des Tages.

| Taste | Aktion |
|---|---|
| Ctrl+1 bis Ctrl+5 | Seite wechseln |
| Tab | Zwischen Bedienelementen wechseln |
| Enter | Auswählen |
| Ctrl+P | Erinnerungen pausieren oder fortsetzen |
| F5 | Aktualisieren |
| Escape | Einen Dialog schließen, oder das Fenster schließen |

## Terminal-Oberfläche

`argvus-wellness --tui` öffnet die Terminal-Oberfläche. Sie hat dieselben Seiten und Aktionen wie das Fenster.

| Taste | Aktion |
|---|---|
| Tab, Shift+Tab, 1 bis 5 | Seite wechseln |
| Auf, Ab, j, k | Bewegen |
| Links, Rechts, h, l | Eine Einstellung ändern |
| Enter, Leertaste | Auswählen |
| P | Erinnerungen pausieren oder fortsetzen |
| Entf, D | Den ausgewählten Wassereintrag entfernen |
| F5 | Aktualisieren |
| ? oder F1 | Tasten anzeigen |
| Q, Esc | Von einer Seite aus beenden; Esc geht auf anderen Bildschirmen zurück |
| Strg+C | Beenden |

Startet sie außerhalb eines Terminals, zum Beispiel aus dem Anwendungsmenü, öffnet sie ein Terminalfenster über `argvus tui-terminal`. Dafür braucht man das Paket `argvus`.

## Wahl der Oberfläche

`argvus-wellness` ohne Schalter wählt die Oberfläche in dieser Reihenfolge:

1. Der Schalter `--gui` oder `--tui`.
2. Ohne Bildschirm (`WAYLAND_DISPLAY` oder `DISPLAY`) die Terminal-Oberfläche.
3. Mit installiertem ARGVUS die Wahl im ARGVUS-Kontrollzentrum: Darstellung → Anwendungsstil → Anwendungsoberflächen.
4. Sonst das Fenster.

## Pause und Nicht stören

**Pause** stoppt alle Erinnerungen und friert die Countdowns ein. Nutze **1 Stunde pausieren** bei den Schnellaktionen oder führe `argvus-wellness pause --duration 30m` aus. Ohne Dauer dauert die Pause, bis du fortsetzt. Mit `argvus-wellness resume` endet sie.

Ist **Bei „Nicht stören“ warten** eingeschaltet (Standard), warten Erinnerungen, solange „Nicht stören“ aktiv ist. ARGVUS Wellness erkennt „Nicht stören“ nur bei Dunst. Mit einem anderen Benachrichtigungsserver nimmt es an, dass „Nicht stören“ aus ist.

## Taskleistensymbol

Das Taskleistensymbol ist standardmäßig ausgeblendet. Aktiviere es unter Control Center → Erscheinungsbild → Taskleiste → Symbole → Optionale Module → ARGVUS Wellness (`/taskbar/icons/wellness_enabled`). Die Option erscheint nur, wenn das optionale Paket `argvus-wellness` installiert ist.

Das Symbol übernimmt seine Farben vom Theme: normal, solange Erinnerungen laufen, Akzentfarbe, während eine Erinnerung angezeigt wird, die Pausenfarbe bei Pause und gedämpft, wenn der Dienst gestoppt ist. Der Tooltip zeigt die nächste Erinnerung mit Uhrzeit, die Erinnerung auf dem Bildschirm (oder dass Erinnerungen pausiert oder gestoppt sind) und das Wasser von heute. Linksklick öffnet ARGVUS Wellness in der gewählten Oberfläche. Rechtsklick pausiert oder setzt die Erinnerungen fort und startet den Dienst, wenn er gestoppt ist. Das Lesen des Status für das Symbol startet den Dienst nie.

## Mit der Sitzung starten

Der Autostart ist standardmäßig aus. Beim ersten Öffnen einer Oberfläche fragt sie: **Erinnerungen mit deiner Sitzung starten?** Wähle **Nicht jetzt**, um ihn aus zu lassen.

Die Einstellung **Mit der Sitzung starten** schaltet den systemd-Benutzerdienst `argvus-wellness.service` ein. Ohne sie startet der Dienst trotzdem, wenn eine Oberfläche oder die Befehlszeile ihn braucht.

## Einstellungen

Die Einstellungen werden in `config.toml` gespeichert. Du änderst sie auf der Seite Einstellungen im Fenster oder in der Terminal-Oberfläche. Ein Schlüssel, der nicht geschrieben ist, nutzt seinen Standardwert. Ist die Datei ungültig oder liegt ein Wert außerhalb seines Bereichs, gelten die Standardwerte und die Datei bleibt erhalten.

**Verlauf löschen** (Einstellungen, Daten) entfernt jeden Wassereintrag und jede beantwortete Erinnerung. Deine Einstellungen bleiben.

| Einstellung | Schlüssel | Standard | Zulässige Werte |
|---|---|---|---|
| Darstellung der Erinnerungen | `delivery` | `overlay` | `gentle`, `overlay`, `immersive` |
| Dauer beim Verschieben | `snooze_minutes` | 5 | 1 bis 120 Minuten |
| Bei „Nicht stören“ warten | `respect_do_not_disturb` | `true` | `true`, `false` |
| Augenpflege | `eye.enabled`, `eye.interval_minutes`, `eye.break_seconds` | `true`, 20, 20 | Intervall 1 bis 480 Minuten; Pause 5 bis 3600 Sekunden |
| Trinken | `hydration.enabled`, `hydration.interval_minutes`, `hydration.glass_ml`, `hydration.goal_ml` | `true`, 45, 250, 0 | Intervall 1 bis 480 Minuten; Glas 10 bis 5000 ml; Ziel 0 (kein Ziel) bis 20000 ml |
| Bewegung | `movement.enabled`, `movement.interval_minutes`, `movement.break_seconds` | `true`, 60, 120 | Intervall 1 bis 480 Minuten; Pause 5 bis 3600 Sekunden |

## Wo deine Daten liegen

| Daten | Ort |
|---|---|
| Einstellungen | `~/.config/argvus/wellness/config.toml` |
| Verlauf: Antworten und Wasser | `~/.local/share/argvus/wellness/wellness.db` |
| Timer: wann jede Erinnerung als Nächstes fällig ist | `~/.local/state/argvus/wellness/timers.json` |

Die Ordner gehören deinem Benutzer. Die Daten verlassen deinen Computer nie. Die Variablen `XDG_CONFIG_HOME`, `XDG_DATA_HOME` und `XDG_STATE_HOME` ändern diese Ordner, wenn sie absolute Pfade enthalten.

## Befehlszeile

Dauern schreibst du zum Beispiel als `90s`, `25m` oder `1h30m`. Die längste ist 24 Stunden. `--day` erwartet ein Datum im Format `JJJJ-MM-TT`. Mit `argvus-wellness --help` siehst du die vollständige Liste.

| Befehl | Zweck |
|---|---|
| `argvus-wellness status [--json \| --taskbar] [--follow]` | Timer und Wasser von heute. Startet den Dienst nicht. Mit `--taskbar` eine JSON-Zeile mit `text`, `tooltip` und `class` (`running`, `reminder`, `paused` oder `stopped`) für das Taskleistensymbol; nicht zusammen mit `--json` verwendbar. |
| `argvus-wellness done` | Die Erinnerung auf dem Bildschirm als erledigt markieren. Bei Wasser wird ein Glas erfasst. |
| `argvus-wellness snooze [--duration ZEIT]` | Die Erinnerung auf dem Bildschirm später wieder anzeigen. Ohne Dauer gilt die eingestellte Verzögerung. |
| `argvus-wellness skip` | Die Erinnerung auf dem Bildschirm überspringen. |
| `argvus-wellness pause [--duration ZEIT \| --toggle]` | Alle Erinnerungen anhalten, bis `resume` oder für eine Zeit. Mit `--toggle` laufende Erinnerungen anhalten oder pausierte fortsetzen; ein gestoppter Dienst wird nur mit laufenden Erinnerungen gestartet. Nicht zusammen mit `--duration` verwendbar. |
| `argvus-wellness resume` | Nach einer Pause fortsetzen. |
| `argvus-wellness break start eye\|movement` | Jetzt eine Pause starten. |
| `argvus-wellness hydration add [ML]` | Wasser erfassen. Ohne Menge ein Glas. |
| `argvus-wellness hydration list [--json]` | Die Wassereinträge von heute auflisten. |
| `argvus-wellness hydration edit ID ML` | Die Menge eines Eintrags ändern. |
| `argvus-wellness hydration remove ID` | Einen Eintrag entfernen. |
| `argvus-wellness stats [--today \| --day JJJJ-MM-TT] [--json]` | Zeigen, was an einem Tag erledigt wurde. |
| `argvus-wellness completions SHELL` | Das Vervollständigungsskript einer Shell ausgeben. |

## Exit-Codes

| Code | Bedeutung |
|---|---|
| 0 | Erfolg |
| 1 | Fehler |
| 2 | Falsche Verwendung |
| 3 | Der Dienst ist nicht verfügbar |
| 4 | Nichts zu tun: Keine Erinnerung ist auf dem Bildschirm, oder die Erinnerung wurde schon beantwortet oder existiert nicht mehr |

## Noch nicht enthalten

Pomodoro-Timer, Erkennung von Leerlauf und Vollbild, Töne, Profile, Bildschirmzeit, Atemübungen und eine Blinzel-Erinnerung sind in dieser Version noch nicht enthalten.
