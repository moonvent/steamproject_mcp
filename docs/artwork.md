# Artwork and client icons

Base store/library artwork replacement and installation client icons.

## Base store and library artwork replacement

`graphical-assets` reads the English base store and library draft image URLs,
localized preview links and screenshot configuration. It selects the existing
base asset set, never a temporary override. This adapter currently requires all
nine existing base images; it replaces artwork rather than creating missing slots.

```json
{"command":"graphical-assets"}
{"command":"graphical-asset-plan","assets":[{"slot":"header_capsule","file":"/private/header.png","rules_confirmed":false}]}
{"command":"graphical-asset-upload","assets":[{"slot":"header_capsule","file":"/private/header.png","rules_confirmed":true}]}
```

Use slots `header_capsule` (920x430), `small_capsule` (462x174), `main_capsule`
(1232x706), `vertical_capsule` (748x896), `page_background` (1438x810),
`library_header` (920x430), `library_capsule` (600x900), `library_hero` (3840x1240)
and `library_logo` (1280x720, transparency required). Sources must be PNG, at most
30 MB, with distinct filenames. Supply only the specific requested slots.

Plan validates local files and returns the exact native graphical rules. Inspect
the images against those rules before setting `rules_confirmed` to true. Upload
uses the reviewed native preview, explicit category/English selection, Graphical
Asset Rules checkboxes and Confirm and Upload. A private before-image backup and
source copies precede submission. Native HTTP acknowledgement, success redirect,
reload, full asset/screenshot comparison and downloaded-image comparison verify
the result. AppID, editor identity and the native Save destination are validated
on every browser step, including immediately before submission and confirmation.
Steam reencodes capsule, hero and background artwork to JPEG, which removes
source alpha. The result reports RGB pixel error rather than claiming byte
equality. Library Logo PNG transparency is checked separately.

Upload immediately saves the image draft. No extra store Save or publication is
performed. No pending store/schema edits may exist. After an uncertain operation,
inspect `graphical-assets` and private `graphical-asset-backups/`. If native
acknowledgement succeeded, `graphical-assets-verify` resumes read-only comparison
from the backed-up source copies without another upload. Otherwise review state
before `graphical-assets-discard`. Discard only clears the persistent failure
guard and cannot undo uploads. Never retry an uncertain upload blindly. Screenshots, video,
localized artwork writes, overrides, deletion and publication are not implemented
by these commands. New artwork still requires human Placement Tool review.

## Installation client icons

Use the separate Installation → Client Images editor with no pending store or
schema edits. These assets are not language-specific:

```json
{"command":"client-images"}
{"command":"client-icon-upload","slot":"shortcut","file":"~/Pictures/shortcut.png"}
{"command":"client-icon-upload","slot":"app","file":"~/Pictures/app.jpg"}
```

The shortcut adapter accepts 256×256 or 512×512 PNG; Steam generates the ICO.
The app adapter requires 184×184 JPEG. Each file must be at most 3,000,000 bytes.
Native ICO input, Mac ICNS and Linux ZIP uploads are not implemented.
Shortcut upload explicitly disables automatic app icon conversion, preserving a
separately supplied App Icon. Each Upload immediately saves the image draft;
there is no additional store Save and nothing is published.

The adapter validates the page identity, native form, target, file input and
callback, backs up current preview images and the source file privately under
`apps/<app-id>/client-image-backups/`, observes native acknowledgement, reloads
and compares all four image previews, and downloads the saved target image.
Screenshots, journal and optional video cover this editor. Mac/Linux assets have
no native preview here; the adapter submits only the requested PNG/JPEG form.
After an uncertain failure, read `client-images` and inspect the private backup
before `client-images-discard`; this only clears the local failure guard and
cannot undo uploads. Do not retry an uncertain upload blindly.
