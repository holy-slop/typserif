## Before you update

- **Back up your data first.** This version adds a table to the database when it starts. See [updates and backups](https://sudotea.github.io/Typserif/self-hosting/updates-and-backups/).
- A package version that is deleted can no longer be published again under the same number. Publish a new version instead.
- Each person can invite up to 100 people an hour, to items and teams together.
- Update the server before [Typserif Desktop 2.5.3](https://github.com/sudotea/typserif-desktop/releases), which uses the new routes.

## Additions

- Open PDF, Markdown, CSV, Excel, Word and ZIP files as full pages, and highlight, draw on and add notes to PDFs (a2c7911)
- Export PDF/A and PDF/UA (1038968)
- Drag a heading in the outline to move its whole section (69d8e06)
- Rename a label or citation key everywhere with `F2`, and follow it with Ctrl+click (0fcc326)
- Compare versions as finished pages (c8cab21)
- Figure grids with zoomed areas, and notation tables (2e0f471)
- Progress for each file while uploading (bbaafcd)

## Improvements

- The drive opens faster (c4510db)
- The trash, recent items, ownership transfers and snippets load faster (5000ce5)
- Previews and larger API responses are compressed, and preview pages show as images, so long documents are lighter (c7eac39, 5a247d5)
- Recent items have their own page in the sidebar (#83, 65d67c4)
- Typserif Desktop can manage teams, packages, snippets and public links, and syncs with fewer requests (79fe943, 0e2e6ac)

## Fixes

- Going back from an editor returns to the folder the item is in (#84, 65d67c4)
- Images show in the cards of Markdown documents (2a3b7b4)
- Copies of Typserif that share Redis exchange what they missed after the connection comes back (a96911d)

## Security

- Deleted package versions cannot be replaced with different code (507cb8a)
- Invitations are limited for each person (7fc6474)
- A Zotero sync stops when the person who set it up can no longer edit the item (f21029d)
- Revoked devices and people are disconnected even when Redis was down at the time (a96911d)
- A `Permissions-Policy` header turns off the camera, microphone, location and other devices (f21029d)

**Full Changelog**: https://github.com/sudotea/Typserif/compare/2.5.4...2.5.5
