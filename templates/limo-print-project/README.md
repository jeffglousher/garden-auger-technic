# Limo CAD print project starter

Copy this folder into a new repository, then replace this introduction with what the model does and put the main print and CAD links at the top. From a clone containing this folder, you can package just the starter:

```sh
git archive --format=zip -o limo-print-project.zip HEAD:templates/limo-print-project
```

Use one of each source file and give different print setups descriptive names.

```text
README.md               What the project does and how to print or assemble it
AGENTS.md               Project-specific editing and release checks
model.limo              Editable Limo CAD source
cad/                    Additional editable CAD sources, when needed
print/
  project.3mf           Reopenable slicer project
  parts/                Individual STL exports
docs/
  validation.md         Fit, slicing and physical print evidence
  images/               Selected assembly or print views, when helpful
```

Create only the folders the design needs. Put printer, nozzle, plate, material and hardware requirements beside the print links. Name the CAD source after the project if that is clearer.

Before the first release, reopen the model in [Limo CAD](https://github.com/limo-cad/Limo-CAD), slice each print variant in its native slicer, and fill in the [validation record](docs/validation.md). Pick a license before distributing the project. Add project-specific scripts when a repeatable operation needs one.
