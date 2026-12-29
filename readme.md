# Calendar

A native ViewKit / AppCore calendar. The month grid and selected-day agenda use
standard omochi buttons, typography, colors, continuous corners and interaction
states. Event editing uses the shared Dialog, TextField, Checkbox and TextEditor.
The app icon is extracted from the user's existing Desktop mock SVG; existing
system icons and Dock styling are unchanged.

## Build

`mmake ui` includes Calendar in the real desktop application catalogue. The
right-hand desktop clock uses Binder's existing activation queue to open or
activate Calendar. `mmake preview-calendar` launches it independently on Linux;
`mmake calendar` builds the native binary, and rootfs staging packages Calendar.app
and its capability manifest. Sources are managed in Calendar.app's dedicated
repository; the root workspace records its repository reference.

Tests cover civil-date arithmetic, leap centuries and month grids, parsing,
storage round trips and corruption, concurrent-window conflicts, recovery, failed
saves, and native control flows for create/edit/confirmed deletion. UI tests
also cover wide/stacked layouts in both themes, the month pane's corner backdrop,
active/inactive day selection, and bounded agenda drawing with 1,000 events.

- [Event editing and storage](docs/events.md)
