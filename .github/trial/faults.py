import subprocess,sys
A='crates/sim1000-aircraft/src/'; C=A+'panel/controls.rs'; P=A+'panel.rs'; M=A+'panel/mesh.rs'
B=[
('a key without a place',C,'    ("menu", [0.1336, -0.0422]),\n','',('; 8]','; 7]')),
('a place without a key',C,'    ("menu", [0.1336, -0.0422]),\n','    ("menu", [0.1336, -0.0422]),\n    ("back", [0.1262, -0.0422]),\n',('; 8]','; 9]')),
('a push without a knob',C,'push: Some("nav_push")','push: None'),
('the name of another',C,'large: Some("com_large")','large: Some("com_larger")'),
('eleven softkeys',C,'SOFTKEYS: u8 = 12','SOFTKEYS: u8 = 11'),
('softkeys from the right',C,'let at = [from_middle * SOFTKEY_APART','let at = [-from_middle * SOFTKEY_APART'),
('a key over the screen',C,'("clear", [0.1194','("clear", [0.1094'),
('two keys in one place',C,'("enter", [0.1336, -0.0641]','("enter", [0.1194, -0.0641]'),
('a knob over the edge',C,'at: [-0.1272, -0.0844]','at: [-0.1272, -0.0944]'),
('the other way round',C,'"step": TAU / CLICKS','"step": -TAU / CLICKS'),
('a push out of the panel',C,'"in": TRAVEL','"in": -TRAVEL'),
('the knob stays out',C,'        more(&mut entry, "carried_by", json!([push]));\n',''),
('the small ring behind',C,'Some(_) => (SMALL, LARGE_FRONT)','Some(_) => (SMALL, FRAME_FRONT)'),
('a path to nothing',C,'{screen}_controls/{}", self.name)','{screen}_keys/{}", self.name)'),
('the panel elsewhere',C,'InstrumentPanel/TwoDisplays"','InstrumentPanel/Displays"'),
('knobs seen from behind',M,'''                corner(at, back),
                corner(next, back),
                corner(next, front),''','''                corner(next, front),
                corner(next, back),
                corner(at, back),'''),
('the list is not in the package',A+'aircraft.rs','const CONTROLS_FILE: &str = "cockpit/controls.json"','const CONTROLS_FILE: &str = "cockpit/control.json"'),
('a screen as deep as before',P,'const GLASS: f64 = 0.5523','const GLASS: f64 = 0.5555'),
('a volume knob too large',C,'const VOLUME: f64 = 0.0047','const VOLUME: f64 = 0.0147'),
('the range knob without its push',C,'push: Some("stick_push")','push: None'),
('the bezels over each other',P,'middle: [0.0612, 0.227]','middle: [0.045, 0.227]'),
('the cover as short as before',P,'[-0.202, 0.21, 0.028]','[-0.202, 0.178, 0.028]'),
]
def test():
    return subprocess.run(['cargo','test','--no-fail-fast','--config',sys.argv[1],'-p','sim1000-aircraft','-p','sim1000-simulate','--lib'],capture_output=True,text=True,encoding='utf-8')
r=test(); print('without a fault','passes' if r.returncode==0 else 'FAILS '+r.stdout[-2000:]+r.stderr[-2000:],flush=True)
if r.returncode: sys.exit(1)
got=0
i=[f[0] for f in B]; B=[f for f in B if f[0]=='the knob stays out']+B[i.index('a path to nothing')+1:]; print('to do:',len(B),[f[0] for f in B],flush=True)
for n,p,a,b,*k in B:
    s=open(p,encoding='utf-8',newline='').read()
    if s.count(a)!=1: print('NOT PUT IN',n,s.count(a),flush=True); continue
    t=s.replace(a,b)
    for x,y in k: t=t.replace(x,y,1)
    try: open(p,'w',encoding='utf-8',newline='').write(t); r=test()
    finally: open(p,'w',encoding='utf-8',newline='').write(s)
    f=[l.split()[1].split('::')[-1] for l in r.stdout.splitlines() if l.startswith('test ') and l.endswith('FAILED')]
    ok=bool(f) and 'could not compile' not in r.stderr; got+=ok
    print('caught    ' if ok else 'NOT CAUGHT',n,'|',', '.join(f),'' if ok else r.stderr[-900:],flush=True)
print(got,'of',len(B)); sys.exit(got!=len(B))
