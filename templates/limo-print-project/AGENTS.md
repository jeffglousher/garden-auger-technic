# Working on this print project

Edit the Limo CAD source in `cad/`. When geometry changes, regenerate the affected meshes and replace them in every affected project under `print/`. Name features and slicer modifiers for the part and their purpose.

- **Design.** Record confirmed measurements and fit assumptions in the [validation record](docs/validation.md). Preserve mating interfaces unless the task changes them.
- **Slicing.** Check each affected project in the native slicer. Inspect first-layer contact, part clearance, support and extrusion material. Keep experimental files in ignored build output.
- **Release.** Use the [validation record](docs/validation.md) for native results and outstanding physical tests. Commit the release record after confirming it describes the checked files. The [publishing guide](README.md#use-github-actions) covers GitHub Actions and the local commands. Keep printer identifiers, credentials and generated G-code out of the published tree.
- **Printer.** Confirm the exact job, printer and loaded materials before sending a print the operator has requested.
