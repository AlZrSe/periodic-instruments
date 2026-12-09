# Test Scenarios — Task 130: Per-element instrument screen

Executable checks for QA.

## TS-130-001: Open/close navigation

**Steps:** open the editor; click H; observe the element screen; click Back.
**Expected:** H screen shows H identity; Back returns to the table with H still selected and the same scroll position.
**Evidence:** video.

## TS-130-002: Keyboard navigation

**Steps:** arrow to Fe; press Enter; press Escape.
**Expected:** Fe screen opens and closes; focus returns to the Fe cell.
**Evidence:** video.

## TS-130-003: Identity correctness

**Steps:** open H, Fe, La, Au, Pu and compare each field with `ElementRegistry`.
**Expected:** symbol, name, Z and color correct for all five.
**Evidence:** screenshots + expected/actual table.

## TS-130-004: Knob → host

**Steps:** arm automation write; move each knob; stop; play back.
**Expected:** all five parameters recorded and reproduced.
**Evidence:** automation lane screenshots.

## TS-130-005: Host → knob

**Steps:** draw automation on Master Gain and Mass; play.
**Expected:** knobs follow smoothly with no jumps.
**Evidence:** video.

## TS-130-006: State preservation

**Steps:** set Mass = 0.8, select Pu, open the screen, return.
**Expected:** Mass still 0.8, Pu still selected, Element Selector unchanged.
**Evidence:** parameter dump + screenshot.

## TS-130-007: Stress

**Steps:** open/close the element screen 100 times while a note plays.
**Expected:** no crash, no audio dropouts, stable handles/memory.
**Evidence:** measurements.

## TS-130-008: DAW matrix

**Steps:** repeat TS-130-001/007 in FL Studio (required) and Reaper/Bitwig if available.
**Expected:** no host crash.
**Evidence:** screenshots.

## TS-130-009: Resize/DPI

**Steps:** resize the editor window on the element screen; change DPI 100% → 150%.
**Expected:** layout adapts, no clipping.
**Evidence:** screenshots.

## Pass / Fail

**Pass:** AC-130-001 … 006 satisfied with evidence.
**Fail:** any host crash, lost selection/knob state, unsynced parameter, or missing controls.
