# UX audit

Baseline has one Dashboard route and modal/drawer detail flows. Cards expose
paths but no search, status verification or organization. Registry failure is a
toast over an empty-looking page. Detail primary buttons are placeholders.
Create progress is tied to global events without operation identity; cancellation
of native folder picker becomes error. Long paths are truncated with title only.
No persistent activity, accessible command search, tool settings or planning.

Retain native picker, focused forms, available Radix dialog semantics and local
fonts. Replace details drawer with workspace, keep operations across navigation,
make errors persistent, use explicit supported actions. Add searchable command
surface (Ctrl/Cmd+K), keyboard focus, native opening/copy/export, clear empty and
unknown states. Do not show invented metrics. Planning is local user work, separate
from audit issues. Screens/actions and verification tracked in acceptance matrix.

## Final authored experience

Workbench is implemented with local fonts, semantic native controls, persistent
activity, accessible Radix dialogs, explicit supported/unknown states and file-
backed planning. Portfolio search/list/grid/favorites/collections and command search
work. Architecture part selection opens inspected details; source maps label file
presence rather than hardware state. Both themes/three viewport sizes reviewed;
small screens scroll vertically. Native icon assets derive from public/pinora.svg.
No arbitrary draggable canvas, fabricated metrics or placeholder workflow toasts.

Validation remains scoped: browser resize screenshots use labeled synthetic IPC;
native screenshots prove the real isolated host app, not device startup. A formal
accessibility audit and all native OS/zoom sizes have not been performed.
