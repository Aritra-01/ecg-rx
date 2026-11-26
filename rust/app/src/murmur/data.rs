//! The page's own tables: what each condition is called, what the info panel
//! says about it, where the listening spots sit on the chest and how the valve
//! glyphs are hinged.
//!
//! None of these numbers are acoustic: the model crate decides how loud and how
//! long every sound is. What is here is presentation — names, copy, coordinates —
//! exactly as `heart-murmur-lab.html` carries it.

/// One auscultation site: its label, its anatomy note and its place on the
/// 200×200 chest map.
pub struct Site {
    pub id: &'static str,
    pub name: &'static str,
    pub where_: &'static str,
    pub x: f64,
    pub y: f64,
}

pub const SITES: [Site; 5] = [
    Site {
        id: "A",
        name: "Aortic area",
        where_: "2nd right intercostal space at the sternal border",
        x: 82.0,
        y: 52.0,
    },
    Site {
        id: "P",
        name: "Pulmonic area",
        where_: "2nd left intercostal space at the sternal border",
        x: 118.0,
        y: 52.0,
    },
    Site {
        id: "E",
        name: "Erb’s point",
        where_: "3rd left intercostal space at the sternal border",
        x: 118.0,
        y: 76.0,
    },
    Site {
        id: "T",
        name: "Tricuspid area",
        where_: "4th–5th intercostal space, lower left sternal border",
        x: 112.0,
        y: 102.0,
    },
    Site {
        id: "M",
        name: "Mitral area (apex)",
        where_: "5th intercostal space, mid-clavicular line",
        x: 148.0,
        y: 122.0,
    },
];

/// One bedside maneuver chip.
pub struct Maneuver {
    pub id: &'static str,
    pub name: &'static str,
    pub why: &'static str,
}

pub const MANEUVERS: [Maneuver; 5] = [
    Maneuver {
        id: "none",
        name: "Resting",
        why: "",
    },
    Maneuver {
        id: "insp",
        name: "Inspiration",
        why: "Breathing in pulls more blood into the right heart.",
    },
    Maneuver {
        id: "valsalva",
        name: "Valsalva / standing",
        why: "Straining or standing reduces blood returning to the heart (less preload).",
    },
    Maneuver {
        id: "squat",
        name: "Squatting",
        why: "Squatting raises venous return and systemic resistance.",
    },
    Maneuver {
        id: "handgrip",
        name: "Handgrip",
        why: "A sustained fist raises systemic resistance (afterload).",
    },
];

/// The seven paragraphs of the info panel.
pub struct Info {
    pub summary: &'static str,
    pub timing: &'static str,
    pub sound: &'static str,
    pub best: &'static str,
    pub radiation: &'static str,
    pub maneuvers: &'static str,
    pub clues: &'static str,
    pub causes: &'static str,
}

/// One condition: the copy the page shows, plus the per-site weights the
/// "how loud here" line needs.
pub struct Cond {
    pub id: &'static str,
    pub group: &'static str,
    pub name: &'static str,
    pub tag: &'static str,
    pub best: &'static str,
    pub radiation: &'static [&'static str],
    pub defects: &'static [&'static str],
    pub sites: &'static [(&'static str, f64)],
    pub info: Info,
}

/// The six radiation arrows the chest map can light up.
pub const RADIATION: [&str; 6] = ["carotid", "leftneck", "axilla", "back", "lsb", "rsb"];

/// The five defect callouts on the heart.
pub const DEFECTS: [&str; 5] = ["asd", "vsd", "pda", "coa", "hcm"];

pub const CONDS: [Cond; 14] = [
    Cond {
        id: "normal",
        group: "Normal",
        name: "Normal heart",
        tag: "No murmur",
        best: "M",
        radiation: &[],
        defects: &[],
        sites: &[],
        info: Info {
            summary: "Two sounds per beat. S1 (“lub”) is the mitral and tricuspid valves closing as the ventricles start to squeeze. S2 (“dub”) is the aortic and pulmonary valves closing as they relax. Breathing in delays pulmonary closure, so S2 splits into A2 and P2.",
            timing: "No murmur",
            sound: "Crisp S1 and S2",
            best: "S1 loudest at the apex, S2 loudest at the base (upper sternal borders)",
            radiation: "None",
            maneuvers: "Inspiration widens the split of S2; listen at the pulmonic area with Inspiration on and off",
            clues: "Physiological splitting of S2",
            causes: "None",
        },
    },
    Cond {
        id: "as",
        group: "Valvular",
        name: "Aortic stenosis",
        tag: "Systolic ejection murmur",
        best: "A",
        radiation: &["carotid"],
        defects: &[],
        sites: &[("A", 1.0), ("P", 0.7), ("E", 0.7), ("T", 0.45), ("M", 0.55)],
        info: Info {
            summary: "A narrowed, often calcified aortic valve makes the left ventricle eject through a small opening. Turbulence builds and fades with ejection, giving a diamond-shaped murmur between S1 and S2.",
            timing: "Mid-systolic, crescendo–decrescendo (diamond). The later it peaks, the more severe",
            sound: "Harsh, medium pitch",
            best: "Aortic area, 2nd right intercostal space",
            radiation: "Carotid arteries",
            maneuvers: "Louder with squatting or leg raise; softer with Valsalva, standing and handgrip",
            clues: "Ejection click (bicuspid valve), soft A2, S4, slow-rising weak pulse (pulsus parvus et tardus); angina, syncope and heart failure on exertion",
            causes: "Age-related calcification, bicuspid aortic valve, rheumatic heart disease",
        },
    },
    Cond {
        id: "ar",
        group: "Valvular",
        name: "Aortic regurgitation",
        tag: "Early diastolic murmur",
        best: "E",
        radiation: &["lsb"],
        defects: &[],
        sites: &[("A", 0.75), ("P", 0.6), ("E", 1.0), ("T", 0.65), ("M", 0.4)],
        info: Info {
            summary: "The aortic valve does not seal, so blood leaks back into the left ventricle as soon as it closes. The leak is fastest just after S2 and fades as the pressures even out.",
            timing: "Early diastolic, decrescendo, starting right after S2",
            sound: "High-pitched and blowing, easy to miss",
            best: "Erb’s point and left sternal border, patient sitting forward with breath held out",
            radiation: "Down the left sternal border toward the apex",
            maneuvers: "Louder with handgrip and squatting; softer with Valsalva",
            clues: "Wide pulse pressure, collapsing (water-hammer) pulse, head bobbing; Austin Flint rumble at the apex",
            causes: "Aortic root dilation (hypertension, Marfan syndrome), bicuspid valve, infective endocarditis, rheumatic disease",
        },
    },
    Cond {
        id: "ms",
        group: "Valvular",
        name: "Mitral stenosis",
        tag: "Diastolic rumble",
        best: "M",
        radiation: &[],
        defects: &[],
        sites: &[("M", 1.0), ("T", 0.5), ("E", 0.4), ("A", 0.2), ("P", 0.25)],
        info: Info {
            summary: "A narrowed mitral valve blocks filling of the left ventricle. The stiff valve snaps open after S2, blood rumbles through, and the murmur swells again when the atrium contracts.",
            timing: "Diastolic: opening snap, mid-diastolic rumble, then presystolic accentuation",
            sound: "Low-pitched rumble, heard with the bell",
            best: "Apex, with the patient rolled onto their left side",
            radiation: "Usually stays at the apex",
            maneuvers: "Louder with exercise, left lateral position and expiration; softer with Valsalva",
            clues: "Loud S1. A shorter gap between S2 and the opening snap means more severe stenosis. The presystolic swell disappears in atrial fibrillation",
            causes: "Rheumatic heart disease (by far the most common), mitral annular calcification",
        },
    },
    Cond {
        id: "mr",
        group: "Valvular",
        name: "Mitral regurgitation",
        tag: "Holosystolic murmur",
        best: "M",
        radiation: &["axilla"],
        defects: &[],
        sites: &[("M", 1.0), ("T", 0.6), ("E", 0.55), ("A", 0.3), ("P", 0.35)],
        info: Info {
            summary: "A leaky mitral valve lets the left ventricle push blood back into the left atrium for the whole of systole, so the murmur fills the gap between S1 and S2.",
            timing: "Holosystolic (pansystolic), flat plateau",
            sound: "High-pitched, blowing",
            best: "Apex",
            radiation: "Left axilla",
            maneuvers: "Louder with handgrip and squatting; softer with Valsalva and standing",
            clues: "Soft S1, S3 from volume overload, displaced apex beat",
            causes: "Mitral valve prolapse, ischaemic papillary muscle dysfunction, dilated left ventricle, rheumatic disease, endocarditis",
        },
    },
    Cond {
        id: "mvp",
        group: "Valvular",
        name: "Mitral valve prolapse",
        tag: "Click + late systolic murmur",
        best: "M",
        radiation: &["axilla"],
        defects: &[],
        sites: &[("M", 1.0), ("T", 0.6), ("E", 0.55), ("A", 0.3), ("P", 0.35)],
        info: Info {
            summary: "Floppy mitral leaflets balloon back into the left atrium during systole. The chordae tighten suddenly, making a click, and the valve then leaks for the rest of systole.",
            timing: "Mid-systolic click, then a late systolic murmur",
            sound: "Sharp click followed by a high-pitched murmur",
            best: "Apex",
            radiation: "Axilla, if it leaks",
            maneuvers: "Valsalva or standing (smaller ventricle) bring the click earlier and lengthen the murmur; squatting and handgrip delay it. Try it",
            clues: "Often young women; palpitations, atypical chest pain",
            causes: "Myxomatous degeneration, Marfan and Ehlers–Danlos syndromes, polycystic kidney disease",
        },
    },
    Cond {
        id: "tr",
        group: "Valvular",
        name: "Tricuspid regurgitation",
        tag: "Holosystolic murmur",
        best: "T",
        radiation: &["rsb"],
        defects: &[],
        sites: &[("T", 1.0), ("E", 0.6), ("M", 0.4), ("P", 0.35), ("A", 0.2)],
        info: Info {
            summary: "Blood leaks from the right ventricle back into the right atrium throughout systole. Breathing in sends more blood to the right heart, so the murmur gets louder.",
            timing: "Holosystolic, plateau",
            sound: "Blowing, medium pitch",
            best: "Tricuspid area, lower left sternal border",
            radiation: "Right sternal border, liver",
            maneuvers: "Louder with inspiration (Carvallo’s sign); softer with Valsalva",
            clues: "Giant v waves in the jugular pulse, pulsatile liver, leg swelling",
            causes: "Right ventricular dilation from pulmonary hypertension or left heart failure, endocarditis in IV drug use, rheumatic disease, Ebstein anomaly, carcinoid",
        },
    },
    Cond {
        id: "ps",
        group: "Valvular",
        name: "Pulmonary stenosis",
        tag: "Systolic ejection murmur",
        best: "P",
        radiation: &["leftneck"],
        defects: &[],
        sites: &[("P", 1.0), ("E", 0.7), ("A", 0.5), ("T", 0.4), ("M", 0.3)],
        info: Info {
            summary: "The right ventricle ejects through a narrowed pulmonary valve, producing a diamond-shaped murmur high on the left chest and a late, soft pulmonary closure sound.",
            timing: "Systolic ejection, crescendo–decrescendo",
            sound: "Harsh",
            best: "Pulmonic area, 2nd left intercostal space",
            radiation: "Left neck and shoulder, back",
            maneuvers: "Murmur louder with inspiration, while the ejection click gets softer (the only right-sided sound that does)",
            clues: "Ejection click, widely split S2 with a soft P2, right ventricular heave",
            causes: "Congenital (isolated or with Noonan syndrome), part of tetralogy of Fallot, carcinoid",
        },
    },
    Cond {
        id: "vsd",
        group: "Congenital and structural",
        name: "Ventricular septal defect",
        tag: "Holosystolic murmur",
        best: "T",
        radiation: &[],
        defects: &["vsd"],
        sites: &[("T", 1.0), ("E", 0.85), ("M", 0.55), ("P", 0.5), ("A", 0.35)],
        info: Info {
            summary: "A hole in the wall between the ventricles lets high-pressure blood jet from left to right throughout systole. Small holes make the loudest murmurs.",
            timing: "Holosystolic",
            sound: "Harsh, often with a palpable thrill",
            best: "Lower left sternal border, 3rd–4th intercostal space",
            radiation: "Across the front of the chest",
            maneuvers: "Louder with handgrip; softer with Valsalva",
            clues: "The most common congenital heart defect. Small muscular holes often close on their own; large untreated shunts can reverse (Eisenmenger syndrome)",
            causes: "Congenital (isolated, Down syndrome, fetal alcohol syndrome); septal rupture after a heart attack in adults",
        },
    },
    Cond {
        id: "asd",
        group: "Congenital and structural",
        name: "Atrial septal defect",
        tag: "Fixed split S2",
        best: "P",
        radiation: &[],
        defects: &["asd"],
        sites: &[("P", 1.0), ("E", 0.7), ("A", 0.4), ("T", 0.5), ("M", 0.3)],
        info: Info {
            summary: "Blood crosses from the left to the right atrium at low pressure, which is silent. The murmur comes from the extra blood flowing across a normal pulmonary valve, and the overloaded right side keeps S2 split by the same amount in every breath.",
            timing: "Systolic ejection (pulmonary flow); a mid-diastolic rumble at the lower left sternal border if the shunt is large",
            sound: "Soft, medium pitch",
            best: "Pulmonic area, upper left sternal border",
            radiation: "None",
            maneuvers: "The S2 split does not change with breathing. Toggle Inspiration to compare with the normal heart",
            clues: "Wide, fixed splitting of S2; paradoxical embolism, atrial arrhythmias",
            causes: "Ostium secundum (most common), ostium primum (Down syndrome), sinus venosus",
        },
    },
    Cond {
        id: "pda",
        group: "Congenital and structural",
        name: "Patent ductus arteriosus",
        tag: "Continuous murmur",
        best: "P",
        radiation: &["back"],
        defects: &["pda"],
        sites: &[("P", 1.0), ("E", 0.6), ("A", 0.55), ("T", 0.35), ("M", 0.3)],
        info: Info {
            summary: "The fetal duct between the aorta and pulmonary artery stays open. Aortic pressure is higher in both systole and diastole, so blood flows into the pulmonary artery all the time.",
            timing: "Continuous through S2, loudest around S2",
            sound: "“Machinery” murmur",
            best: "Left infraclavicular area and pulmonic area",
            radiation: "Back",
            maneuvers: "Louder with handgrip; softer with Valsalva",
            clues: "Bounding pulses, wide pulse pressure. Closed with indomethacin or ibuprofen; kept open with prostaglandin E1 when needed",
            causes: "Prematurity, congenital rubella, birth at high altitude",
        },
    },
    Cond {
        id: "coa",
        group: "Congenital and structural",
        name: "Coarctation of the aorta",
        tag: "Systolic murmur, back",
        best: "P",
        radiation: &["back"],
        defects: &["coa"],
        sites: &[("P", 1.0), ("E", 0.6), ("A", 0.6), ("T", 0.3), ("M", 0.3)],
        info: Info {
            summary: "The aorta is pinched just beyond the arch. Blood speeds through the narrowing in systole; in severe cases collateral arteries add a continuous murmur.",
            timing: "Systolic, may spill past S2",
            sound: "Harsh to soft",
            best: "Upper left sternal border and between the shoulder blades",
            radiation: "Back (interscapular)",
            maneuvers: "Little change with standard maneuvers",
            clues: "High blood pressure in the arms, weak and delayed femoral pulses, rib notching on X-ray; often a bicuspid aortic valve (click)",
            causes: "Congenital; strongly linked to Turner syndrome",
        },
    },
    Cond {
        id: "tof",
        group: "Congenital and structural",
        name: "Tetralogy of Fallot",
        tag: "Systolic ejection murmur",
        best: "E",
        radiation: &[],
        defects: &["vsd", "rvh"],
        sites: &[("E", 1.0), ("P", 0.85), ("T", 0.7), ("A", 0.5), ("M", 0.3)],
        info: Info {
            summary: "Four linked defects: VSD, an aorta that overrides the septum, right ventricular outflow obstruction and right ventricular hypertrophy. The murmur comes from the narrowed outflow; the large VSD itself is silent because the pressures are equal.",
            timing: "Systolic ejection, crescendo–decrescendo",
            sound: "Harsh",
            best: "Left sternal border, 2nd–3rd intercostal space",
            radiation: "None",
            maneuvers: "Squatting raises systemic resistance and pushes more blood to the lungs: louder murmur, less cyanosis",
            clues: "Single S2 (P2 inaudible), cyanosis, “tet spells” during which the murmur softens, boot-shaped heart on X-ray",
            causes: "Congenital; associated with 22q11 deletion (DiGeorge) syndrome",
        },
    },
    Cond {
        id: "hcm",
        group: "Congenital and structural",
        name: "Hypertrophic cardiomyopathy",
        tag: "Systolic, louder with Valsalva",
        best: "T",
        radiation: &[],
        defects: &["hcm"],
        sites: &[("T", 1.0), ("M", 0.85), ("E", 0.8), ("A", 0.4), ("P", 0.4)],
        info: Info {
            summary: "A thickened septum, together with the mitral leaflet pulled forward in systole, blocks the left ventricular outflow. Anything that makes the ventricle smaller worsens the obstruction.",
            timing: "Systolic ejection, crescendo–decrescendo",
            sound: "Harsh",
            best: "Lower left sternal border and apex",
            radiation: "Not to the carotids, unlike aortic stenosis",
            maneuvers: "Louder with Valsalva and standing; softer with squatting, leg raise and handgrip. The opposite of aortic stenosis",
            clues: "S4, bisferiens pulse, family history of sudden death in the young; often with mitral regurgitation",
            causes: "Autosomal dominant mutations in sarcomere proteins such as β-myosin heavy chain",
        },
    },
];

/// The valve glyphs: two leaflets hinged on `h`, `length` long, opened by a
/// rotation of up to `angle` degrees (sign `dir`), `av` for the two
/// atrioventricular valves.
pub struct Valve {
    pub id: &'static str,
    pub h: [(f64, f64); 2],
    pub length: f64,
    pub dir: f64,
    pub av: bool,
}

pub const VALVES: [Valve; 4] = [
    Valve {
        id: "tricuspid",
        h: [(80.0, 228.0), (185.0, 228.0)],
        length: 52.5,
        dir: 1.0,
        av: true,
    },
    Valve {
        id: "mitral",
        h: [(215.0, 228.0), (335.0, 228.0)],
        length: 60.0,
        dir: 1.0,
        av: true,
    },
    Valve {
        id: "pulmonary",
        h: [(33.0, 222.0), (57.0, 222.0)],
        length: 12.0,
        dir: -1.0,
        av: false,
    },
    Valve {
        id: "aortic",
        h: [(358.0, 222.0), (382.0, 222.0)],
        length: 12.0,
        dir: -1.0,
        av: false,
    },
];

/// One path the blood dots run along, and the gate that lets them through.
pub struct FlowLane {
    pub d: &'static str,
    pub class: &'static str,
    pub gate: &'static str,
    pub dots: usize,
}

pub const FLOW: [FlowLane; 7] = [
    FlowLane {
        d: "M112,128 Q124,176 132,214",
        class: "d",
        gate: "in",
        dots: 4,
    },
    FlowLane {
        d: "M132,214 Q134,262 128,314",
        class: "d",
        gate: "av",
        dots: 4,
    },
    FlowLane {
        d: "M120,332 Q60,322 45,262 V96 L22,58",
        class: "d",
        gate: "sl",
        dots: 9,
    },
    FlowLane {
        d: "M45,112 V96 L72,58",
        class: "d",
        gate: "sl",
        dots: 2,
    },
    FlowLane {
        d: "M292,128 Q284,176 275,214",
        class: "o",
        gate: "in",
        dots: 4,
    },
    FlowLane {
        d: "M275,214 Q276,268 282,332",
        class: "o",
        gate: "av",
        dots: 4,
    },
    FlowLane {
        d: "M300,352 Q358,326 368,272 L370,250 V75 Q370,35 330,35 H180 Q145,35 145,96",
        class: "o",
        gate: "slA",
        dots: 13,
    },
];

/// Looks a condition up by id.
pub fn cond(id: &str) -> Option<&'static Cond> {
    CONDS.iter().find(|cond| cond.id == id)
}

/// Looks a site up by id.
pub fn site(id: &str) -> Option<&'static Site> {
    SITES.iter().find(|site| site.id == id)
}

/// Looks a maneuver up by id.
pub fn maneuver(id: &str) -> Option<&'static Maneuver> {
    MANEUVERS.iter().find(|maneuver| maneuver.id == id)
}

/// `siteOf(obj, site)` — a missing or `None` weight reads as 0.5.
pub fn site_weight(table: &[(&'static str, f64)], id: &str) -> f64 {
    table
        .iter()
        .find(|(key, _)| *key == id)
        .map_or(0.5, |(_, weight)| *weight)
}
