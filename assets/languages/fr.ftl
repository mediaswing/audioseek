# Les textes de l'application en français. Voir en.ftl pour les explications,
# et le README pour ajouter une langue.

## The tabs

tabs = Onglets
tab-general = Général
tab-podcasts = Podcasts
tab-settings = Paramètres
tab-playback = Lecture

## The status bar

ready = Prêt.
something-went-wrong = Un problème est survenu
settings-unreadable = Vos paramètres n’ont pas pu être lus, les valeurs par défaut sont donc utilisées : { $error }.
settings-copied = Une copie du fichier endommagé est conservée dans { $path }.
settings-unsaved = Vos paramètres n’ont pas pu être enregistrés, ce choix ne sera donc pas conservé la prochaine fois : { $error }.
log-unstarted = Le journal de débogage n’a pas pu être démarré : { $error }.
library-unopened = Votre liste de podcasts n’a pas pu être ouverte, ses modifications ne seront donc pas conservées après la fermeture de l’application : { $error }.
library-unreadable = Votre liste de podcasts n’a pas pu être lue : { $error }.

## The buttons of dialog boxes

dialog-yes = Oui
dialog-no = Non
dialog-ok = OK

## The General tab

opml-label = Fichier OPML de flux de podcasts. Saisissez son chemin et appuyez sur Entrée, ou utilisez le bouton pour le choisir.
opml-choose = Choisir un fichier OPML
opml-dialog = Choisissez un fichier OPML de flux de podcasts
opml-kind = Fichiers OPML
opml-path-missing = Saisissez d’abord le chemin d’un fichier OPML.
opml-busy = Des podcasts sont en cours de téléchargement. Arrêtez d’abord, puis choisissez un autre fichier OPML.
opml-nothing-new =
    { $name } contient { $listed ->
        [one] { $listed } podcast, déjà présent
       *[other] { $listed } podcasts, déjà présents
    } dans vos podcasts.
opml-all-new =
    { $name } contient { $listed ->
        [one] { $listed } podcast, maintenant ajouté
       *[other] { $listed } podcasts, maintenant ajoutés
    } à vos podcasts. Appuyez sur Tout télécharger pour télécharger ceux qui sont cochés.
opml-some-new =
    { $name } contient { $listed ->
        [one] { $listed } podcast
       *[other] { $listed } podcasts
    }, dont { $new ->
        [one] { $new } nouveau, maintenant ajouté
       *[other] { $new } nouveaux, maintenant ajoutés
    } à vos podcasts. Appuyez sur Tout télécharger pour télécharger ceux qui sont cochés.

folder-label = Dossier où télécharger les épisodes. Chaque podcast y a son propre dossier. Saisissez son chemin et appuyez sur Entrée, ou utilisez le bouton pour le choisir.
folder-choose = Choisir un dossier
folder-dialog = Choisissez le dossier où télécharger les épisodes
folder-path-missing = Saisissez d’abord le chemin d’un dossier.
folder-busy = Des podcasts sont en cours de téléchargement. Arrêtez d’abord, puis choisissez un autre dossier.
folder-missing = Choisissez d’abord le dossier où télécharger les épisodes.
folder-set = Les épisodes seront téléchargés dans { $folder }.
folder-not-made = Le dossier { $folder } n’a pas pu être créé : { $error }.
folder-unsaved = { $problem } Appuyez à nouveau sur Tout télécharger pour télécharger quand même dans { $folder }.

download-all = Tout télécharger
pause = Pause
resume = Reprendre
stop = Arrêter

progress = Progression
progress-paused = En pause
progress-starting = Démarrage
progress-finished = Terminé
progress-idle = Aucune activité

podcasts-to-download = Podcasts à télécharger
podcasts-none = Aucun pour l’instant. Choisissez un fichier OPML pour ajouter les podcasts qu’il contient.
podcast-tick-unsaved = Cette modification n’a pas pu être enregistrée : { $error }.

## Downloading

downloads-already-going = Des podcasts sont déjà en cours de téléchargement.
downloads-no-opml = Choisissez d’abord un fichier OPML de flux de podcasts.
downloads-none-ticked = Aucun podcast n’est coché. Cochez d’abord ceux à télécharger.
downloads-reading-feeds =
    Lecture { $podcasts ->
        [one] du flux de { $podcasts } podcast
       *[other] des flux de { $podcasts } podcasts
    } pour voir ce qu’il y a à télécharger.
downloads-started =
    Téléchargement de { $episodes ->
        [one] { $episodes } épisode
       *[other] { $episodes } épisodes
    } dans { $folder }. Appuyez sur Échap pour arrêter.
downloads-none-going = Aucun téléchargement en cours.
downloads-paused = En pause.
downloads-resumed = Téléchargement repris.
downloads-stopping = Arrêt en cours.
downloads-still-going = Le téléchargement continue.

confirm-stop-title = Arrêter le téléchargement ?
confirm-stop = Voulez-vous arrêter le téléchargement des podcasts ?

reading-feed = Lecture du flux de { $podcast }.
progress-reading-feed = Lecture du flux { $number } sur { $total }
measuring-speed = Mesure de la vitesse de votre connexion.
progress-measuring-speed = Mesure de la vitesse de votre connexion
downloading-file = Téléchargement de { $file } depuis { $podcast }.
progress-episode = Podcast { $podcast } sur { $podcasts }, épisode { $episode } sur { $episodes }
progress-episode-percent = Podcast { $podcast } sur { $podcasts }, épisode { $episode } sur { $episodes } : { $percent } %

estimate-title = Télécharger les podcasts ?
estimate-episodes =
    Il y a { $episodes ->
        [one] { $episodes } épisode
       *[other] { $episodes } épisodes
    } à télécharger{ $skipped ->
        [0] { "" }
        [one] , en plus de { $skipped } déjà téléchargé
       *[other] , en plus de { $skipped } déjà téléchargés
    }, soit { $exact ->
        [no] environ { $size }
       *[yes] { $size }
    } au total.
estimate-feeds =
    { $feeds ->
        [one] { $feeds } flux n’a pas pu être lu, ses épisodes ne sont donc pas comptés.
       *[other] { $feeds } flux n’ont pas pu être lus, leurs épisodes ne sont donc pas comptés.
    }
estimate-time = À la vitesse actuelle de votre connexion, cela devrait prendre { $time }.
estimate-time-unknown = La vitesse de votre connexion n’a pas pu être mesurée, la durée du téléchargement est donc inconnue.
estimate-question = Voulez-vous commencer le téléchargement ?

date = { $day }/{ $month }/{ $year }

decimal-separator = ,
size-gigabytes = { $size } Go
size-megabytes = { $size } Mo
size-small = moins de 1 Mo

time-under-a-minute = moins d’une minute
time-minutes =
    { $minutes ->
        [one] environ { $minutes } minute
       *[other] environ { $minutes } minutes
    }
time-hours =
    environ { $hours ->
        [one] { $hours } heure
       *[other] { $hours } heures
    }{ $quarters ->
       *[0] { "" }
        [1] { " " }et quart
        [2] { " " }et demie
        [3] { " " }trois quarts
    }
time-days =
    { $days ->
        [one] environ { $days } jour
       *[other] environ { $days } jours
    }

summary =
    { $stopped ->
        [yes] Arrêté
       *[no] Terminé
    }. { $downloaded ->
        [one] { $downloaded } épisode téléchargé
       *[other] { $downloaded } épisodes téléchargés
    }, { $skipped ->
        [one] { $skipped } déjà téléchargé
       *[other] { $skipped } déjà téléchargés
    }{ $failed ->
        [0] { "" }
        [one] , { $failed } n’a pas pu être téléchargé
       *[other] , { $failed } n’ont pas pu être téléchargés
    }{ $feeds ->
        [0] { "" }
        [one] , et { $feeds } flux n’a pas pu être lu
       *[other] , et { $feeds } flux n’ont pas pu être lus
    }.
summary-see-record = Le registre des téléchargements, indiqué dans l’onglet Paramètres, précise lesquels.
summary-see-log = Le journal de débogage, indiqué dans l’onglet Paramètres, précise lesquels.
summary-record-unwritten = Le registre des téléchargements n’a pas pu être écrit : { $error }.
nothing-downloaded = Rien n’a été téléchargé.
nothing-downloaded-feeds =
    Rien n’a été téléchargé. { $feeds ->
        [one] { $feeds } flux n’a pas pu être lu
       *[other] { $feeds } flux n’ont pas pu être lus
    }. Le journal de débogage, indiqué dans l’onglet Paramètres, précise lesquels.
finished-title = Téléchargements terminés
finished-title-problems = Téléchargements terminés, avec des problèmes
finished-title-stopped = Téléchargements arrêtés

record-run =
    { $time } { $stopped ->
        [yes] Arrêté
       *[no] Terminé
    } : téléchargés : { $downloaded }, échecs : { $failed }, déjà téléchargés : { $skipped }, flux illisibles : { $feeds }
failed-feed = { $podcast } : le flux n’a pas pu être lu. { $reason }
failed-podcast = { $podcast } : rien n’a été téléchargé. { $reason }
failed-folder = { $podcast } : le dossier { $folder } n’a pas pu être créé : { $error }.
failed-episode = { $podcast } : { $file } ({ $title }) n’a pas pu être téléchargé. { $reason }
failed-outright = Un problème est survenu pendant le téléchargement.

## The Podcasts tab

podcasts-none-general = Aucun pour l’instant. Choisissez un fichier OPML dans l’onglet Général pour ajouter les podcasts qu’il contient.
podcasts-count =
    { $podcasts ->
        [one] { $podcasts } podcast
       *[other] { $podcasts } podcasts, dans l’ordre de leur ajout
    }. Supprimer un podcast laisse en place les épisodes déjà téléchargés.
podcasts-table = Vos podcasts
podcasts-column-podcast = Podcast
podcasts-column-remove = Supprimer
podcast-remove = Supprimer
podcast-remove-name = Supprimer { $podcast }
podcast-remove-title = Supprimer le podcast ?
podcast-remove-question = Supprimer { $podcast } de vos podcasts ? Les épisodes déjà téléchargés restent dans son dossier, { $folder }.
podcast-kept = { $podcast } est toujours dans vos podcasts.
podcast-removed = { $podcast } a été supprimé. Les épisodes déjà téléchargés sont toujours dans son dossier.
podcast-not-removed = { $podcast } n’a pas pu être supprimé : { $error }.
podcasts-column-options = Options
podcast-options = Options
podcast-since = { $podcast } (à partir du { $date })
menu-episodes = Choisir les épisodes à télécharger
menu-since = Télécharger seulement à partir d’une date
options-heading = Options de { $podcast }
options-back = Retour à vos podcasts
since-heading = Télécharger seulement à partir d’une date
since-label = Tout télécharger ignore les épisodes publiés avant cette date. Saisissez le jour, le mois et l’année, par exemple 05/03/2024, et appuyez sur Entrée, ou laissez ce champ vide pour tous les épisodes.
since-save = Enregistrer la date
since-not-a-date = Ce n’est pas une date. Saisissez le jour, le mois et l’année, par exemple 05/03/2024.
since-set = Tout télécharger ignorera les épisodes de { $podcast } publiés avant le { $date }.
since-cleared = Tout télécharger téléchargera tous les épisodes de { $podcast }.
episodes-heading = Choisir des épisodes
episodes-loading = Lecture du flux pour lister les épisodes.
episodes-none = Le flux ne contient aucun épisode.
episodes-not-listed = Les épisodes n’ont pas pu être listés. { $reason }
episodes-retry = Réessayer
episodes-listed =
    { $episodes ->
        [one] { $episodes } épisode listé
       *[other] { $episodes } épisodes listés
    }, dont { $downloaded } déjà téléchargés.
episodes-intro = Cochez les épisodes voulus, les plus récents en premier. Ils sont téléchargés une seule fois, quelle que soit la date ci-dessus et que le podcast soit coché ou non dans l’onglet Général.
episodes-download = Télécharger les épisodes cochés
episodes-tick-all = Tout cocher
episodes-untick-all = Tout décocher
episodes-ticked = { $ticked } sur { $episodes } cochés.
episodes-none-ticked = Aucun épisode n’est coché. Cochez d’abord ceux à télécharger.
episode-there = { $episode } : déjà téléchargé
episode-untitled = Épisode sans titre
episodes-more =
    { $episodes ->
        [one] Afficher { $episodes } épisode de plus
       *[other] Afficher { $episodes } épisodes de plus
    }

## The Settings tab

language-heading = Langue
language-label = Langue de l’application
language-computer = Celle de cet ordinateur : { $language }
language-changed = L’application est maintenant en français.

appearance-heading = Apparence et sons
appearance-label = Couleurs et texte
appearance-standard = Standard : couleurs claires, texte de graisse moyenne
appearance-high-contrast = Contraste élevé : blanc et jaune sur noir, texte en gras
appearance-changed-standard = L’apparence Standard est utilisée.
appearance-changed-high-contrast = L’apparence Contraste élevé est utilisée.
sounds-label = Émettre un son en cas de réussite, d’échec ou de question
sounds-on = Les sons sont activés.
sounds-off = Les sons sont désactivés.

naming-heading = Fichiers des épisodes
naming-label = Nommer les épisodes par
naming-date-time = Date et heure : 05-03-24-14-30.mp3
naming-date-title = Date et titre : 2024-03-05 - Titre de l’épisode.mp3
naming-title = Titre : Titre de l’épisode.mp3
naming-changed =
    Les épisodes seront nommés par { $scheme ->
       *[date-time] date et heure
        [date-title] date et titre
        [title] titre
    }{ $downloading ->
        [yes] , à partir du prochain téléchargement
       *[no] { "" }
    }.
naming-note = Les épisodes déjà téléchargés seront renommés en conséquence la prochaine fois que vous appuierez sur Tout télécharger.

kept-heading = Emplacement des données
kept-settings = Les paramètres sont conservés dans { $path }.
kept-settings-nowhere = Les paramètres ne seront pas conservés après la fermeture de l’application.
kept-podcasts = Votre liste de podcasts est conservée dans { $path }.
kept-podcasts-nowhere = Votre liste de podcasts ne sera pas conservée après la fermeture de l’application.
kept-log = Le journal de débogage est { $path }.
kept-record = Le registre des téléchargements, qui compte ce que chaque session a téléchargé et nomme les échecs, est { $path }.

updates-heading = Mises à jour
updates-version = Vous utilisez la version { $current }.
updates-version-newer = Vous utilisez la version { $current }. La version { $newer } est disponible.
updates-link = Télécharger la version { $newer } depuis GitHub
updates-label = Rechercher les mises à jour au démarrage de l’application
updates-yes = Oui, demander à GitHub le numéro de la dernière version au démarrage de l’application
updates-no = Non, rechercher seulement quand j’appuie sur le bouton
updates-check = Rechercher maintenant
updates-checking = Recherche de mises à jour.
updates-already-checking = La recherche de mises à jour est déjà en cours.
updates-latest = Vous avez la dernière version, { $current }.
updates-failed = Impossible de rechercher les mises à jour. { $reason }
updates-title = Mise à jour disponible
updates-question =
    La version { $newer } de { $app } est disponible. Vous avez la version { $current }.

    Ouvrir la page de téléchargement dans votre navigateur web ?
updates-opening = Ouverture de la page de téléchargement de la version { $newer } dans votre navigateur web.
updates-available = La version { $newer } de { $app } est disponible. Vous avez la version { $current }. La section Mises à jour de l’onglet Paramètres contient un lien pour la télécharger.

## The Playback tab

playback-no-podcasts = Aucun podcast pour l’instant. Choisissez un fichier OPML dans l’onglet Général pour ajouter les podcasts qu’il contient.
playback-podcast = Podcast
playback-episode = Épisode, du plus récent au plus ancien
playback-no-episodes = Aucun épisode de ce podcast n’a été téléchargé.
playback-count =
    { $episodes ->
        [0] Aucun épisode de { $podcast } téléchargé.
        [one] { $episodes } épisode de { $podcast } téléchargé.
       *[other] { $episodes } épisodes de { $podcast } téléchargés.
    }
play = Lire
playback-back = Reculer de { $seconds } secondes
playback-forward = Avancer de { $seconds } secondes
now-playing =
    { $paused ->
        [yes] En pause
       *[no] En cours de lecture
    } : { $episode }, { $position }.
now-playing-of =
    { $paused ->
        [yes] En pause
       *[no] En cours de lecture
    } : { $episode }, { $position } sur { $total }.
now-playing-nothing = Aucune lecture en cours.
playback-playing = Lecture de { $episode }.
playback-already-playing = { $episode } est déjà en cours de lecture.
playback-paused = En pause à { $position }.
playback-already-paused = Déjà en pause. Appuyez sur Lire pour continuer.
playback-stopped = Lecture de { $episode } arrêtée.
playback-finished = Lecture de { $episode } terminée.
playback-moved-back = Retour à { $position }.
playback-moved-forward = Avance à { $position }.
playback-nothing = Aucune lecture en cours. Choisissez d’abord un épisode et appuyez sur Lire.
playback-no-episode = Il n’y a aucun épisode à lire. Téléchargez-en d’abord dans l’onglet Général.
playback-device-lost = En pause, car le périphérique de sortie audio a cessé de fonctionner. Appuyez sur Lire pour continuer.
playback-failed = { $episode } n’a pas pu être lu. { $reason }
playback-not-moved = Impossible de se déplacer depuis { $position }. { $reason }

## The keyboard shortcuts, which F1 shows

shortcuts-heading = Raccourcis clavier
shortcuts-label = Raccourcis clavier, un par ligne
shortcuts-close = Fermer les raccourcis clavier
shortcuts-line = { $keys } : { $action }
shortcut-move-keys = Tab, Maj+Tab
shortcut-move = Passer d’un élément à l’autre
shortcut-press-keys = Espace, Entrée
shortcut-press = Activer l’élément sélectionné
shortcut-tabs = Aller à Général, Podcasts, Paramètres ou Lecture
shortcut-open = Choisir un fichier OPML
shortcut-download = Télécharger tous les épisodes
shortcut-pause = Suspendre ou reprendre le téléchargement
shortcut-stop = Arrêter le téléchargement, après confirmation ; fermer une liste déroulante ou les raccourcis clavier
shortcut-shortcuts = Afficher ou masquer les raccourcis clavier
shortcut-repeat = Répéter le message d’état
shortcut-choice-keys = Haut, Bas, Début, Fin ou une lettre
shortcut-choice = Changer le choix dans une liste déroulante
shortcut-dropdown-keys = Alt+Bas (Option+Bas sur Mac)
shortcut-dropdown = Ouvrir une liste déroulante ; Alt+Haut la ferme
shortcut-zoom = Tout agrandir ou réduire, ou rétablir la taille

## What went wrong

error-path-not-made = { $path } n’a pas pu être créé
error-path-not-opened = { $path } n’a pas pu être ouvert
error-path-not-read = { $path } n’a pas pu être lu
error-path-not-saved = { $path } n’a pas pu être enregistré
error-path-not-used = { $path } n’a pas pu être utilisé
error-path-not-written = { $path } n’a pas pu être écrit
error-path-damaged = { $path } est endommagé

error-opml-too-large = { $path } est trop volumineux pour être un fichier OPML
error-opml-empty = { $path } ne contient aucun flux de podcast
error-opml-invalid = ce n’est pas un fichier OPML valide
error-not-opml = ce n’est pas un fichier OPML

error-feed-address = l’adresse du flux n’est pas une adresse web
error-feed-download = le flux n’a pas pu être téléchargé
error-feed-invalid = le flux n’est pas du XML valide
error-feed-not-podcast = l’adresse ne mène pas à un flux de podcast
error-feed-slow = le téléchargement du flux a pris plus de 10 minutes
error-feed-crashed = un problème est survenu à la lecture du flux

error-episode-address = l’adresse de l’épisode n’est pas une adresse web
error-episode-not-sent = le serveur n’a pas envoyé l’épisode
error-server-silent = le serveur n’a pas répondu
error-server-stopped = le serveur a cessé d’envoyer l’épisode
error-cut-off = le téléchargement a été interrompu
error-disk = le fichier n’a pas pu être écrit ; le disque est-il plein ?
error-file-not-written = le fichier n’a pas pu être écrit
error-empty-file = le serveur a envoyé un fichier vide
error-web-page = le serveur a envoyé une page web au lieu de l’épisode

error-newer-library = elle a été créée par une version plus récente de l’application
error-records-unread = le registre des épisodes téléchargés n’a pas pu être lu
error-records-unsaved = le registre des épisodes téléchargés n’a pas pu être enregistré

error-no-audio-device = aucun périphérique de sortie audio n’est disponible
error-cant-play = le fichier est endommagé, ou d’un type que cette application ne peut pas lire
error-file-not-opened = le fichier n’a pas pu être ouvert
error-place-not-found = cet endroit du fichier n’a pas pu être trouvé
error-past-end = c’est après la fin

error-crashed = un problème est survenu ; le journal de débogage donne les détails
error-github-unreached = GitHub n’a pas pu être joint. Vérifiez votre connexion Internet
error-github-no-release = aucune version n’a encore été publiée sur GitHub
error-github-busy = GitHub a reçu trop de demandes depuis ce réseau. Réessayez plus tard
error-github-refused = GitHub a refusé la demande (erreur HTTP { $status })
error-github-reply = GitHub a envoyé une réponse incompréhensible
error-github-version = la dernière version sur GitHub a un numéro que cette application ne comprend pas
