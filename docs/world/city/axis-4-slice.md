# The Axis: 4. The first slice

Sheet: [axis-4-slice.png](axis-4-slice.png). Part of the [register](axis-2-buildings.md) and [traffic](axis-3-traffic.md)
plans, checked by `python tools/world/axis_plan.py`. The plan stays full size; only this much is built as a place first,
and the rest stands as skyline.

## Inside
<!-- in -->
| Code | Name (placeholder) | What it is |
|---|---|---|
| G | The Great Gate | The arch the Line comes in under, buffers inside it |
| 2N | Arrivals hall | Departures board, tickets, lost property; its bridge is the checkpoint over the axis |
| 2S | Pass control | Permit queues and the booths that stamp them |
| 5N | North ration arcade | Licensed shops in one long low row on the Procession |
| 5S | South ration arcade | The same row, mirrored |
| S1 | Sector 1: tenements | Homes; the courts between the slabs are a street market |
| S2 | Sector 2: container courts | Freight turned into flats and workshops |
<!-- /in -->

## Edges
The west yard ends in fences 60 m north and south of the axis, and the sector streets end in barriers behind sectors 1
and 2 and along their east side. The Spire is straight ahead and shut.

## Outside, and what that costs
<!-- out -->
| Left outside | Which |
|---|---|
| People (6 of 18) | Authority clerk, Teller, Resident, Clinic nurse, Street sweeper, Company man |
| Shop signs (6 of 22) | Pawn & Loan, Sleep 40, Spin Cycle, Patch Clinic, Dose, Small Friends |
<!-- /out -->

The bank and the clinic are among them. Recommended: a teller window in the arrivals hall and a nurse's stall in a
sector 1 court until the Exchange and sector 3 open.

## Traffic
<!-- loops -->
| Loop | Path | Vehicles | Length |
|---|---|---|---|
| North slice loop | Wn2 → An2 → An1 → Wn1 → Wn2 | 2 | 458 m |
| North slice loop, back | Wn1 → An1 → An2 → Wn2 → Wn1 | 1 | 458 m |
| South slice loop | Ws2 → As2 → As1 → Ws1 → Ws2 | 2 | 458 m |
| South slice loop, back | Ws1 → As1 → As2 → Ws2 → Ws1 | 1 | 458 m |
<!-- /loops -->

Right-hand, 8 m/s. The loops' corners are plain bends, so only the four crossings have lights: 20 s to walk, then 40 s
for the cars. No monorail runs in the slice: its loop is the whole ring, so it comes with the rest of the City (its beam
and stops can stand as skyline).
