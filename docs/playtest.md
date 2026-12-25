# Playtest

One thing waits: **Old School combat**, about 10 minutes. Nothing of the old combat is deleted until you have said how this feels
(`plans/2026-12-25-old-school-combat.md`, step 4).

Start, from the repository, with a new character of its own at the dogs, a pry bar and ten fish in the bag:

```powershell
cargo run -q -p studio -- play --name=Fighter --db=D:/Temp/last-neon-fights.db "--cmd=::tele dog;::item pry_bar;::item cooked_canal_fish 10"
```

## Try
1. **A dog, bare hands, then with the pry bar.** Click it once and leave it. Does the exchange read, or is it standing about?
2. **The Combat window** (crossed blades, bottom right). Change style in a fight: max hit moves with Aggressive. Is it clear what each does?
3. **Walk off mid-fight.** It should end, and the dog should fall behind when you run.
4. **Auto retaliate off**, and let a dog bite you while you salvage; then on again.
5. **Eat when hurt.** Health no longer comes back quickly by itself: is that right, or tedious?
6. **A harder one:** `::setlevel all 14`, then `::spawn yard_shunter`. About 50 s and half your health on paper.
7. **A gun:** `::item nail_gun`, `::item nails 200`, wear both, and try Rapid and Long range.
8. **The slam:** `::tele arena`, `::setlevel constitution 60`, `::spawn superintendent`. Walk out of the red square. You cannot win alone.

## Decide
- **Does it stay?** Yes: step 4 takes the abilities, adrenaline, parry and dodge out for good (recommended if 1 and 3 feel right). Or say what is missing first.
