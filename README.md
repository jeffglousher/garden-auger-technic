# Garden auger

A printable garden auger driven by a continuous-rotation servo. The two-piece housing holds the servo and drive, with rounded grips and a replaceable wear bushing.

[Print in Bambu Studio](print/garden-auger.3mf) · [Open in Limo CAD](garden-auger.limo) · [Assembly guide](docs/assembly.md)

![Garden auger turning, with the auger rotating](docs/images/turntable.gif)

## What you'll print

- **Housing.** Two halves with flat print bases, four screw joints and a split servo cable exit.
- **Auger.** A 240 mm screw with a backed chisel tip, thick flights and a rotating dirt shield. Shallow flats help support the shaft and drive journal during printing.
- **Drive.** A square adapter connects the servo to the auger. A round PLA bushing guides the journal.

## How to run it

A manual PWM servo tester gives you a knob for forward, stop and reverse. The optional [tester tray](print/trials/servo-tester-tray.3mf) holds a Yahboom single-channel tester on the upper housing. Start with the [wiring and power guide](docs/assembly.md#servo-control-and-power) before connecting a battery.

The optional [Anker Nano A1638 saddle](print/trials/anker-a1638-saddle.3mf) carries a power bank under the lower housing. Use a short USB-A to Micro-USB cable for the tester. [Mounting and power checks](docs/assembly.md#optional-battery-saddle)

## Print files

The two-plate project prints both housing halves together. The second plate holds the auger, adapter and bushing. Use PETG for the housing, auger, adapter and support body. The bushing uses PLA Basic, and the support contact layers use Bambu Support for PLA/PETG.

- [Complete two-plate project](print/garden-auger.3mf)
- [Auger-only plate](print/auger-only.3mf) for reprinting the 240 mm screw with the revised shaft and drive flats
- [Individual STLs](print/parts/)

![Both print plates with Bambu Studio slicing estimates](docs/images/print-plates.png)

The [long-anchor auger trial](print/trials/auger-long-anchor.3mf) uses a removable bed anchor and 60% gyroid along the drive load path. It completed in yellow PETG on the X2D, with some upward bending near the support. The slice estimated **4 h 13 min** and **78.55 g**. Support adjustment and another print test are still needed. See the [editable trial model](cad/auger-long-anchor.limo) and [print validation record](docs/validation.json).

## Inside the housing

![Exploded assembly with part labels](docs/images/exploded.png)

<details>
<summary>Watch it come apart with the drive turning</summary>

![The housing opens while the auger and adapter rotate](docs/images/exploding-drive.gif)

</details>


## How we made it

We modeled the assembly in [Limo CAD](https://github.com/limo-cad/Limo-CAD), exported the parts and prepared the plates in Bambu Studio. The print projects use three walls and gyroid infill, with extra infill around the fasteners and along the drive.

[Editable flight](cad/auger-flight.limo) · [Design and print workflow](docs/workflow.md)

## Publish another model

The [Limo CAD project starter](templates/limo-print-project/README.md) gives a new model its own CAD, print files and release notes. Its optional Rust checker flags any staged CAD, STL or 3MF that differs from the files recorded for the release.
