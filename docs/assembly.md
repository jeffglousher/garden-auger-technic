# Assembly

The five printed parts are the upper housing, lower housing with both grips, auger with rotating shield, servo adapter and PLA bushing. Open `garden-auger.limo` for the complete assembly and named feature history. The purchased servo is a reference envelope, not a printable part.

![Lower housing interior](images/housing-lower.png)

![Upper housing interior](images/housing-upper.png)

## Hardware and fit

- Four M3 x18 housing screws and four ruthex RX-M3x5.7 heat-set inserts. Nominal insert pilot holes: diameter4.0 mm, depth6.7 mm.
- Both housing halves use matching 0.6 mm, 45° exterior chamfers. The Ø6.2 mm upper screw-head recesses have closed rims with at least 1.6 mm of nominal material at the exterior face. The screws and lower inserts use the original centers.
- The upper shoulders taper by 3 mm at the servo-ear section. The continuous flat bed face and the fastener lands carry the print.
- Existing compatible servo center screw for the owner-proven adapter connection.
- Diameter4.70 mm locating pins in diameter5.00 mm sockets: 0.30 mm diametral clearance, or 0.15 mm per side. This is the owner's selected three-notch coupon fit. The pins project 1.8 mm into 2.2 mm deep sockets, leaving 0.4 mm bottom clearance. Nominal material between each socket mouth and the inner cavity is at least 3.0 mm; the smallest exterior edge margin is about 2.7 mm in native mesh sections.
- Diameter28 mm journal; bushing ID28.6 /OD34 /length9.8 mm, captured in the diameter35.6 mm housing seat.
- 14 mm rounded-square adapter drive and 14.7 mm mating socket. Turn the existing adapter to align its flats with the diagonal socket.

The existing 28.6 mm bore bushing fits the revised journal at nominal dimensions. The journal has a shallow flat on the top and bottom and keeps its 28 mm diameter across the round sides. Use the [auger-only plate](../print/auger-only.3mf) to keep a ring and adapter you already have.

Both housings, the auger and the adapter use PETG. Filament 4 is **Bambu PLA Basic**, used only for the ring. The auger's support bodies use orange PETG (filament 2); their contact layers use **Bambu Support for PLA/PETG** (filament 5). That dedicated interface filament is separate from the ring's PLA. The project assigns it to the auxiliary nozzle; map the saved materials to the loaded spools before printing.

The owner measured 27 mm from rear case face to rear-facing mounting-ear underside, and 38 mm main case length excluding ears. Other servo dimensions remain drawing references; no missing shaft-relative measurement is inferred. The successful servo-to-adapter connection was confirmed complete on 5 November 2026.

![Upper mating face and locator clearances](images/locator-layout.svg)

The first zero-clearance print was too tight. The owner selected the three-notch 4.70 mm pin after printing the fit coupons. The housing used for the fit report closes fully with the servo and cable removed. The owner fully assembled the updated design before the lettering was removed. Locator centres and upper sockets match revision 194ccec, so the new lower half is intended to mate with that upper half. Earlier locator layouts remain incompatible.

Install the heat-set inserts before closing the housing. Assemble the proven servo adapter with its compatible center screw, engage the square drive, place the bushing around the auger journal and seat the mechanism in the lower half. Lay the flexible cable flat in the 5.4 × 2.2 mm split rear exit with its connector outside. The measured cable is 5.00 × 1.69 mm. The rubber boot and the bend sit in the wider pocket inside the housing. Check that the case closes around the cable without pinching before tightening the four screw joints. The clamshell holds the servo by its mounting ears.

## Servo control and power

The reference [INJORA INJS035-360](https://www.injora.com/products/injora-injs035-360-35kg-waterproof-digital-servo-360-steering-winch-wheel-for-rc) turns slowly. INJORA lists 61 rpm at 6 V and a 4.8 to 6.0 V supply range. Check the marking on your servo before wiring it.

A [Yahboom single-channel PWM tester](https://category.yahboom.net/products/single-servo-board) has a manual knob and a Micro-USB input. [Find the single-channel version on Amazon](https://www.amazon.com/s?k=Yahboom+single+channel+PWM+servo+tester+Micro+USB). The [eight-channel version on Amazon](https://www.amazon.com/dp/B0973CWG2N) is another bench option, but this auger only needs one channel. Only the single-channel board fits the tray. Its current capacity under digging loads still needs verification.

1. With power disconnected, route the lead through the rear slot. Connect the signal wire to the tester's signal pin and the ground wire to the common ground. Check the pin markings first.
2. For a separate servo supply, use a breakout harness. Connect servo positive directly to a switched, regulated 5 V supply and servo ground to its return. Tie that return to tester ground. Keep servo positive isolated from the tester's positive pin. Power the tester by Micro-USB and leave its battery input disconnected.
3. Test with the auger detached. Set the knob to center before applying power. On the single-channel board, confirm the red manual-mode LED is on and adjust until the shaft stops. Turn a little each way to confirm direction, then mark neutral. Disconnect power before fitting the auger. Keep the power switch within reach and switch off immediately if the auger jams.

A portable setup needs a battery with a regulated output and wiring rated for the servo's peak current. Confirm the stall current and regulator capacity before digging. A two-cell lithium pack wired directly to this servo exceeds its voltage rating. Test any USB power bank for shutdown at idle and voltage drop under load. [Servo power and signal basics](https://www.pololu.com/blog/16/electrical-characteristics-of-servos-and-introduction-to-the-servo-control-interface) and [Continuous rotation control](https://www.pololu.com/blog/24/continuous-rotation-servos-and-multi-turn-servos)

### Optional tester tray

Print the [PETG tray](../print/trials/servo-tester-tray.3mf) flat, guides up. The X2D estimate is 17 min 29 s and 6.15 g. The 35.8 mm guide spacing gives the 35 mm board 0.4 mm per side. The open rear lets the USB end overhang by about 1 mm. [Yahboom board drawing](https://cdn.shopify.com/s/files/1/0066/9686/1780/files/02_e75d932f-02ca-4843-a33e-4403006633a5_2048x2048.jpg?v=1621505397) | [Editable tray](../cad/servo-tester-tray.limo) | [STL](../print/trials/servo-tester-tray.stl)

Place the 50 mm dimension along the shaft on the upper housing, with the open end toward the cable exit. On the upper STL viewed from above, the tray starts 14 mm from the minimum X edge and 20 mm from the front. Dry-fit first, keeping the four screw heads accessible. Attach the tray with removable mounting tape. Support the board on insulating foam tape under clear areas of the PCB, high enough to clear solder tails. Check that the USB plug seats fully and the knob turns freely before sticking it down.

This open tray is for dry bench trials. Board retention, USB clearance and the loaded power supply still need a physical check. Use manual mode only. The button can also select automatic reversing.

### Optional battery saddle

The saddle fits the published 81 × 50 × 36 mm outline of the **Anker Nano 10K 45 W, model A1638** with a retractable cable. Check the model number before ordering. [Amazon US](https://www.amazon.com/dp/B0DGKWTQQC) · [Anker dimensions](https://www.anker.com/uk/products/a1638) · [Output ratings](https://www.anker.com/products/a1638-10k-45w-power-bank)

[Print the saddle](../print/trials/anker-a1638-saddle.3mf) flat with the guides up. The X2D estimate is 32 min 37 s and 16.49 g of PETG without supports. [Editable CAD](../cad/anker-a1638-saddle.limo) · [STL](../print/trials/anker-a1638-saddle.stl)

![Saddle with two pairs of strap notches and low end stops](images/anker-a1638-saddle.png)

1. Thread two 12 mm wide hook-and-loop straps under the saddle through the paired edge notches. Start with straps around 250 mm long. Leave the closures on the outside.
2. Place the saddle lengthwise on the flat underside of the lower housing, opposite the tester. Center it 6 mm toward the offset servo side from the shaft axis, 50 mm back from the front housing face. The saddle starts 5.5 mm behind that face.
3. Use three strips of removable interlocking fastener between the saddle and housing. Put a 44 × 24 mm patch in the middle and a 40 × 10 mm patch 35 mm each way from center. The engaged fastener must stand taller than the strap backing. Check adhesion to the printed surface before loading the mount.
4. Place the pack between the guides with the ports accessible toward the rear. Secure both straps clear of the connectors and button. With power disconnected, check retention over a bench, grip clearance, cable slack and clearance from the rotating shield. Remove the pack for charging.

Use **USB-A to Micro-USB** for the Yahboom tester. Keep the retractable lead stowed. For a one-pack bench trial, the USB-C port can feed a separate switched 5 V servo branch through a properly rated USB-C sink that requests only 5 V. Follow the common-ground wiring above. Keep the two positive outputs separate.

Anker lists up to 3 A at 5 V on each port individually. The available combined current, servo startup demand and behavior under load still need testing. Verify that connecting either branch leaves the other running, that the pack stays awake at neutral and that servo voltage stays within 4.8–6.0 V under load. Treat this as a dry bench prototype until the power and retention checks pass.

## Auger

The auger is 240 mm overall. The short chisel pilot has a 6.8 mm wide, 2.8 mm thick contact face. Two bevels back it with a widening shoulder that merges into the core and first flight. The flight then opens to 31 mm over its 14 mm entry ramp and grows gently to 34 mm. Pitch is 24 mm. The flight edge thickens from 2.0 to 3.2 mm along the entry, with a 6.4 mm root.

The auger prints lengthwise, underside down. Shallow flats run along the flight edges and tapered core underneath. The paired drive-end flats follow the slight plate tilt, giving the journal and drive a level support landing about 10 mm wide at midspan. The shield supplies direct bed contact. Use Snug supports from the build plate with the dedicated Bambu interface at zero nominal top gap and interface spacing. Check adhesion and support removal on the print.

All parts keep three perimeter walls and use 20% gyroid bulk infill. Ten contained regions use solid infill: eight housing screw anchors, one continuous adapter region from the square drive peg to the servo hub, and one connected auger region from the socket through the journal and shoulder into the loaded shaft. The auger region tapers away over one 24 mm flight pitch. Its opening follows the rounded-square socket, placing infill behind the loaded flats; the low-radius shaft center keeps ordinary gyroid. These change infill only and stay at least 0.4 mm inside the part surfaces.

Earth augers use the pilot to center the hole, cutting edges to break the soil and the flight to lift it. Commercial units treat the pilot and cutting teeth as separate wear parts. This printed chisel is a candidate for ordinary garden soil. For abrasive soil, a replaceable steel pilot is the next design to evaluate. A matched trial should record time to depth, stalls, soil removed and loss of tip length after the same number of holes. A wider face may require more starting pressure in packed soil. [Digga auger guide](https://diggaeurope.com/about-augers/) · [Auger Torque operator manual](https://www.augertorque.com.au/wp-content/uploads/2023/05/99-95200001-REV-09-4-EARTH-DRILL-OPERATORS-MANUAL-ENGLISH.pdf)

The rotating shield is 38 mm wide and 3 mm thick, with upper and lower flats reducing its height to 36.8 mm. Its minimum radius is 18.4 mm, with 0.6 mm nominal coverage beyond the 17.8 mm housing opening. The rear gap is 1.6 mm. The diagonal socket is 14.7 mm across flats and 12.4 mm deep, with a 1.1 mm entry chamfer. Test the printed drive fit, support removal and soil exclusion before use.

![240 mm auger and shallow print flats](images/auger-240.png)

The load path is illustrated in the [reinforcement section from the earlier flight revision](images/torque-paths.svg).

![Actual auger layer paths: walls, gyroid bulk and contained solid zones](images/auger-infill.svg)

![Finished underside](images/underside.png)

Check the revised print for full seam closure, free auger rotation, cable routing, hand comfort and fastener retention. Existing open project issues track those physical checks.
