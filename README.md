# Garden auger

A printable garden auger driven by a continuous-rotation servo. The two-piece housing holds the servo and drive, with rounded grips and a replaceable wear bushing.

[Print in Bambu Studio](print/garden-auger.3mf) · [Open in Limo CAD](garden-auger.limo) · [Assembly guide](docs/assembly.md)

![Garden auger turning, with the auger rotating](docs/images/turntable.gif)

## What you'll print

- **Housing.** Two halves with flat print bases, four screw joints and recessed pads with flush part and hardware labels.
- **Auger.** A 240 mm screw with a backed chisel tip, thick flights and a rotating dirt shield. Shallow flats help support the shaft and drive journal during printing.
- **Drive.** A square adapter connects the servo to the auger. A round PLA bushing guides the journal.

## Print files

The two-plate projects print both housing halves together. The second plate holds the auger, adapter and bushing. Use PETG for the housing, auger, adapter and support body. The bushing uses PLA Basic, and the support contact layers use Bambu Support for PLA/PETG.

- [Two plates with contrasting PETG lettering](print/garden-auger.3mf)
- [Two plates with same-color textured lettering](print/garden-auger-single-color.3mf)
- [Auger-only plate](print/auger-only.3mf) for reprinting the 240 mm screw with the revised shaft and drive flats
- [Individual STLs](print/parts/)

![Both print plates with Bambu Studio slicing estimates](docs/images/print-plates.png)

The auger-only plate was sliced at **3 h 32 min** on an X2D with two 0.4 mm nozzles and a textured PEI plate. Assign PETG to the main nozzle (87.72 g including support bodies) and Bambu Support for PLA/PETG to the auxiliary nozzle (2.11 g for the contact layers). Reopen the 3MF, map those two materials and slice for your printer. The first print lifted and was stopped. The [print validation record](docs/validation.json) tracks the retry on a washed plate.

## Inside the housing

![Exploded assembly with part labels](docs/images/exploded.png)

<details>
<summary>Watch it come apart with the drive turning</summary>

![The housing opens while the auger and adapter rotate](docs/images/exploding-drive.gif)

</details>

![Flush part IDs and hardware details inside both housing halves](docs/images/inside-labels.png)

## How we made it

We modeled the assembly in [Limo CAD](https://github.com/limo-cad/Limo-CAD), exported the parts and prepared the plates in Bambu Studio. The print projects use three walls and gyroid infill, with extra infill around the fasteners and along the drive.

[Editable flight](cad/auger-flight.limo) · [Design and print workflow](docs/workflow.md)

## Publish another model

The [Limo CAD project starter](templates/limo-print-project/README.md) gives a new model its own CAD, print files and release notes. Its optional Rust checker flags any staged CAD, STL or 3MF that differs from the files recorded for the release.
