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
4. Commit the checked files and validation notes. On GitHub, the **Print release check** workflow builds the Rust checker on a hosted runner and verifies that the commit matches the release record.

### Use GitHub Actions

When the release record is missing or stale, the run fails and offers a **print-release-record** download on its summary page if the input files are complete. Confirm the commit contains the files you validated, then save the downloaded `release-files.txt` as `docs/release-files.txt` and commit it. The next run checks the updated record. You can do this without building the checker on your computer.

### Run the checker locally

The same check runs with Git and Rust 1.89 or newer.

```sh
git add -- cad print docs/validation.md
cargo run --locked -- record
git add -- docs/release-files.txt
cargo run --locked -- check
```

Commit the model, exports, validation notes and release record together when working locally. After a change, repeat the affected native checks before updating the record.

The checker verifies file identity. Use CAD, the slicer and physical prints for the fit, printability and strength results in your validation notes.
