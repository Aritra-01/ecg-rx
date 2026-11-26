// Heart murmur lab signal model — extracted verbatim from heart-murmur-lab.html by tools/extract-murmur.mjs.
// Do not edit by hand: the page is the reference, this file is its pure half.
// Nothing in the sliced region touches the DOM, a canvas or an AudioContext.
const SITES={
  A:{name:'Aortic area',where:'2nd right intercostal space at the sternal border',x:82,y:52},
  P:{name:'Pulmonic area',where:'2nd left intercostal space at the sternal border',x:118,y:52},
  E:{name:'Erb’s point',where:'3rd left intercostal space at the sternal border',x:118,y:76},
  T:{name:'Tricuspid area',where:'4th–5th intercostal space, lower left sternal border',x:112,y:102},
  M:{name:'Mitral area (apex)',where:'5th intercostal space, mid-clavicular line',x:148,y:122}
};
const S1SITE={M:1,T:.9,E:.75,P:.6,A:.6}, A2SITE={A:1,P:.9,E:.85,T:.6,M:.55}, P2SITE={P:1,E:.75,A:.5,T:.45,M:.25};

const MAN=[
  {id:'none',name:'Resting'},
  {id:'insp',name:'Inspiration',why:'Breathing in pulls more blood into the right heart.'},
  {id:'valsalva',name:'Valsalva / standing',why:'Straining or standing reduces blood returning to the heart (less preload).'},
  {id:'squat',name:'Squatting',why:'Squatting raises venous return and systemic resistance.'},
  {id:'handgrip',name:'Handgrip',why:'A sustained fist raises systemic resistance (afterload).'}
];

const CONDS=[
{id:'normal',group:'Normal',name:'Normal heart',tag:'No murmur',
 sites:{},best:'M',radiation:[],murmurs:[],extras:[],jets:[],valves:{},defects:[],man:{},
 info:{summary:'Two sounds per beat. S1 (“lub”) is the mitral and tricuspid valves closing as the ventricles start to squeeze. S2 (“dub”) is the aortic and pulmonary valves closing as they relax. Breathing in delays pulmonary closure, so S2 splits into A2 and P2.',
 timing:'No murmur',sound:'Crisp S1 and S2',best:'S1 loudest at the apex, S2 loudest at the base (upper sternal borders)',radiation:'None',maneuvers:'Inspiration widens the split of S2; listen at the pulmonic area with Inspiration on and off',clues:'Physiological splitting of S2',causes:'None'}},
{id:'as',group:'Valvular',name:'Aortic stenosis',tag:'Systolic ejection murmur',a2:.4,
 extras:[{type:'click',p:.07,g:.45},{type:'S4',p:1.88,g:.35}],
 murmurs:[{pts:[[.1,0],[.52,1],[.93,0]],f:230,q:.9,g:.9}],
 sites:{A:1,P:.7,E:.7,T:.45,M:.55},best:'A',radiation:['carotid'],
 valves:{aortic:'stenosis'},defects:[],jets:[{d:'M370,210 V108'}],
 man:{insp:.9,valsalva:.55,squat:1.3,handgrip:.7},
 info:{summary:'A narrowed, often calcified aortic valve makes the left ventricle eject through a small opening. Turbulence builds and fades with ejection, giving a diamond-shaped murmur between S1 and S2.',
 timing:'Mid-systolic, crescendo–decrescendo (diamond). The later it peaks, the more severe',sound:'Harsh, medium pitch',best:'Aortic area, 2nd right intercostal space',radiation:'Carotid arteries',maneuvers:'Louder with squatting or leg raise; softer with Valsalva, standing and handgrip',clues:'Ejection click (bicuspid valve), soft A2, S4, slow-rising weak pulse (pulsus parvus et tardus); angina, syncope and heart failure on exertion',causes:'Age-related calcification, bicuspid aortic valve, rheumatic heart disease'}},
{id:'ar',group:'Valvular',name:'Aortic regurgitation',tag:'Early diastolic murmur',a2:.8,
 murmurs:[{pts:[[1.01,0],[1.04,1],[1.6,.3],[1.97,0]],f:520,q:1.1,g:.75}],
 sites:{A:.75,P:.6,E:1,T:.65,M:.4},best:'E',radiation:['lsb'],
 valves:{aortic:'regurg'},defects:[],jets:[{d:'M370,228 Q366,268 318,302'}],
 man:{insp:.85,valsalva:.6,squat:1.2,handgrip:1.4},
 info:{summary:'The aortic valve does not seal, so blood leaks back into the left ventricle as soon as it closes. The leak is fastest just after S2 and fades as the pressures even out.',
 timing:'Early diastolic, decrescendo, starting right after S2',sound:'High-pitched and blowing, easy to miss',best:'Erb’s point and left sternal border, patient sitting forward with breath held out',radiation:'Down the left sternal border toward the apex',maneuvers:'Louder with handgrip and squatting; softer with Valsalva',clues:'Wide pulse pressure, collapsing (water-hammer) pulse, head bobbing; Austin Flint rumble at the apex',causes:'Aortic root dilation (hypertension, Marfan syndrome), bicuspid valve, infective endocarditis, rheumatic disease'}},
{id:'ms',group:'Valvular',name:'Mitral stenosis',tag:'Diastolic rumble',s1:1.5,
 extras:[{type:'snap',p:1.11,g:.7}],
 murmurs:[{pts:[[1.16,0],[1.24,.85],[1.5,.35],[1.75,.3],[1.96,.95],[2,0]],f:95,q:.8,g:.95,am:[22,.45]}],
 sites:{M:1,T:.5,E:.4,A:.2,P:.25},best:'M',radiation:[],
 valves:{mitral:'stenosis'},defects:[],jets:[{d:'M275,232 Q276,290 282,342'}],
 man:{insp:.9,valsalva:.6,squat:1.2,handgrip:1.15},
 info:{summary:'A narrowed mitral valve blocks filling of the left ventricle. The stiff valve snaps open after S2, blood rumbles through, and the murmur swells again when the atrium contracts.',
 timing:'Diastolic: opening snap, mid-diastolic rumble, then presystolic accentuation',sound:'Low-pitched rumble, heard with the bell',best:'Apex, with the patient rolled onto their left side',radiation:'Usually stays at the apex',maneuvers:'Louder with exercise, left lateral position and expiration; softer with Valsalva',clues:'Loud S1. A shorter gap between S2 and the opening snap means more severe stenosis. The presystolic swell disappears in atrial fibrillation',causes:'Rheumatic heart disease (by far the most common), mitral annular calcification'}},
{id:'mr',group:'Valvular',name:'Mitral regurgitation',tag:'Holosystolic murmur',s1:.6,
 extras:[{type:'S3',p:1.25,g:.4}],
 murmurs:[{pts:[[0,0],[.03,.85],[.95,.85],[1,0]],f:480,q:1,g:.7}],
 sites:{M:1,T:.6,E:.55,A:.3,P:.35},best:'M',radiation:['axilla'],
 valves:{mitral:'regurg'},defects:[],jets:[{d:'M275,222 Q270,180 302,146'}],
 man:{insp:.85,valsalva:.6,squat:1.2,handgrip:1.4},
 info:{summary:'A leaky mitral valve lets the left ventricle push blood back into the left atrium for the whole of systole, so the murmur fills the gap between S1 and S2.',
 timing:'Holosystolic (pansystolic), flat plateau',sound:'High-pitched, blowing',best:'Apex',radiation:'Left axilla',maneuvers:'Louder with handgrip and squatting; softer with Valsalva and standing',clues:'Soft S1, S3 from volume overload, displaced apex beat',causes:'Mitral valve prolapse, ischaemic papillary muscle dysfunction, dilated left ventricle, rheumatic disease, endocarditis'}},
{id:'mvp',group:'Valvular',name:'Mitral valve prolapse',tag:'Click + late systolic murmur',
 extras:[{type:'click',p:.55,g:.75}],
 murmurs:[{pts:[[.57,0],[.62,.6],[.98,.9],[1,0]],f:460,q:1,g:.65}],
 shift:{valsalva:-.22,squat:.15,handgrip:.12},
 sites:{M:1,T:.6,E:.55,A:.3,P:.35},best:'M',radiation:['axilla'],
 valves:{mitral:'prolapse'},defects:[],jets:[{d:'M275,222 Q270,180 302,146'}],
 man:{insp:.95,valsalva:1.2,squat:.8,handgrip:.85},
 info:{summary:'Floppy mitral leaflets balloon back into the left atrium during systole. The chordae tighten suddenly, making a click, and the valve then leaks for the rest of systole.',
 timing:'Mid-systolic click, then a late systolic murmur',sound:'Sharp click followed by a high-pitched murmur',best:'Apex',radiation:'Axilla, if it leaks',maneuvers:'Valsalva or standing (smaller ventricle) bring the click earlier and lengthen the murmur; squatting and handgrip delay it. Try it',clues:'Often young women; palpitations, atypical chest pain',causes:'Myxomatous degeneration, Marfan and Ehlers–Danlos syndromes, polycystic kidney disease'}},
{id:'tr',group:'Valvular',name:'Tricuspid regurgitation',tag:'Holosystolic murmur',
 murmurs:[{pts:[[0,0],[.03,.8],[.95,.8],[1,0]],f:300,q:.9,g:.65}],
 sites:{T:1,E:.6,M:.4,P:.35,A:.2},best:'T',radiation:['rsb'],
 valves:{tricuspid:'regurg'},defects:[],jets:[{d:'M132,222 Q128,180 106,148'}],
 man:{insp:1.6,valsalva:.6,squat:1.1,handgrip:1},
 info:{summary:'Blood leaks from the right ventricle back into the right atrium throughout systole. Breathing in sends more blood to the right heart, so the murmur gets louder.',
 timing:'Holosystolic, plateau',sound:'Blowing, medium pitch',best:'Tricuspid area, lower left sternal border',radiation:'Right sternal border, liver',maneuvers:'Louder with inspiration (Carvallo’s sign); softer with Valsalva',clues:'Giant v waves in the jugular pulse, pulsatile liver, leg swelling',causes:'Right ventricular dilation from pulmonary hypertension or left heart failure, endocarditis in IV drug use, rheumatic disease, Ebstein anomaly, carcinoid'}},
{id:'ps',group:'Valvular',name:'Pulmonary stenosis',tag:'Systolic ejection murmur',p2:.35,split:{exp:50,insp:85},
 extras:[{type:'click',p:.06,g:.55,insp:.35}],
 murmurs:[{pts:[[.1,0],[.45,1],[.95,0]],f:240,q:.9,g:.85}],
 sites:{P:1,E:.7,A:.5,T:.4,M:.3},best:'P',radiation:['leftneck'],
 valves:{pulmonary:'stenosis'},defects:[],jets:[{d:'M45,210 V118'}],
 man:{insp:1.45,valsalva:.6,squat:1.2,handgrip:.9},
 info:{summary:'The right ventricle ejects through a narrowed pulmonary valve, producing a diamond-shaped murmur high on the left chest and a late, soft pulmonary closure sound.',
 timing:'Systolic ejection, crescendo–decrescendo',sound:'Harsh',best:'Pulmonic area, 2nd left intercostal space',radiation:'Left neck and shoulder, back',maneuvers:'Murmur louder with inspiration, while the ejection click gets softer (the only right-sided sound that does)',clues:'Ejection click, widely split S2 with a soft P2, right ventricular heave',causes:'Congenital (isolated or with Noonan syndrome), part of tetralogy of Fallot, carcinoid'}},
{id:'vsd',group:'Congenital and structural',name:'Ventricular septal defect',tag:'Holosystolic murmur',
 murmurs:[{pts:[[0,0],[.03,.9],[.95,.95],[1,0]],f:260,q:.6,g:.95}],
 sites:{T:1,E:.85,M:.55,P:.5,A:.35},best:'T',radiation:[],
 valves:{},defects:['vsd'],jets:[{d:'M244,287 H150'}],
 man:{insp:.9,valsalva:.6,squat:1.2,handgrip:1.4},
 info:{summary:'A hole in the wall between the ventricles lets high-pressure blood jet from left to right throughout systole. Small holes make the loudest murmurs.',
 timing:'Holosystolic',sound:'Harsh, often with a palpable thrill',best:'Lower left sternal border, 3rd–4th intercostal space',radiation:'Across the front of the chest',maneuvers:'Louder with handgrip; softer with Valsalva',clues:'The most common congenital heart defect. Small muscular holes often close on their own; large untreated shunts can reverse (Eisenmenger syndrome)',causes:'Congenital (isolated, Down syndrome, fetal alcohol syndrome); septal rupture after a heart attack in adults'}},
{id:'asd',group:'Congenital and structural',name:'Atrial septal defect',tag:'Fixed split S2',p2:.85,split:{exp:60,insp:60},
 murmurs:[{pts:[[.1,0],[.42,.65],[.9,0]],f:230,q:.9,g:.65},{pts:[[1.12,0],[1.28,.4],[1.55,0]],f:95,q:.8,g:.6,sites:{T:1,E:.5,M:.4,P:.2,A:.1}}],
 sites:{P:1,E:.7,A:.4,T:.5,M:.3},best:'P',radiation:[],
 valves:{},defects:['asd'],jets:[{d:'M248,164 H150',env:.55},{d:'M45,210 V122'}],
 man:{insp:1.15,valsalva:.6,squat:1.1,handgrip:1},
 info:{summary:'Blood crosses from the left to the right atrium at low pressure, which is silent. The murmur comes from the extra blood flowing across a normal pulmonary valve, and the overloaded right side keeps S2 split by the same amount in every breath.',
 timing:'Systolic ejection (pulmonary flow); a mid-diastolic rumble at the lower left sternal border if the shunt is large',sound:'Soft, medium pitch',best:'Pulmonic area, upper left sternal border',radiation:'None',maneuvers:'The S2 split does not change with breathing. Toggle Inspiration to compare with the normal heart',clues:'Wide, fixed splitting of S2; paradoxical embolism, atrial arrhythmias',causes:'Ostium secundum (most common), ostium primum (Down syndrome), sinus venosus'}},
{id:'pda',group:'Congenital and structural',name:'Patent ductus arteriosus',tag:'Continuous murmur',
 murmurs:[{pts:[[0,.3],[.55,.65],[1,1],[1.5,.55],[2,.3]],f:320,q:.7,g:.8,am:[14,.4]}],
 sites:{P:1,E:.6,A:.55,T:.35,M:.3},best:'P',radiation:['back'],
 valves:{},defects:['pda'],jets:[{d:'M132,82 H62'}],
 man:{insp:.95,valsalva:.6,squat:1.15,handgrip:1.3},
 info:{summary:'The fetal duct between the aorta and pulmonary artery stays open. Aortic pressure is higher in both systole and diastole, so blood flows into the pulmonary artery all the time.',
 timing:'Continuous through S2, loudest around S2',sound:'“Machinery” murmur',best:'Left infraclavicular area and pulmonic area',radiation:'Back',maneuvers:'Louder with handgrip; softer with Valsalva',clues:'Bounding pulses, wide pulse pressure. Closed with indomethacin or ibuprofen; kept open with prostaglandin E1 when needed',causes:'Prematurity, congenital rubella, birth at high altitude'}},
{id:'coa',group:'Congenital and structural',name:'Coarctation of the aorta',tag:'Systolic murmur, back',
 extras:[{type:'click',p:.06,g:.35}],
 murmurs:[{pts:[[.2,0],[.7,.75],[1,.45],[1.18,0]],f:260,q:.8,g:.7}],
 sites:{P:1,E:.6,A:.6,T:.3,M:.3},best:'P',radiation:['back'],
 valves:{},defects:['coa'],jets:[{d:'M190,35 H168 Q145,35 145,88'}],
 man:{insp:1,valsalva:.75,squat:1.1,handgrip:1.1},
 info:{summary:'The aorta is pinched just beyond the arch. Blood speeds through the narrowing in systole; in severe cases collateral arteries add a continuous murmur.',
 timing:'Systolic, may spill past S2',sound:'Harsh to soft',best:'Upper left sternal border and between the shoulder blades',radiation:'Back (interscapular)',maneuvers:'Little change with standard maneuvers',clues:'High blood pressure in the arms, weak and delayed femoral pulses, rib notching on X-ray; often a bicuspid aortic valve (click)',causes:'Congenital; strongly linked to Turner syndrome'}},
{id:'tof',group:'Congenital and structural',name:'Tetralogy of Fallot',tag:'Systolic ejection murmur',p2:0,
 murmurs:[{pts:[[.1,0],[.45,1],[.95,0]],f:230,q:.7,g:.9}],
 sites:{E:1,P:.85,T:.7,A:.5,M:.3},best:'E',radiation:[],
 valves:{pulmonary:'stenosis'},defects:['vsd','rvh'],jets:[{d:'M45,210 V122'},{d:'M150,288 Q262,290 360,244',env:'sys'}],
 man:{insp:1.1,valsalva:.55,squat:1.45,handgrip:1.25},
 info:{summary:'Four linked defects: VSD, an aorta that overrides the septum, right ventricular outflow obstruction and right ventricular hypertrophy. The murmur comes from the narrowed outflow; the large VSD itself is silent because the pressures are equal.',
 timing:'Systolic ejection, crescendo–decrescendo',sound:'Harsh',best:'Left sternal border, 2nd–3rd intercostal space',radiation:'None',maneuvers:'Squatting raises systemic resistance and pushes more blood to the lungs: louder murmur, less cyanosis',clues:'Single S2 (P2 inaudible), cyanosis, “tet spells” during which the murmur softens, boot-shaped heart on X-ray',causes:'Congenital; associated with 22q11 deletion (DiGeorge) syndrome'}},
{id:'hcm',group:'Congenital and structural',name:'Hypertrophic cardiomyopathy',tag:'Systolic, louder with Valsalva',
 extras:[{type:'S4',p:1.88,g:.45}],
 murmurs:[{pts:[[.12,0],[.5,.9],[.92,0]],f:250,q:.8,g:.8}],
 sites:{T:1,M:.85,E:.8,A:.4,P:.4},best:'T',radiation:[],
 valves:{},defects:['hcm'],jets:[{d:'M300,302 Q356,286 368,234'}],
 man:{insp:.9,valsalva:1.6,squat:.5,handgrip:.55},
 info:{summary:'A thickened septum, together with the mitral leaflet pulled forward in systole, blocks the left ventricular outflow. Anything that makes the ventricle smaller worsens the obstruction.',
 timing:'Systolic ejection, crescendo–decrescendo',sound:'Harsh',best:'Lower left sternal border and apex',radiation:'Not to the carotids, unlike aortic stenosis',maneuvers:'Louder with Valsalva and standing; softer with squatting, leg raise and handgrip. The opposite of aortic stenosis',clues:'S4, bisferiens pulse, family history of sudden death in the young; often with mitral regurgitation',causes:'Autosomal dominant mutations in sarcomere proteins such as β-myosin heavy chain'}}
];

const VALVES={
  tricuspid:{h:[[80,228],[185,228]],L:52.5,dir:1,av:true},
  mitral:{h:[[215,228],[335,228]],L:60,dir:1,av:true},
  pulmonary:{h:[[33,222],[57,222]],L:12,dir:-1,av:false},
  aortic:{h:[[358,222],[382,222]],L:12,dir:-1,av:false}
};

const S={cond:CONDS[0],site:'M',man:'none',hr:68,vol:.7,speed:.5,mvol:.4};
let E=null;

/* ---------- helpers ---------- */
const clamp=(x,a=0,b=1)=>Math.max(a,Math.min(b,x));
const ramp=(p,a,b)=>clamp((p-a)/(b-a));
const sysDur=T=>0.1+0.25*T;
function envAt(pts,p){
  if(p<pts[0][0]||p>pts[pts.length-1][0]) return 0;
  for(let i=0;i<pts.length-1;i++){const [p0,a0]=pts[i],[p1,a1]=pts[i+1]; if(p<=p1) return p1===p0?a1:a0+(a1-a0)*(p-p0)/(p1-p0);}
  return 0;
}
function siteOf(obj,site){return obj&&obj[site]!=null?obj[site]:.5;}

function computeE(){
  const c=S.cond, m=S.man, site=S.site;
  const mm=m==='none'?1:((c.man||{})[m]??1);
  const sh=(c.shift||{})[m]||0;
  const split=c.split||{exp:8,insp:40};
  const insp=m==='insp';
  return {
    s1g:(c.s1??1)*S1SITE[site],
    a2g:(c.a2??1)*A2SITE[site],
    p2g:(c.p2??.6)*P2SITE[site],
    split:insp?split.insp:split.exp,
    extras:(c.extras||[]).map(x=>({...x,p:x.type==='click'?x.p+sh:x.p,g:x.g*(insp&&x.insp?x.insp:1)*((x.type==='S3'||x.type==='S4')?S1SITE[site]:1)})),
    murmurs:(c.murmurs||[]).map(mu=>({...mu,pts:mu.pts.map(([p,a])=>[p<.99&&sh?Math.max(.08,p+sh):p,a]),gain:mu.g*mm*siteOf(mu.sites||c.sites,site)})),
    manMul:mm,shift:sh
  };
}

function gate(g){const {av,sl,p}=lastO;
  if(g==='in') return .45;
  if(g==='av') return av*(p>1.72?1.7:1.1);
  if(g==='sl') return sl*1.7;
  return sl*1.7+.12;}

function phaseNow(n){
  let c=cycles[0];for(const x of cycles){if(x.start<=n)c=x;}
  if(!c) return null;
  const dt=Math.max(0,n-c.start);const p=dt<c.sys?dt/c.sys:1+(dt-c.sys)/(c.T-c.sys);
  return {c,p:Math.min(p,1.9999)};
}

// ---------------------------------------------------------------- recording API
// The page keeps its acoustic state in S (condition, maneuver, listening site)
// and reads it through computeE(). updateHeart() and scheduleAudio() compute the
// per-frame state and the audio events but also write the DOM and the
// AudioContext, so their maths is mirrored here as data. Every function takes
// plain arguments and returns plain JSON: no closures or functions cross this
// boundary.

/** JS String(value), the way the page interpolates a value into a message. */
const text = (value) => String(value);

/** A finite number argument. */
function num(name, value) {
  if (typeof value !== 'number' || !Number.isFinite(value)) throw new TypeError(name + ' must be a finite number');
  return value;
}

/** A finite number argument greater than zero. */
function positive(name, value) {
  num(name, value);
  if (value <= 0) throw new RangeError(name + ' must be greater than zero');
  return value;
}

/** Bind the module state to one condition, maneuver and listening site. */
function bind(condId, manId, siteId) {
  const c = CONDS.find((entry) => entry.id === condId);
  if (!c) throw new Error('unknown condition: ' + text(condId));
  if (!MAN.some((entry) => entry.id === manId)) throw new Error('unknown maneuver: ' + text(manId));
  if (typeof siteId !== 'string' || !Object.prototype.hasOwnProperty.call(SITES, siteId)) {
    throw new Error('unknown site: ' + text(siteId));
  }
  S.cond = c;
  S.man = manId;
  S.site = siteId;
  return c;
}

/** Condition ids, in page order. */
export function conditionIds() {
  return CONDS.map((c) => c.id);
}

/** Maneuver ids, in page order. */
export function maneuverIds() {
  return MAN.map((m) => m.id);
}

/** Auscultation site ids, in page order (A, P, E, T, M). */
export function siteIds() {
  return Object.keys(SITES);
}

/** Valve ids, in page order. */
export function valveIds() {
  return Object.keys(VALVES);
}

/** computeE(): the acoustic config for one condition, maneuver and site. */
export function config(condId, manId, siteId) {
  bind(condId, manId, siteId);
  return computeE();
}

/** updatePhase(): the phase name and caption the page shows at phase p. */
function phaseWords(p) {
  if (p < 1) {
    return { name: 'Systole', text: p < .06 ? 'S1: mitral and tricuspid valves close' : 'Ventricles squeeze; aortic and pulmonary valves open' };
  }
  return { name: 'Diastole', text: p < 1.07 ? 'S2: aortic and pulmonary valves close' : (p < 1.72 ? 'Ventricles relax and fill' : 'Atria contract to top up the ventricles') };
}

let lastO = { av: 0, sl: 0, p: 0 };
let cycles = [];

/** phaseNow() over the cycle that contains t: pump() steps T from its origin. */
function clock(t, T, sys) {
  const cycle = Math.floor(t / T);
  cycles = [{ start: cycle * T, T, sys }];
  const ph = phaseNow(t);
  cycles = [];
  return { cycle, start: ph.c.start, T: ph.c.T, sys: ph.c.sys, p: ph.p };
}

/** The clock: cycle index, cycle start, systole/diastole lengths and phase p. */
export function phase(t, hr, speed) {
  const time = num('t', t);
  const rate = positive('hr', hr);
  const pace = positive('speed', speed);
  const T0 = 60 / rate;
  return clock(time, T0 / pace, sysDur(T0) / pace);
}

/** updateHeart() and gate(): the valve, jet, murmur and flow state at phase p. */
function frameAt(p) {
  const vs = p < 1 ? 1 - 0.055 * Math.sin(Math.PI * p) : 1;
  const as = p >= 1.72 ? 1 - 0.07 * Math.sin(Math.PI * (p - 1.72) / 0.28) : 1;
  const oAV = ramp(p, 1.06, 1.16) * (1 - ramp(p, 1.94, 2));
  const oSL = ramp(p, .05, .12) * (1 - ramp(p, .9, .99));
  lastO = { av: oAV, sl: oSL, p };
  const e = computeE();
  const clickP = (e.extras.find((x) => x.type === 'click') || { p: .55 }).p;
  const valves = {};
  for (const k in VALVES) {
    const st = S.cond.valves[k] || 'normal';
    const v = VALVES[k];
    const o = v.av ? oAV : oSL;
    const open = v.av ? (st === 'stenosis' ? 24 : 74) : (st === 'stenosis' ? 30 : 80);
    let closed = st === 'regurg' ? 13 : 0;
    if (st === 'prolapse') closed = p < 1 ? -30 * ramp(p, clickP - .08, clickP + .02) : -30 * (1 - ramp(p, 1, 1.05));
    valves[k] = { state: st, open, closed, o, angle: closed + (open - closed) * o };
  }
  const jets = (S.cond.jets || []).map((j) => {
    let a;
    if (typeof j.env === 'number') a = j.env;
    else if (j.env === 'sys') a = (p > .08 && p < .92) ? .8 : 0;
    else { const mu = e.murmurs[0]; a = mu ? envAt(mu.pts, p) * Math.min(1.2, e.manMul) : 0; }
    const jet = { d: j.d };
    if (j.env != null) jet.env = j.env;
    jet.opacity = Math.min(1, a * 1.15);
    return jet;
  });
  const murmurs = e.murmurs.map((mu) => ({ env: envAt(mu.pts, p), gain: mu.gain }));
  const words = phaseWords(p);
  return {
    p,
    phase: words.name,
    phaseText: words.text,
    ventricleScale: vs,
    atriumScale: as,
    clickP,
    valves,
    jets,
    murmurs,
    extras: e.extras,
    flow: { in: gate('in'), av: gate('av'), sl: gate('sl'), slA: gate('slA') },
    manMul: e.manMul,
    shift: e.shift,
  };
}

/** The per-frame state at phase p (0-1 systole, 1-2 diastole). */
export function frame(condId, manId, siteId, p) {
  bind(condId, manId, siteId);
  return frameAt(num('p', p));
}

/** The per-frame state at time t (seconds) for one heart rate and playback speed. */
export function state(condId, manId, siteId, t, hr, speed) {
  bind(condId, manId, siteId);
  const time = num('t', t);
  const rate = positive('hr', hr);
  const pace = positive('speed', speed);
  const T0 = 60 / rate;
  const ph = clock(time, T0 / pace, sysDur(T0) / pace);
  const f = frameAt(ph.p);
  return {
    cycle: ph.cycle,
    cycleStart: ph.start,
    T: ph.T,
    sys: ph.sys,
    dia: ph.T - ph.sys,
    ...f,
  };
}

/** The murmur envelopes and synth gains over a time grid. */
export function envelopeSeries(condId, manId, siteId, t0, t1, step, hr, speed) {
  bind(condId, manId, siteId);
  const from = num('t0', t0);
  const to = num('t1', t1);
  const stride = positive('step', step);
  const rate = positive('hr', hr);
  const pace = positive('speed', speed);
  const T0 = 60 / rate;
  const T = T0 / pace;
  const sys = sysDur(T0) / pace;
  const e = computeE();
  const count = Math.floor((to - from) / stride + 1e-9);
  if (!(count <= 1000000)) throw new RangeError('envelopeSeries would return more than 1000000 samples');
  const samples = [];
  for (let i = 0; i <= count; i += 1) {
    const t = from + i * stride;
    const ph = clock(t, T, sys);
    samples.push({ t, p: ph.p, env: e.murmurs.map((mu) => envAt(mu.pts, ph.p)) });
  }
  return {
    t0: from,
    t1: to,
    step: stride,
    murmurs: e.murmurs.map((mu) => ({ f: mu.f, q: mu.q, gain: mu.gain })),
    samples,
  };
}

/** scheduleAudio(): one cardiac cycle's audio events as data. */
export function schedule(condId, manId, siteId, start, hr, speed, mvol, sampleRate) {
  bind(condId, manId, siteId);
  const t0 = num('start', start);
  const rate = positive('hr', hr);
  const pace = positive('speed', speed);
  const vol = num('mvol', mvol);
  if (vol < 0 || vol > 1) throw new RangeError('mvol must be between zero and one');
  const sr = positive('sampleRate', sampleRate);
  const e = computeE();
  const T0 = 60 / rate;
  const T = T0 / pace;
  const sys = sysDur(T0) / pace;
  const dia = T - sys;
  const tp = (p) => t0 + (p < 1 ? p * sys : sys + (p - 1) * dia);
  const events = [];
  thumpEvents(events, t0, 58, .12, .95 * e.s1g);
  const tS2 = tp(1);
  thumpEvents(events, tS2, 72, .09, .85 * e.a2g);
  if (e.p2g > .02) thumpEvents(events, tS2 + e.split / 1000, 78, .08, .85 * e.p2g);
  e.extras.forEach((x) => {
    const t = tp(x.p);
    if (x.type === 'click') clickEvents(events, t, x.g, 380);
    else if (x.type === 'snap') clickEvents(events, t, x.g, 260);
    else thumpEvents(events, t, 40, .09, x.g * .55);
  });
  e.murmurs.forEach((mu) => murmurEvents(events, mu, tp, vol, sr));
  return { start: t0, T, sys, dia, mvol: vol, sampleRate: sr, events };
}

/** thump(): three swept partials and one low-passed noise burst. */
function thumpEvents(out, t, f, dur, g) {
  if (g < .01) return;
  out.push({
    kind: 'thump',
    time: t,
    f,
    dur,
    gain: g,
    partials: [[f, 1], [f * 2.1, .6], [f * 3.3, .35]].map(([fr, k]) => ({ freq: fr, start: fr * 1.25, gain: g * k })),
    tone: { set: .0001, attack: .008, release: .0001, end: dur },
    noise: { filter: 'lowpass', freq: f * 5, set: .0001, attack: .005, release: .0001, end: dur * .7, gain: g * .35 },
    stop: t + dur + .03,
  });
}

/** click(): one fixed partial and one band-passed noise burst. */
function clickEvents(out, t, g, f) {
  if (g < .01) return;
  out.push({
    kind: 'click',
    time: t,
    f,
    gain: g,
    tone: { set: .0001, attack: .002, peak: g * .8, release: .0001, end: .035 },
    noise: { filter: 'bandpass', freq: f * 2, q: 1, set: .0001, attack: .002, peak: g * .9, release: .0001, end: .025 },
    stop: t + .05,
  });
}

/** murmurSound(): the filtered noise burst and its envelope, as data. */
function murmurEvents(out, mu, tp, mvol, sampleRate) {
  if (mu.gain < .02) return;
  const pts = mu.pts;
  const tA = tp(pts[0][0]);
  const tB = tp(pts[pts.length - 1][0]);
  const norm = .2 * mvol * Math.pow(250 / mu.f, .3) / (.577 * Math.sqrt((Math.PI / 2) * mu.f / mu.q / (sampleRate / 2)));
  const event = {
    kind: 'murmur',
    start: tA,
    stop: tB + .02,
    f: mu.f,
    q: mu.q,
    gain: mu.gain,
    norm,
    envelope: pts.map(([p, a]) => ({ time: tp(p), value: a * mu.gain * norm })),
  };
  if (mu.am) event.am = { rate: mu.am[0], depth: mu.am[1], gain: 1 - mu.am[1] / 2, start: tA, stop: tB + .05 };
  out.push(event);
}
