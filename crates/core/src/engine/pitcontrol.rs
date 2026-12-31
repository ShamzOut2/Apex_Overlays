//! Pit stop controls: set up the next stop from a hotkey or a wheel button instead of the
//! game's black box (iRacing). Each action reads what is set now and works out the pit
//! commands that change it, with a short message to show on the overlays.

use serde::{Deserialize, Serialize};

/// One iRacing pit command (irsdk_PitCommandMode with its value).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PitCmd {
    /// Untick everything.
    Clear,
    Tearoff,
    /// Fuel to add (litres), ticked.
    Fuel(f32),
    /// Change a tyre (0 LF, 1 RF, 2 LR, 3 RR) at a pressure (kPa; 0: as set).
    Tyre(usize, f32),
    ClearTyres,
    FastRepair,
    ClearTearoff,
    ClearFastRepair,
    ClearFuel,
    /// Tyre compound (the game's index).
    Compound(i32),
}

impl PitCmd {
    /// The same as an iRacing chat command (pit macro): "#fuel 42l", "#lf 172k", "#-ws".
    /// `compounds`: the car's compound indexes in order (the chat counts them from 1).
    pub fn chat(&self, compounds: &[i32]) -> String {
        const T: [&str; 4] = ["lf", "rf", "lr", "rr"];
        match *self {
            PitCmd::Clear => "#clear".into(),
            PitCmd::Tearoff => "#ws".into(),
            PitCmd::Fuel(l) => format!("#fuel {}l", l.round().max(1.0)),
            PitCmd::Tyre(i, kpa) if kpa > 0.0 => format!("#{} {}k", T[i.min(3)], kpa.round()),
            PitCmd::Tyre(i, _) => format!("#{}", T[i.min(3)]),
            PitCmd::ClearTyres => "#cleartires".into(),
            PitCmd::FastRepair => "#fr".into(),
            PitCmd::ClearTearoff => "#-ws".into(),
            PitCmd::ClearFastRepair => "#-fr".into(),
            PitCmd::ClearFuel => "#-fuel".into(),
            PitCmd::Compound(c) => format!("#tc {}", compounds.iter().position(|x| *x == c).map_or(c + 1, |p| p as i32 + 1)),
        }
    }

    /// irsdk_PitCommandMode and its value.
    pub fn code(&self) -> (i32, i32) {
        match *self {
            PitCmd::Clear => (0, 0),
            PitCmd::Tearoff => (1, 0),
            PitCmd::Fuel(l) => (2, l.round().max(1.0) as i32),
            PitCmd::Tyre(i, kpa) => (3 + i.min(3) as i32, kpa.round().max(0.0) as i32),
            PitCmd::ClearTyres => (7, 0),
            PitCmd::FastRepair => (8, 0),
            PitCmd::ClearTearoff => (9, 0),
            PitCmd::ClearFastRepair => (10, 0),
            PitCmd::ClearFuel => (11, 0),
            PitCmd::Compound(c) => (12, c),
        }
    }
}

/// How much each press changes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct PitControls {
    /// Fuel added or taken off per press (litres).
    pub fuel_step: f32,
    /// Tyre pressure up or down per press (kPa; 6.9 kPa = 1 psi).
    pub pressure_step: f32,
    /// Extra fuel on top of the calculator's amount (laps of fuel).
    pub plan_extra_laps: f32,
    /// How changes reach the game: "direct" (iRacing's pit commands) or "chat" (typed as pit
    /// macros into iRacing's chat; iRacing must be the active window).
    pub method: String,
}

impl Default for PitControls {
    fn default() -> Self {
        Self { fuel_step: 1.0, pressure_step: 6.9, plan_extra_laps: 0.0, method: "direct".into() }
    }
}

/// The black box as it is now.
#[derive(Debug, Clone, Default)]
pub struct PitState {
    /// PitSvFlags: tyres LF 0x01, RF 0x02, LR 0x04, RR 0x08, fuel 0x10, tear-off 0x20, fast repair 0x40.
    pub flags: u32,
    /// Fuel to add as set (litres).
    pub fuel: f32,
    pub level: f32,
    pub capacity: f32,
    /// Pressures set (kPa; 0: not known).
    pub pressures: [f32; 4],
    pub compound: i32,
    /// The car's compounds: (index, name).
    pub compounds: Vec<(i32, String)>,
    /// The fuel calculator's amount to add (litres), and the use per lap.
    pub plan: Option<f32>,
    pub per_lap: Option<f32>,
    /// Show fuel in gallons and pressures in psi.
    pub imperial: bool,
    /// iRacing's auto fuel is on.
    pub auto_fuel: bool,
    /// The stint planner's next stop: litres to add and new tyres (None: no plan, or no more
    /// stops in it).
    pub plan_stop: Option<(f32, bool)>,
}

/// Auto fuel on / off: iRacing has it only as a chat command.
pub const AUTO_FUEL_CHAT: &str = "#!autofuel";

const FUEL: u32 = 0x10;
const TEAROFF: u32 = 0x20;
const FAST_REPAIR: u32 = 0x40;
const CORNERS: [&str; 4] = ["LF", "RF", "LR", "RR"];

/// The pit stop actions: id, name, group (for hotkey lists and SimHub).
pub const ACTIONS: &[(&str, &str, &str)] = &[
    ("fuelPlan", "Fuel: the calculator's amount", "fuel"),
    ("planStop", "Next stop as planned (stint planner): fuel and tyres", "fuel"),
    ("fuelAdd", "Fuel: add more", "fuel"),
    ("fuelRemove", "Fuel: add less", "fuel"),
    ("fuelFull", "Fuel: fill up", "fuel"),
    ("fuelToggle", "Fuel: on / off", "fuel"),
    ("autoFuelToggle", "Auto fuel: on / off", "fuel"),
    ("tearoffToggle", "Windscreen tear-off: on / off", "fuel"),
    ("fastRepairToggle", "Fast repair: on / off", "fuel"),
    ("pitClear", "Clear everything", "fuel"),
    ("tyresAll", "Tyres: all four on / off", "tyres"),
    ("tyresFront", "Tyres: fronts on / off", "tyres"),
    ("tyresRear", "Tyres: rears on / off", "tyres"),
    ("tyresLeft", "Tyres: lefts on / off", "tyres"),
    ("tyresRight", "Tyres: rights on / off", "tyres"),
    ("tyreLF", "Tyre: left front on / off", "tyres"),
    ("tyreRF", "Tyre: right front on / off", "tyres"),
    ("tyreLR", "Tyre: left rear on / off", "tyres"),
    ("tyreRR", "Tyre: right rear on / off", "tyres"),
    ("pressureUp", "Tyre pressures up", "tyres"),
    ("pressureDown", "Tyre pressures down", "tyres"),
    ("compoundNext", "Tyre compound: next", "tyres"),
];

pub fn is_pit_action(id: &str) -> bool {
    ACTIONS.iter().any(|a| a.0 == id)
}

fn litres(l: f32, imperial: bool) -> String {
    if imperial {
        format!("{:.1} gal", l * 0.264_172)
    } else {
        format!("{l:.1} L")
    }
}

fn pressure(kpa: f32, imperial: bool) -> String {
    if imperial {
        format!("{:.1} psi", kpa * 0.145_038)
    } else {
        format!("{} kPa", kpa.round())
    }
}

/// Tyres to change from a set: untick all, then tick each (iRacing cannot untick just one).
fn tyres_to(set: [bool; 4], pressures: Option<[f32; 4]>) -> Vec<PitCmd> {
    let mut out = vec![PitCmd::ClearTyres];
    for (i, on) in set.iter().enumerate() {
        if *on {
            out.push(PitCmd::Tyre(i, pressures.map_or(0.0, |p| p[i])));
        }
    }
    out
}

fn tyre_names(set: [bool; 4]) -> String {
    match set {
        [true, true, true, true] => "all four".into(),
        [false, false, false, false] => "none".into(),
        [true, true, false, false] => "fronts".into(),
        [false, false, true, true] => "rears".into(),
        [true, false, true, false] => "lefts".into(),
        [false, true, false, true] => "rights".into(),
        _ => CORNERS.iter().zip(set).filter(|(_, on)| *on).map(|(n, _)| *n).collect::<Vec<_>>().join(" "),
    }
}

/// The commands for an action, and what to tell the driver. None: not a pit action.
pub fn plan(action: &str, st: &PitState, cfg: &PitControls) -> Option<(Vec<PitCmd>, String)> {
    let fuel_on = st.flags & FUEL != 0;
    let tyres = [st.flags & 0x01 != 0, st.flags & 0x02 != 0, st.flags & 0x04 != 0, st.flags & 0x08 != 0];
    let imp = st.imperial;
    let cap = if st.capacity > 0.0 { st.capacity } else { 999.0 };
    let set_fuel = |l: f32, what: &str| -> (Vec<PitCmd>, String) {
        let l = l.clamp(0.0, cap);
        if l < 0.5 {
            (vec![PitCmd::ClearFuel], format!("{what}: no fuel"))
        } else {
            (vec![PitCmd::Fuel(l)], format!("{what}: {}", litres(l.round(), imp)))
        }
    };
    let toggle_group = |group: [bool; 4]| -> (Vec<PitCmd>, String) {
        let all_on = (0..4).all(|i| !group[i] || tyres[i]);
        let mut next = tyres;
        for i in 0..4 {
            if group[i] {
                next[i] = !all_on;
            }
        }
        (tyres_to(next, None), format!("Tyres: {}", tyre_names(next)))
    };
    let out = match action {
        "fuelPlan" => match st.plan {
            Some(p) => {
                let extra = st.per_lap.unwrap_or(0.0) * cfg.plan_extra_laps.max(0.0);
                set_fuel((p + extra).ceil(), "Fuel to finish")
            }
            None => (vec![], "Fuel: the calculator has no amount yet (a lap or two of fuel use first)".into()),
        },
        "planStop" => match st.plan_stop {
            Some((fuel, new_tyres)) => {
                // Fuel as planned (rounded up, never short), and all four tyres or none, kept
                // at their pressures.
                let (mut cmds, msg) = set_fuel(fuel.ceil(), "Planned stop");
                let set = [new_tyres; 4];
                cmds.extend(tyres_to(set, None));
                (cmds, format!("{msg}, tyres: {}", tyre_names(set)))
            }
            None => (vec![], "Planned stop: no plan in use, or no more stops in it".into()),
        },
        "fuelAdd" => set_fuel(if fuel_on { st.fuel } else { st.fuel.max(0.0) } + cfg.fuel_step.max(0.1), "Fuel"),
        "fuelRemove" => set_fuel(st.fuel - cfg.fuel_step.max(0.1), "Fuel"),
        "fuelFull" => (vec![PitCmd::Fuel(cap.min(999.0))], "Fuel: fill up".into()),
        "fuelToggle" => {
            if fuel_on {
                (vec![PitCmd::ClearFuel], "Fuel: off".into())
            } else {
                let l = if st.fuel >= 0.5 { st.fuel } else { st.plan.filter(|p| *p >= 0.5).unwrap_or(cfg.fuel_step.max(1.0)) };
                set_fuel(l, "Fuel")
            }
        }
        "tearoffToggle" => {
            if st.flags & TEAROFF != 0 {
                (vec![PitCmd::ClearTearoff], "Tear-off: off".into())
            } else {
                (vec![PitCmd::Tearoff], "Tear-off: on".into())
            }
        }
        "fastRepairToggle" => {
            if st.flags & FAST_REPAIR != 0 {
                (vec![PitCmd::ClearFastRepair], "Fast repair: off".into())
            } else {
                (vec![PitCmd::FastRepair], "Fast repair: on".into())
            }
        }
        "pitClear" => (vec![PitCmd::Clear], "Pit stop: nothing ticked".into()),
        // Only through the chat: see `AUTO_FUEL_CHAT`.
        "autoFuelToggle" => (vec![], if st.auto_fuel { "Auto fuel: off" } else { "Auto fuel: on" }.into()),
        "tyresAll" => toggle_group([true; 4]),
        "tyresFront" => toggle_group([true, true, false, false]),
        "tyresRear" => toggle_group([false, false, true, true]),
        "tyresLeft" => toggle_group([true, false, true, false]),
        "tyresRight" => toggle_group([false, true, false, true]),
        "tyreLF" => toggle_group([true, false, false, false]),
        "tyreRF" => toggle_group([false, true, false, false]),
        "tyreLR" => toggle_group([false, false, true, false]),
        "tyreRR" => toggle_group([false, false, false, true]),
        "pressureUp" | "pressureDown" => {
            if st.pressures.iter().all(|p| *p <= 0.0) {
                return Some((vec![], "Tyre pressures: this car's cannot be changed".into()));
            }
            let step = cfg.pressure_step.max(0.5) * if action == "pressureUp" { 1.0 } else { -1.0 };
            // The tyres ticked, or all four when none are.
            let set = if tyres.iter().any(|t| *t) { tyres } else { [true; 4] };
            let mut p = st.pressures;
            for i in 0..4 {
                if set[i] && p[i] > 0.0 {
                    p[i] = (p[i] + step).max(50.0);
                }
            }
            let shown: Vec<f32> = (0..4).filter(|i| set[*i]).map(|i| p[i]).collect();
            let all_same = shown.windows(2).all(|w| (w[0] - w[1]).abs() < 0.5);
            let what = if all_same { pressure(shown[0], imp) } else { format!("{}{}", if step > 0.0 { "+" } else { "" }, pressure(step, imp)) };
            (tyres_to(set, Some(p)), format!("Tyre pressures ({}): {what}", tyre_names(set)))
        }
        "compoundNext" => {
            if st.compounds.len() < 2 {
                return Some((vec![], "Tyre compound: this car has only one".into()));
            }
            let at = st.compounds.iter().position(|c| c.0 == st.compound).unwrap_or(0);
            let (idx, name) = &st.compounds[(at + 1) % st.compounds.len()];
            (vec![PitCmd::Compound(*idx)], format!("Tyre compound: {name}"))
        }
        _ => return None,
    };
    Some(out)
}

/// What a set of commands does to the black box (the built-in race simulator's, and tests).
pub fn apply(st: &mut PitState, cmds: &[PitCmd]) {
    for c in cmds {
        match *c {
            PitCmd::Clear => st.flags = 0,
            PitCmd::Tearoff => st.flags |= TEAROFF,
            PitCmd::Fuel(l) => {
                st.flags |= FUEL;
                st.fuel = l.round();
            }
            PitCmd::Tyre(i, kpa) => {
                st.flags |= 1 << i.min(3);
                if kpa > 0.0 {
                    st.pressures[i.min(3)] = kpa.round();
                }
            }
            PitCmd::ClearTyres => st.flags &= !0x0f,
            PitCmd::FastRepair => st.flags |= FAST_REPAIR,
            PitCmd::ClearTearoff => st.flags &= !TEAROFF,
            PitCmd::ClearFastRepair => st.flags &= !FAST_REPAIR,
            PitCmd::ClearFuel => st.flags &= !FUEL,
            PitCmd::Compound(i) => st.compound = i,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> PitState {
        PitState {
            flags: 0,
            fuel: 0.0,
            level: 20.0,
            capacity: 100.0,
            pressures: [165.0; 4],
            compound: 0,
            compounds: vec![(0, "Dry".into()), (1, "Wet".into())],
            plan: Some(41.3),
            per_lap: Some(3.0),
            imperial: false,
            auto_fuel: false,
            plan_stop: Some((61.2, true)),
        }
    }

    fn run(st: &mut PitState, action: &str) -> String {
        let (cmds, msg) = plan(action, st, &PitControls::default()).unwrap();
        apply(st, &cmds);
        msg
    }

    #[test]
    fn the_planned_stop() {
        let cfg = PitControls::default();
        let (cmds, msg) = plan("planStop", &state(), &cfg).unwrap();
        assert_eq!(cmds, vec![PitCmd::Fuel(62.0), PitCmd::ClearTyres, PitCmd::Tyre(0, 0.0), PitCmd::Tyre(1, 0.0), PitCmd::Tyre(2, 0.0), PitCmd::Tyre(3, 0.0)]);
        assert_eq!(msg, "Planned stop: 62.0 L, tyres: all four");
        let (cmds, msg) = plan("planStop", &PitState { plan_stop: Some((10.0, false)), ..state() }, &cfg).unwrap();
        assert_eq!(cmds, vec![PitCmd::Fuel(10.0), PitCmd::ClearTyres]);
        assert!(msg.ends_with("tyres: none"));
        let (cmds, _) = plan("planStop", &PitState { plan_stop: None, ..state() }, &cfg).unwrap();
        assert!(cmds.is_empty());
    }

    #[test]
    fn fuel() {
        let mut st = state();
        assert_eq!(run(&mut st, "fuelPlan"), "Fuel to finish: 42.0 L");
        assert_eq!((st.flags & FUEL, st.fuel), (FUEL, 42.0));
        assert_eq!(run(&mut st, "fuelAdd"), "Fuel: 43.0 L");
        assert_eq!(run(&mut st, "fuelRemove"), "Fuel: 42.0 L");
        assert_eq!(run(&mut st, "fuelToggle"), "Fuel: off");
        assert_eq!(st.flags & FUEL, 0);
        // Back on with the amount it had.
        assert_eq!(run(&mut st, "fuelToggle"), "Fuel: 42.0 L");
        // Down to nothing: unticked (an amount of 0 would mean "as set" to the game).
        st.fuel = 0.6;
        assert_eq!(run(&mut st, "fuelRemove"), "Fuel: no fuel");
        assert_eq!(st.flags & FUEL, 0);
        // Never more than the tank.
        st.fuel = 99.5;
        run(&mut st, "fuelAdd");
        assert_eq!(st.fuel, 100.0);
        // Extra laps on top of the calculator's amount.
        let cfg = PitControls { plan_extra_laps: 1.0, ..Default::default() };
        let (cmds, _) = plan("fuelPlan", &state(), &cfg).unwrap();
        assert_eq!(cmds, vec![PitCmd::Fuel(45.0)]);
        // In gallons.
        let st = PitState { imperial: true, ..state() };
        assert_eq!(plan("fuelPlan", &st, &PitControls::default()).unwrap().1, "Fuel to finish: 11.1 gal");
        // No amount yet: nothing sent.
        let st = PitState { plan: None, ..state() };
        assert!(plan("fuelPlan", &st, &PitControls::default()).unwrap().0.is_empty());
    }

    #[test]
    fn tyres() {
        let mut st = state();
        assert_eq!(run(&mut st, "tyresAll"), "Tyres: all four");
        assert_eq!(st.flags & 0x0f, 0x0f);
        assert_eq!(run(&mut st, "tyresAll"), "Tyres: none");
        assert_eq!(run(&mut st, "tyresFront"), "Tyres: fronts");
        assert_eq!(run(&mut st, "tyreLR"), "Tyres: LF RF LR");
        assert_eq!(run(&mut st, "tyresRear"), "Tyres: all four");
        assert_eq!(run(&mut st, "tyreRF"), "Tyres: LF LR RR");
        assert_eq!(run(&mut st, "tyresLeft"), "Tyres: RR");
        // Untick one: all unticked, the others ticked again.
        let (cmds, _) = plan("tyreRR", &state_with(0x0f), &PitControls::default()).unwrap();
        assert_eq!(cmds, vec![PitCmd::ClearTyres, PitCmd::Tyre(0, 0.0), PitCmd::Tyre(1, 0.0), PitCmd::Tyre(2, 0.0)]);
        // Pressures: the ticked tyres, or all four.
        let mut st = state();
        assert_eq!(run(&mut st, "pressureUp"), "Tyre pressures (all four): 172 kPa");
        assert_eq!(st.flags & 0x0f, 0x0f);
        let mut st = state_with(0x03);
        assert_eq!(run(&mut st, "pressureDown"), "Tyre pressures (fronts): 158 kPa");
        assert_eq!(st.pressures, [158.0, 158.0, 165.0, 165.0]);
        let st = PitState { pressures: [0.0; 4], ..state() };
        assert!(plan("pressureUp", &st, &PitControls::default()).unwrap().0.is_empty());
        // Compound round the list.
        let mut st = state();
        assert_eq!(run(&mut st, "compoundNext"), "Tyre compound: Wet");
        assert_eq!(run(&mut st, "compoundNext"), "Tyre compound: Dry");
    }

    #[test]
    fn toggles_and_codes() {
        let mut st = state();
        assert_eq!(run(&mut st, "tearoffToggle"), "Tear-off: on");
        assert_eq!(run(&mut st, "fastRepairToggle"), "Fast repair: on");
        assert_eq!(st.flags, TEAROFF | FAST_REPAIR);
        run(&mut st, "pitClear");
        assert_eq!(st.flags, 0);
        assert!(plan("nope", &st, &PitControls::default()).is_none());
        assert_eq!(PitCmd::Fuel(42.4).code(), (2, 42));
        assert_eq!(PitCmd::Tyre(3, 172.4).code(), (6, 172));
        assert_eq!(PitCmd::Compound(1).code(), (12, 1));
        assert!(ACTIONS.iter().all(|a| plan(a.0, &state(), &PitControls::default()).is_some()), "every action is planned");
        // As chat commands.
        let c = [0, 1];
        assert_eq!(PitCmd::Fuel(42.4).chat(&c), "#fuel 42l");
        assert_eq!(PitCmd::Tyre(0, 172.4).chat(&c), "#lf 172k");
        assert_eq!(PitCmd::Tyre(3, 0.0).chat(&c), "#rr");
        assert_eq!(PitCmd::ClearFuel.chat(&c), "#-fuel");
        assert_eq!(PitCmd::Compound(1).chat(&c), "#tc 2");
        assert_eq!(plan("autoFuelToggle", &state(), &PitControls::default()).unwrap().1, "Auto fuel: on");
    }

    fn state_with(flags: u32) -> PitState {
        PitState { flags, ..state() }
    }
}
