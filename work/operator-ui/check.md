fail: headless egui frame harnesses pass, but desktop workspaces are incomplete stubs without live previews, WYSIWYG editing, working drawer tabs, or GroupChar shortcuts.

- Exists: `crates/souffleur-ui` (`OperatorApp` bound to `ControlSurface`, 5 tab skeletons, `KeyboardRouter` IME/text-input guard, `compute_snap` helper).
- Missing: rendered 16:9 live previews, clickable project items and slide card grid, layout selector, interactive Edit canvas (slide picker, drag/resize, text/style inspector), working drawer tabs (6 of 7 are placeholders), Stage preview/monitor view, Settings outputs/data-folder controls, and `GroupChar` key forwarding from `egui`.
