# leatwright

Design and restoration calculations for watermills: the leat that brings the water, the
weirs and sluices that hold and measure it, the wheel that turns it into work, the gearing
that carries the work to the stones, and the stones themselves.

It is written for millwrights, mill trusts and engineers looking at a mill that has stood
idle and asking what it could do again: how much water the stream gives through the year,
what a licence would leave in the river, which kind of wheel suits the fall, how a set of
gears should be cut so every pair hunts, and how much flour a day's work would grind.

## Building

leatwright is a single Rust program with no system dependencies.

```
cargo build --release
./target/release/leatwright --help
```

Rust 1.84 or later is needed. Every quantity is written with its unit, as on a drawing, and
lengths may be given in feet and inches as old drawings give them: `14 ft 6 in` or `14'6"`.
Reports are metric unless `--imperial` is given, or the mill file asks for imperial.

## A few calculations

```
$ leatwright convert "14 ft 6 in" m
4.4196 m    (a length)
```

A thin plate V notch, the usual way to gauge a small stream:

```
$ leatwright weir --vnotch 90 --head "150 mm"
weir:            90 degree V notch
head over crest: 0.150 m
flow:            0.012 m3/s
```

A corn mill train from wheelshaft to stone spindle. Every pair here hunts: no two tooth
counts share a factor, so each cog meets every tooth in turn.

```
$ leatwright gears --pit 97 --wallower 33 --spur 121 --nut 19 --pitch "4 in" --spur-pitch "3 in" --rpm "6 rpm"
gear              teeth  pitch circle    turns at  hunts
pit wheel            97       3137 mm    6.00 rpm    yes
wallower             33       1067 mm   17.64 rpm    yes
great spur wheel    121       2935 mm   17.64 rpm    yes
stone nut            19        461 mm  112.32 rpm    yes

stones turn 18.72 times as fast as the wheel, at 112.32 rpm
```

Every kind of wheel sized for a site and run through its own model:

```
$ leatwright compare --head "15 ft" --flow "150 l/s"
0.150 m3/s falling 4.572 m: 6.72 kW in the water

kind         diameter     width      speed    power  efficiency  note
overshot      4.072 m   1.090 m   7.50 rpm  4.20 kW         62%
high-breast   5.629 m   0.508 m   4.95 rpm  5.11 kW         76%
low-breast    8.000 m   0.498 m   7.08 rpm  4.39 kW         65%  outside its usual range
poncelet      4.000 m   0.088 m          -        -           -  cannot be built: so little water would want a wheel only 88 mm wide
undershot     4.000 m   0.088 m          -        -           -  cannot be built: so little water would want a wheel only 88 mm wide
screw         0.806 m  12.205 m  51.20 rpm  5.43 kW         81%
(for a screw the width column is its length)
```

## A whole mill

A mill is described in a TOML file: the river and its flow record, the licence, the leat
reach by reach, the wheel, the gearing, the shaft, the stones, the pond and the tail. See
`examples/cleave-end.toml` for a two pair corn mill with every part filled in, and
`leatwright new` for a first file sized for a site of your own.

```
$ leatwright check examples/cleave-end.toml
warning: leat: upper leat: 0.25 m/s is slow enough to silt and weed up
Cleave End Mill: 0 faults, 1 warning
```

The commands that work a mill file are `info`, `leat`, `intake`, `pond`, `day`, `tail`,
`year`, `generate`, `budget`, `cost`, `check` and `report`. `report --generator 3kW
--drawings DIR` writes a whole restoration report with an estimate, a year's generation and
drawings of the wheel, the duration curve and the leat. `leatwright examples` prints a worked
example of every command, and `leatwright list` the catalogues of linings, cog woods, stones,
products, screens, kinds of wheel, machines and units.

Four example mills come with it: Cleave End, an overshot corn mill with its flow record,
gaugings, level book and every part filled in; Brindle Weir, a high breast wheel with a
culvert in its leat; Marrowby, a Poncelet wheel on a low fall; and Wetherhope, a pitchback
on the same stream as Cleave End, below datum, with a pond and a generator.

## The methods

```
$ leatwright explain hunting
A pair of gears hunts when their tooth counts share no factor, so every cog
meets every tooth of the other in turn and wear spreads evenly. Millwrights
added or took off a cog to make a pair hunt. The train command searches for
counts that hunt and bring the stones to speed.
```

`leatwright explain` lists every topic. In brief: Manning's formula and the standard step
method for the leat; Kindsvater and Carter for thin plate weirs, Villemonte for drowned ones;
energy and momentum for drowned sluice gates; Weibull plotting positions for the duration
curve and the Institute of Hydrology's five day minimum method for the base flow index; the
water held in each bucket found by clipping its section at the spill level, tipped by the
centrifugal pull; Rorres's spill condition for the Archimedes screw, integrated in
coordinates that follow the helix; Lewis with Barth's speed factor for the cogs.

## Licence

MIT.
