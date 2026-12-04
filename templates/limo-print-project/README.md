# Limo CAD print project starter

Use this starter to publish a Limo CAD model with a slicer project that someone else can open and print. The [garden auger](https://github.com/jeffglousher/garden-auger-technic) shows a finished project.

## Start a project

From a clone of the auger repo, export the starter and unpack it into a new folder:

```sh
git archive --format=zip -o limo-print-project.zip HEAD:templates/limo-print-project
```

Run `git init` in the unpacked folder. Save your editable `.limo` model under `cad/` and your reopenable slicer projects under `print/`. If people need individual meshes, put them in `print/parts/` as STLs. Use descriptive names for different printer setups or part sets.

Replace this README with the model's purpose, a photo or assembled view, and links to the CAD and print files. Put the intended printer, nozzle, plate, materials and any assembly hardware beside the print links. Choose a license for your model before publishing.

## Make a release

1. Reopen the model in [Limo CAD](https://github.com/limo-cad/Limo-CAD). Verify the critical dimensions and mating parts, and export the finished geometry.
2. Open each saved 3MF in its native slicer. Slice every plate and check the first layer, support contact, material assignments and clearance. Compare the solid meshes when the same part appears in multiple projects.
3. Record results in [docs/validation.md](docs/validation.md). Save reopenable projects under `print/` and keep generated G-code and machine-specific exports under `.build/`.
4. Stage the files you checked and record their exact Git contents. The optional checker needs Git and Rust 1.89 or newer. It has no package dependencies.

```sh
git add -- cad print docs/validation.md
cargo run --locked -- record
git add -- docs/release-files.txt
cargo run --locked -- check
```

Commit the model, exports, validation notes and release record together. Run `check` again before publishing. It identifies added, missing or changed assets and validation notes. After a change, repeat the affected native checks before updating the record.

The checker verifies file identity. Use CAD, the slicer and physical prints for the fit, printability and strength results in your validation notes.
