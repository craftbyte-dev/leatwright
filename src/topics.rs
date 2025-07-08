//! Short notes on the trade and on the methods behind each calculation.

/// Every topic and its note, in the order they are listed.
pub const TOPICS: [(&str, &str); 25] = [
    ("overshot", "An overshot wheel takes its water over the top from the pentrough into buckets, and the weight of water held on the descending side turns it. The best are as tall as the fall allows after a short jet, with buckets a third to a half full and the rim moving at about a metre and a half a second. Faster, and the buckets tip their water out before the bottom; slower, and they overfill."),
    ("pitchback", "A pitchback or backshot wheel takes its water just short of the top and turns back towards the pentrough. It works as an overshot does, but its bottom moves the same way as the tail water, so it suffers less when the tail rises in flood."),
    ("breast", "A breast wheel takes its water part way down, over a sill into cells between paddles that turn in a close fitting curved breast. High breast wheels take it above the axle, low breast wheels below. The gap between paddle tips and breast lets water past without working: a centimetre or two costs a little, a worn breast a great deal."),
    ("undershot", "An undershot wheel has flat paddles pushed by water shooting under a sluice. At best, with the rim at half the jet's speed, it could take half the jet's energy; splash and slip under the paddles leave it with a quarter to a third of the fall's power."),
    ("poncelet", "Poncelet's wheel has curved blades the water runs up and falls back from, so its speed is turned round rather than merely stopped. On the same low fall it makes about twice what flat paddles do."),
    ("screw", "An Archimedes screw run as a turbine carries water down in the buckets between its blades, core and trough. Each bucket fills to the level at which it would spill over the core into the one below. Muysken's rule keeps the speed under 50 over the diameter in metres to the two thirds power, in rpm."),
    ("buckets", "Each bucket lies between two boards across the shrouds. A board rises straight from the sole for part of the depth and then leans back against the turn to its lip, so the mouth faces up on the descending side. In the turning wheel the water lies square to gravity and the centrifugal pull together, which tips it out sooner the faster the wheel turns."),
    ("hunting", "A pair of gears hunts when their tooth counts share no factor, so every cog meets every tooth of the other in turn and wear spreads evenly. Millwrights added or took off a cog to make a pair hunt. The train command searches for counts that hunt and bring the stones to speed."),
    ("stones", "Millstones were run so the skirt moved at about eight metres a second, so a big stone turns slower than a small one. A pair can grind only so much for the face it has, and the power it takes is what turning the runner empty needs plus the energy the grain needs to be broken: finer flour takes more."),
    ("dressing", "A stone's face is cut in harps of furrows. The master furrow of each harp runs from the eye to the skirt tangent to the draft circle; journeymen run parallel to it and stop at the next harp's master. Turned face down, the runner's furrows cross the bedstone's like scissors at an angle twice the arcsine of the draft over the radius."),
    ("leat", "A leat carries water from the river to the mill on a gentle fall. Too fast and it scours its bed; slower than about 0.3 m/s and it silts and weeds up. Its water surface is worked up from the pentrough by the standard step method, and its capacity is the flow at which the river level at the intake just suffices."),
    ("manning", "Manning's formula gives the flow in a channel from its section, roughness and fall: Q = A R^(2/3) S^(1/2) / n, with R the area over the wetted perimeter. The normal depth is the depth at which a long channel carries a flow steadily."),
    ("weirs", "Thin plate weirs follow Kindsvater and Carter's method, with small corrections to width and head. A broad crest passes critical depth on its top. A weir drowned by its tail passes less, by Villemonte's rule for thin plates; a broad crest stands its tail up to two thirds of its head first."),
    ("sluices", "Water leaving under a sharp edged gate contracts to 0.61 of the opening. With a low tail the jet runs free; once the tail stands higher than a jump from the jet could reach, the flow is found from energy upstream and momentum downstream together, and steps down a few per cent at the moment the jet drowns."),
    ("hands-off", "An abstraction licence leaves a hands off flow in the river untouched, allows a share of what is above it, caps the rate the leat may draw, and may cap the volume taken in a water year from October to September."),
    ("duration", "A flow duration curve gives the flow exceeded for each share of the time: Q95 is the flow exceeded ninety five days in a hundred, a measure of how low the stream runs. It is read here by Weibull plotting positions."),
    ("base-flow", "The base flow index is the share of a stream's flow that comes from ground water. It is found by the Institute of Hydrology's five day minimum method: block minima that sit well below their neighbours are joined to make the base flow."),
    ("tail-water", "When the river below rises over the bottom of the wheel, the fall is cut by as much and the buckets must push through the water standing in the pit, which drags at the rim. In a big flood the wheel stops altogether. The river's level follows its rating, fitted to gaugings at the tail."),
    ("rise-and-fall", "Levelling by rise and fall reduces each staff reading after the first in a set up as a rise or fall from the one before. The sum of backsights less foresights, of rises less falls, and the last level less the first must agree; a closed loop may miss its start by five millimetres times the root of the set ups."),
    ("generator", "A generator's losses are a fixed part there however lightly it is loaded and a part growing with the square of its load, so it does poorly on a trickle. The capacity factor is what it makes in a year over what it would make at full load all year."),
    ("crump", "A Crump weir has a triangular profile, sloping one in two upstream and one in five down, and is built across a river to gauge it. It passes its rated flow until the tail stands three quarters of the head over its crest, and less after that by a drowning factor, so it keeps gauging further into a flood than a broad crest."),
    ("intake", "The head gate lets water from the river into the leat. Its opening for a flow depends on the river above it and the leat's own level below, which the backwater from the pentrough sets: when the river rises the gate must be lowered to keep the leat from overfilling, and when the river stands no higher than the leat nothing comes in at all."),
    ("wear", "Stones are dressed again after so many tonnes of grain, fewer for soft stone than for French burr, and every dressing takes a little off the runner's face. A runner worn thin is too light to grind well and must be replaced."),
    ("costs", "The estimate prices a new wheel by the weight of its making, cogs and pinion teeth one by one, stones by the dressing, the leat by the metre, gates by their width and a generator by its rating. The rates are round figures for a first budget and a millwright's quotation replaces every one of them."),
    ("inertia", "A wheel's rim, buckets and sole lie near its rim and its arms run out from the axle, so it is a great flywheel: it runs evenly, comes up to speed only as fast as the water's torque can turn it, and runs on for a while after the shuttle is shut, against the friction of its gudgeons."),
];

/// The note on a topic, if there is one.
pub fn note(topic: &str) -> Option<&'static str> {
    let key = topic.trim().to_ascii_lowercase().replace([' ', '_'], "-");
    TOPICS.iter().find(|(t, _)| *t == key).map(|(_, n)| *n)
}

/// The topic whose name is nearest to `topic`, by the letters they share in order.
pub fn nearest(topic: &str) -> &'static str {
    let key = topic.to_ascii_lowercase();
    let score = |name: &str| {
        let (a, b): (Vec<char>, Vec<char>) = (key.chars().collect(), name.chars().collect());
        let mut table = vec![vec![0usize; b.len() + 1]; a.len() + 1];
        for i in 1..=a.len() {
            for j in 1..=b.len() {
                table[i][j] = if a[i - 1] == b[j - 1] {
                    table[i - 1][j - 1] + 1
                } else {
                    table[i - 1][j].max(table[i][j - 1])
                };
            }
        }
        table[a.len()][b.len()]
    };
    TOPICS
        .iter()
        .map(|(t, _)| *t)
        .max_by_key(|t| score(t))
        .unwrap_or("overshot")
}

/// Wrap text at `width` columns.
pub fn wrap(text: &str, width: usize) -> String {
    let mut out = String::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            out.push_str(&line);
            out.push('\n');
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        out.push_str(&line);
        out.push('\n');
    }
    out
}
