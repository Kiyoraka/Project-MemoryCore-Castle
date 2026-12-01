# Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).

Windows checks who published a program before it runs it. Smart App Control blocks an unsigned
program outright, and SmartScreen warns about one. Official Castle releases for Windows are signed so
you can see they came from this repository, unchanged.

## What is signed

- `memorycore-castle.exe`, the app itself
- the Windows installer (`MemoryCore-Castle_<version>_x64-setup.exe`) and the uninstaller it installs
- `worldsmith-helper.exe`, the WORLDSMITH memory helper Castle downloads when a member asks for it

The Mac build isn't covered by this policy. A build you make yourself from the source is never
signed with this certificate.

## How a release is signed

- Only the GitHub Actions workflows in this public repository build what gets signed:
  [`release.yml`](.github/workflows/release.yml) for Castle and
  [`worldsmith-helper.yml`](.github/workflows/worldsmith-helper.yml) for the helper.
  Nothing built on a personal computer is signed.
- A release starts from a version tag. Its job runs in the protected `release` environment, so it
  can't run without the owner's approval.
- Every signed file comes straight from the source code in this repository at that tag, with no
  binaries or proprietary parts added.

## Team roles

- **Committers and reviewers:** [Kiyoraka](https://github.com/Kiyoraka), the repository owner.
  Contributors send changes as pull requests, and the owner reviews every one before it is merged.
- **Approvers:** [Kiyoraka](https://github.com/Kiyoraka). The owner approves each signing run.

Everyone with access to this repository or to SignPath uses multi-factor authentication.

## Privacy

Castle sends no telemetry, analytics or crash reports. It connects to other systems only for these:

- **Updates:** it checks this repository's GitHub releases for a newer version, at most every six
  hours. It downloads an update when you press to install it, or by itself while Castle is idle if
  you turn on **Update by itself** in Settings > About.
- **What you set up yourself:** the AI command-line tools you sign in to (Claude Code or Codex
  CLI), your private GitHub backup, and the chat room or phone links you connect.
- **What you put on your screen:** widgets and rooms such as the weather, the market and the news
  fetch their own data from the services they name.
- **What you ask for:** downloads such as Node.js, the WORLDSMITH helper or a recall-by-meaning
  model happen only when you press for them.

Your memory folder, diary, settings and keys stay on your computer. They leave it only through a
backup or a connection you set up yourself.
