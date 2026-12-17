# How we build a place

The recipe for a town, camp or landmark, worked out on Brakeman's Cross. One place goes all the way before the next
starts. What it should feel like is in `direction.md`; how to edit a map is in `../../design/maps.md`.

Thinking, drawing and judging are separate jobs. An agent doing all three at once draws what is easy to draw and then
approves its own work.

## A region, before its places
Agreed with the user on the west, 2026-12-16; later regions go the same way.
1. Find it on the master map (`world-3-regions.png`). Land first: what shapes it, what stands between it and its neighbour.
2. One detailed preview picture of the region (`world-west-preview.svg` is the example): rail and roads, towns, fields or
   ruins, places to find, and 3-4 numbered views a player gets. A town every 4-5 minutes on foot, a stop about every 2,
   something to find about every minute. The user picks between options and locks it.
3. Grey walk of the whole region in the game. The user walks it for distances before any art.
4. Then each place in it, by the steps below.

## Steps

1. **Mood and layout, in words.** Ask a fresh subagent. No drawing, no code, no coordinates. Prompt below. Bring its
   options to the user; lore, names and feel are theirs to pick.
2. **Draw the blueprint** from the chosen words: one top-down picture with the views a player gets numbered on it
   (`brakemans-cross.svg` is the example). The user scribbles on it until they like it. No game changes before that.
3. **Grey version**, on a branch: the layout in the real game as plain shapes (`object.grey_*`), including terrain
   (bend the water, raise the hill) and every NPC, shop and resource in its new spot. Point tests at things by key
   (`at = "object.cookfire"`), not by coordinates.
4. **Plan view.** `studio godot shot <png> --no-ui --at=x,y --plan=<tiles across>` (or `::plan` in the game) shows what
   was really built, colour-coded, with an arrow out of the front of anything that has one.
5. **Compare.** A fresh subagent gets the blueprint and the plan picture, nothing else. Prompt below. Fix, plan view
   again. The builder knows what they meant, so they see it whether or not it is there.
6. **Look from the ground** at each numbered view, and go through the checklist.
7. **The user walks it** and approves. Only then art, biggest first: kits and buildings, edges and ground, props and
   light last.

## Checklist, before showing the user

- Screens, billboards, banners, signs, counters and benches face the people they are for, with room to stand in front.
- Stand where a player is put down (a cart, a tram, a door): the next place to go is in view or signposted.
- Lamp posts stand at the edge of a street with the arm over it. The plan view rings the ones that don't in red.
- Nothing faces a wall, hangs over a roof or cuts through cargo or another building.
- Places people wait or work (platform, counter, step) still have room for several players.
- Each view that is meant to be hidden is hidden from every way in, not just the main one. Look for a second path.
- A wall round something closes, or its gap is on purpose.
- A path leads all the way to the thing it is for.

## Prompts

Mood and layout (step 1), filling in the brackets:

> Read docs/world/world.md and docs/world/blueprints/direction.md. [Place] is [what the game already needs there:
> who lives in it, what is done there, what connects to it]. Propose two or three different ways it could be. For each:
> why it exists where it does, who built it and out of what, what you see first when you arrive, what is hidden and
> revealed later, the route people wear into it, and three details that tell its history. Words only: no drawings,
> coordinates or code. Say which you would pick and why.

Compare (step 5):

> Look at two images and nothing else: the blueprint at [path] and a colour-coded top-down plan of what was built at
> [path] (north up, grid in metres, pink arrows show which way a thing faces). It is grey-boxed: ignore art. It need not
> be 1:1. [Deliberate changes.] Report what would matter to someone walking through: layout, sight lines, paths that
> exist or don't, landmarks in the wrong relation, overlaps, things facing a wall. At most 8, ranked, each with grid
> coordinates and a concrete fix. Say when something might be an artifact of the drawing.
