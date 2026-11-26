// ECG RX signal model — extracted verbatim from index.html by tools/extract-js.mjs.
// Do not edit by hand: the page is the reference, this file is its pure half.
// Nothing here touches the DOM, a canvas or an AudioContext.
const LEADS=['I','II','III','aVR','aVL','aVF','V1','V2','V3','V4','V5','V6'];
// [p,q,r,s,t] in mV
const BASE={I:[.08,-.04,.55,-.08,.2],II:[.15,-.05,1,-.12,.3],III:[.07,-.05,.55,-.15,.12],aVR:[-.11,0,.12,-.7,-.25],aVL:[.02,-.05,.3,-.2,.06],aVF:[.11,-.05,.75,-.12,.2],
V1:[.06,0,.22,-.9,.1],V2:[.07,0,.45,-1.2,.4],V3:[.07,0,.75,-.8,.45],V4:[.07,-.03,1.25,-.45,.4],V5:[.07,-.06,1.15,-.2,.32],V6:[.07,-.06,.9,-.1,.25]};
const VS={I:.6,II:1,III:.9,aVR:-.9,aVL:-.4,aVF:1,V1:-.9,V2:-.8,V3:-.3,V4:.5,V5:.9,V6:1};
const AFS={I:.4,II:1,III:.9,aVR:-.6,aVL:.3,aVF:.9,V1:1.3,V2:1,V3:.6,V4:.4,V5:.3,V6:.3};
const FLS={I:.2,II:1,III:1,aVR:-.5,aVL:-.2,aVF:1,V1:-.6,V2:-.3,V3:.15,V4:.15,V5:.15,V6:.15};
const each=(M,f)=>LEADS.forEach(L=>f(M[L],L));

const CONDS=[
/* ---------- normal & sinus ---------- */
{id:'normal',group:'Normal and sinus',name:'Normal sinus rhythm',tag:'Reference',lead:'II',r:{type:'sinus',rate:72,pr:.16},
 read:['72','Regular sinus','160 ms','90 ms','400 ms'],
 summary:'The SA node fires 60–100 times a minute. Each impulse spreads through the atria (P wave), pauses in the AV node (PR segment), then races down the His–Purkinje system to activate the ventricles (QRS). The T wave is ventricular repolarisation.',
 crit:['Rate 60–100 bpm, regular','Upright P waves in I, II and aVF; inverted in aVR','PR interval 120–200 ms','QRS under 120 ms','QTc under about 440 ms (men) or 460 ms (women)','R waves grow from V1 to V5 (normal R‑wave progression)'],
 causes:'Healthy heart.',pearl:'Read every ECG in the same order: rate, rhythm, axis, P waves, PR, QRS, ST segment, T waves, QT.'},
{id:'brady',group:'Normal and sinus',name:'Sinus bradycardia',tag:'Slow sinus rhythm',lead:'II',r:{type:'sinus',rate:46,pr:.16},
 read:['46','Regular sinus','160 ms','90 ms','400 ms'],
 summary:'Normal sinus beats, just slower than 60 per minute. Every P is followed by a QRS.',
 crit:['Rate under 60 bpm','Normal P before every QRS','Normal PR and QRS'],
 causes:'Athletes and sleep, beta‑blockers, calcium channel blockers, digoxin, hypothyroidism, hypothermia, raised intracranial pressure (Cushing reflex), inferior MI, sick sinus syndrome.',
 pearl:'Treat only if symptomatic or unstable: atropine first, then pacing if it fails.'},
{id:'tachy',group:'Normal and sinus',name:'Sinus tachycardia',tag:'Fast sinus rhythm',lead:'II',r:{type:'sinus',rate:118,pr:.14},
 read:['118','Regular sinus','140 ms','90 ms','400 ms'],
 summary:'The SA node fires faster than 100 per minute, usually as a response to the body’s needs. P waves may start to merge with the preceding T wave at high rates.',
 crit:['Rate over 100 bpm','Normal P before every QRS','Gradual onset and offset'],
 causes:'Fever, pain, anxiety, anaemia, hypovolaemia, sepsis, pulmonary embolism, thyrotoxicosis, caffeine, salbutamol.',
 pearl:'Treat the cause, not the rate. Sinus tachycardia is the most common ECG finding in pulmonary embolism.'},
/* ---------- supraventricular ---------- */
{id:'af',group:'Supraventricular',name:'Atrial fibrillation',tag:'Irregularly irregular',lead:'II',r:{type:'af'},diag:{af:1},
 read:['~80, varies','Irregularly irregular','No P waves','90 ms','—'],
 summary:'Hundreds of chaotic impulses swirl around the atria, so there is no organised P wave. The AV node lets through some of them at random, giving an irregularly irregular ventricular rhythm.',
 crit:['No P waves; fine fibrillatory waves, often best seen in V1','Irregularly irregular R–R intervals','Narrow QRS (unless there is a bundle branch block)'],
 causes:'Hypertension, mitral valve disease (especially mitral stenosis), ischaemic heart disease, thyrotoxicosis, alcohol (“holiday heart”), sepsis, heart failure, post‑operative.',
 pearl:'Assess stroke risk with CHA₂DS₂‑VASc for anticoagulation. Choose rate or rhythm control; unstable patients need synchronised DC cardioversion.'},
{id:'flutter',group:'Supraventricular',name:'Atrial flutter',tag:'Sawtooth waves',lead:'II',r:{type:'flutter'},diag:{fl:1},
 mod:M=>{each(M,m=>{m.t*=.4;});},
 read:['75 (4:1)','Regular','Flutter waves 300/min','90 ms','—'],
 summary:'A single large re‑entry circuit spins around the right atrium about 300 times a minute, producing sawtooth flutter waves. The AV node conducts only some of them, commonly 2:1 or 4:1.',
 crit:['Sawtooth flutter waves at about 300/min, best in II, III and aVF','Regular ventricular rate, often 150 (2:1) or 75 (4:1)','Narrow QRS'],
 causes:'Similar to atrial fibrillation: ischaemic and hypertensive heart disease, COPD, after cardiac surgery.',
 pearl:'A regular narrow‑complex tachycardia at exactly 150 bpm is atrial flutter with 2:1 block until proven otherwise. Cavotricuspid isthmus ablation is curative.'},
{id:'svt',group:'Supraventricular',name:'SVT (AVNRT)',tag:'Regular narrow tachycardia',lead:'II',r:{type:'svt',rate:180},diag:{re:1},
 read:['180','Regular','P hidden','90 ms','—'],
 summary:'A tiny re‑entry circuit within the AV node fires the ventricles very fast. Atria and ventricles activate almost together, so P waves hide inside the QRS.',
 crit:['Regular narrow‑complex tachycardia, 150–250 bpm','P waves absent or buried (sometimes a pseudo‑R′ in V1)','Sudden onset and offset'],
 causes:'Usually a structurally normal heart, often young adults; triggered by caffeine, alcohol, stress.',
 pearl:'Vagal manoeuvres first (modified Valsalva), then IV adenosine as a rapid push. Unstable patients need synchronised cardioversion.'},
/* ---------- ventricular & arrest ---------- */
{id:'pvc',group:'Ventricular and arrest',name:'Ventricular ectopics (PVCs)',tag:'Early wide beats',lead:'II',r:{type:'sinus',rate:75,pr:.16,pvcEvery:4},diag:{ect:1},
 read:['75','Sinus with ectopics','160 ms','PVC 160 ms','400 ms'],
 summary:'An irritable spot in the ventricle fires early. The impulse spreads slowly through muscle rather than the fast conduction system, so the QRS is wide and bizarre, with no P wave before it.',
 crit:['Early, wide (120 ms or more), bizarre QRS','No preceding P wave','T wave points opposite to the QRS','Full compensatory pause afterwards'],
 causes:'Caffeine, stress, hypokalaemia, hypomagnesaemia, ischaemia, cardiomyopathy, digoxin toxicity; often benign.',
 pearl:'A very high PVC burden (over about 10–15%) can cause cardiomyopathy. A PVC landing on the T wave (“R on T”) can trigger VT or VF.'},
{id:'vt',group:'Ventricular and arrest',name:'Ventricular tachycardia',tag:'Regular broad tachycardia',lead:'II',r:{type:'vt',rate:170},diag:{ect:1},
 read:['170','Regular','Dissociated P','160 ms','—'],
 summary:'A ventricular focus or scar circuit drives the heart fast with wide complexes. The atria keep beating on their own, so P waves march through unrelated to the QRS (AV dissociation).',
 crit:['Regular broad‑complex tachycardia, usually 120–250 bpm','QRS over 120 ms','AV dissociation, capture and fusion beats','Concordance across the chest leads'],
 causes:'Ischaemic heart disease and old MI scar, cardiomyopathy, electrolyte disturbance, drugs.',
 pearl:'Treat any regular broad‑complex tachycardia as VT until proven otherwise. Pulseless: defibrillate. With pulse but unstable: synchronised cardioversion. Stable: amiodarone.'},
{id:'tdp',group:'Ventricular and arrest',name:'Torsades de pointes',tag:'Twisting polymorphic VT',lead:'II',r:{type:'tdp'},diag:{ect:1},
 read:['~230','Irregular, twisting','—','Varies','Long before onset'],
 summary:'A polymorphic VT in which the QRS axis rotates, so complexes appear to twist around the baseline. It arises on a background of a long QT interval.',
 crit:['Polymorphic broad complexes with waxing and waning amplitude','Rate usually 200–250 bpm','Long QT on the ECG before the episode'],
 causes:'QT‑prolonging drugs (macrolides, fluoroquinolones, antipsychotics, ondansetron, class Ia and III antiarrhythmics), hypokalaemia, hypomagnesaemia, congenital long QT.',
 pearl:'Give IV magnesium sulphate. Defibrillate if pulseless. Stop the offending drug and correct potassium.'},
{id:'vf',group:'Ventricular and arrest',name:'Ventricular fibrillation',tag:'Cardiac arrest',lead:'II',r:{type:'vf'},diag:{vf:1},
 read:['—','Chaotic','—','None','—'],
 summary:'The ventricles quiver chaotically with no co‑ordinated contraction, so there is no cardiac output.',
 crit:['Chaotic, irregular deflections of varying shape and size','No identifiable P, QRS or T','Coarse VF becomes fine VF with time'],
 causes:'Acute MI and ischaemia, cardiomyopathy, electrolyte disturbance, electrocution, drowning, untreated VT.',
 pearl:'Shockable rhythm: start CPR and defibrillate immediately. Every minute without defibrillation sharply lowers survival.'},
{id:'asys',group:'Ventricular and arrest',name:'Asystole',tag:'Cardiac arrest',lead:'II',r:{type:'asys'},diag:{dead:1},
 read:['0','None','—','None','—'],
 summary:'No electrical activity at all. The line is almost flat with slight wander.',
 crit:['Flat or almost flat line','No P waves or QRS complexes'],
 causes:'End stage of untreated VF or prolonged arrest; reversible causes (the 4 Hs and 4 Ts).',
 pearl:'Check leads, gain and a second lead before calling it asystole. Not shockable: CPR, adrenaline, and treat reversible causes.'},
/* ---------- blocks & conduction ---------- */
{id:'avb1',group:'Blocks and conduction',name:'First‑degree AV block',tag:'Long PR',lead:'II',r:{type:'sinus',rate:70,pr:.30},
 read:['70','Regular sinus','300 ms','90 ms','400 ms'],
 summary:'Every impulse gets through, but the AV node is slow, so the PR interval is long. Watch the AV node stay lit longer.',
 crit:['PR over 200 ms, constant','Every P followed by a QRS'],
 causes:'High vagal tone, athletes, beta‑blockers, calcium channel blockers, digoxin, inferior MI, rheumatic fever, Lyme disease.',
 pearl:'Usually benign and needs no treatment. Review AV‑blocking drugs.'},
{id:'wenck',group:'Blocks and conduction',name:'Second‑degree AV block, Mobitz I',tag:'Wenckebach',lead:'II',r:{type:'seq',atrial:80,seq:[.16,.26,.32,null]},diag:{blockAt:'av'},
 read:['~60','Grouped beating','Lengthens, then drop','90 ms','400 ms'],
 summary:'The AV node tires a little more with each beat, so the PR interval lengthens until one P wave is not conducted at all. Then the cycle restarts.',
 crit:['PR progressively lengthens, then a P wave is not followed by a QRS','Grouped beating','The PR after the dropped beat is the shortest'],
 causes:'High vagal tone, AV‑nodal blocking drugs, inferior MI, myocarditis.',
 pearl:'Block is at the AV node, so it is usually benign and responds to atropine.'},
{id:'mob2',group:'Blocks and conduction',name:'Second‑degree AV block, Mobitz II',tag:'Sudden dropped beats',lead:'II',qrs:.11,r:{type:'seq',atrial:80,seq:[.18,.18,.18,null]},diag:{blockAt:'his'},
 read:['~60','Regular P, dropped QRS','180 ms constant','110 ms','400 ms'],
 summary:'The PR interval stays fixed, then a P wave is suddenly not conducted. The block lies below the AV node in the His–Purkinje system.',
 crit:['Constant PR interval','Intermittent P waves without a QRS','QRS often wide (co‑existing bundle branch disease)'],
 causes:'Anterior MI, degenerative conduction disease (Lenègre–Lev), cardiac surgery, infiltrative disease.',
 pearl:'High risk of progressing to complete heart block: needs a permanent pacemaker.'},
{id:'chb',group:'Blocks and conduction',name:'Third‑degree (complete) heart block',tag:'AV dissociation',lead:'II',r:{type:'chb',atrial:80,vent:38},diag:{xav:1,blockAt:'av',ect:1},
 read:['38','Regular escape','No relation','140 ms','—'],
 summary:'No atrial impulses reach the ventricles. The atria and ventricles beat independently, the ventricles driven by a slow escape rhythm.',
 crit:['P waves and QRS complexes have no relationship','Atrial rate faster than ventricular rate','Escape: narrow (junctional, 40–60) or wide (ventricular, 20–40)'],
 causes:'Inferior MI (often temporary), anterior MI, degenerative fibrosis, drugs, hyperkalaemia, Lyme disease, congenital (maternal anti‑Ro antibodies).',
 pearl:'Needs pacing: transcutaneous or temporary first, then permanent. Atropine rarely helps a wide escape.'},
{id:'rbbb',group:'Blocks and conduction',name:'Right bundle branch block',tag:'MaRRoW',lead:'V1',qrs:.14,r:{type:'sinus',rate:72,pr:.16},diag:{xrb:1},
 mod:M=>{
  Object.assign(M.V1,{q:0,r:.25,rt:.2,s:-.45,sT:.45,r2:.85,r2t:.8,t:-.2});
  Object.assign(M.V2,{r:.35,rt:.22,s:-.7,sT:.45,r2:.6,r2t:.8,t:-.12});
  Object.assign(M.V3,{r2:.25,r2t:.82,t:.15});
  ['I','aVL','V5','V6'].forEach(L=>Object.assign(M[L],{r2:-.35,r2t:.8,r2w:1.8}));
  Object.assign(M.II,{r2:-.12,r2t:.8}); Object.assign(M.aVR,{r2:.35,r2t:.8});
 },
 read:['72','Regular sinus','160 ms','140 ms','400 ms'],
 summary:'The right bundle is blocked, so the left ventricle activates normally first and the right ventricle activates late through muscle. That late right‑sided activity adds an R′ in V1 and a slurred S in the lateral leads.',
 crit:['QRS 120 ms or more','rSR′ “M” pattern in V1–V2','Wide slurred S wave in I, aVL, V5–V6 (“W”)','T inversion in V1–V3 is expected'],
 causes:'Normal variant, atrial septal defect, pulmonary embolism, right ventricular strain, ischaemic heart disease, cardiomyopathy.',
 pearl:'Mnemonic MaRRoW: M in V1, W in V6. A new RBBB with chest pain and breathlessness: think pulmonary embolism.'},
{id:'lbbb',group:'Blocks and conduction',name:'Left bundle branch block',tag:'WiLLiaM',lead:'V1',qrs:.15,r:{type:'sinus',rate:72,pr:.16},diag:{xlb:1},
 mod:M=>{
  ['I','aVL','V5','V6'].forEach(L=>Object.assign(M[L],{q:0,s:0,r:.75,rt:.35,rw:1.4,r2:.75,r2t:.7,r2w:1.3,t:-.3,st:-.1}));
  Object.assign(M.V1,{q:0,r:.08,rt:.15,s:-1.3,sT:.55,sw:2.2,t:.35,st:.15});
  Object.assign(M.V2,{q:0,r:.12,rt:.15,s:-1.7,sT:.55,sw:2.2,t:.45,st:.2});
  Object.assign(M.V3,{q:0,r:.2,rt:.18,s:-1.2,sT:.55,sw:2,t:.35,st:.15});
  Object.assign(M.V4,{q:0,r:.5,rw:1.5,s:-.5,sT:.7,sw:1.5,t:.1});
  Object.assign(M.II,{q:0,r:.7,rw:1.6,s:-.05,t:.1});
  Object.assign(M.aVF,{q:0,r:.45,rw:1.6,s:-.1,t:.05});
  Object.assign(M.III,{q:0,r:.2,rw:1.4,s:-.25,t:.05});
  Object.assign(M.aVR,{q:0,r:0,s:-.75,sT:.5,sw:2,t:.3,st:.05});
 },
 read:['72','Regular sinus','160 ms','150 ms','400 ms'],
 summary:'The left bundle is blocked, so the septum activates from right to left and the left ventricle activates slowly through muscle. This produces a broad, notched R in the lateral leads and a deep broad S in V1.',
 crit:['QRS 120 ms or more','Deep broad QS or rS in V1 (“W”)','Broad notched or monophasic R in I, aVL, V5–V6 (“M”)','No septal Q waves in lateral leads','ST and T point opposite to the QRS (discordant)'],
 causes:'Ischaemic heart disease, hypertension, aortic stenosis, dilated cardiomyopathy, degenerative conduction disease.',
 pearl:'Mnemonic WiLLiaM: W in V1, M in V6. LBBB hides ischaemia; use the Sgarbossa criteria to look for an MI.'},
{id:'wpw',group:'Blocks and conduction',name:'Wolff–Parkinson–White',tag:'Delta wave',lead:'II',qrs:.12,r:{type:'sinus',rate:72,pr:.09},diag:{acc:1},
 mod:M=>{each(M,(m,L)=>{m.delta=(m.r+m.s*.6>=0?1:-1)*.28;});M.aVR.delta=-.25;},
 read:['72','Regular sinus','90 ms','120 ms','400 ms'],
 summary:'An extra pathway (bundle of Kent) bypasses the AV node, so part of the ventricle activates early. The PR is short and the QRS starts with a slurred upstroke, the delta wave.',
 crit:['Short PR interval (under 120 ms)','Delta wave: slurred start of the QRS','QRS widened','Secondary ST and T changes'],
 causes:'Congenital accessory pathway; associated with Ebstein anomaly.',
 pearl:'In AF with WPW, avoid AV‑nodal blockers (adenosine, beta‑blockers, calcium channel blockers, digoxin): they can trigger VF. Use procainamide or cardioversion; ablation is curative.'},
/* ---------- ischaemia ---------- */
{id:'antstemi',group:'Ischaemia and infarction',name:'Anterior STEMI',tag:'LAD occlusion',lead:'V3',r:{type:'sinus',rate:78,pr:.16},diag:{inj:'ant'},
 mod:M=>{const st={V1:.2,V2:.4,V3:.45,V4:.35,V5:.12,I:.08,aVL:.1};for(const L in st)M[L].st=st[L];['V2','V3','V4'].forEach(L=>{M[L].t+=.35;});M.V1.t=.3;['II','III','aVF'].forEach(L=>{M[L].st=-.12;});},
 read:['78','Regular sinus','160 ms','90 ms','400 ms'],
 summary:'A blocked left anterior descending artery injures the front wall of the left ventricle. Injured muscle lifts the ST segment in the chest leads facing it.',
 crit:['ST elevation in V1–V4 (two or more contiguous leads)','In V2–V3: at least 2 mm in men over 40, 2.5 mm in men under 40, 1.5 mm in women; at least 1 mm in other leads','Hyperacute, broad T waves early','Reciprocal ST depression in the inferior leads','Later: Q waves and T inversion'],
 causes:'Plaque rupture and thrombus in the LAD.',
 pearl:'Time is muscle: primary PCI as fast as possible. If PCI is not available in time, give fibrinolysis.'},
{id:'infstemi',group:'Ischaemia and infarction',name:'Inferior STEMI',tag:'RCA occlusion',lead:'III',r:{type:'sinus',rate:62,pr:.17},diag:{inj:'inf'},
 mod:M=>{Object.assign(M.II,{st:.3,t:.55});Object.assign(M.III,{st:.4,t:.4});Object.assign(M.aVF,{st:.35,t:.45});M.I.st=-.12;Object.assign(M.aVL,{st:-.22,t:-.1});M.V2.st=-.1;M.V1.st=-.05;},
 read:['62','Regular sinus','170 ms','90 ms','400 ms'],
 summary:'Usually a blocked right coronary artery, injuring the bottom (inferior) wall of the heart. ST rises in II, III and aVF with mirror‑image depression in I and aVL.',
 crit:['ST elevation in II, III and aVF','Reciprocal ST depression in I and aVL','ST elevation in III greater than in II suggests the RCA'],
 causes:'Right coronary artery (about 80%) or left circumflex occlusion.',
 pearl:'Record right‑sided leads (V4R) to look for right ventricular infarction, and avoid nitrates if present. Bradycardia and AV block are common because the RCA supplies the AV node.'},
{id:'nstemi',group:'Ischaemia and infarction',name:'NSTEMI / ischaemia',tag:'ST depression',lead:'V5',r:{type:'sinus',rate:88,pr:.16},diag:{inj:'sub'},
 mod:M=>{const st={V3:-.08,V4:-.18,V5:-.2,V6:-.15,I:-.08,II:-.12,aVF:-.1,III:-.05,aVR:.1};for(const L in st)M[L].st=st[L];Object.assign(M.V4,{t:-.12});Object.assign(M.V5,{t:-.2});Object.assign(M.V6,{t:-.18});M.I.t=-.05;},
 read:['88','Regular sinus','160 ms','90 ms','400 ms'],
 summary:'The inner (subendocardial) layer is ischaemic. Instead of ST elevation, the ST segment is pushed down, often with inverted T waves.',
 crit:['Horizontal or downsloping ST depression of 0.5 mm or more in two contiguous leads','T‑wave inversion','ST depression does not localise the artery well'],
 causes:'Partial coronary occlusion, demand ischaemia (anaemia, tachycardia, hypotension).',
 pearl:'The diagnosis of NSTEMI needs a rising troponin. Widespread ST depression with ST elevation in aVR suggests left main or three‑vessel disease.'},
{id:'peric',group:'Ischaemia and infarction',name:'Acute pericarditis',tag:'Saddle‑shaped ST elevation',lead:'II',r:{type:'sinus',rate:92,pr:.16},diag:{peri:1},
 mod:M=>{['I','II','aVF','V5','V6'].forEach(L=>Object.assign(M[L],{st:.15,prseg:-.06}));['V2','V3','V4'].forEach(L=>Object.assign(M[L],{st:.2,prseg:-.06}));Object.assign(M.III,{st:.05});Object.assign(M.aVL,{st:.08,prseg:-.03});Object.assign(M.aVR,{st:-.12,prseg:.06});},
 read:['92','Regular sinus','160 ms','90 ms','400 ms'],
 summary:'Inflammation of the pericardium irritates the whole surface of the heart, so ST elevation is widespread rather than in one territory, and the atrial injury pushes the PR segment down.',
 crit:['Widespread concave (saddle‑shaped) ST elevation','PR depression in most leads','ST depression and PR elevation in aVR','No reciprocal changes (apart from aVR and V1)','Often sinus tachycardia'],
 causes:'Viral, uraemia, post‑MI (Dressler syndrome), tuberculosis, autoimmune disease, after cardiac surgery.',
 pearl:'Pain is sharp, eased by sitting forward. Treat with NSAIDs plus colchicine.'},
/* ---------- electrolytes & other ---------- */
{id:'hyperk',group:'Electrolytes and other',name:'Hyperkalaemia',tag:'Peaked T waves',lead:'V3',qrs:.13,r:{type:'sinus',rate:70,pr:.2},
 mod:M=>{each(M,m=>{m.p*=.3;m.t=m.t>0?Math.min(1.1,m.t*2.8+.15):m.t*2.5;m.tw1=.035;m.tw2=.03;});},
 read:['70','Regular sinus','200 ms','130 ms','400 ms'],
 summary:'High potassium speeds repolarisation (tall, narrow T waves) and slows conduction (flat P waves, wide QRS). Untreated, it progresses to a sine‑wave pattern and arrest.',
 crit:['Tall, narrow, peaked T waves (earliest sign)','Long PR and flattened or absent P waves','Widened QRS','Late: sine‑wave pattern, VF or asystole'],
 causes:'Kidney failure, ACE inhibitors and ARBs, spironolactone, rhabdomyolysis, diabetic ketoacidosis, Addison disease, haemolysed sample.',
 pearl:'IV calcium gluconate stabilises the heart within minutes; insulin with dextrose and nebulised salbutamol move potassium into cells.'},
{id:'hypok',group:'Electrolytes and other',name:'Hypokalaemia',tag:'U waves',lead:'V3',r:{type:'sinus',rate:72,pr:.16},
 mod:M=>{each(M,(m,L)=>{m.st=m.t>0?-.05:0;m.t*=.25;m.u=(L==='V2'||L==='V3')?.16:.1;});},
 read:['72','Regular sinus','160 ms','90 ms','QU prolonged'],
 summary:'Low potassium delays repolarisation: T waves flatten and a U wave appears after them, which can be mistaken for a long QT.',
 crit:['Flat or inverted T waves','Prominent U waves, best in V2–V3','ST depression','Apparent long QT (really a long QU)'],
 causes:'Diuretics, vomiting, diarrhoea, hyperaldosteronism, insulin, salbutamol.',
 pearl:'Raises the risk of arrhythmias, including torsades and digoxin toxicity. Check and replace magnesium too.'},
{id:'lvh',group:'Electrolytes and other',name:'Left ventricular hypertrophy',tag:'High voltage + strain',lead:'V5',qrs:.1,r:{type:'sinus',rate:72,pr:.16},diag:{lvh:1},
 mod:M=>{M.V1.s=-2;M.V2.s=-2.4;M.V3.s=-1.2;M.V5.r=2.4;M.V6.r=2;M.I.r=.9;M.aVL.r=1.1;['I','aVL','V5','V6'].forEach(L=>Object.assign(M[L],{st:-.1,t:-.25}));M.V1.st=.08;M.V2.st=.1;},
 read:['72','Regular sinus','160 ms','100 ms','400 ms'],
 summary:'A thickened left ventricle generates more electrical force, so QRS voltages become very large. Over time the strained muscle shows ST depression and T inversion in the lateral leads.',
 crit:['Sokolow–Lyon: S in V1 plus R in V5 or V6 of 35 mm or more','R in aVL of 11 mm or more','Strain pattern: ST depression and T inversion in I, aVL, V5–V6','Often left axis deviation and left atrial enlargement'],
 causes:'Hypertension, aortic stenosis, hypertrophic cardiomyopathy, coarctation of the aorta.',
 pearl:'Voltage criteria alone are unreliable in young, thin people; echocardiography confirms LVH.'},
{id:'lqt',group:'Electrolytes and other',name:'Long QT',tag:'Prolonged repolarisation',lead:'II',qtc:.56,r:{type:'sinus',rate:62,pr:.16},
 mod:M=>{each(M,m=>{m.tw1=.075;m.tw2=.05;});},
 read:['62','Regular sinus','160 ms','90 ms','560 ms'],
 summary:'Ventricular repolarisation is delayed, so the T wave ends late. This leaves a window in which an early beat can set off torsades de pointes.',
 crit:['QTc over 450 ms (men) or 460 ms (women)','QTc over 500 ms: high risk of torsades','Broad or notched T waves'],
 causes:'Drugs (macrolides, fluoroquinolones, antipsychotics, ondansetron, methadone, class Ia and III antiarrhythmics), hypokalaemia, hypomagnesaemia, hypocalcaemia, congenital (Romano–Ward; Jervell and Lange‑Nielsen with deafness).',
 pearl:'Correct the QT for heart rate: Bazett QTc = QT ÷ √(RR interval in seconds).'}
];

/* ---------- state ---------- */
const S={cond:CONDS[0],lead:'II',speed:1,playing:true,beep:false};
let MORPH={},VM={},RH=null;
const G=(x,s)=>Math.exp(-x*x/(2*s*s));
const ss=(x,a,b)=>{const t=Math.max(0,Math.min(1,(x-a)/(b-a)));return t*t*(3-2*t);};
function rng(seed){return()=>{seed|=0;seed=seed+0x6D2B79F5|0;let t=Math.imul(seed^seed>>>15,1|seed);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296;};}

function buildMorph(c){
  const M={};
  LEADS.forEach(L=>{const b=BASE[L];M[L]={p:b[0],q:b[1],r:b[2],s:b[3],t:b[4],qrs:c.qrs||.09};});
  if(c.mod) c.mod(M);
  LEADS.forEach(L=>{M[L].qrs=c.qrs||.09;});
  const V={};LEADS.forEach(L=>{V[L]={q:0,r:VS[L]*.9,rt:.45,rw:1.6,s:0,t:-VS[L]*.4,tw1:.07,tw2:.05,st:-VS[L]*.08};});
  return [M,V];
}

const LOOP=240;
function genRhythm(c){
  const r=c.r,rnd=rng(7),A=[],V=[];
  const add=(t0,kind,pr)=>{const v={t0,kind,pr};V.push(v);return v;};
  if(r.type==='sinus'){
    const rr=60/r.rate;let t=.3,i=0;
    while(t<LOOP){const jit=1+(rnd()-.5)*.04;
      if(r.pvcEvery&&i%r.pvcEvery===r.pvcEvery-1&&V.length){add(V[V.length-1].t0+.6*rr,'pvc',0);}
      else{A.push({t,c:1});add(t+r.pr,'n',r.pr);}
      t+=rr*jit;i++;}
  } else if(r.type==='seq'){
    const rr=60/r.atrial;let t=.3,i=0;
    while(t<LOOP){const pr=r.seq[i%r.seq.length];A.push({t,c:pr!=null?1:0});if(pr!=null)add(t+pr,'n',pr);t+=rr;i++;}
  } else if(r.type==='chb'){
    let t=.25;while(t<LOOP){A.push({t,c:0});t+=60/r.atrial;}
    t=.7;while(t<LOOP){add(t,'esc',0);t+=60/r.vent;}
  } else if(r.type==='af'){
    let t=.3;while(t<LOOP){add(t,'n',0);t+=.42+rnd()*.62;}
  } else if(r.type==='flutter'){
    let t=.17;while(t<LOOP){add(t,'n',0);t+=.8;}
  } else if(r.type==='svt'){
    let t=.2;while(t<LOOP){add(t,'n',0);t+=60/r.rate;}
  } else if(r.type==='vt'){
    let t=.2;while(t<LOOP){add(t,'vt',0);t+=60/r.rate;}
    t=.45;while(t<LOOP){A.push({t,c:0});t+=.8;}
  } else if(r.type==='tdp'){
    let t=.2;while(t<LOOP){const v=add(t,'tdp',0);let a=Math.cos(2*Math.PI*t/2.8);if(Math.abs(a)<.25)a=.25*(a<0?-1:1);v.amp=a;t+=.24+rnd()*.06;}
  }
  const qtc=c.qtc||.40;
  V.forEach((v,i)=>{const rr=i>0?v.t0-V[i-1].t0:(V[1]?V[1].t0-v.t0:.83);
    v.qt=v.kind==='n'?Math.max(.24,Math.min(.62,qtc*Math.sqrt(rr))):Math.max(.24,Math.min(.46,.44*Math.sqrt(rr)));
    v.D=v.kind==='n'?(c.qrs||.09):(v.kind==='esc'?.14:.16);});
  let base=null;
  if(r.type==='af') base=(L,t)=>AFS[L]*.05*(Math.sin(2*Math.PI*5.7*t+1)*.6*(1+.4*Math.sin(2*Math.PI*.37*t))+Math.sin(2*Math.PI*7.3*t+2)*.5+Math.sin(2*Math.PI*9.1*t)*.3*(1+.5*Math.sin(2*Math.PI*.23*t+1)));
  if(r.type==='flutter') base=(L,t)=>{const ph=((t/.2)%1+1)%1;const s=ph<.75?.5-ph/.75:-.5+(ph-.75)/.25;return FLS[L]*.38*s;};
  if(r.type==='vf') base=(L,t)=>(VS[L]>0?1:-1)*(.55+.25*Math.abs(VS[L]))*.5*(Math.sin(2*Math.PI*4.3*t+.5)*(.6+.4*Math.sin(2*Math.PI*.31*t))+.7*Math.sin(2*Math.PI*5.6*t+1.7)*(.5+.5*Math.sin(2*Math.PI*.17*t+2))+.5*Math.sin(2*Math.PI*3.1*t+.3)+.3*Math.sin(2*Math.PI*7.2*t));
  if(r.type==='asys') base=(L,t)=>.015*Math.sin(2*Math.PI*.25*t);
  return {A,V,base};
}

function lb(arr,x,key){let lo=0,hi=arr.length;while(lo<hi){const m=(lo+hi)>>1;if(arr[m][key]<x)lo=m+1;else hi=m;}return lo;}
function vbeat(L,v,t){
  const dt=t-v.t0;if(dt<-.36||dt>.8)return 0;
  const n=v.kind==='n',m=n?MORPH[L]:VM[L],D=v.D;
  let y=0;
  if(n&&m.prseg&&v.pr>0) y+=m.prseg*ss(dt,-v.pr+.1,-v.pr+.13)*(1-ss(dt,-.02,0));
  if(dt>-.06){
    if(n&&m.delta) y+=m.delta*G(dt-.025,.02);
    y+=m.q*G(dt-D*.18,D*.07)+m.r*G(dt-D*(m.rt||.42),D*.1*(m.rw||1))+m.s*G(dt-D*(m.sT||.68),D*.08*(m.sw||1));
    if(m.r2) y+=m.r2*G(dt-D*(m.r2t||.85),D*.09*(m.r2w||1));
    const tw1=m.tw1||.06,tw2=m.tw2||.042,tc=v.qt-2.2*tw2;
    y+=m.t*(dt<tc?G(dt-tc,tw1):G(dt-tc,tw2));
    if(m.st) y+=m.st*ss(dt,D-.01,D+.02)*(1-ss(dt,tc,tc+2*tw2));
    if(m.u) y+=m.u*G(dt-(v.qt+.08),.035);
  }
  return v.kind==='tdp'?y*v.amp*1.3:y;
}
function sig(L,t){
  let y=0;const A=RH.A,V=RH.V;
  for(let i=lb(A,t-.2,'t');i<A.length&&A[i].t<t+.05;i++) y+=MORPH[L].p*G(t-A[i].t-.05,.022);
  for(let j=lb(V,t-.8,'t0');j<V.length&&V[j].t0<t+.37;j++) y+=vbeat(L,V[j],t);
  if(RH.base) y+=RH.base(L,t);
  return y;
}

// ---------------------------------------------------------------- recording API
// The page keeps its model in module state (MORPH, VM, RH) and reads it from
// sig(). These wrappers set that state from a condition id, so a recording can
// drive the model with plain arguments and plain JSON answers.

/** Bind the module state to one condition, exactly as setCond() does. */
function bind(condId) {
  const c = CONDS.find((entry) => entry.id === condId);
  if (!c) throw new Error('unknown condition: ' + condId);
  const [m, v] = buildMorph(c);
  MORPH = m;
  VM = v;
  RH = genRhythm(c);
  return c;
}

/** Condition ids, in page order. */
export function conditionIds() {
  return CONDS.map((c) => c.id);
}

/** Lead names, in page order. */
export function leadIds() {
  return LEADS.slice();
}

/** The page's own RNG, as a list of values. */
export function rngValues(seed, count) {
  const next = rng(seed);
  const out = [];
  for (let i = 0; i < count; i += 1) out.push(next());
  return out;
}

/** Morphology and ventricular-morph tables for one condition. */
export function morphology(condId) {
  const c = CONDS.find((entry) => entry.id === condId);
  if (!c) throw new Error('unknown condition: ' + condId);
  const [m, v] = buildMorph(c);
  return { morphology: m, ventricular: v };
}

/** Rhythm event lists for one condition, with the baseline kind named. */
export function rhythm(condId) {
  const c = bind(condId);
  return {
    type: c.r.type,
    atrial: RH.A.map((a) => ({ t: a.t, c: a.c })),
    ventricular: RH.V.map((v) => ({ t0: v.t0, kind: v.kind, pr: v.pr, qt: v.qt, D: v.D, amp: v.amp ?? 0 })),
    hasBaseline: RH.base !== null,
  };
}

/** sig(L, t) for every lead and time given, after binding one condition. */
export function sampleSeries(condId, lead, times) {
  bind(condId);
  return times.map((t) => sig(lead, t));
}

/** The rhythm baseline contribution alone, for the rhythms that have one. */
export function baselineSeries(condId, lead, times) {
  bind(condId);
  if (!RH.base) return times.map(() => 0);
  return times.map((t) => RH.base(lead, t));
}
