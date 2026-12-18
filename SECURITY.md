# Security Policy

## Supported versions

Only the latest release of Podcast Downloader gets security fixes. If you are
on an older version, update first and check whether the problem is still there.
The app can check for a new version for you, from the Settings tab.

## Reporting a vulnerability

Please don't report security problems in a public issue, discussion or pull
request.

Report them privately through GitHub instead:

1. Go to the [Security tab](https://github.com/mediaswing/audioseek/security)
   of this repository.
2. Choose **Report a vulnerability**.
3. Fill in the form.

Only the maintainers can see your report, and you can talk it over with them
there in private.

It helps to include:

- what the problem is, and what someone could do with it
- the steps to make it happen, such as an OPML file or feed that triggers it
- the version of Podcast Downloader, and your operating system
- anything you know about how it could be fixed

## What happens next

This is a small project looked after in spare time, so there are no fixed
response times, but every report will be read. You can expect:

- a reply saying the report has arrived and whether it is accepted
- updates on the fix, and a new release once it is ready
- credit in the security advisory and the changelog, if you would like it

Please give a reasonable time for a fix to be released before you share
details of the problem publicly.

## What counts

Things worth reporting include:

- an OPML file or podcast feed that makes the app write files outside the
  chosen download folder, run code, or crash
- HTTPS connections, such as the check for updates, that could be tampered
  with in transit. Many feeds and episodes are only offered over plain HTTP,
  which nothing can protect, so those don't count.
- problems with the installers, or with how the app is packaged or signed

Not counted:

- what podcasts themselves contain: the app downloads whatever a feed lists
- problems in dependencies that are already publicly known. These are checked
  for on every change, but a pointer to one that affects the app is still
  welcome.
