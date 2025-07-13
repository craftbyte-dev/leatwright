//! Properties that must hold for any sensible input, checked over seeded random cases.
mod common;

use common::{close, Rng};
use leatwright::bucket::Buckets;
use leatwright::channel::{self, Section};
use leatwright::fit::{self, Gauging};
use leatwright::gear::{self, Ranges};
use leatwright::pond::Pond;
use leatwright::sluice::Gate;
use leatwright::tail::Rating;
use leatwright::weir::Weir;

fn section(r: &mut Rng) -> Section {
    match r.int(0, 2) {
        0 => Section::rectangle(r.range(0.3, 3.0)).unwrap(),
        1 => Section::trapezoid(r.range(0.0, 2.5), r.range(0.5, 3.0)).unwrap(),
        _ => Section::circle(r.range(0.6, 2.0)).unwrap(),
    }
}

#[test]
fn normal_depth_carries_its_flow_and_rises_with_it() {
    let mut r = Rng::new(1);
    let mut checked = 0;
    for _ in 0..200 {
        let s = section(&mut r);
        let (n, slope) = (r.range(0.012, 0.04), r.range(1e-4, 5e-3));
        let q1 = r.range(0.01, 0.3);
        let q2 = q1 * r.range(1.1, 2.0);
        let (Ok(y1), Ok(y2)) = (
            channel::normal_depth(&s, q1, n, slope),
            channel::normal_depth(&s, q2, n, slope),
        ) else {
            continue;
        };
        close(channel::manning_flow(&s, y1, n, slope), q1, 1e-8);
        assert!(y2 > y1, "{s:?} {q1} {q2}");
        checked += 1;
    }
    assert!(checked > 150, "only {checked} cases checked");
}

#[test]
fn critical_depth_has_a_froude_number_of_one() {
    let mut r = Rng::new(2);
    let mut checked = 0;
    for _ in 0..200 {
        let s = section(&mut r);
        let q = r.range(0.01, 1.0);
        if let Ok(yc) = channel::critical_depth(&s, q) {
            close(channel::state(&s, q, yc).unwrap().froude, 1.0, 1e-6);
            checked += 1;
        }
    }
    assert!(checked > 150, "only {checked} cases checked");
}

#[test]
fn every_weir_head_reads_back_from_its_flow() {
    let mut r = Rng::new(3);
    for _ in 0..200 {
        let w = match r.int(0, 2) {
            0 => {
                let c = r.range(0.5, 3.0);
                Weir::rectangular(c * r.range(0.2, 1.0), c, r.range(0.2, 1.0)).unwrap()
            }
            1 => Weir::v_notch(r.range(20.0, 100.0)).unwrap(),
            _ => Weir::broad_crested(r.range(0.5, 5.0), r.range(0.8, 1.0)).unwrap(),
        };
        let h = r.range(0.02, 0.8);
        close(w.head(w.flow(h)).unwrap(), h, 1e-8);
        let tail = h * r.unit();
        assert!(w.drowned_flow(h, tail) <= w.flow(h) + 1e-15);
    }
}

#[test]
fn a_drowned_gate_never_passes_more_than_a_free_one() {
    let mut r = Rng::new(4);
    for _ in 0..200 {
        let up = r.range(0.4, 2.0);
        let g = Gate::new(r.range(0.3, 2.0), up * r.range(0.05, 0.8)).unwrap();
        let free = g.discharge(up, 0.0).unwrap();
        let tail = up * r.range(0.0, 0.98);
        let d = g.discharge(up, tail).unwrap();
        assert!(
            d.flow <= free.flow * (1.0 + 1e-9),
            "{g:?} up {up} tail {tail}"
        );
        assert!(d.coefficient > 0.0 && d.coefficient < 0.65);
    }
}

#[test]
fn buckets_only_lose_water_and_never_do_negative_work() {
    let mut r = Rng::new(5);
    for _ in 0..25 {
        let radius = r.range(1.2, 3.5);
        let b = Buckets::new(
            radius,
            radius * r.range(0.08, 0.2),
            r.int(24, 72),
            r.range(0.5, 2.5),
        )
        .unwrap()
        .shaped(r.range(0.0, 0.8), r.range(0.0, 0.9))
        .unwrap();
        let fill = b.area() * r.range(0.05, 0.9);
        let omega = r.range(0.0, 1.5);
        let ret = b.retention(fill, r.range(0.0, 0.4), omega).unwrap();
        for w in ret.held.windows(2) {
            assert!(w[1].area <= w[0].area + 1e-12);
        }
        assert!(ret.work >= -1e-9, "{b:?}: {}", ret.work);
        assert!(ret.held.last().unwrap().area <= 1e-12);
    }
}

#[test]
fn ponds_give_back_what_they_store() {
    let mut r = Rng::new(6);
    for _ in 0..100 {
        let n = r.int(2, 6);
        let mut levels = vec![r.range(0.0, 100.0)];
        let mut areas = vec![r.range(0.0, 500.0)];
        for _ in 1..n {
            levels.push(levels.last().unwrap() + r.range(0.1, 1.0));
            areas.push(areas.last().unwrap() + r.range(0.0, 800.0));
        }
        if *areas.last().unwrap() <= 0.0 {
            continue;
        }
        let p = Pond::new(levels, areas, Weir::broad_crested(2.0, 0.9).unwrap()).unwrap();
        let v = p.storage(p.crest()) * r.range(0.01, 1.2);
        close(p.storage(p.level_for(v).unwrap()), v, 1e-7);
    }
}

#[test]
fn a_rating_comes_back_from_clean_gaugings() {
    let mut r = Rng::new(7);
    for _ in 0..30 {
        let truth =
            Rating::new(r.range(1.0, 20.0), r.range(1.3, 2.6), r.range(10.0, 100.0)).unwrap();
        let g: Vec<Gauging> = (0..8)
            .map(|i| {
                let h = truth.zero + 0.1 + 0.15 * i as f64;
                Gauging {
                    level: h,
                    flow: truth.flow(h),
                }
            })
            .collect();
        let f = fit::fit(&g).unwrap();
        assert!(f.worst < 0.01, "{truth:?} fitted {:?}", f.rating);
    }
}

#[test]
fn searched_trains_always_hunt_and_hit_their_ratio() {
    let mut r = Rng::new(8);
    let mut checked = 0;
    for _ in 0..12 {
        let wheel = r.range(3.0, 10.0);
        let stone = r.range(90.0, 150.0);
        if let Ok(found) = gear::search(wheel, stone, 0.01, &Ranges::default(), 5) {
            for c in found {
                assert!((wheel * c.step_up() / stone - 1.0).abs() <= 0.01);
                assert_eq!(leatwright::numeric::gcd(c.pit as u64, c.wallower as u64), 1);
                assert_eq!(leatwright::numeric::gcd(c.spur as u64, c.nut as u64), 1);
                checked += 1;
            }
        }
    }
    assert!(checked > 30, "only {checked} trains checked");
}

#[test]
fn gauging_a_uniform_flow_gives_area_times_speed() {
    let mut r = Rng::new(9);
    for _ in 0..50 {
        let n = r.int(5, 40);
        let (width, depth, speed) = (r.range(0.5, 10.0), r.range(0.1, 2.0), r.range(0.05, 2.0));
        let mut vs = vec![leatwright::gauging::Vertical {
            distance: 0.0,
            depth: 0.0,
            velocity: 0.0,
        }];
        for i in 1..n {
            vs.push(leatwright::gauging::Vertical {
                distance: width * i as f64 / n as f64,
                depth,
                velocity: speed,
            });
        }
        vs.push(leatwright::gauging::Vertical {
            distance: width,
            depth: 0.0,
            velocity: 0.0,
        });
        let g = leatwright::gauging::mid_section(&vs).unwrap();
        close(
            g.flow,
            width * (n - 1) as f64 / n as f64 * depth * speed,
            1e-9,
        );
    }
}

#[test]
fn every_crump_head_reads_back_and_drowning_only_cuts() {
    let mut r = Rng::new(10);
    for _ in 0..150 {
        let w = Weir::crump(r.range(0.5, 20.0)).unwrap();
        let h = r.range(0.04, 1.5);
        close(w.head(w.flow(h)).unwrap(), h, 1e-8);
        let tail = h * r.unit();
        let d = w.drowned_flow(h, tail);
        assert!(d <= w.flow(h) * (1.0 + 1e-12) && d >= 0.0);
    }
}

#[test]
fn a_seasonal_licence_always_leaves_its_hands_off_flow() {
    use leatwright::licence::Licence;
    let mut r = Rng::new(11);
    for _ in 0..100 {
        let months: [f64; 12] = std::array::from_fn(|_| r.range(0.0, 0.5));
        let l = Licence::new(
            r.range(0.0, 0.3),
            r.range(0.1, 1.0),
            r.range(0.05, 1.0),
            None,
        )
        .unwrap()
        .seasonal(months)
        .unwrap();
        for m in 1..=12u32 {
            let river = r.range(0.0, 2.0);
            let left = river - l.take_in(m, river);
            assert!(
                left >= river.min(months[m as usize - 1]) - 1e-12,
                "month {m}"
            );
            assert!(l.take_in(m, river) <= l.max_rate + 1e-12);
        }
    }
}

#[test]
fn filling_a_gap_stays_between_its_ends() {
    use leatwright::date::Date;
    use leatwright::hydrology::Series;
    let mut r = Rng::new(12);
    for _ in 0..100 {
        let n = r.int(5, 60);
        let flows: Vec<Option<f64>> = (0..n)
            .map(|i| {
                if i > 0 && i < n - 1 && r.unit() < 0.3 {
                    None
                } else {
                    Some(r.range(0.1, 5.0))
                }
            })
            .collect();
        let s = Series::new(Date::new(2024, 1, 1).unwrap(), flows.clone()).unwrap();
        let (f, filled) = s.filled(n);
        assert_eq!(filled, flows.iter().filter(|q| q.is_none()).count());
        let lo = flows
            .iter()
            .flatten()
            .copied()
            .fold(f64::INFINITY, f64::min);
        let hi = flows.iter().flatten().copied().fold(0.0, f64::max);
        for q in f.flows.iter().flatten() {
            assert!(*q >= lo - 1e-12 && *q <= hi + 1e-12);
        }
    }
}

#[test]
fn collimation_always_agrees_with_rise_and_fall() {
    use leatwright::survey::{self, Reading};
    let mut r = Rng::new(13);
    for _ in 0..60 {
        let mut book = vec![Reading {
            station: "BM".into(),
            backsight: Some(r.range(0.5, 3.5)),
            intermediate: None,
            foresight: None,
            remark: String::new(),
        }];
        for k in 0..r.int(1, 15) {
            let change = r.unit() < 0.4;
            book.push(Reading {
                station: format!("S{k}"),
                backsight: change.then(|| r.range(0.5, 3.5)),
                intermediate: (!change).then(|| r.range(0.2, 3.8)),
                foresight: change.then(|| r.range(0.2, 3.8)),
                remark: String::new(),
            });
        }
        book.push(Reading {
            station: "END".into(),
            backsight: None,
            intermediate: None,
            foresight: Some(r.range(0.2, 3.8)),
            remark: String::new(),
        });
        let start = r.range(-50.0, 300.0);
        let rf = survey::reduce(&book, start).unwrap();
        assert!(rf.checks());
        let hc = survey::collimate(&book, start).unwrap();
        for (c, l) in hc.iter().zip(&rf.lines) {
            // levels agree to the micron whatever their size, so judge them absolutely
            assert!((c.level - l.level).abs() < 1e-9, "{} {}", c.level, l.level);
        }
    }
}
