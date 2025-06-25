mod common;

use common::close;
use leatwright::channel::{self, Section};
use leatwright::leat::{Leat, Reach};

fn mill_leat() -> Leat {
    let earth = channel::lining("earth").unwrap();
    let stone = channel::lining("dressed-stone").unwrap();
    let mut upper = Reach::new(
        "upper",
        380.0,
        0.19,
        Section::trapezoid(1.2, 1.5).unwrap(),
        earth,
    )
    .unwrap();
    upper.bank = Some(0.9);
    let lower = Reach::new(
        "by the mill",
        60.0,
        0.03,
        Section::rectangle(1.1).unwrap(),
        stone,
    )
    .unwrap();
    Leat::new(12.0, vec![upper, lower]).unwrap()
}

#[test]
fn lengths_falls_and_bed_levels() {
    let l = mill_leat();
    close(l.length(), 440.0, 1e-12);
    close(l.fall(), 0.22, 1e-12);
    let z = l.bed_levels();
    assert_eq!(z.len(), 3);
    close(z[1], 11.81, 1e-12);
    close(z[2], 11.78, 1e-12);
    close(l.reaches[0].slope(), 0.0005, 1e-12);
}

#[test]
fn uniform_flow_reach_by_reach() {
    let l = mill_leat();
    let rows = l.uniform(0.25).unwrap();
    assert_eq!(rows.len(), 2);
    for (row, r) in rows.iter().zip(&l.reaches) {
        close(
            channel::manning_flow(&r.section, row.depth, r.lining.manning_n, r.slope()),
            0.25,
            1e-9,
        );
    }
    let fb = rows[0].freeboard.unwrap();
    close(fb, 0.9 - rows[0].depth, 1e-12);
    assert!(rows[1].freeboard.is_none());
    close(
        l.delivered_level(0.25).unwrap(),
        11.78 + rows[1].depth,
        1e-12,
    );
}

#[test]
fn a_slow_earth_leat_is_noted_for_silting() {
    let rows = mill_leat().uniform(0.05).unwrap();
    assert!(
        rows[0].notes.iter().any(|n| n.contains("silt")),
        "{:?}",
        rows[0].notes
    );
}

#[test]
fn a_steep_earth_reach_is_noted_for_scour() {
    let earth = channel::lining("earth").unwrap();
    let r = Reach::new("steep", 50.0, 0.5, Section::rectangle(0.8).unwrap(), earth).unwrap();
    let rows = Leat::new(5.0, vec![r]).unwrap().uniform(0.4).unwrap();
    assert!(
        rows[0].notes.iter().any(|n| n.contains("scour")),
        "{:?}",
        rows[0].notes
    );
}

#[test]
fn a_full_leat_is_noted_for_freeboard() {
    let rows = mill_leat().uniform(1.5).unwrap();
    assert!(
        rows[0].notes.iter().any(|n| n.contains("freeboard")),
        "{:?}",
        rows[0].notes
    );
}

#[test]
fn errors_name_the_reach() {
    let conc = channel::lining("concrete").unwrap();
    let pipe = Reach::new(
        "road culvert",
        12.0,
        0.01,
        Section::circle(0.3).unwrap(),
        conc,
    )
    .unwrap();
    let err = Leat::new(3.0, vec![pipe])
        .unwrap()
        .uniform(1.0)
        .unwrap_err();
    assert!(err.to_string().starts_with("reach road culvert"), "{err}");
}

#[test]
fn reaches_and_leats_refuse_nonsense() {
    let earth = channel::lining("earth").unwrap();
    let s = Section::rectangle(1.0).unwrap();
    assert!(Reach::new("x", 0.0, 0.1, s, earth).is_err());
    assert!(Reach::new("x", 10.0, 0.0, s, earth).is_err());
    assert!(Reach::new("x", 10.0, 11.0, s, earth).is_err());
    assert!(Leat::new(1.0, vec![]).is_err());
    let r = Reach::new("x", 10.0, 0.1, s, earth).unwrap();
    assert!(Leat::new(f64::NAN, vec![r]).is_err());
}

#[test]
fn every_lining_scours_faster_than_silt_settles() {
    for l in channel::LININGS {
        assert!(l.scour_velocity > channel::SILTING_VELOCITY, "{}", l.name);
    }
}

#[test]
fn a_profile_held_at_normal_depth_stays_at_normal_depth() {
    let earth = channel::lining("earth").unwrap();
    let r = Reach::new("long", 1000.0, 0.5, Section::rectangle(1.5).unwrap(), earth).unwrap();
    let l = Leat::new(10.0, vec![r]).unwrap();
    let yn = l.uniform(0.4).unwrap()[0].depth;
    let p = l.backwater(0.4, 9.5 + yn).unwrap();
    assert_eq!(p.len(), 41);
    for pt in &p {
        close(pt.depth, yn, 2e-3);
    }
    close(p[0].chainage, 0.0, 1e-9);
    close(p[40].chainage, 1000.0, 1e-9);
}

#[test]
fn holding_the_end_up_backs_water_up_the_leat() {
    let l = mill_leat();
    let free = l.uniform(0.25).unwrap();
    let held = l.backwater(0.25, 11.78 + 0.8).unwrap();
    // deeper everywhere than normal depth, deepest at the end, levels falling downstream
    assert!(held[0].depth > free[0].depth);
    for w in held.windows(2) {
        assert!(w[1].level <= w[0].level + 1e-9, "{:?}", w);
    }
    close(held.last().unwrap().depth, 0.8, 1e-12);
}

#[test]
fn a_low_end_level_falls_freely_from_critical_depth() {
    let l = mill_leat();
    let p = l.backwater(0.25, 0.0).unwrap();
    let yc = channel::critical_depth(&l.reaches[1].section, 0.25).unwrap();
    close(p.last().unwrap().depth, yc, 1e-12);
    // drawn down near the end, but back to about normal depth far upstream
    let yn = l.uniform(0.25).unwrap()[0].depth;
    close(p[0].depth, yn, 0.02);
}

#[test]
fn intake_level_and_capacity_invert_each_other() {
    let l = mill_leat();
    let end = 11.78 + 0.45;
    let need = l.intake_level_for(0.3, end).unwrap();
    assert!(need > l.backwater(0.3, end).unwrap()[0].level);
    close(l.capacity(need, end).unwrap(), 0.3, 1e-6);
}

#[test]
fn capacity_rises_with_the_river() {
    let l = mill_leat();
    let end = 12.1;
    let low = l.capacity(12.3, end).unwrap();
    let high = l.capacity(12.5, end).unwrap();
    assert!(high > low && low > 0.0);
    assert_eq!(l.capacity(12.3, 12.4).unwrap(), 0.0);
    assert!(l.capacity(11.9, 11.0).is_err());
}

#[test]
fn a_culvert_drowned_by_the_tail_is_an_error() {
    let conc = channel::lining("concrete").unwrap();
    let pipe = Reach::new("road", 15.0, 0.02, Section::circle(0.6).unwrap(), conc).unwrap();
    let l = Leat::new(5.0, vec![pipe]).unwrap();
    let err = l.backwater(0.2, 6.0).unwrap_err();
    assert!(err.to_string().contains("crown"), "{err}");
    assert!(l.backwater(0.2, 5.0).is_ok());
}

use leatwright::leat;

#[test]
fn a_culvert_mouth_holds_the_water_up_behind_it() {
    let earth = channel::lining("earth").unwrap();
    let brick = channel::lining("brick").unwrap();
    let open = Reach::new("open", 200.0, 0.1, Section::rectangle(1.5).unwrap(), earth).unwrap();
    let pipe = Reach::new("culvert", 15.0, 0.01, Section::circle(0.9).unwrap(), brick).unwrap();
    let wide = Reach::new("wide", 15.0, 0.01, Section::rectangle(1.5).unwrap(), earth).unwrap();
    let with_pipe = Leat::new(10.0, vec![open.clone(), pipe.clone()]).unwrap();
    let without = Leat::new(10.0, vec![open.clone(), wide]).unwrap();
    let end = 9.89 + 0.5;
    let a = with_pipe.backwater(0.5, end).unwrap();
    let b = without.backwater(0.5, end).unwrap();
    assert!(a[0].level > b[0].level, "{} {}", a[0].level, b[0].level);
    let v = 0.5 / Section::circle(0.9).unwrap().area(0.5);
    close(
        leat::junction_loss(0.5, &open, &pipe, 0.6, 0.5),
        0.5 * v * v / (2.0 * 9.806_65),
        1e-9,
    );
}

#[test]
fn junction_losses_are_smaller_speeding_up_than_slowing_down() {
    let earth = channel::lining("earth").unwrap();
    let narrow = Reach::new(
        "narrow",
        50.0,
        0.05,
        Section::rectangle(0.8).unwrap(),
        earth,
    )
    .unwrap();
    let wide = Reach::new("wide", 50.0, 0.05, Section::rectangle(2.0).unwrap(), earth).unwrap();
    let into_narrow = leat::junction_loss(0.4, &wide, &narrow, 0.4, 0.4);
    let into_wide = leat::junction_loss(0.4, &narrow, &wide, 0.4, 0.4);
    assert!(into_narrow > 0.0 && into_wide > 0.0);
    // the same change of velocity head costs three times as much slowing as speeding
    close(into_wide / into_narrow, 3.0, 1e-9);
}

#[test]
fn weed_by_midsummer_raises_an_earthen_leat() {
    let l = mill_leat();
    let summer = l.in_summer();
    assert!(summer.reaches[0].lining.manning_n > l.reaches[0].lining.manning_n);
    // the dressed stone reach grows no weed
    assert_eq!(
        summer.reaches[1].lining.manning_n,
        l.reaches[1].lining.manning_n
    );
    let (w, s) = (l.uniform(0.25).unwrap(), summer.uniform(0.25).unwrap());
    assert!(s[0].depth > w[0].depth);
    assert!(channel::lining("earth").unwrap().grows_weed());
    assert!(!channel::lining("brick").unwrap().grows_weed());
}
