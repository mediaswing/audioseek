# Los textos de la aplicación en español. Las explicaciones están en en.ftl, y
# el README dice cómo añadir un idioma.

## The tabs

tabs = Pestañas
tab-general = General
tab-podcasts = Pódcasts
tab-settings = Ajustes
tab-playback = Reproducción

## The status bar

ready = Listo.
something-went-wrong = Algo ha fallado
settings-unreadable = No se han podido leer sus ajustes, así que se usan los predeterminados: { $error }.
settings-copied = Se guarda una copia del archivo dañado en { $path }.
settings-unsaved = No se han podido guardar sus ajustes, así que este cambio no se recordará la próxima vez: { $error }.
log-unstarted = No se ha podido iniciar el registro de depuración: { $error }.
library-unopened = No se ha podido abrir su lista de pódcasts, así que los cambios en ella se perderán al cerrar la aplicación: { $error }.
library-unreadable = No se ha podido leer su lista de pódcasts: { $error }.

## The buttons of dialog boxes

dialog-yes = Sí
dialog-no = No
dialog-ok = Aceptar

## The General tab

opml-label = Archivo OPML de canales de pódcasts. Escriba su ruta y pulse Intro, o use el botón para elegirlo.
opml-choose = Elegir un archivo OPML
opml-dialog = Elija un archivo OPML de canales de pódcasts
opml-kind = Archivos OPML
opml-path-missing = Escriba primero la ruta de un archivo OPML.
opml-busy = Se están descargando pódcasts. Deténgalos primero y luego elija otro archivo OPML.
opml-nothing-new =
    { $name } contiene { $listed ->
        [one] { $listed } pódcast, que ya estaba
       *[other] { $listed } pódcasts, que ya estaban
    } en su lista.
opml-all-new =
    { $name } contiene { $listed ->
        [one] { $listed } pódcast, que se ha añadido
       *[other] { $listed } pódcasts, que se han añadido
    } a su lista. Pulse Descargar todo para descargar los marcados.
opml-some-new =
    { $name } contiene { $listed ->
        [one] { $listed } pódcast
       *[other] { $listed } pódcasts
    }, de los que { $new ->
        [one] { $new } es nuevo y se ha añadido
       *[other] { $new } son nuevos y se han añadido
    } a su lista. Pulse Descargar todo para descargar los marcados.

folder-label = Carpeta donde descargar los episodios. Cada pódcast tiene dentro su propia carpeta. Escriba su ruta y pulse Intro, o use el botón para elegirla.
folder-choose = Elegir una carpeta
folder-dialog = Elija la carpeta donde descargar los episodios
folder-path-missing = Escriba primero la ruta de una carpeta.
folder-busy = Se están descargando pódcasts. Deténgalos primero y luego elija otra carpeta.
folder-missing = Elija primero la carpeta donde descargar los episodios.
folder-set = Los episodios se descargarán en { $folder }.
folder-not-made = No se ha podido crear la carpeta { $folder }: { $error }.
folder-unsaved = { $problem } Pulse Descargar todo otra vez para descargar en { $folder } de todos modos.

download-all = Descargar todo
pause = Pausar
resume = Reanudar
stop = Detener

progress = Progreso
progress-paused = En pausa
progress-starting = Iniciando
progress-finished = Terminado
progress-idle = No hay nada en curso

podcasts-to-download = Pódcasts para descargar
podcasts-none = Todavía no hay ninguno. Elija un archivo OPML para añadir los pódcasts que contiene.
podcast-tick-unsaved = No se ha podido guardar ese cambio: { $error }.

## Downloading

downloads-already-going = Ya se están descargando pódcasts.
downloads-no-opml = Elija primero un archivo OPML de canales de pódcasts.
downloads-none-ticked = No hay ningún pódcast marcado. Marque primero los que quiera descargar.
downloads-reading-feeds =
    Leyendo { $podcasts ->
        [one] el canal de { $podcasts } pódcast
       *[other] los canales de { $podcasts } pódcasts
    } para ver qué hay que descargar.
downloads-started =
    Descargando { $episodes ->
        [one] { $episodes } episodio
       *[other] { $episodes } episodios
    } en { $folder }. Pulse Escape para detener la descarga.
downloads-none-going = No se está descargando nada.
downloads-paused = En pausa.
downloads-resumed = Descarga reanudada.
downloads-stopping = Deteniendo.
downloads-still-going = La descarga continúa.

confirm-stop-title = ¿Detener la descarga?
confirm-stop = ¿Quiere detener la descarga de los pódcasts?

reading-feed = Leyendo el canal de { $podcast }.
progress-reading-feed = Leyendo el canal { $number } de { $total }
measuring-speed = Midiendo la velocidad de su conexión.
progress-measuring-speed = Midiendo la velocidad de su conexión
downloading-file = Descargando { $file } de { $podcast }.
progress-episode = Pódcast { $podcast } de { $podcasts }, episodio { $episode } de { $episodes }
progress-episode-percent = Pódcast { $podcast } de { $podcasts }, episodio { $episode } de { $episodes }: { $percent } %

estimate-title = ¿Descargar los pódcasts?
estimate-episodes =
    Hay { $episodes ->
        [one] { $episodes } episodio
       *[other] { $episodes } episodios
    } para descargar{ $skipped ->
        [0] { "" }
        [one] , además de { $skipped } ya descargado
       *[other] , además de { $skipped } ya descargados
    }, { $exact ->
        [no] aproximadamente { $size }
       *[yes] { $size }
    } en total.
estimate-feeds =
    { $feeds ->
        [one] No se ha podido leer { $feeds } canal, así que sus episodios no se han contado.
       *[other] No se han podido leer { $feeds } canales, así que sus episodios no se han contado.
    }
estimate-time = A la velocidad actual de su conexión, es probable que tarde { $time }.
estimate-time-unknown = No se ha podido medir la velocidad de su conexión, así que no se sabe cuánto tardará.
estimate-question = ¿Quiere empezar la descarga?

date = { $day }/{ $month }/{ $year }

decimal-separator = ,
size-gigabytes = { $size } GB
size-megabytes = { $size } MB
size-small = menos de 1 MB

time-under-a-minute = menos de un minuto
time-minutes =
    { $minutes ->
        [one] alrededor de { $minutes } minuto
       *[other] alrededor de { $minutes } minutos
    }
time-hours =
    alrededor de { $hours ->
        [one] { $hours } hora
       *[other] { $hours } horas
    }{ $quarters ->
       *[0] { "" }
        [1] { " " }y cuarto
        [2] { " " }y media
        [3] { " " }y tres cuartos
    }
time-days =
    { $days ->
        [one] alrededor de { $days } día
       *[other] alrededor de { $days } días
    }

summary =
    { $stopped ->
        [yes] Detenido
       *[no] Terminado
    }. { $downloaded ->
        [one] { $downloaded } episodio descargado
       *[other] { $downloaded } episodios descargados
    }, { $skipped ->
        [one] { $skipped } ya descargado antes
       *[other] { $skipped } ya descargados antes
    }{ $failed ->
        [0] { "" }
        [one] , { $failed } no se ha podido descargar
       *[other] , { $failed } no se han podido descargar
    }{ $feeds ->
        [0] { "" }
        [one] , y { $feeds } canal no se ha podido leer
       *[other] , y { $feeds } canales no se han podido leer
    }.
summary-see-record = El historial de descargas, indicado en la pestaña Ajustes, dice cuáles.
summary-see-log = El registro de depuración, indicado en la pestaña Ajustes, dice cuáles.
summary-record-unwritten = No se ha podido escribir el historial de descargas: { $error }.
nothing-downloaded = No se ha descargado nada.
nothing-downloaded-feeds =
    No se ha descargado nada. { $feeds ->
        [one] No se ha podido leer { $feeds } canal
       *[other] No se han podido leer { $feeds } canales
    }. El registro de depuración, indicado en la pestaña Ajustes, dice cuáles.
finished-title = Descargas terminadas
finished-title-problems = Descargas terminadas, con problemas
finished-title-stopped = Descargas detenidas

record-run =
    { $time } { $stopped ->
        [yes] Detenido
       *[no] Terminado
    }: descargados: { $downloaded }, fallidos: { $failed }, ya descargados: { $skipped }, canales no leídos: { $feeds }
failed-feed = { $podcast }: no se ha podido leer el canal. { $reason }
failed-podcast = { $podcast }: no se ha descargado nada. { $reason }
failed-folder = { $podcast }: no se ha podido crear la carpeta { $folder }: { $error }.
failed-episode = { $podcast }: no se ha podido descargar { $file } ({ $title }). { $reason }
failed-outright = Algo ha fallado durante la descarga.

## The Podcasts tab

podcasts-none-general = Todavía no hay ninguno. Elija un archivo OPML en la pestaña General para añadir los pódcasts que contiene.
podcasts-count =
    { $podcasts ->
        [one] { $podcasts } pódcast
       *[other] { $podcasts } pódcasts, en el orden en que se añadieron
    }. Al quitar un pódcast, los episodios ya descargados se quedan donde están.
podcasts-table = Sus pódcasts
podcasts-column-podcast = Pódcast
podcasts-column-remove = Quitar
podcast-remove = Quitar
podcast-remove-name = Quitar { $podcast }
podcast-remove-title = ¿Quitar el pódcast?
podcast-remove-question = ¿Quitar { $podcast } de sus pódcasts? Los episodios ya descargados se quedan en su carpeta, { $folder }.
podcast-kept = { $podcast } sigue en sus pódcasts.
podcast-removed = Se ha quitado { $podcast }. Los episodios ya descargados siguen en su carpeta.
podcast-not-removed = No se ha podido quitar { $podcast }: { $error }.
podcasts-column-options = Opciones
podcast-options = Opciones
podcast-since = { $podcast } (desde el { $date })
menu-episodes = Elegir episodios para descargar
menu-since = Descargar solo desde una fecha
options-heading = Opciones de { $podcast }
options-back = Volver a sus pódcasts
since-heading = Descargar solo desde una fecha
since-label = Descargar todo omite los episodios publicados antes de esta fecha. Escriba el día, el mes y el año, como 05/03/2024, y pulse Intro, o deje el cuadro vacío para todos los episodios.
since-save = Guardar la fecha
since-not-a-date = Eso no es una fecha. Escriba el día, el mes y el año, como 05/03/2024.
since-set = Descargar todo omitirá los episodios de { $podcast } publicados antes del { $date }.
since-cleared = Descargar todo descargará todos los episodios de { $podcast }.
episodes-heading = Elegir episodios
episodes-loading = Leyendo el canal para mostrar los episodios.
episodes-none = El canal no tiene episodios.
episodes-not-listed = No se han podido mostrar los episodios. { $reason }
episodes-retry = Intentar de nuevo
episodes-listed =
    { $episodes ->
        [one] { $episodes } episodio
       *[other] { $episodes } episodios
    } en la lista, { $downloaded } ya descargados.
episodes-intro = Marque los episodios que quiera; los más recientes aparecen primero. Se descargan una sola vez, sea cual sea la fecha de arriba y esté o no marcado el pódcast en la pestaña General.
episodes-download = Descargar episodios marcados
episodes-tick-all = Marcar todos
episodes-untick-all = Desmarcar todos
episodes-ticked = { $ticked } de { $episodes } marcados.
episodes-none-ticked = No hay ningún episodio marcado. Marque primero los que quiera descargar.
episode-there = { $episode }: ya descargado
episode-untitled = Episodio sin título
episodes-more =
    { $episodes ->
        [one] Mostrar { $episodes } episodio más
       *[other] Mostrar { $episodes } episodios más
    }

## The Settings tab

language-heading = Idioma
language-label = Idioma de la aplicación
language-computer = El mismo que este ordenador: { $language }
language-changed = La aplicación está ahora en español.

appearance-heading = Apariencia y sonidos
appearance-label = Colores y texto
appearance-standard = Estándar: colores claros, texto de grosor medio
appearance-high-contrast = Contraste alto: blanco y amarillo sobre negro, texto en negrita
appearance-changed-standard = Se usa la apariencia Estándar.
appearance-changed-high-contrast = Se usa la apariencia Contraste alto.
sounds-label = Reproducir sonidos cuando algo funciona, falla o requiere una respuesta
sounds-on = Los sonidos están activados.
sounds-off = Los sonidos están desactivados.

naming-heading = Archivos de los episodios
naming-label = Nombrar los episodios por
naming-date-time = Fecha y hora: 05-03-24-14-30.mp3
naming-date-title = Fecha y título: 2024-03-05 - Título del episodio.mp3
naming-title = Título: Título del episodio.mp3
naming-changed =
    Los episodios se nombrarán por { $scheme ->
       *[date-time] fecha y hora
        [date-title] fecha y título
        [title] título
    }{ $downloading ->
        [yes] , a partir de la próxima descarga
       *[no] { "" }
    }.
naming-note = Los episodios ya descargados cambiarán de nombre en consecuencia la próxima vez que pulse Descargar todo.

kept-heading = Dónde se guarda todo
kept-settings = Los ajustes se guardan en { $path }.
kept-settings-nowhere = Los ajustes se perderán al cerrar la aplicación.
kept-podcasts = Su lista de pódcasts se guarda en { $path }.
kept-podcasts-nowhere = Su lista de pódcasts se perderá al cerrar la aplicación.
kept-log = El registro de depuración es { $path }.
kept-record = El historial de descargas, que cuenta lo que se descargó cada vez y nombra lo que falló, es { $path }.

updates-heading = Actualizaciones
updates-version = Esta es la versión { $current }.
updates-version-newer = Esta es la versión { $current }. La versión { $newer } está disponible.
updates-link = Descargar la versión { $newer } desde GitHub
updates-label = Buscar actualizaciones al iniciar la aplicación
updates-yes = Sí, preguntar a GitHub el número de la última versión al iniciar la aplicación
updates-no = No, buscar solo cuando pulse el botón
updates-check = Buscar actualizaciones ahora
updates-checking = Buscando actualizaciones.
updates-already-checking = Ya se están buscando actualizaciones.
updates-latest = Tiene la última versión, { $current }.
updates-failed = No se han podido buscar actualizaciones. { $reason }
updates-title = Actualización disponible
updates-question =
    La versión { $newer } de { $app } está disponible. Usted tiene la { $current }.

    ¿Abrir la página de descarga en su navegador web?
updates-opening = Abriendo la página de descarga de la versión { $newer } en su navegador web.
updates-available = La versión { $newer } de { $app } está disponible. Usted tiene la { $current }. La sección Actualizaciones de la pestaña Ajustes tiene un enlace para descargarla.

## The Playback tab

playback-no-podcasts = Todavía no hay pódcasts. Elija un archivo OPML en la pestaña General para añadir los pódcasts que contiene.
playback-podcast = Pódcast
playback-episode = Episodio, del más reciente al más antiguo
playback-no-episodes = No se ha descargado ningún episodio de este pódcast.
playback-count =
    { $episodes ->
        [0] Ningún episodio de { $podcast } descargado.
        [one] { $episodes } episodio de { $podcast } descargado.
       *[other] { $episodes } episodios de { $podcast } descargados.
    }
play = Reproducir
playback-back = Retroceder { $seconds } segundos
playback-forward = Avanzar { $seconds } segundos
now-playing =
    { $paused ->
        [yes] En pausa
       *[no] Reproduciendo
    }: { $episode }, { $position }.
now-playing-of =
    { $paused ->
        [yes] En pausa
       *[no] Reproduciendo
    }: { $episode }, { $position } de { $total }.
now-playing-nothing = No se está reproduciendo nada.
playback-playing = Reproduciendo { $episode }.
playback-already-playing = { $episode } ya se está reproduciendo.
playback-paused = En pausa en { $position }.
playback-already-paused = Ya está en pausa. Pulse Reproducir para continuar.
playback-stopped = Se ha detenido { $episode }.
playback-finished = Ha terminado { $episode }.
playback-moved-back = Atrás hasta { $position }.
playback-moved-forward = Adelante hasta { $position }.
playback-nothing = No se está reproduciendo nada. Elija primero un episodio y pulse Reproducir.
playback-no-episode = No hay ningún episodio para reproducir. Descargue primero alguno en la pestaña General.
playback-device-lost = En pausa, porque el dispositivo de salida de audio ha dejado de funcionar. Pulse Reproducir para continuar.
playback-failed = No se ha podido reproducir { $episode }. { $reason }
playback-not-moved = No ha sido posible moverse desde { $position }. { $reason }

## The keyboard shortcuts, which F1 shows

shortcuts-heading = Atajos de teclado
shortcuts-label = Atajos de teclado, uno en cada línea
shortcuts-close = Cerrar los atajos de teclado
shortcuts-line = { $keys }: { $action }
shortcut-move-keys = Tab, Mayús+Tab
shortcut-move = Moverse entre los controles
shortcut-press-keys = Espacio, Intro
shortcut-press = Activar el control que tiene el foco
shortcut-tabs = Ir a General, Pódcasts, Ajustes o Reproducción
shortcut-open = Elegir un archivo OPML
shortcut-download = Descargar todos los episodios
shortcut-pause = Pausar o reanudar la descarga
shortcut-stop = Detener la descarga, tras confirmarlo; cerrar una lista desplegable o los atajos de teclado
shortcut-shortcuts = Mostrar u ocultar los atajos de teclado
shortcut-repeat = Repetir el mensaje de estado
shortcut-choice-keys = Arriba, Abajo, Inicio, Fin o una letra
shortcut-choice = Cambiar la opción de una lista desplegable
shortcut-dropdown-keys = Alt+Abajo (Opción+Abajo en un Mac)
shortcut-dropdown = Abrir una lista desplegable; Alt+Arriba la cierra
shortcut-zoom = Ampliar o reducir todo, o restablecer el tamaño

## What went wrong

error-path-not-made = no se ha podido crear { $path }
error-path-not-opened = no se ha podido abrir { $path }
error-path-not-read = no se ha podido leer { $path }
error-path-not-saved = no se ha podido guardar { $path }
error-path-not-used = no se ha podido usar { $path }
error-path-not-written = no se ha podido escribir { $path }
error-path-damaged = { $path } está dañado

error-opml-too-large = { $path } es demasiado grande para ser un archivo OPML
error-opml-empty = { $path } no contiene ningún canal de pódcast
error-opml-invalid = este no es un archivo OPML válido
error-not-opml = este no es un archivo OPML

error-feed-address = la dirección del canal no es una dirección web
error-feed-download = no se ha podido descargar el canal
error-feed-invalid = el canal no es XML válido
error-feed-not-podcast = la dirección no lleva a un canal de pódcast
error-feed-slow = el canal ha tardado más de 10 minutos en descargarse
error-feed-crashed = algo ha fallado al leer el canal

error-episode-address = la dirección del episodio no es una dirección web
error-episode-not-sent = el servidor no ha enviado el episodio
error-server-silent = el servidor no ha respondido
error-server-stopped = el servidor ha dejado de enviar el episodio
error-cut-off = la descarga se ha interrumpido
error-disk = no se ha podido escribir el archivo; quizá el disco esté lleno
error-file-not-written = no se ha podido escribir el archivo
error-empty-file = el servidor ha enviado un archivo vacío
error-web-page = el servidor ha enviado una página web en lugar del episodio

error-newer-library = se creó con una versión más reciente de la aplicación
error-records-unread = no se ha podido leer el registro de episodios descargados
error-records-unsaved = no se ha podido guardar el registro de episodios descargados

error-no-audio-device = no hay ningún dispositivo de salida de audio disponible
error-cant-play = el archivo está dañado o es de un tipo que esta aplicación no puede reproducir
error-file-not-opened = no se ha podido abrir el archivo
error-place-not-found = no se ha podido encontrar ese punto del archivo
error-past-end = eso está después del final

error-crashed = algo ha fallado; el registro de depuración tiene los detalles
error-github-unreached = no se ha podido conectar con GitHub. Compruebe su conexión a Internet
error-github-no-release = todavía no se ha publicado ninguna versión en GitHub
error-github-busy = GitHub ha recibido demasiadas solicitudes desde esta red. Inténtelo de nuevo más tarde
error-github-refused = GitHub ha rechazado la solicitud (error HTTP { $status })
error-github-reply = GitHub ha enviado una respuesta que no se ha podido entender
error-github-version = la última versión en GitHub tiene un número que esta aplicación no entiende
