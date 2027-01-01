# Die Texte der App auf Deutsch. Erklärungen stehen in en.ftl, und im README
# steht, wie man eine Sprache hinzufügt.

## The tabs

tabs = Registerkarten
tab-general = Allgemein
tab-podcasts = Podcasts
tab-settings = Einstellungen
tab-playback = Wiedergabe

## The status bar

ready = Bereit.
something-went-wrong = Etwas ist schiefgegangen
settings-unreadable = Ihre Einstellungen konnten nicht gelesen werden, daher gelten die Standardwerte: { $error }.
settings-copied = Eine Kopie der beschädigten Datei wird in { $path } aufbewahrt.
settings-unsaved = Ihre Einstellungen konnten nicht gespeichert werden, daher gilt diese Änderung beim nächsten Mal nicht mehr: { $error }.
log-unstarted = Das Debug-Protokoll konnte nicht gestartet werden: { $error }.
library-unopened = Ihre Podcast-Liste konnte nicht geöffnet werden, daher gehen Änderungen daran beim Schließen der App verloren: { $error }.
library-unreadable = Ihre Podcast-Liste konnte nicht gelesen werden: { $error }.

## The buttons of dialog boxes

dialog-yes = Ja
dialog-no = Nein
dialog-ok = OK

## The General tab

opml-label = OPML-Datei mit Podcast-Feeds. Geben Sie den Pfad ein und drücken Sie die Eingabetaste, oder wählen Sie die Datei über die Schaltfläche aus.
opml-choose = OPML-Datei auswählen
opml-dialog = OPML-Datei mit Podcast-Feeds auswählen
opml-kind = OPML-Dateien
opml-path-missing = Geben Sie zuerst den Pfad einer OPML-Datei ein.
opml-busy = Es werden gerade Podcasts heruntergeladen. Stoppen Sie zuerst, und wählen Sie dann eine andere OPML-Datei aus.
opml-nothing-new =
    { $name } enthält { $listed ->
        [one] { $listed } Podcast, der bereits
       *[other] { $listed } Podcasts, die bereits
    } in Ihrer Liste { $listed ->
        [one] ist
       *[other] sind
    }.
opml-all-new =
    { $name } enthält { $listed ->
        [one] { $listed } Podcast, der jetzt in Ihrer Liste ist
       *[other] { $listed } Podcasts, die jetzt in Ihrer Liste sind
    }. Drücken Sie „Alle herunterladen“, um die ausgewählten herunterzuladen.
opml-some-new =
    { $name } enthält { $listed ->
        [one] { $listed } Podcast
       *[other] { $listed } Podcasts
    }, davon { $new ->
        [one] { $new } neuer, der jetzt in Ihrer Liste ist
       *[other] { $new } neue, die jetzt in Ihrer Liste sind
    }. Drücken Sie „Alle herunterladen“, um die ausgewählten herunterzuladen.

folder-label = Ordner für die heruntergeladenen Folgen. Jeder Podcast bekommt darin einen eigenen Ordner. Geben Sie den Pfad ein und drücken Sie die Eingabetaste, oder wählen Sie den Ordner über die Schaltfläche aus.
folder-choose = Ordner auswählen
folder-dialog = Ordner für die heruntergeladenen Folgen auswählen
folder-path-missing = Geben Sie zuerst den Pfad eines Ordners ein.
folder-busy = Es werden gerade Podcasts heruntergeladen. Stoppen Sie zuerst, und wählen Sie dann einen anderen Ordner aus.
folder-missing = Wählen Sie zuerst den Ordner für die heruntergeladenen Folgen aus.
folder-set = Folgen werden in { $folder } heruntergeladen.
folder-not-made = Der Ordner { $folder } konnte nicht erstellt werden: { $error }.
folder-unsaved = { $problem } Drücken Sie noch einmal „Alle herunterladen“, um trotzdem in { $folder } herunterzuladen.

download-all = Alle herunterladen
pause = Pause
resume = Fortsetzen
stop = Stopp

progress = Fortschritt
progress-paused = Angehalten
progress-starting = Wird gestartet
progress-finished = Fertig
progress-idle = Zurzeit passiert nichts

podcasts-to-download = Podcasts zum Herunterladen
podcasts-none = Noch keine. Wählen Sie eine OPML-Datei aus, um die Podcasts darin hinzuzufügen.
podcast-tick-unsaved = Diese Änderung konnte nicht gespeichert werden: { $error }.

## Downloading

downloads-already-going = Es werden bereits Podcasts heruntergeladen.
downloads-no-opml = Wählen Sie zuerst eine OPML-Datei mit Podcast-Feeds aus.
downloads-none-ticked = Es sind keine Podcasts ausgewählt. Wählen Sie zuerst aus, welche heruntergeladen werden sollen.
downloads-reading-feeds =
    { $podcasts ->
        [one] Der Feed von { $podcasts } Podcast wird
       *[other] Die Feeds von { $podcasts } Podcasts werden
    } gelesen, um zu sehen, was es herunterzuladen gibt.
downloads-started =
    { $episodes ->
        [one] { $episodes } Folge wird
       *[other] { $episodes } Folgen werden
    } in { $folder } heruntergeladen. Drücken Sie Esc, um zu stoppen.
downloads-none-going = Es wird nichts heruntergeladen.
downloads-paused = Angehalten.
downloads-resumed = Fortgesetzt.
downloads-stopping = Wird gestoppt.
downloads-still-going = Es wird weiter heruntergeladen.

confirm-stop-title = Herunterladen stoppen?
confirm-stop = Möchten Sie das Herunterladen der Podcasts stoppen?

reading-feed = Der Feed von { $podcast } wird gelesen.
progress-reading-feed = Feed { $number } von { $total } wird gelesen
measuring-speed = Die Geschwindigkeit Ihrer Verbindung wird gemessen.
progress-measuring-speed = Die Geschwindigkeit Ihrer Verbindung wird gemessen
downloading-file = { $file } von { $podcast } wird heruntergeladen.
progress-episode = Podcast { $podcast } von { $podcasts }, Folge { $episode } von { $episodes }
progress-episode-percent = Podcast { $podcast } von { $podcasts }, Folge { $episode } von { $episodes }: { $percent } %

estimate-title = Podcasts herunterladen?
estimate-episodes =
    Es gibt { $episodes ->
        [one] { $episodes } Folge
       *[other] { $episodes } Folgen
    } zum Herunterladen{ $skipped ->
        [0] { "" }
       *[other] , zusätzlich zu { $skipped } bereits heruntergeladenen
    }, insgesamt { $exact ->
        [no] ungefähr { $size }
       *[yes] { $size }
    }.
estimate-feeds =
    { $feeds ->
        [one] { $feeds } Feed konnte nicht gelesen werden, daher sind seine Folgen nicht mitgezählt.
       *[other] { $feeds } Feeds konnten nicht gelesen werden, daher sind ihre Folgen nicht mitgezählt.
    }
estimate-time = Bei der jetzigen Geschwindigkeit Ihrer Verbindung dauert das voraussichtlich { $time }.
estimate-time-unknown = Die Geschwindigkeit Ihrer Verbindung konnte nicht gemessen werden, daher ist die Dauer nicht bekannt.
estimate-question = Möchten Sie mit dem Herunterladen beginnen?

date = { $day }.{ $month }.{ $year }

decimal-separator = ,
size-gigabytes = { $size } GB
size-megabytes = { $size } MB
size-small = weniger als 1 MB

time-under-a-minute = weniger als eine Minute
time-minutes =
    { $minutes ->
        [one] etwa { $minutes } Minute
       *[other] etwa { $minutes } Minuten
    }
time-hours =
    etwa { $hours ->
        [one] { $hours } Stunde
       *[other] { $hours } Stunden
    }{ $quarters ->
       *[0] { "" }
        [1] { " " }und 15 Minuten
        [2] { " " }und 30 Minuten
        [3] { " " }und 45 Minuten
    }
time-days =
    { $days ->
        [one] etwa { $days } Tag
       *[other] etwa { $days } Tage
    }

summary =
    { $stopped ->
        [yes] Gestoppt
       *[no] Fertig
    }. { $downloaded ->
        [one] { $downloaded } Folge
       *[other] { $downloaded } Folgen
    } heruntergeladen, { $skipped } bereits vorhanden{ $failed ->
        [0] { "" }
        [one] , { $failed } konnte nicht heruntergeladen werden
       *[other] , { $failed } konnten nicht heruntergeladen werden
    }{ $feeds ->
        [0] { "" }
        [one] , und { $feeds } Feed konnte nicht gelesen werden
       *[other] , und { $feeds } Feeds konnten nicht gelesen werden
    }.
summary-see-record = Näheres steht im Download-Protokoll, das auf der Registerkarte „Einstellungen“ genannt ist.
summary-see-log = Näheres steht im Debug-Protokoll, das auf der Registerkarte „Einstellungen“ genannt ist.
summary-record-unwritten = Das Download-Protokoll konnte nicht geschrieben werden: { $error }.
nothing-downloaded = Es wurde nichts heruntergeladen.
nothing-downloaded-feeds =
    Es wurde nichts heruntergeladen. { $feeds ->
        [one] { $feeds } Feed konnte
       *[other] { $feeds } Feeds konnten
    } nicht gelesen werden. Näheres steht im Debug-Protokoll, das auf der Registerkarte „Einstellungen“ genannt ist.
finished-title = Herunterladen abgeschlossen
finished-title-problems = Herunterladen abgeschlossen, mit Problemen
finished-title-stopped = Herunterladen gestoppt

record-run =
    { $time } { $stopped ->
        [yes] Gestoppt
       *[no] Fertig
    }: { $downloaded } heruntergeladen, { $failed } fehlgeschlagen, { $skipped } bereits vorhanden, { $feeds ->
        [one] { $feeds } Feed
       *[other] { $feeds } Feeds
    } nicht lesbar
failed-feed = { $podcast }: Der Feed konnte nicht gelesen werden. { $reason }
failed-podcast = { $podcast }: Es wurde nichts heruntergeladen. { $reason }
failed-folder = { $podcast }: Der Ordner { $folder } konnte nicht erstellt werden: { $error }.
failed-episode = { $podcast }: { $file } ({ $title }) konnte nicht heruntergeladen werden. { $reason }
failed-outright = Beim Herunterladen ist etwas schiefgegangen.

## The Podcasts tab

podcasts-none-general = Noch keine. Wählen Sie auf der Registerkarte „Allgemein“ eine OPML-Datei aus, um die Podcasts darin hinzuzufügen.
podcasts-count =
    { $podcasts ->
        [one] { $podcasts } Podcast
       *[other] { $podcasts } Podcasts
    } in der Reihenfolge des Hinzufügens. Wenn Sie einen entfernen, bleiben die bereits heruntergeladenen Folgen, wo sie sind.
podcasts-table = Ihre Podcasts
podcasts-column-podcast = Podcast
podcasts-column-remove = Entfernen
podcast-remove = Entfernen
podcast-remove-name = { $podcast } entfernen
podcast-remove-title = Podcast entfernen?
podcast-remove-question = { $podcast } aus Ihren Podcasts entfernen? Bereits heruntergeladene Folgen bleiben im zugehörigen Ordner, { $folder }.
podcast-kept = { $podcast } ist weiterhin in Ihren Podcasts.
podcast-removed = { $podcast } wurde entfernt. Bereits heruntergeladene Folgen sind weiterhin im zugehörigen Ordner.
podcast-not-removed = { $podcast } konnte nicht entfernt werden: { $error }.
podcasts-column-options = Optionen
podcast-options = Optionen
podcast-since = { $podcast } (ab { $date })
menu-episodes = Folgen zum Herunterladen auswählen
menu-since = Erst ab einem Datum herunterladen
options-heading = Optionen für { $podcast }
options-back = Zurück zu Ihren Podcasts
since-heading = Erst ab einem Datum herunterladen
since-label = „Alle herunterladen“ lässt Folgen aus, die vor diesem Datum erschienen sind. Geben Sie Tag, Monat und Jahr ein, etwa 05.03.2024, und drücken Sie die Eingabetaste, oder lassen Sie das Feld für alle Folgen leer.
since-save = Datum speichern
since-not-a-date = Das ist kein Datum. Geben Sie Tag, Monat und Jahr ein, etwa 05.03.2024.
since-set = „Alle herunterladen“ lässt Folgen von { $podcast } aus, die vor dem { $date } erschienen sind.
since-cleared = „Alle herunterladen“ lädt alle Folgen von { $podcast } herunter.
episodes-heading = Folgen auswählen
episodes-loading = Der Feed wird gelesen, um die Folgen aufzulisten.
episodes-none = Der Feed enthält keine Folgen.
episodes-not-listed = Die Folgen konnten nicht aufgelistet werden. { $reason }
episodes-retry = Erneut versuchen
episodes-listed =
    { $episodes ->
        [one] { $episodes } Folge
       *[other] { $episodes } Folgen
    } aufgelistet, { $downloaded } bereits heruntergeladen.
episodes-intro = Wählen Sie die gewünschten Folgen aus, die neuesten stehen oben. Sie werden einmalig heruntergeladen, unabhängig vom Datum oben und davon, ob der Podcast auf der Registerkarte „Allgemein“ ausgewählt ist.
episodes-download = Ausgewählte Folgen herunterladen
episodes-tick-all = Alle auswählen
episodes-untick-all = Alle abwählen
episodes-ticked = { $ticked } von { $episodes } ausgewählt.
episodes-none-ticked = Es sind keine Folgen ausgewählt. Wählen Sie zuerst aus, welche heruntergeladen werden sollen.
episode-there = { $episode }: bereits heruntergeladen
episode-untitled = Folge ohne Titel
episodes-more =
    { $episodes ->
        [one] { $episodes } weitere Folge anzeigen
       *[other] { $episodes } weitere Folgen anzeigen
    }

## The Settings tab

language-heading = Sprache
language-label = Sprache der App
language-computer = Wie dieser Computer: { $language }
language-changed = Die App ist jetzt auf Deutsch.

appearance-heading = Darstellung und Töne
appearance-label = Farben und Text
appearance-standard = Standard: helle Farben, mittelstarke Schrift
appearance-high-contrast = Hoher Kontrast: Weiß und Gelb auf Schwarz, fette Schrift
appearance-changed-standard = Die Darstellung „Standard“ wird verwendet.
appearance-changed-high-contrast = Die Darstellung „Hoher Kontrast“ wird verwendet.
sounds-label = Töne abspielen, wenn etwas gelingt, fehlschlägt oder eine Frage gestellt wird
sounds-on = Töne sind eingeschaltet.
sounds-off = Töne sind ausgeschaltet.

naming-heading = Dateien der Folgen
naming-label = Folgen benennen nach
naming-date-time = Datum und Uhrzeit: 05-03-24-14-30.mp3
naming-date-title = Datum und Titel: 2024-03-05 - Titel der Folge.mp3
naming-title = Titel: Titel der Folge.mp3
naming-changed =
    Folgen werden { $downloading ->
        [yes] ab dem nächsten Herunterladen{ " " }
       *[no] { "" }
    }nach { $scheme ->
       *[date-time] Datum und Uhrzeit
        [date-title] Datum und Titel
        [title] Titel
    } benannt.
naming-note = Bereits heruntergeladene Folgen werden entsprechend umbenannt, wenn Sie das nächste Mal „Alle herunterladen“ drücken.

kept-heading = Speicherorte
kept-settings = Die Einstellungen werden in { $path } gespeichert.
kept-settings-nowhere = Die Einstellungen gehen beim Schließen der App verloren.
kept-podcasts = Ihre Podcast-Liste wird in { $path } gespeichert.
kept-podcasts-nowhere = Ihre Podcast-Liste geht beim Schließen der App verloren.
kept-log = Das Debug-Protokoll ist { $path }.
kept-record = Das Download-Protokoll, das für jeden Durchgang die heruntergeladenen Folgen zählt und Fehlgeschlagenes nennt, ist { $path }.

updates-heading = Updates
updates-version = Dies ist Version { $current }.
updates-version-newer = Dies ist Version { $current }. Version { $newer } ist verfügbar.
updates-link = Version { $newer } von GitHub herunterladen
updates-label = Beim Start der App nach Updates suchen
updates-yes = Ja, beim Start der App bei GitHub nach der neuesten Versionsnummer fragen
updates-no = Nein, nur suchen, wenn ich die Schaltfläche drücke
updates-check = Jetzt nach Updates suchen
updates-checking = Es wird nach Updates gesucht.
updates-already-checking = Es wird bereits nach Updates gesucht.
updates-latest = Sie haben die neueste Version, { $current }.
updates-failed = Die Suche nach Updates ist fehlgeschlagen. { $reason }
updates-title = Update verfügbar
updates-question =
    Version { $newer } von { $app } ist verfügbar. Sie haben Version { $current }.

    Möchten Sie die Download-Seite im Webbrowser öffnen?
updates-opening = Die Download-Seite für Version { $newer } wird im Webbrowser geöffnet.
updates-available = Version { $newer } von { $app } ist verfügbar. Sie haben Version { $current }. Einen Link zum Herunterladen finden Sie auf der Registerkarte „Einstellungen“ im Abschnitt „Updates“.

## The Playback tab

playback-no-podcasts = Noch keine Podcasts. Wählen Sie auf der Registerkarte „Allgemein“ eine OPML-Datei aus, um die Podcasts darin hinzuzufügen.
playback-podcast = Podcast
playback-episode = Folge, neueste zuerst
playback-no-episodes = Von diesem Podcast wurden keine Folgen heruntergeladen.
playback-count =
    { $episodes ->
        [0] Keine Folgen
        [one] { $episodes } Folge
       *[other] { $episodes } Folgen
    } von { $podcast } heruntergeladen.
play = Abspielen
playback-back = { $seconds } Sekunden zurück
playback-forward = { $seconds } Sekunden vor
now-playing =
    { $paused ->
        [yes] Angehalten
       *[no] Wiedergabe
    }: { $episode }, { $position }.
now-playing-of =
    { $paused ->
        [yes] Angehalten
       *[no] Wiedergabe
    }: { $episode }, { $position } von { $total }.
now-playing-nothing = Es wird nichts abgespielt.
playback-playing = { $episode } wird abgespielt.
playback-already-playing = { $episode } wird bereits abgespielt.
playback-paused = Angehalten bei { $position }.
playback-already-paused = Bereits angehalten. Drücken Sie „Abspielen“, um fortzufahren.
playback-stopped = { $episode } wurde gestoppt.
playback-finished = { $episode } ist zu Ende.
playback-moved-back = Zurück zu { $position }.
playback-moved-forward = Vor zu { $position }.
playback-nothing = Es wird nichts abgespielt. Wählen Sie zuerst eine Folge aus, und drücken Sie „Abspielen“.
playback-no-episode = Es gibt keine Folge zum Abspielen. Laden Sie zuerst auf der Registerkarte „Allgemein“ welche herunter.
playback-device-lost = Angehalten, weil das Audioausgabegerät nicht mehr funktioniert. Drücken Sie „Abspielen“, um fortzufahren.
playback-failed = { $episode } konnte nicht abgespielt werden. { $reason }
playback-not-moved = Von { $position } aus konnte nicht gesprungen werden. { $reason }

## The keyboard shortcuts, which F1 shows

shortcuts-heading = Tastenkombinationen
shortcuts-label = Tastenkombinationen, eine pro Zeile
shortcuts-close = Tastenkombinationen schließen
shortcuts-line = { $keys }: { $action }
shortcut-move-keys = Tab, Umschalt+Tab
shortcut-move = Zwischen Steuerelementen wechseln
shortcut-press-keys = Leertaste, Eingabetaste
shortcut-press = Das Steuerelement mit dem Fokus betätigen
shortcut-tabs = Zu Allgemein, Podcasts, Einstellungen oder Wiedergabe wechseln
shortcut-open = OPML-Datei auswählen
shortcut-download = Alle Folgen herunterladen
shortcut-pause = Herunterladen anhalten oder fortsetzen
shortcut-stop = Herunterladen nach Rückfrage stoppen; eine Auswahlliste oder die Tastenkombinationen schließen
shortcut-shortcuts = Tastenkombinationen ein- oder ausblenden
shortcut-repeat = Statusmeldung noch einmal ansagen
shortcut-choice-keys = Pfeil auf, Pfeil ab, Pos1, Ende oder ein Buchstabe
shortcut-choice = Auswahl in einer Auswahlliste ändern
shortcut-dropdown-keys = Alt+Pfeil ab (Wahltaste+Pfeil ab auf dem Mac)
shortcut-dropdown = Eine Auswahlliste öffnen; Alt+Pfeil auf schließt sie
shortcut-zoom = Alles vergrößern, verkleinern oder zurücksetzen

## What went wrong

error-path-not-made = { $path } konnte nicht erstellt werden
error-path-not-opened = { $path } konnte nicht geöffnet werden
error-path-not-read = { $path } konnte nicht gelesen werden
error-path-not-saved = { $path } konnte nicht gespeichert werden
error-path-not-used = { $path } konnte nicht verwendet werden
error-path-not-written = { $path } konnte nicht geschrieben werden
error-path-damaged = { $path } ist beschädigt

error-opml-too-large = { $path } ist zu groß für eine OPML-Datei
error-opml-empty = { $path } enthält keine Podcast-Feeds
error-opml-invalid = dies ist keine gültige OPML-Datei
error-not-opml = dies ist keine OPML-Datei

error-feed-address = die Adresse des Feeds ist keine Webadresse
error-feed-download = der Feed konnte nicht heruntergeladen werden
error-feed-invalid = der Feed ist kein gültiges XML
error-feed-not-podcast = die Adresse führt nicht zu einem Podcast-Feed
error-feed-slow = das Herunterladen des Feeds hat mehr als 10 Minuten gedauert
error-feed-crashed = beim Lesen des Feeds ist etwas schiefgegangen

error-episode-address = die Adresse der Folge ist keine Webadresse
error-episode-not-sent = der Server hat die Folge nicht gesendet
error-server-silent = der Server hat nicht geantwortet
error-server-stopped = der Server hat aufgehört, die Folge zu senden
error-cut-off = das Herunterladen wurde unterbrochen
error-disk = die Datei konnte nicht geschrieben werden; ist der Datenträger voll?
error-file-not-written = die Datei konnte nicht geschrieben werden
error-empty-file = der Server hat eine leere Datei gesendet
error-web-page = der Server hat statt der Folge eine Webseite gesendet

error-newer-library = sie wurde von einer neueren Version der App erstellt
error-records-unread = die Aufzeichnung der heruntergeladenen Folgen konnte nicht gelesen werden
error-records-unsaved = die Aufzeichnung der heruntergeladenen Folgen konnte nicht gespeichert werden

error-no-audio-device = es ist kein Audioausgabegerät verfügbar
error-cant-play = die Datei ist beschädigt oder von einer Art, die diese App nicht abspielen kann
error-file-not-opened = die Datei konnte nicht geöffnet werden
error-place-not-found = diese Stelle in der Datei konnte nicht gefunden werden
error-past-end = das liegt hinter dem Ende

error-crashed = etwas ist schiefgegangen; Näheres steht im Debug-Protokoll
error-github-unreached = GitHub war nicht erreichbar. Prüfen Sie Ihre Internetverbindung
error-github-no-release = auf GitHub wurde noch keine Version veröffentlicht
error-github-busy = GitHub hat zu viele Anfragen aus diesem Netzwerk erhalten. Versuchen Sie es später noch einmal
error-github-refused = GitHub hat die Anfrage abgelehnt (HTTP-Fehler { $status })
error-github-reply = GitHub hat eine unverständliche Antwort gesendet
error-github-version = die neueste Version auf GitHub hat eine Nummer, die diese App nicht versteht
