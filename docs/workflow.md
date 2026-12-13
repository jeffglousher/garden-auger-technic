# Limo CAD to a locally reinforced print

## Demonstration

Open `garden-auger.limo` in [Limo CAD](https://github.com/limo-cad/Limo-CAD) and choose **Complete assembly**. The named features cover the servo reference, housing and grips, fasteners, drive, locators, auger flats and lettering. The gallery renders the assembly with the manufacturing color masks.

The `.limo` model owns fitted solid geometry and the two named lettering sketches. `print/garden-auger.3mf` contains the saved printer, materials, support settings, two-plate placement, ten reinforcement regions and two color-only lettering masks. STLs preserve only the five solid part meshes.

For an auger geometry change, fuse the shaft and flight in a CAD export copy. Replace the auger STL and its mesh in both full projects and the [auger-only plate](../print/auger-only.3mf). Rebuild the full projects, bring the rebuilt auger reinforcement into the auger-only plate, and slice that plate separately using its own placement.

The [long-anchor trial](../print/trials/auger-long-anchor.3mf) has its own [editable Limo CAD project](../cad/auger-long-anchor.limo) and [STL](../print/trials/auger-long-anchor.stl). The 14 × 22 mm rounded foot is fused to the drive flat through a removable 6.4 × 7 mm contact. The project keeps three walls and uses 60% gyroid in the auger reinforcement region. Slice with PETG for the auger, foot and support bodies and Bambu Support for PLA/PETG on the auxiliary nozzle for the contact layers. The trial completed with some upward bending near the support. Check that area after cooldown on the next revision, then check anchor removal, adapter fit and drive torque.

The model also saves **Exploded assembly**, **Inside the housing**, **Lower housing labels** and **Upper housing labels** views. Limo resolves their component offsets and cameras without changing the mechanical assembly. The gallery uses those native meshes and resolved poses; the turntable, rotating-drive explosion GIFs and part callouts are rendered and encoded externally. They illustrate the parts rather than defining an assembly motion constraint. Plate previews and time/material estimates come directly from the saved Bambu project. Asset hashes and source details are recorded in [validation.json](validation.json).

## Rebuild the tools and images

Install stable Rust (1.89 or newer), Limo CAD and Bambu Studio. No Python environment is needed. Run these commands from the repository root:

```powershell
cargo test --workspace --locked
cargo xtask verify-model
cargo xtask lengthen-auger --length 240 --evidence .build/long-auger
cargo xtask build-print --output .build/rebuilt.3mf
cargo xtask build-print --slicer "C:/Program Files/Bambu Studio/bambu-studio.exe" --output .build/sliced.3mf
cargo xtask build-print --single-color-lettering --slicer "C:/Program Files/Bambu Studio/bambu-studio.exe" --output print/garden-auger-single-color.3mf
cargo xtask gallery --output .build/gallery-preview
cargo xtask gallery --plates-only
cargo xtask review-strength --slice PATH_TO_CURRENT_SLICE --reference-slice PATH_TO_EARLIER_SLICE --output .build/strength-review
cargo xtask coupons --slicer "C:/Program Files/Bambu Studio/bambu-studio.exe"
cargo xtask lettering-coupons --slicer "C:/Program Files/Bambu Studio/bambu-studio.exe"
```

`build-print` defaults to replacing `print/garden-auger.3mf` after a successful rebuild. With `--single-color-lettering`, the default output is `print/garden-auger-single-color.3mf`. Use `--output` to keep a separate candidate. Comparisons made with `--no-reinforcement` require an explicit output. The rebuild preserves the five normal meshes, regenerates the modifiers and lettering, and clears cached slice data. Keep normal 3MF components at identity and place them through their build items. A failed native slice keeps the previous output and temporary evidence for inspection.

The model uses the current Limo CAD project identity. Validation checks that identity, and print rebuilds set the printer job title to **Garden auger**.

The rebuild preserves namespaced component paths and UUIDs, including files with multiple prefixes for the same namespace. Core model elements are written in Bambu's accepted default-namespace form. Both prefixed-core input and a production namespace declared as default plus prefix were rebuilt and sliced locally.

`verify-model` and the full `gallery` command start a private headless CAD process. They accept `--executable`, or `LIMO_CAD_EXE`; Windows defaults to the installed Limo CAD path. The gallery reads the current model, saved poses and saved print previews; it does not depend on archived images or a live desktop session. It renders the two 48-frame loops, exploded callouts, label closeups, both plate estimates and an annotated locator layout. That layout uses the native upper mating-face mesh and source sketch dimensions. Without `--output`, it refreshes the gallery images in `docs/images`. `--font` selects a TrueType font; the defaults are Segoe UI on Windows and DejaVu Sans on Linux. Check the generated `manifest.json` under `.build/gallery-rust` and update the published image hashes in [validation.json](validation.json) when publishing new images.

After a material or slicing change, `gallery --plates-only` refreshes just `print-plates.png` from the current project's native previews and estimates. It starts no CAD process and writes a separate `plate-manifest.json` in the evidence directory.

`lengthen-auger` regenerates the flight as native per-turn lofts and exports a candidate under `.build/long-auger`. Its optional `--install` installs the 240 mm version in the CAD source, STL and all three print projects, clearing old slice data. The auger-only plate keeps its own angle and placement. Follow the rebuild and slicing steps above before publishing.

The [editable flight source](../cad/auger-flight.limo) contains the native lofts and named upper/lower flat cuts. Construction sketches are hidden when opened. The complete assembly keeps an embedded STEP copy for faster replay; exporting an edited flight back into that import is a separate step. `lengthen-auger --install` regenerates both files from the Rust dimensions, replacing hand edits to the generated flight source.

The print placement tilts the auger just under half a degree along its axis to level the lower flight lands about 2 mm above the bed. The tapered shaft and pilot transition have an underside flat. The paired drive flats use the same slope as the lower flight lands and retain the journal's 28 mm diameter across the circular sides. If you change the length or tilt, review the shaft, drive and pilot flats in the saved plate orientation. Both projects use PETG for the housings, auger, adapter and support bodies, PLA Basic for the ring, and Bambu Support for PLA/PETG for the interface.

`print/materials.json` defines the part assignments and support policy. `build-print` replaces inherited object and normal-volume material overrides, checks the saved filament types and exact preset IDs, and verifies the material of every parsed native extrusion path by object and support role. Both plate maps use manual nozzle assignment, with filament 5 on the auxiliary nozzle. The checks also require a complete filament variant index and the interface's native 210°C temperature wait. Filament 5 uses the installed Bambu Support for PLA/PETG profile, with zero top gap and interface spacing. This follows [Bambu's guidance for dedicated support material](https://csm.bblcdn.com/hub/4668d0ca43994ff3bff4b37f1a65c2e7.pdf). Bambu classifies this dedicated support profile as PLA internally; its GFS05 ID and support flag distinguish it from the ring's ordinary PLA Basic.

`cargo xtask review-supports --slice PATH_TO_NATIVE_SLICE_DIRECTORY` checks the input hashes, placement, settings and G-code from a native two-plate slice. It draws the first-layer paths and samples interface coverage at the flight flats on plate 2. Use `--project` for another two-plate candidate with that same layout. The auger-only journal and drive-end counts in [validation.json](validation.json) came from a separate check of the standalone slice.

The same audit writes `structure-layer.svg`: actual paths through a middle print layer, with walls/skins, bulk infill and infill within the active auger reinforcement zones shown separately. It reads the saved object's named modifiers, so a trial with reinforcement removed does not get labeled as reinforced.

All commands support `--help`. Evidence stays under ignored `.build` directories. The Cargo lockfile pins tool dependencies; `cargo xtask` uses `--locked` automatically.

For a small physical trial, use the [fit and lettering coupons](coupons.md). They copy the current locating profiles and compare single-color with contrasting PETG flush lettering on one plate.

The [larger lettering coupons](lettering-coupons.md) compare 7 and 8 mm heavy curved type with wider spacing. They have separate AMS and single-color projects and an actual native surface-path preview. Their text is a trial; production housing lettering stays unchanged pending the printed choice.

The full assembly and lettering coupons use five solid top layers (1.2 mm at 0.24 mm), normal top-surface flow and ironing off. This follows Bambu's recommended 4–6-layer range. Printed PETG gaps still require flow calibration and a physical check; no calibration value is inferred from a slice. See the [surface notes](lettering-coupons.md#surface-settings).

## Flush lettering

`print/lettering.json` selects the two native lettering sketches, a 0.72 mm material depth and PETG filament 3 for contrast. The Rust rebuild follows the sketches' closed 0.8 mm stencil grid and preserves letter counters. The color masks end flush with the label pads, which sit 0.48 mm below the adjacent servo pocket floors. The rebuild checks that every mask vertex sits in its solid parent. The contrast masks set only `extruder`.

Use `--single-color-lettering` for the single-color version, or set `filament` to 1 in `print/lettering.json`. A plain same-color assignment was merged away by Bambu on the first coupon. The single-color mask sets `top_surface_pattern` to `concentric` so the letter boundaries survive as distinct surface paths on the pad. The surrounding face uses the global pattern. Check readability on the printed housing.

![Actual sliced surface paths before and after preserving the same-color lettering](images/same-color-lettering.png)

The saved model has flat floors and named sketch profiles; color and surface-texture assignment happen in the manufacturing project. The gallery overlays the contrasting manufacturing masks. This does not claim a Limo CAD face-painting feature. Bambu's [region configuration](https://github.com/bambulab/BambuStudio/blob/master/src/libslic3r/PrintConfig.hpp) supports the local top-surface pattern; the installed native slicer was used to check the actual resulting paths.

## Local reinforcement

`print/reinforcement.json` names ten contained infill regions in CAD body-definition coordinates. Eight rings surround the housing screw and insert load paths. The adapter and auger each have one connected profile-shaped region. They request 100% zig-zag infill; the global process stays at three walls and 20% gyroid. Local wall, surface and adhesion changes are rejected.

The housing rings remain diameter9 mm outside /5.2 mm inside, 7.8 mm high below the seam and 12.8 mm above it. The adapter profile runs from its square peg into the servo hub, around the existing screw passage. The auger profile follows the socket walls, passes continuously through the journal and shoulder, and tapers into the loaded shaft over one 24 mm flight pitch. Its low-radius center remains ordinary infill; the rotating shield rim and the thin flight edges receive no extra zone.

The profiles in `reinforcement.json` define axial stations and inner/outer radii. The auger inner contour blends to a rounded square before the socket floor, with a 0.7 mm nominal offset from the socket profile. This replaces the former circular band that missed the loaded flats. Every rebuild checks complete modifier/part mesh boundaries for at least 0.4 mm separation and rejects exterior regions or enclosed part voids. The zones alter internal infill; they create no rib, cavity, brim or support foot.

Supports are enabled only for the horizontal auger. It uses normal Snug supports from the build plate, a 45° threshold and the small overhang filter turned off. Build-plate-only support keeps the diagonal socket clear. The housing screw-head recesses bridge. Brims, skirts and rafts are disabled.

`cargo xtask build-print` rebuilds the named Bambu `modifier_part` volumes without altering the normal-part meshes. It translates each CAD-frame region into the centered manufacturing mesh frame. Existing component/plate transforms position each region with its parent. There are ten strength regions and two color-only masks; none adds a separate printed object.

Open the 3MF in Bambu Studio and expand the housings, adapter or auger in the Objects list to inspect named modifier regions and their local infill settings. Global edits affect the baseline; explicit local regions retain their overrides. To change this scripted example reproducibly, edit `reinforcement.json`, run `cargo xtask build-print`, then slice again. Building without `--slicer` invalidates cached slice statistics/previews and makes no new print-time claim.

Use `build-print --no-reinforcement --output .build/baseline.3mf --slicer "C:/Program Files/Bambu Studio/bambu-studio.exe"` for an unreinforced comparison with the same parts, lettering, placement and global process. The original five-wall zones generated additional contours; reinforcement now changes infill only. Automatic tree supports had also created wide feet under the upper housing's screw recesses, including in the unreinforced baseline. Comparing ordinary brim paths alone missed those support bases. Inspect the first layer and the flush lettering in the sliced result before printing.

With `--slicer`, the command uses a temporary copy, verifies both plates, modifier readback and the named support exception, checks actual object order and the PLA bed-temperature wait, refreshes previews/statistics and retains evidence under ignored `.build/print`. Its complete G-code feature audit rejects every brim, skirt or raft, rejects support under any part except the auger, and requires the auger's supports to remain. It checks paths outside object blocks too. The published 3MF contains no G-code and the command never contacts a printer. `review-strength` compares the revised regions with an earlier paired slice of identical parts, placement, global settings and materials. It reports positive programmed infill feed separately in the peg, hub, socket, journal and shaft sections, and renders the actual material section with current/previous modifier outlines. It rejects changed comparison geometry or process, changed native archive hashes, or a current input that does not match the generated zones. This checks programmed paths, not physical strength. The housing recess bridges also remain a print check.

`--reuse-slice PATH_TO_NATIVE_SLICE_DIRECTORY` revalidates a completed local slice without starting Studio. Every saved input archive entry must match the current rebuild, and `native-pair.json` binds the input, native archive and results by hash. Changed files or a mismatched job are rejected before publication. Native materials, paths, warnings and process checks still run. Use it instead of `--slicer` when the slice completed but a later validation or publication step was interrupted. Older evidence without this record needs a fresh slice.

## Existing Limo capabilities and remaining qualification

The installed engine's focused MCP operations include `print_intent_get`, `print_modifier_create`, `print_modifier_update`, `print_modifier_remove`, `print_modifier_copy`, `print_modifier_reset` and `print_modifier_effective`. They also appear in `cad_interface` under `document/print-intent`. Tool focus can hide them from the initial `tools/list`; that does not mean they are missing. Read operations were exercised in this session. Mutations require a current `expected_model_json` snapshot and stable body attachment.

Closed [modifier feature request #314](https://github.com/limo-cad/Limo-CAD/issues/314) covers primitive zones, shared engine/MCP behavior and Bevy controls. Open [handoff acceptance #316](https://github.com/limo-cad/Limo-CAD/issues/316) owns remaining visible/native qualification. This repository implements no CAD application feature and claims no completion of that application acceptance. The saved auger `.limo` intentionally has empty print intent, accurately demonstrating the verified external workflow.

The existing typed operations are callable through MCP/stdio, including from an external script. This repository's Rust xtask is the verified manufacturing path. Native Limo command-script parity and a UI create/edit/save/reopen/export walkthrough using this exact example are requested qualification; neither was exercised here.

Use this public case to qualify discoverable UI controls and named overlays, MCP/script parity, saved local intent and export of all ten zones through both print-by-object layouts. Compare actual Bambu toolpaths and distinguish CAD intent, exported metadata, native slicing and physical results. Preserve PETG-to-PLA thermal order; no built-in slicer or printer connection is required.
