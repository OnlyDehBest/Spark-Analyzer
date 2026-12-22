fn rule_end(css: &str, from: usize) -> Option<usize> {
    let open = from + css[from..].find(['{', '}'])?;
    if css.as_bytes()[open] != b'{' {
        return None;
    }
    let close = open + 1 + css[open + 1..].find(['{', '}'])?;
    (css.as_bytes()[close] == b'}').then_some(close + 1)
}

fn soften_hero_rules(css: &str) -> String {
    const SELECTOR: &str = ".hcard";
    let mut out = String::with_capacity(css.len());
    let (mut copied, mut search) = (0, 0);
    while let Some(found) = css[search..].find(SELECTOR) {
        let start = search + found;
        match rule_end(css, start + SELECTOR.len()) {
            Some(end) => {
                out.push_str(&css[copied..start]);
                out.push_str(&css[start..end].replace("!important", ""));
                copied = end;
                search = end;
            }
            None => search = start + 1,
        }
    }
    out.push_str(&css[copied..]);
    out
}

pub fn layered(parts: &[&str]) -> String {
    let legacy = soften_hero_rules(&parts.concat());
    format!("@layer legacy{{{}}}{}", legacy, DESIGN_CSS)
}

pub const DESIGN_CSS: &str = r#"
:root,[data-theme=dark]{color-scheme:dark;--mono:"JetBrains Mono",ui-monospace,SFMono-Regular,Menlo,monospace;--bg:#141414;--side:#141414;--card:#1a1a1a;--card2:#202020;--card3:#262626;--line:#303030;--line2:#222222;--fg:#b5b5b5;--hd:#ffffff;--muted:#888888;--acc:#f77669;--acc2:#ff9388;--accl:rgba(247,118,105,.13);--on-acc:#141414;--bar:#ffc93a;--bar-grad:linear-gradient(90deg,#ffd93d,#ff9f43);--code:#262626;--crit:#ff5252;--high:#ff9f43;--med:#ffc93a;--low:#888888;--info:#888888;--ok:#6bcf7f;--spike:rgba(255,82,82,.1);--shadow:none;--glass:rgba(20,20,20,.78);--fl-text:#111;--fade-a:#ffc93a;--fade-b:#f77669}
[data-theme=light]{color-scheme:light;--bg:#ffffff;--side:#ffffff;--card:#f8f9fa;--card2:#f1f3f5;--card3:#e9ecef;--line:#dee2e6;--line2:#e9ecef;--fg:#4a4a4a;--hd:#1a1a1a;--muted:#666666;--acc:#d84539;--acc2:#b93228;--accl:rgba(216,69,57,.1);--on-acc:#ffffff;--bar:#ffbc00;--bar-grad:linear-gradient(90deg,#fdde5c,#fba252);--code:#f1f3f5;--crit:#d92d2d;--high:#c2570c;--med:#9a6b00;--low:#666666;--info:#666666;--ok:#2f8a3f;--spike:rgba(250,82,82,.08);--glass:rgba(255,255,255,.8);--fade-a:#ffbc00;--fade-b:#d84539}
html{scroll-padding-top:92px}
body{background:var(--bg);color:var(--fg);font:15px/1.6 Inter,system-ui,-apple-system,"Segoe UI",sans-serif;-webkit-font-smoothing:antialiased}
body::before,.content::before{display:none!important}
::selection{background:var(--acc);color:var(--on-acc)}
a{color:var(--acc);text-decoration:none}
a:hover{color:var(--acc2);text-decoration:underline;text-underline-offset:3px}
a:focus-visible,button:focus-visible,summary:focus-visible,select:focus-visible,[tabindex]:focus-visible,input:focus-visible,label:focus-within{outline:2px solid var(--acc);outline-offset:2px}
.shell{display:block;padding:0;gap:0;min-height:100vh}
.shell .side,body.noside .side{position:sticky;top:12px;z-index:30;display:flex;flex-direction:row;align-items:center;gap:12px;width:calc(100% - 32px);max-width:1200px;height:58px;flex:none;margin:12px auto 0;padding:0 10px 0 20px;background:var(--glass);-webkit-backdrop-filter:blur(14px);backdrop-filter:blur(14px);border:1px solid var(--line);border-radius:999px;overflow:hidden}
.side .brand{display:flex;align-items:center;gap:10px;border:0;padding:0;margin:0;flex:none;font-size:15px;font-weight:700;letter-spacing:-.02em;color:var(--hd);text-decoration:none;white-space:nowrap}
.side .brand:hover{color:var(--hd);text-decoration:none}
.side .logo{width:28px;height:28px}
.side .status{display:flex;align-items:center;gap:8px;margin:0;padding:5px 12px;border:1px solid var(--line);border-radius:999px;font-size:12.5px;color:var(--fg);white-space:nowrap;flex:none}
.side .status i{width:8px;height:8px;border-radius:50%;background:var(--ok);box-shadow:none;animation:none}
.side .status.lag i{background:var(--crit)}
.side nav{display:flex;flex-direction:row;align-items:center;justify-content:flex-start;gap:2px;flex:1;min-width:0;margin:0;padding:0 24px 0 4px;border:0;overflow-x:auto;scrollbar-width:none;-webkit-mask-image:linear-gradient(90deg,#000 calc(100% - 28px),transparent);mask-image:linear-gradient(90deg,#000 calc(100% - 28px),transparent)}
.side nav::-webkit-scrollbar{display:none}
.side nav a{display:inline-flex;align-items:center;flex:none;min-height:0;height:36px;padding:0 14px;border:0;border-radius:999px;background:none;box-shadow:none;color:var(--fg);font-size:14px;font-weight:500;text-decoration:none;white-space:nowrap}
.side nav a svg{display:none}
.side nav a span{display:inline}
.side nav a:hover{color:var(--hd);background:var(--card2);text-decoration:none}
.side nav a.on{color:var(--hd);background:var(--card3);box-shadow:none}
.side .sidefoot{display:flex;flex-direction:row;align-items:center;gap:8px;margin:0 0 0 auto;padding:0;border:0;background:none;flex:none}
.side .srv{display:flex;flex-direction:row;gap:10px;margin:0 8px 0 0;padding:0;font:12px var(--mono);color:var(--muted);white-space:nowrap}
.side .srv b{font-weight:500;color:var(--fg)}
.ghost,.side .ghost{display:inline-grid;place-items:center;min-width:38px;height:38px;padding:0 12px;border:1px solid var(--line);border-radius:999px;background:var(--card);color:var(--hd);font:600 12.5px Inter,sans-serif;box-shadow:none}
.ghost:hover{background:var(--card3);color:var(--hd)}
.topbar{display:none}
.content{max-width:1200px;margin:0 auto;padding:56px 24px 120px}
.btn{display:inline-flex;align-items:center;justify-content:center;gap:8px;height:46px;padding:0 26px;border:1px solid var(--acc);border-radius:999px;background:var(--acc);color:var(--on-acc);font:600 14.5px Inter,sans-serif;text-decoration:none;box-shadow:none;cursor:pointer}
.btn:hover{background:var(--acc2);border-color:var(--acc2);color:var(--on-acc);text-decoration:none}
.btn.sec{background:var(--card3);color:var(--hd);border-color:var(--line)}
.btn.sec:hover{background:var(--card2);border-color:var(--muted);color:var(--hd)}
.btn svg{width:16px;height:16px;flex:none}
.btn[disabled]{opacity:.4;cursor:not-allowed}
input[type=text],input:not([type]),input[type=search],input[type=url],textarea,select{background:var(--bg);color:var(--hd);border:1px solid var(--line);border-radius:999px;font:14px var(--mono);box-shadow:none}
input:focus{border-color:var(--acc);box-shadow:none}
h1,h2,h3{color:var(--hd);text-wrap:balance}
.news{display:flex;align-items:center;gap:12px;margin:0 auto 56px;padding:8px 10px 8px 8px;border:1px solid var(--line);border-radius:999px;background:var(--card);font-size:13.5px;color:var(--fg);flex-wrap:nowrap;max-width:max-content;width:auto}
.news .nb{padding:4px 12px;border:0;border-radius:999px;background:var(--acc);color:var(--on-acc);font:700 12px Inter,sans-serif;text-transform:none;letter-spacing:0}
.news .nt{min-width:0;white-space:normal}
.news button{margin-left:2px;width:26px;height:26px;border:0;border-radius:50%;background:var(--card3);color:var(--muted);font-size:15px;line-height:1;cursor:pointer}
.hcard,.hcard.hcard{position:static;display:block;margin:0 0 72px;padding:0;border:0;border-radius:0;background:none!important;box-shadow:none;text-align:center}
.hcard::before,.hcard::after,.hcard .wave{display:none!important}
.hcard .hmain{padding:0;background:none;border:0}
.hcard .hrow{display:block;margin:0}
.hcard .hlogo{display:none}
.hcard h1{margin:0;font:700 clamp(46px,7.2vw,92px)/1 Inter,sans-serif;letter-spacing:-.045em;color:var(--hd);background:none;-webkit-text-fill-color:currentColor}
.hcard .htag{max-width:36em;margin:24px auto 0;font-size:19px;line-height:1.55;color:var(--muted)}
.hcard .chips{display:flex;flex-wrap:wrap;justify-content:center;gap:10px;margin:30px 0 0}
.hcard .chips span{padding:8px 16px;border:1px solid var(--line);border-radius:999px;background:var(--card);font:500 13.5px Inter,sans-serif;color:var(--fg)}
.hprev{display:block;max-width:860px;margin:56px auto 0;border:1px solid var(--line);border-radius:24px;background:var(--card);padding:0;font-size:13px;box-shadow:none;overflow:hidden;text-align:left}
.hprev .pvh{display:flex;align-items:baseline;gap:12px;margin:0;padding:16px 24px;border:0;border-bottom:1px solid var(--line2);border-radius:0;background:none;color:var(--muted)}
.hprev .pvh i,.hprev .pvw{display:none}
.hprev .pvh span{font-weight:600;color:var(--hd)}
.hprev .pvh em{border:0;padding:0;font:12px var(--mono);font-style:normal}
.hprev .pvk{margin:0;padding:20px 24px;border-bottom:1px solid var(--line2)}
.hprev .pvc{margin:0;border:0;border-bottom:1px solid var(--line2);border-radius:0;background:none;height:110px}
.hprev .pvf{margin:0;padding:13px 24px;border:0;border-bottom:1px solid var(--line2);border-left:0;border-radius:0;background:none}
.hprev .pvf:last-child{border-bottom:0}
.hprev .pvf span{padding:3px 10px;border-radius:999px;background:var(--accl);font:600 11.5px Inter,sans-serif;text-transform:lowercase;letter-spacing:0;color:var(--crit)}
.hprev .pvf span::first-letter{text-transform:uppercase}
.hprev .pvf.h span{color:var(--high);background:color-mix(in srgb,var(--high) 14%,transparent)}
.modesel{display:flex;justify-content:center;margin:0 0 28px}
.seg.big,.modesel .seg{display:inline-flex;gap:4px;padding:4px;border:1px solid var(--line);border-radius:999px;background:var(--card)}
.seg.big button,.modesel .seg button{height:40px;padding:0 22px;margin:0;border:0;border-radius:999px;background:none;color:var(--muted);font:600 14.5px Inter,sans-serif;box-shadow:none}
.seg.big button.on,.modesel .seg button.on{color:var(--hd);background:var(--card3)}
.seg:not(.big){display:inline-flex;gap:2px;border:1px solid var(--line);border-radius:999px;padding:3px;background:var(--card)}
.seg:not(.big) button{border:0;border-radius:999px;background:none;color:var(--muted);padding:5px 14px;font:12px var(--mono)}
.seg:not(.big) button.on{background:var(--card3);color:var(--hd)}
section.hero,#drop{display:block;max-width:860px;margin:0 auto;padding:44px 40px;border:1px solid var(--line);border-radius:24px;background:var(--card);text-align:center;box-shadow:none}
section.hero .dicon,#drop .dicon{display:grid;place-items:center;width:52px;height:52px;margin:0 auto 18px;border:0;border-radius:16px;background:var(--accl);color:var(--acc)!important;box-shadow:none}
section.hero .dicon::before,section.hero .dicon::after,#drop .dicon::before,#drop .dicon::after{display:none}
section.hero h2,#drop h2{display:block;margin:0 0 26px;width:auto;text-align:center;font:650 26px/1.25 Inter,sans-serif;letter-spacing:-.03em}
section.hero .lrow,#drop .lrow{max-width:none;margin:0 auto}
section.hero .or,#drop .or{display:block;margin:20px 0;max-width:none;color:var(--muted);font-size:13px;text-align:center}
section.hero .or::before,section.hero .or::after,#drop .or::before,#drop .or::after{display:none}
section.hero .hint,#drop .hint{margin:26px 0 0;text-align:center;color:var(--muted);font-size:13px}
.hint span{display:block}
.lrow{display:flex;gap:10px;align-items:stretch}
.lrow .lin{flex:1;min-width:0;display:flex}
.lrow .lin span[aria-hidden]{display:none}
.lrow .lin{height:52px;border:1px solid var(--line);border-radius:999px;background:var(--bg);overflow:hidden}
.lrow .lin:focus-within{border-color:var(--acc)}
.lrow .lin input{border:0!important;background:none!important;border-radius:0;height:100%}
#lform .btn svg,.slinkform .btn svg{display:none}
.lrow input{width:100%;height:52px;padding:0 22px}
#lform .btn,.slinkform .btn{height:52px;border-radius:999px;padding:0 30px;background:var(--acc);color:var(--on-acc);border-color:var(--acc)}
.slinkform .btn.sec{background:var(--card3);color:var(--hd);border-color:var(--line)}
label.pick{height:auto;padding:13px 22px;justify-content:center;gap:14px}
.pick .fmt{font:12px var(--mono);color:var(--muted);border:0;padding:0}
.pick .fmt i{font:700 10.5px Inter,sans-serif;font-style:normal;color:var(--med);border:1px solid var(--med);border-radius:999px;padding:1px 8px;margin-left:6px}
code{font-family:var(--mono);font-size:.9em;background:var(--card3);border:0;border-radius:6px;padding:2px 7px;color:var(--hd)}
.slot,.drop{border:1px solid var(--line);border-radius:20px;background:var(--card2);box-shadow:none}
.panel{margin:20px 0 0;padding:32px;border:1px solid var(--line);border-radius:24px;background:var(--card);box-shadow:none}
.panel>h2{display:flex;align-items:center;gap:14px;margin:0 0 24px;padding:0;border:0;background:none;font:650 26px/1.2 Inter,sans-serif;letter-spacing:-.03em;color:var(--hd)}
.panel>h2::after{display:none!important}
.panel>h2 .hi{display:grid;place-items:center;flex:none;width:42px;height:42px;border:0;border-radius:14px;background:var(--accl);color:var(--acc)}
.panel>h2 .hi svg{width:20px;height:20px}
.panel>h2>a{margin-left:auto;padding:8px 16px;border:1px solid var(--line);border-radius:999px;background:var(--card2);color:var(--hd);font:500 13px Inter,sans-serif;white-space:nowrap}
.panel>h2>a:hover{background:var(--card3);text-decoration:none}
.panel .note{color:var(--muted);font-size:14.5px;max-width:62em}
.top{display:block;margin:12px 0 32px}
.top h1{margin:0;font:700 clamp(34px,5vw,60px)/1.05 Inter,sans-serif;letter-spacing:-.04em}
.top .sub{margin:16px 0 0;font:12.5px/1.7 var(--mono);color:var(--muted);max-width:none}
.top .actions{margin-top:18px}
.unitbar{display:flex;align-items:center;gap:12px;margin:0 0 20px;color:var(--muted);font-size:13px}
.sumcard,.sumcard.bad,.sumcard.wrn{display:grid;grid-template-columns:minmax(0,1fr);gap:8px;align-items:start;margin:0 0 16px;padding:36px 40px;border:1px solid var(--line);border-radius:24px;background:var(--card)!important;box-shadow:none}
.sumtxt{min-width:0}
.sumtxt .l1{margin:0 0 14px;font:12.5px/1.6 var(--mono);color:var(--muted)}
.sumtxt .ln{margin:0 0 8px;overflow-wrap:anywhere;font-size:15.5px;line-height:1.55;color:var(--fg)}
.sumtxt .ln:first-of-type{margin-bottom:14px;font:650 clamp(22px,2.6vw,32px)/1.2 Inter,sans-serif;letter-spacing:-.03em;color:var(--hd)}
.sumcard #copysum{justify-self:start;margin-top:14px;height:40px;font-size:13.5px}
.kpis{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:12px;margin:0;padding:0;border:0;border-radius:0;background:none;box-shadow:none}
.kpi{padding:20px 22px;margin:0;border:1px solid var(--line);border-radius:20px;background:var(--card);box-shadow:none}
.kpi .sl{font:500 12.5px Inter,sans-serif;text-transform:none;letter-spacing:0;color:var(--muted)}
.kpi .sv{margin-top:8px;font:600 30px/1.1 var(--mono);letter-spacing:-.03em;color:var(--hd)}
.kpi .sv small{font:12.5px var(--mono);color:var(--muted);letter-spacing:0}
.kpi.bad .sv{color:var(--crit)}
.kpi.wrn .sv{color:var(--high)}
.finding{margin:10px 0 0;padding:0;border:1px solid var(--line);border-radius:18px;background:var(--card2)!important;box-shadow:none;animation:none}
.finding:first-of-type{margin-top:0}
.finding>summary{display:grid;grid-template-columns:auto minmax(0,1fr) auto auto auto;gap:6px 16px;align-items:center;padding:18px 22px;list-style:none;cursor:pointer}
.finding>summary::-webkit-details-marker{display:none}
.finding .sev{grid-column:1;grid-row:1;display:inline-block;padding:3px 12px;border:0;border-radius:999px;background:var(--card3)!important;font:700 12px Inter,sans-serif;text-transform:lowercase;letter-spacing:0;color:var(--info)!important;animation:none}
.finding .sev::first-letter{text-transform:uppercase}
.finding.crit .sev{color:var(--crit)!important;background:color-mix(in srgb,var(--crit) 15%,transparent)!important}
.finding.high .sev{color:var(--high)!important;background:color-mix(in srgb,var(--high) 15%,transparent)!important}
.finding.med .sev{color:var(--med)!important;background:color-mix(in srgb,var(--med) 15%,transparent)!important}
.finding .ft{grid-column:2;font:600 16px/1.35 Inter,sans-serif;color:var(--hd)}
.finding .area{grid-column:3;padding:3px 10px;border:1px solid var(--line);border-radius:999px;background:none;color:var(--muted);font:11.5px var(--mono)}
.finding .imp{grid-column:4;font:600 15px var(--mono);color:var(--hd)}
.finding .gain{grid-column:5;padding:3px 10px;border:0;border-radius:999px;background:var(--card3);color:var(--muted);font:11.5px var(--mono)}
.finding .fa{grid-column:2/-1;grid-row:2;color:var(--muted);font-size:14px}
.finding .fb{padding:0 22px 22px}
.sev,.lv{border-radius:999px}
table{border-collapse:collapse;background:none;border:0;border-radius:0}
.panel table{background:none;border:0}
th,.panel table th{font:600 12.5px Inter,sans-serif;text-transform:none;letter-spacing:0;color:var(--muted);background:none;border-bottom:1px solid var(--line);text-align:left}
td{border-bottom:1px solid var(--line2)}
td:first-child{font-weight:600;color:var(--hd)}
.panel table tbody tr:hover td{background:var(--card2)}
.bar{height:6px;border-radius:999px;background:var(--card3);overflow:hidden}
.bar i{display:block;height:100%;border-radius:999px;background:var(--bar-grad)}
.chart{background:none;border:0;border-bottom:1px solid var(--line);border-radius:0}
.cknote{border-radius:20px;box-shadow:none;background:var(--card);border:1px solid var(--line)}
footer.copy{margin-top:72px;padding-top:24px;border-top:1px solid var(--line);color:var(--muted);font-size:13px;text-align:center}
:root,[data-theme=dark]{--g-bg:rgba(26,26,26,.6);--g-bg2:rgba(255,255,255,.05);--g-on:rgba(255,255,255,.1);--g-line:rgba(255,255,255,.1);--g-hi:inset 0 1px 0 rgba(255,255,255,.07);--g-track:rgba(255,255,255,.1)}
[data-theme=light]{--g-bg:rgba(248,249,250,.72);--g-bg2:rgba(0,0,0,.045);--g-on:rgba(255,255,255,.95);--g-line:rgba(0,0,0,.09);--g-hi:inset 0 1px 0 rgba(255,255,255,.9);--g-track:rgba(0,0,0,.09)}
@supports not ((backdrop-filter:blur(1px)) or (-webkit-backdrop-filter:blur(1px))){:root,[data-theme=dark]{--g-bg:rgba(26,26,26,.94)}[data-theme=light]{--g-bg:rgba(255,255,255,.96)}}
@media(prefers-reduced-transparency:reduce){:root,[data-theme=dark]{--g-bg:#1a1a1a;--g-bg2:#202020;--g-on:#2a2a2a}[data-theme=light]{--g-bg:#ffffff;--g-bg2:#f1f1f5;--g-on:#ffffff}}
.shell::before{content:"";position:fixed;inset:0;z-index:-1;pointer-events:none;background:radial-gradient(900px 520px at 12% -6%,color-mix(in srgb,var(--fade-a) 11%,transparent),transparent 70%),radial-gradient(820px 520px at 96% 42%,color-mix(in srgb,var(--fade-b) 10%,transparent),transparent 70%)}
.shell .side,body.noside .side{background:var(--g-bg);-webkit-backdrop-filter:blur(20px) saturate(1.5);backdrop-filter:blur(20px) saturate(1.5);border-color:var(--g-line);box-shadow:var(--g-hi)}
.side nav a:hover{background:var(--g-bg2)}
.side nav a.on{background:var(--g-on)}
.side .status,.ghost,.side .ghost{background:var(--g-bg2);border-color:var(--g-line)}
.ghost:hover{background:var(--g-on)}
.seg.big,.modesel .seg,.seg:not(.big){background:var(--g-bg2);border-color:var(--g-line);-webkit-backdrop-filter:blur(14px);backdrop-filter:blur(14px)}
.seg.big button.on,.modesel .seg button.on,.seg:not(.big) button.on{background:var(--g-on);color:var(--hd)}
.news{background:var(--g-bg);border-color:var(--g-line);-webkit-backdrop-filter:blur(14px);backdrop-filter:blur(14px);box-shadow:var(--g-hi)}
.news button{background:var(--g-bg2)}
.hcard .chips span{background:var(--g-bg2);border-color:var(--g-line)}
.panel,.kpi,.hprev,#drop,section.hero,.slot,.drop{background:var(--g-bg);border-color:var(--g-line);box-shadow:var(--g-hi)}
.sumcard,.sumcard.bad,.sumcard.wrn{background:var(--g-bg)!important;border-color:var(--g-line);box-shadow:var(--g-hi)}
.finding{background:var(--g-bg2)!important;border-color:var(--g-line)}
.finding .area,.finding .gain{background:var(--g-bg2);border-color:var(--g-line)}
.btn.sec{background:var(--g-bg2);border-color:var(--g-line)}
.btn.sec:hover{background:var(--g-on)}
.lrow .lin{background:var(--g-bg2);border-color:var(--g-line)}
code{background:var(--g-bg2)}
.panel table tbody tr:hover td{background:var(--g-bg2)}
.panel>h2>a{background:var(--g-bg2);border-color:var(--g-line)}
.bar{background:var(--g-track);box-shadow:inset 0 1px 2px rgba(0,0,0,.18)}
.cknote{background:var(--g-bg)!important;border-color:var(--g-line);-webkit-backdrop-filter:blur(18px) saturate(1.4);backdrop-filter:blur(18px) saturate(1.4)}
.grid2{grid-template-columns:repeat(auto-fit,minmax(min(100%,340px),1fr))}
.grid2>*{min-width:0}
label.pick{flex-wrap:wrap;max-width:100%;white-space:normal;text-align:center}
.pick .fmt{flex-basis:100%;justify-content:center}
@media(max-width:700px){.panel>h2>a{margin-left:0;max-width:100%;white-space:normal}}
.content{position:relative;z-index:0}
.shell .content:has(.hcard)::before{display:block!important;content:"";position:absolute;left:50%;top:-80px;width:min(1400px,100vw);height:620px;transform:translateX(-50%);background:radial-gradient(48% 100% at 32% 0%,color-mix(in srgb,var(--fade-a) 15%,transparent),transparent 72%),radial-gradient(46% 100% at 72% 0%,color-mix(in srgb,var(--fade-b) 13%,transparent),transparent 72%);pointer-events:none;z-index:-1}
.hprev{-webkit-mask-image:linear-gradient(180deg,#000 48%,transparent 98%);mask-image:linear-gradient(180deg,#000 48%,transparent 98%)}
.hprev .pvk{display:grid;grid-template-columns:repeat(3,minmax(0,1fr))}
.rel{margin:0 0 16px;padding:14px 22px;border:1px solid var(--g-line);border-radius:18px;background:var(--g-bg2);font-size:13.5px}
.rel .relh{margin:0;font-weight:600;color:var(--hd)}
.rel .relh::before{content:"";display:inline-block;width:8px;height:8px;margin-right:10px;border-radius:50%;background:var(--ok)}
.rel-med .relh::before{background:var(--med)}
.rel-low .relh::before{background:var(--crit)}
.rel .reln{margin:10px 0 0;padding-left:18px;color:var(--fg)}
.rel .reln li{margin:3px 0}
.cert{margin-left:10px;padding:2px 9px;border-radius:999px;font:600 11px Inter,sans-serif;font-style:normal;white-space:nowrap;vertical-align:middle}
.cert-med{color:var(--med);background:color-mix(in srgb,var(--med) 15%,transparent)}
.cert-low{color:var(--crit);background:color-mix(in srgb,var(--crit) 15%,transparent)}
.certl{color:var(--muted)}
.usage{justify-content:center;align-items:center;gap:14px 0;margin:0 0 8px;padding-top:24px;border-top:1px solid var(--line);text-align:center}
.usage .ust{display:flex;flex-direction:column;align-items:center;justify-content:center;padding:0 34px;margin:0;border:0;text-align:center}
.usage .ust+.ust{border-left:1px solid var(--line)}
.usage .ust b,.usage .ust span:not(.usi){text-align:center}
.hprev .pvh{justify-content:center;text-align:center}
.hprev .pvk>div{text-align:center}
.rlist{gap:10px}
.ritem{gap:16px;padding:15px 20px;border:1px solid var(--g-line);border-left:1px solid var(--g-line);border-radius:22px;background:var(--g-bg2)}
.ritem.bad{border-left-color:var(--g-line)}
.ritem::before{content:"";flex:none;width:10px;height:10px;border-radius:50%;background:var(--ok)}
.ritem.bad::before{background:var(--crit)}
.ritem div{flex:1;min-width:0}
.ritem b,.ritem div span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.ritem:hover,.ritem:hover *{text-decoration:none}
.ritem:hover{background:var(--g-on);border-color:var(--muted);transform:none}
.ritem .go{flex:none;padding:6px 15px;border-radius:999px;background:var(--accl);color:var(--acc);font:600 12.5px Inter,sans-serif}
.recent a{border-radius:12px}
.cmds code{border-radius:14px}
code{border-radius:10px}
.pill,.tag,.chip,button:not(.btn):not(.ghost):not(.seg button){border-radius:999px}
.box,dl.kv,.cstats,.callout,.warnbox,.cs{border-radius:18px}
.fb{border-radius:0 0 18px 18px}
.side .recent,.side #recentside,.side .cmds{display:none!important}
@media(min-width:701px){
html{scroll-padding-top:132px}
.shell .side:has(nav a+a+a),body.noside .side:has(nav a+a+a){flex-wrap:wrap;align-content:flex-start;height:auto;gap:0 12px;padding:9px 12px 8px 20px;border-radius:30px;overflow:visible}
.side:has(nav a+a+a) .brand,.side:has(nav a+a+a) .status{min-height:40px}
.side:has(nav a+a+a) .sidefoot{order:2;min-height:40px}
.side:has(nav a+a+a) nav{order:3;flex:1 1 100%;height:auto;margin:7px 0 0;padding:7px 0 0;border-top:1px solid var(--g-line);flex-wrap:wrap;overflow:visible;-webkit-mask-image:none;mask-image:none}
.side:has(nav a+a+a) nav{gap:0}
.side:has(nav a+a+a) nav a{height:34px;padding:0 10px;font-size:13px}
}
@media(max-width:1360px){.side .srv{display:none}}
@media(max-width:900px){
.sumcard,.sumcard.bad,.sumcard.wrn{padding:28px 24px}
.kpis{grid-template-columns:repeat(2,minmax(0,1fr))}
}
@media(max-width:700px){
.shell .side,body.noside .side{gap:8px;padding:0 8px 0 14px;width:calc(100% - 20px);margin-top:10px;top:10px}
.side .brand span:last-child,.side .srv,.side .status{display:none}
.content{padding:36px 16px 88px}
.hcard{margin-bottom:56px}
.hcard h1{font-size:clamp(40px,13vw,64px)}
.hcard .htag{font-size:17px}
.news{flex-wrap:wrap;border-radius:20px;max-width:none}
section.hero,#drop{padding:32px 20px}
.lrow{flex-direction:column}
.lrow .lin{flex:none;width:100%}
.seg.big{display:flex;width:100%}
.seg.big button{flex:1;padding:0 8px;white-space:nowrap;font-size:14px}
#lform .btn,.slinkform .btn{width:100%}
.panel{padding:22px 18px;border-radius:20px}
.panel>h2{font-size:21px}
.panel>h2 .hi{width:36px;height:36px}
.kpi{padding:16px}
.kpi .sv{font-size:24px}
.finding>summary{grid-template-columns:minmax(0,1fr) auto;gap:8px 12px;padding:16px}
.finding .sev,.finding .ft,.finding .fa{grid-column:1/-1}
.finding .ft{grid-row:2}
.finding .area{grid-column:1;grid-row:3;justify-self:start}
.finding .imp{grid-column:2;grid-row:3}
.finding .gain{display:none}
.finding .fa{grid-row:4}
.finding .fb{padding:0 16px 18px}
}
/* technical style: gray neutrals, one accent, radius 8/6/4, tabular numbers */
[data-theme=light]{--bg:#f9fafb;--side:#f9fafb;--card:#ffffff;--card2:#f3f4f6;--card3:#e5e7eb;--line:#e5e7eb;--line2:#f3f4f6;--fg:#374151;--hd:#111827;--muted:#6b7280}
.shell::before,.shell .content:has(.hcard)::before{display:none!important}
.shell .side,body.noside .side{background:color-mix(in srgb,var(--bg) 90%,transparent)!important;-webkit-backdrop-filter:blur(14px) saturate(1.3);backdrop-filter:blur(14px) saturate(1.3);border-color:var(--line);border-radius:28px;box-shadow:0 1px 2px rgba(17,24,39,.06)}
@media(prefers-reduced-transparency:reduce){.shell .side,body.noside .side{background:var(--bg)!important;-webkit-backdrop-filter:none;backdrop-filter:none}}
.panel,.sumcard,.sumcard.bad,.sumcard.wrn,section.hero,#drop,.hprev,.slot,.drop,.cknote,.box,dl.kv,.cstats,.callout,.warnbox,.cs{border-radius:22px}
.kpi,.finding,.rel,.ritem{border-radius:16px}
.fb{border-radius:0 0 16px 16px}
.btn,.ghost,.side .ghost,.seg.big,.modesel .seg,.seg:not(.big),.lrow .lin,#lform .btn,.slinkform .btn,.news,.panel>h2>a,input[type=text],input:not([type]),input[type=search],input[type=url],textarea,select,button:not(.btn):not(.ghost):not(.seg button),.panel>h2 .hi,section.hero .dicon,#drop .dicon{border-radius:999px}
.seg.big button,.modesel .seg button,.seg:not(.big) button,.side nav a{border-radius:999px}
.pill,.tag,.chip,.hcard .chips span,.finding .sev,.finding .area,.cert,.side .status,.ritem .go,.news .nb,.hprev .pvf span{border-radius:999px}
code{border-radius:6px}
.bar,.bar i,.sev,.lv{border-radius:999px}
label.pick{border-radius:24px;padding:14px 24px}
.news{align-items:center}
.hcard .chips{margin-bottom:22px}
.news .nb{display:inline-flex;align-items:center;line-height:1;padding:7px 12px 6px}
.news .nt,.news a{line-height:1.3}
.news button{display:inline-grid;place-items:center;line-height:1;padding:0 0 2px}
.btn,.ghost,.seg button,.side nav a,.side .status{line-height:1}
@media(max-width:700px){
.news{display:grid;grid-template-columns:auto minmax(0,1fr) auto;grid-template-areas:"nb nt x" ". a .";align-items:center;gap:6px 12px;width:100%;max-width:100%;padding:12px;border-radius:18px;margin-bottom:40px}
.news .nb{grid-area:nb;align-self:start}
.news .nt{grid-area:nt;flex-basis:auto;white-space:normal}
.news a{grid-area:a;justify-self:start;margin:0;order:0}
.news button{grid-area:x;align-self:start;margin:0}
}
.pick .fmt{flex-wrap:wrap;justify-content:center;white-space:normal;text-align:center;row-gap:6px}
[data-theme=light] .panel,[data-theme=light] .sumcard,[data-theme=light] .kpi,[data-theme=light] .finding,[data-theme=light] .hprev,[data-theme=light] section.hero,[data-theme=light] #drop{box-shadow:0 1px 2px rgba(17,24,39,.05)}
.imp,.kpi .sv,.sv,td,th,.gain,.bar,.stat b,.ust b{font-variant-numeric:tabular-nums}
.panel{padding:24px;margin:24px 0 0}
.panel>h2{font-size:20px;font-weight:600;letter-spacing:-.02em}
.panel>h2 .hi{width:34px;height:34px}
.hcard h1{font-size:clamp(40px,6vw,76px);font-weight:650;letter-spacing:-.04em}
.top h1{margin:0;font:600 20px/1.3 Inter,sans-serif;letter-spacing:-.01em}
.sumcard,.sumcard.bad,.sumcard.wrn{padding:28px 32px;border-left:4px solid var(--crit)}
.sumtxt .ln:first-of-type{font-size:clamp(26px,3.2vw,40px);line-height:1.15;font-weight:600;letter-spacing:-.025em}
.kpi{padding:18px 20px}
.kpi .sv{font-weight:600;font-size:26px;letter-spacing:-.02em}
.finding{background:transparent!important;border-left:3px solid var(--line);box-shadow:none!important}
.finding.crit{border-left-color:var(--crit)}
.finding.high{border-left-color:var(--high)}
.finding.med{border-left-color:var(--med)}
.finding>summary{-webkit-tap-highlight-color:transparent;border-radius:15px}
.finding[open]>summary{border-radius:15px 15px 0 0}
@media(hover:hover){.finding>summary:hover{background:color-mix(in srgb,var(--hd) 4%,transparent)}}
.finding .imp{font:600 18px var(--mono);letter-spacing:-.02em}
.finding .gain{display:none}
.finding .fa{display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden;white-space:normal;text-overflow:clip}
.bar{height:6px;background:var(--card3);box-shadow:none}
.bar i{background:var(--muted)}
@media(min-width:701px){
html{scroll-padding-top:96px}
.shell .side:has(nav a+a+a),body.noside .side:has(nav a+a+a){flex-wrap:nowrap;align-items:center;height:56px;gap:10px;padding:0 10px 0 16px;border-radius:28px;overflow:hidden}
.side:has(nav a+a+a) nav{order:0;flex:1 1 0;min-width:0;gap:0;margin:0;padding:0 20px 0 0;border-top:0;flex-wrap:nowrap;overflow-x:auto;-webkit-mask-image:linear-gradient(90deg,#000 calc(100% - 24px),transparent);mask-image:linear-gradient(90deg,#000 calc(100% - 24px),transparent)}
.side:has(nav a+a+a) .sidefoot{order:0}
.side:has(nav a+a+a) .brand span:last-child,.side:has(nav a+a+a) .srv{display:none}
.side:has(nav a+a+a) nav a{height:32px;padding:0 7px;font-size:13px}
.side:has(nav a+a+a) .status{padding:4px 9px}
}
.finding{position:relative;border-left:1px solid var(--line)}
.finding::before{content:"";position:absolute;left:-1px;top:16px;bottom:16px;width:3px;border-radius:3px;background:var(--line)}
.finding.crit::before{background:var(--crit)}
.finding.high::before{background:var(--high)}
.finding.med::before{background:var(--med)}
.finding.crit,.finding.high,.finding.med{border-left-color:var(--line)}
.cert-low{color:var(--muted);background:var(--card3)}
.filters{gap:12px 16px}
.filters label{display:inline-flex;align-items:center;gap:10px;cursor:pointer}
#showinfo{-webkit-appearance:none;appearance:none;flex:none;position:relative;width:36px;height:20px;margin:0;border:1px solid var(--line);border-radius:999px;background:var(--card3);cursor:pointer;transition:background .15s}
#showinfo::after{content:"";position:absolute;top:2px;left:2px;width:14px;height:14px;border-radius:50%;background:var(--muted);transition:transform .15s,background .15s}
#showinfo:checked{background:var(--acc);border-color:var(--acc)}
#showinfo:checked::after{transform:translateX(16px);background:#fff}
#showinfo:focus-visible{outline:2px solid var(--acc);outline-offset:2px}
.finding[open] .fa{-webkit-line-clamp:unset;display:block}
@media(max-width:700px){
html{scroll-padding-top:80px}
.shell .side,body.noside .side{height:50px;background:color-mix(in srgb,var(--bg) 94%,transparent)!important}
.side nav{-webkit-mask-image:linear-gradient(90deg,#000 calc(100% - 20px),transparent);mask-image:linear-gradient(90deg,#000 calc(100% - 20px),transparent)}
.side nav a{height:32px;padding:0 11px;font-size:13px}
.content{padding:30px 10px 88px}
#diagnosi{padding:6px 2px 0;border:0;background:none;box-shadow:none;border-radius:0}
#diagnosi>h2{padding:0 6px}
.finding>summary{grid-template-columns:minmax(0,1fr) auto;gap:8px 12px;padding:14px 14px 14px 16px;align-items:start}
.finding .sev{grid-column:1;grid-row:1;justify-self:start}
.finding .imp{grid-column:2;grid-row:1;align-self:center;white-space:nowrap}
.finding .ft{grid-column:1/-1;grid-row:2}
.finding .area{grid-column:1/-1;grid-row:3;justify-self:start}
.finding .fa{grid-column:1;grid-row:4}
.finding>summary::after{content:"";grid-column:2;grid-row:4;align-self:start;justify-self:end;width:8px;height:8px;margin:6px 4px 0 0;border:solid var(--muted);border-width:0 2px 2px 0;transform:rotate(45deg);transition:transform .15s}
.finding[open]>summary::after{transform:rotate(-135deg);margin-top:10px}
.filters{flex-direction:column;align-items:flex-start;gap:12px;margin:0 6px 14px}
#fexp{height:34px;padding:0 14px;font-size:13px}
}
.panel table tbody tr:hover td{background:color-mix(in srgb,var(--hd) 4%,transparent)}
@media(hover:none),(max-width:700px){.panel table tbody tr:hover,.panel table tbody tr:hover td{background:none!important}}
@media(prefers-reduced-motion:reduce){html{scroll-behavior:auto}}
"#;

#[cfg(test)]
mod tests {
    use super::soften_hero_rules;

    #[test]
    fn important_is_removed_only_inside_hero_rules() {
        let css = ".a{x:1!important}.hcard h1{y:2!important}@media(x){.hcard{z:3!important}.b{w:4!important}}.hcard";
        assert_eq!(
            soften_hero_rules(css),
            ".a{x:1!important}.hcard h1{y:2}@media(x){.hcard{z:3}.b{w:4!important}}.hcard"
        );
    }

    #[test]
    fn a_selector_without_its_own_block_is_left_alone() {
        let css = "@media(x){.q .hcard}.b{w:4!important}";
        assert_eq!(soften_hero_rules(css), css);
    }
}
