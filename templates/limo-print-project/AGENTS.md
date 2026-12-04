# Working on this print project

Use the editable Limo CAD model as the source of geometry. Keep its published STLs and slicer projects in sync. Use names that identify each part and the purpose of each feature or slicer modifier.

- **Design.** Record confirmed measurements and fit assumptions in the [validation record](docs/validation.md). Preserve mating interfaces unless the task changes them.
- **Slicing.** Check each affected project in the native slicer. Inspect first-layer contact, part clearance, support and extrusion material. Keep experimental files in ignored build output.
- **Release.** Run project checks against the final files. Record the model revision, saved print variants, estimates and pending physical checks. Keep local machine details and generated G-code out of the published tree.
- **Printer.** Confirm the exact job, printer and loaded materials before sending a print the operator has requested.
