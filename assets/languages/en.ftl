# The words the app shows, in English. Every other language's file has the same
# messages, in the same format: Fluent, https://projectfluent.org/fluent/guide/
# The README says how to add a language.
#
# { $name } is filled in by the app. A message can put these in any order, and
# can choose its words by them, as those with [one] and *[other] do for numbers.
# Leave the names before each = as they are, and keep each message's { $names }.

## The tabs

tabs = Tabs
tab-general = General
tab-podcasts = Podcasts
tab-settings = Settings
tab-playback = Playback

## The status bar

ready = Ready.
something-went-wrong = Something went wrong
# Problems when the app starts. $error is what went wrong, without a full stop.
settings-unreadable = Your settings could not be read, so the defaults are in use: { $error }.
settings-copied = A copy of the damaged file is kept in { $path }.
settings-unsaved = Your settings could not be saved, so this won't be remembered next time: { $error }.
log-unstarted = The debug log could not be started: { $error }.
library-unopened = Your list of podcasts could not be opened, so changes to it won't be kept after the app closes: { $error }.
library-unreadable = Your list of podcasts could not be read: { $error }.

## The buttons of dialog boxes

# On Windows the buttons are in the language of the computer instead.
dialog-yes = Yes
dialog-no = No
dialog-ok = OK

## The General tab

opml-label = OPML file of podcast feeds. Type its path and press Enter, or use the button to choose it.
opml-choose = Choose an OPML file
opml-dialog = Choose an OPML file of podcast feeds
opml-kind = OPML files
opml-path-missing = Type the path of an OPML file first.
opml-busy = Podcasts are being downloaded. Stop first, then choose another OPML file.
# $name is the file's name.
opml-nothing-new =
    { $name } lists { $listed ->
        [one] { $listed } podcast
       *[other] { $listed } podcasts
    }, already in your podcasts.
opml-all-new =
    { $name } lists { $listed ->
        [one] { $listed } podcast
       *[other] { $listed } podcasts
    }, now added to your podcasts. Press Download All to download the ticked ones.
opml-some-new =
    { $name } lists { $listed ->
        [one] { $listed } podcast
       *[other] { $listed } podcasts
    }, { $new } of them new, now added to your podcasts. Press Download All to download the ticked ones.

folder-label = Folder to download episodes into. Each podcast gets a folder of its own inside it. Type its path and press Enter, or use the button to choose it.
folder-choose = Choose a folder
folder-dialog = Choose the folder to download episodes into
folder-path-missing = Type the path of a folder first.
folder-busy = Podcasts are being downloaded. Stop first, then choose another folder.
folder-missing = Choose the folder to download episodes into first.
folder-set = Episodes will be downloaded into { $folder }.
folder-not-made = The folder { $folder } could not be made: { $error }.
# $problem is the message settings-unsaved.
folder-unsaved = { $problem } Press Download All again to download into { $folder } anyway.

# Other messages call this button by name.
download-all = Download All
pause = Pause
resume = Resume
stop = Stop

progress = Progress
progress-paused = Paused
progress-starting = Starting
progress-finished = Finished
progress-idle = Nothing is happening

podcasts-to-download = Podcasts to Download
podcasts-none = None yet. Choose an OPML file to add the podcasts in it.
podcast-tick-unsaved = That change could not be saved: { $error }.

## Downloading

downloads-already-going = Podcasts are already being downloaded.
downloads-no-opml = Choose an OPML file of podcast feeds first.
downloads-none-ticked = No podcasts are ticked. Tick the ones to download first.
downloads-reading-feeds =
    Reading the feeds of { $podcasts ->
        [one] { $podcasts } podcast
       *[other] { $podcasts } podcasts
    } to see what there is to download.
downloads-started =
    Downloading { $episodes ->
        [one] { $episodes } episode
       *[other] { $episodes } episodes
    } into { $folder }. Press Escape to stop.
downloads-none-going = Nothing is being downloaded.
downloads-paused = Paused.
downloads-resumed = Resumed.
downloads-stopping = Stopping.
downloads-still-going = Still downloading.

confirm-stop-title = Stop downloading?
confirm-stop = Do you want to stop downloading podcasts?

reading-feed = Reading the feed for { $podcast }.
progress-reading-feed = Reading feed { $number } of { $total }
measuring-speed = Measuring the speed of your connection.
progress-measuring-speed = Measuring the speed of your connection
downloading-file = Downloading { $file } from { $podcast }.
progress-episode = Podcast { $podcast } of { $podcasts }, episode { $episode } of { $episodes }
progress-episode-percent = Podcast { $podcast } of { $podcasts }, episode { $episode } of { $episodes }: { $percent }%

# The box that asks before downloading. It has estimate-episodes, then
# estimate-feeds if any feeds failed, then estimate-time or
# estimate-time-unknown, then estimate-question.
estimate-title = Download podcasts?
# $size is one of the sizes below. $exact is "no" if it is partly a guess.
estimate-episodes =
    There { $episodes ->
        [one] is { $episodes } episode
       *[other] are { $episodes } episodes
    } to download{ $skipped ->
        [0] { "" }
       *[other] , besides { $skipped } already downloaded
    }, { $exact ->
        [no] roughly { $size }
       *[yes] { $size }
    } in all.
estimate-feeds =
    { $feeds ->
        [one] { $feeds } feed could not be read, so its episodes aren't counted.
       *[other] { $feeds } feeds could not be read, so their episodes aren't counted.
    }
# $time is one of the lengths of time below.
estimate-time = At the speed your connection has now, this is likely to take { $time }.
estimate-time-unknown = The speed of your connection couldn't be measured, so how long it will take isn't known.
estimate-question = Do you want to start downloading?

# A date. $day and $month have two digits and $year four. Dates typed in are read in
# the order day, month, year.
date = { $day }/{ $month }/{ $year }

# Between a number's units and tenths, as in 2.3 GB.
decimal-separator = { "." }
size-gigabytes = { $size } GB
size-megabytes = { $size } MB
size-small = less than 1 MB

time-under-a-minute = less than a minute
time-minutes =
    { $minutes ->
        [one] about { $minutes } minute
       *[other] about { $minutes } minutes
    }
# $quarters is how many quarters of an hour there are as well: 0, 1, 2 or 3.
time-hours =
    about { $hours ->
        [one] { $hours } hour
       *[other] { $hours } hours
    }{ $quarters ->
       *[0] { "" }
        [1] { " " }and a quarter
        [2] { " " }and a half
        [3] { " " }and three quarters
    }
time-days =
    { $days ->
        [one] about { $days } day
       *[other] about { $days } days
    }

# How the downloads went. $stopped is "yes" or "no".
summary =
    { $stopped ->
        [yes] Stopped
       *[no] Finished
    }. Downloaded { $downloaded ->
        [one] { $downloaded } episode
       *[other] { $downloaded } episodes
    }, { $skipped } already downloaded{ $failed ->
        [0] { "" }
       *[other] , { $failed } could not be downloaded
    }{ $feeds ->
        [0] { "" }
        [one] , and { $feeds } feed could not be read
       *[other] , and { $feeds } feeds could not be read
    }.
summary-see-record = The download record, named on the Settings tab, says which.
summary-see-log = The debug log, named on the Settings tab, says which.
summary-record-unwritten = The download record could not be written: { $error }.
nothing-downloaded = Nothing was downloaded.
nothing-downloaded-feeds =
    Nothing was downloaded. { $feeds ->
        [one] { $feeds } feed
       *[other] { $feeds } feeds
    } could not be read. The debug log, named on the Settings tab, says which.
finished-title = Downloads finished
finished-title-problems = Downloads finished, with problems
finished-title-stopped = Downloads stopped

# The download record, output.log. $time is a date and time in UTC.
record-run =
    { $time } { $stopped ->
        [yes] Stopped
       *[no] Finished
    }: { $downloaded } downloaded, { $failed } failed, { $skipped } already downloaded, { $feeds ->
        [one] { $feeds } feed
       *[other] { $feeds } feeds
    } could not be read
# $reason, here and below, is a whole sentence saying what went wrong.
failed-feed = { $podcast }: the feed could not be read. { $reason }
failed-podcast = { $podcast }: nothing was downloaded. { $reason }
failed-folder = { $podcast }: the folder { $folder } could not be made: { $error }.
failed-episode = { $podcast }: { $file } ({ $title }) could not be downloaded. { $reason }
failed-outright = Something went wrong while downloading.

## The Podcasts tab

podcasts-none-general = None yet. Choose an OPML file on the General tab to add the podcasts in it.
podcasts-count =
    { $podcasts ->
        [one] { $podcasts } podcast
       *[other] { $podcasts } podcasts
    } in the order they were added. Removing one leaves the episodes already downloaded where they are.
podcasts-table = Your podcasts
podcasts-column-podcast = Podcast
podcasts-column-remove = Remove
podcast-remove = Remove
# What screen readers call the link podcast-remove.
podcast-remove-name = Remove { $podcast }
podcast-remove-title = Remove podcast?
podcast-remove-question = Remove { $podcast } from your podcasts? Episodes already downloaded stay in its folder, { $folder }.
podcast-kept = { $podcast } is still in your podcasts.
podcast-removed = Removed { $podcast }. Episodes already downloaded are still in its folder.
podcast-not-removed = { $podcast } could not be removed: { $error }.
podcasts-column-options = Options
podcast-options = Options
podcast-since = { $podcast } (from { $date })
# The menu that right-clicking a podcast's name brings up, along with podcast-remove.
menu-episodes = Choose episodes to download
menu-since = Only download from a date
# A podcast's options, and what screen readers call the link podcast-options.
options-heading = Options for { $podcast }
options-back = Back to your podcasts
since-heading = Only Download from a Date
# It calls the button download-all by name.
since-label = Download All leaves out episodes published before this date. Type the day, month and year, such as 05/03/2024, and press Enter, or leave it empty for every episode.
since-save = Save the date
since-not-a-date = That isn't a date. Type the day, month and year, such as 05/03/2024.
since-set = Download All will leave out episodes of { $podcast } published before { $date }.
since-cleared = Download All will download every episode of { $podcast }.
episodes-heading = Choose Episodes
episodes-loading = Reading the feed to list the episodes.
episodes-none = The feed has no episodes.
# $reason is a whole sentence.
episodes-not-listed = The episodes could not be listed. { $reason }
episodes-retry = Try again
episodes-listed =
    { $episodes ->
        [one] { $episodes } episode
       *[other] { $episodes } episodes
    } listed, { $downloaded } already downloaded.
episodes-intro = Tick the episodes you want, newest first. They are downloaded once, whatever the date above, and whether or not the podcast is ticked on the General tab.
episodes-download = Download ticked episodes
episodes-tick-all = Tick all
episodes-untick-all = Untick all
episodes-ticked = { $ticked } of { $episodes } ticked.
episodes-none-ticked = No episodes are ticked. Tick the ones to download first.
# $episode is an episode's title and date.
episode-there = { $episode }: already downloaded
episode-untitled = Untitled episode
episodes-more =
    { $episodes ->
        [one] Show { $episodes } more episode
       *[other] Show { $episodes } more episodes
    }

## The Settings tab

language-heading = Language
language-label = Language of the app
# $language is the computer's language, in that language, such as Français.
language-computer = Same as this computer: { $language }
language-changed = The app is now in English.

appearance-heading = Appearance and Sounds
appearance-label = Colours and text
appearance-standard = Standard: Light colours, medium-weight text
appearance-high-contrast = High Contrast: White and yellow on black, bold text
appearance-changed-standard = Using the Standard appearance.
appearance-changed-high-contrast = Using the High Contrast appearance.
sounds-label = Play sounds when something works, fails or asks a question
sounds-on = Sounds are on.
sounds-off = Sounds are off.

naming-heading = Episode Files
naming-label = Name episodes by
# The examples are files' names. Only the words "Episode title" in them change.
naming-date-time = Date and time: 05-03-24-14-30.mp3
naming-date-title = Date and title: 2024-03-05 - Episode title.mp3
naming-title = Title: Episode title.mp3
# $downloading is "yes" if downloads are going, which keep the old names.
naming-changed =
    Episodes will be named by { $scheme ->
       *[date-time] date and time
        [date-title] date and title
        [title] title
    }{ $downloading ->
        [yes] , from the next time you download
       *[no] { "" }
    }.
naming-note = Episodes already downloaded are renamed to match the next time you press Download All.

kept-heading = Where Things Are Kept
kept-settings = Settings are kept in { $path }.
kept-settings-nowhere = Settings won't be kept after the app closes.
kept-podcasts = Your list of podcasts is kept in { $path }.
kept-podcasts-nowhere = Your list of podcasts won't be kept after the app closes.
kept-log = The debug log is { $path }.
kept-record = The download record, counting what each run downloaded and naming what failed, is { $path }.

updates-heading = Updates
updates-version = This is version { $current }.
updates-version-newer = This is version { $current }. Version { $newer } is available.
updates-link = Download version { $newer } from GitHub
updates-label = Check for updates when the app starts
updates-yes = Yes, ask GitHub for the latest version number when the app starts
updates-no = No, only check when I press the button
updates-check = Check for updates now
updates-checking = Checking for updates.
updates-already-checking = Already checking for updates.
updates-latest = You have the latest version, { $current }.
# $reason is a whole sentence.
updates-failed = Could not check for updates. { $reason }
updates-title = Update available
# $app is the app's name.
updates-question =
    Version { $newer } of { $app } is available. You have { $current }.

    Open the download page in your web browser?
updates-opening = Opening the download page for version { $newer } in your web browser.
updates-available = Version { $newer } of { $app } is available. You have { $current }. The Updates section of the Settings tab has a link to download it.

## The Playback tab

playback-no-podcasts = No podcasts yet. Choose an OPML file on the General tab to add the podcasts in it.
playback-podcast = Podcast
playback-episode = Episode, newest first
playback-no-episodes = No episodes of this podcast have been downloaded.
playback-count =
    { $episodes ->
        [0] No episodes
        [one] { $episodes } episode
       *[other] { $episodes } episodes
    } of { $podcast } downloaded.
play = Play
playback-back = Back { $seconds } seconds
playback-forward = Forward { $seconds } seconds
# $episode is an episode's title, and $position and $total are times such as 1:05.
now-playing =
    { $paused ->
        [yes] Paused
       *[no] Playing
    }: { $episode }, { $position }.
now-playing-of =
    { $paused ->
        [yes] Paused
       *[no] Playing
    }: { $episode }, { $position } of { $total }.
now-playing-nothing = Nothing is playing.
playback-playing = Playing { $episode }.
playback-already-playing = { $episode } is already playing.
playback-paused = Paused at { $position }.
playback-already-paused = Already paused. Press Play to carry on.
playback-stopped = Stopped { $episode }.
playback-finished = Finished playing { $episode }.
playback-moved-back = Back to { $position }.
playback-moved-forward = Forward to { $position }.
playback-nothing = Nothing is playing. Choose an episode and press Play first.
playback-no-episode = There is no episode to play. Download some on the General tab first.
playback-device-lost = Paused, because the audio output device stopped working. Press Play to carry on.
# $reason is a whole sentence.
playback-failed = { $episode } could not be played. { $reason }
playback-not-moved = Could not move from { $position }. { $reason }

## The keyboard shortcuts, which F1 shows

shortcuts-heading = Keyboard Shortcuts
shortcuts-label = Keyboard shortcuts, one on each line
shortcuts-close = Close keyboard shortcuts
shortcuts-line = { $keys }: { $action }
shortcut-move-keys = Tab, Shift+Tab
shortcut-move = Move between controls
shortcut-press-keys = Space, Enter
shortcut-press = Press the control with the focus
shortcut-tabs = Go to General, Podcasts, Settings or Playback
shortcut-open = Choose an OPML file
shortcut-download = Download every episode
shortcut-pause = Pause or resume downloading
shortcut-stop = Stop downloading, after asking; close a dropdown list or the keyboard shortcuts
shortcut-shortcuts = Show or hide the keyboard shortcuts
shortcut-repeat = Say the status message again
shortcut-choice-keys = Up, Down, Home, End, or a letter
shortcut-choice = Change the choice in a dropdown
shortcut-dropdown-keys = Alt+Down (Option+Down on a Mac)
shortcut-dropdown = Open a dropdown's list; Alt+Up closes it
shortcut-zoom = Make everything larger or smaller, or reset it

## What went wrong
## These follow a colon, or have a capital letter and a full stop added to make
## a sentence, so they have neither.

error-path-not-made = { $path } could not be made
error-path-not-opened = { $path } could not be opened
error-path-not-read = { $path } could not be read
error-path-not-saved = { $path } could not be saved
error-path-not-used = { $path } could not be used
error-path-not-written = { $path } could not be written
error-path-damaged = { $path } is damaged

error-opml-too-large = { $path } is too large to be an OPML file
error-opml-empty = { $path } lists no podcast feeds
error-opml-invalid = this isn't a valid OPML file
error-not-opml = this isn't an OPML file

error-feed-address = the feed's address isn't a web address
error-feed-download = the feed could not be downloaded
error-feed-invalid = the feed isn't valid XML
error-feed-not-podcast = the address doesn't lead to a podcast feed
error-feed-slow = the feed took more than 10 minutes to download
error-feed-crashed = something went wrong reading the feed

error-episode-address = the episode's address isn't a web address
error-episode-not-sent = the server didn't send the episode
error-server-silent = the server didn't answer
error-server-stopped = the server stopped sending the episode
error-cut-off = the download was cut off
error-disk = the file could not be written; is the disk full?
error-file-not-written = the file could not be written
error-empty-file = the server sent an empty file
error-web-page = the server sent a web page instead of the episode

error-newer-library = it was made by a newer version of the app
error-records-unread = the record of downloaded episodes could not be read
error-records-unsaved = the record of downloaded episodes could not be saved

error-no-audio-device = no audio output device is available
error-cant-play = the file is damaged, or of a kind this app can't play
error-file-not-opened = the file could not be opened
error-place-not-found = that place in the file could not be found
error-past-end = that is after the end

error-crashed = something went wrong; the debug log has the details
error-github-unreached = GitHub could not be reached. Check your internet connection
error-github-no-release = no release has been published on GitHub yet
error-github-busy = GitHub has had too many requests from this network. Try again later
# $status is a number such as 500.
error-github-refused = GitHub refused the request (HTTP error { $status })
error-github-reply = GitHub sent a reply that could not be understood
error-github-version = the latest release on GitHub has a version number this app doesn't understand
