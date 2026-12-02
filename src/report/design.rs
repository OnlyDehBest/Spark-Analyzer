use regex::{Captures, Regex};
use std::sync::LazyLock;

static HERO_RULES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\.hcard[^{}]*\{[^{}]*\}").expect("valid regex"));

pub fn layered(parts: &[&str]) -> String {
    let legacy = parts.concat();
    let legacy = HERO_RULES.replace_all(&legacy, |c: &Captures| c[0].replace("!important", ""));
    format!("@layer legacy{{{}}}{}", legacy, DESIGN_CSS)
}

pub const DESIGN_CSS: &str = r#"
:root,[data-theme=dark]{color-scheme:dark;--bg:#0b0b0a;--side:#0b0b0a;--card:#121211;--card2:#171715;--card3:#1f1f1c;--line:#2b2b27;--line2:#1e1e1b;--fg:#c9c9c3;--hd:#f5f5f1;--muted:#8e8e86;--acc:#f5f5f1;--acc2:#ffffff;--accl:rgba(255,255,255,.06);--on-acc:#0b0b0a;--bar:#8e8e86;--code:#171715;--crit:#ff5d5d;--high:#ff9a3d;--med:#f2c94c;--low:#8e8e86;--info:#8e8e86;--ok:#9bd36a;--spike:rgba(255,93,93,.10);--shadow:none;--glass:#0b0b0a;--fl-text:#111}
[data-theme=light]{color-scheme:light;--bg:#f3f1ec;--side:#f3f1ec;--card:#fbfaf7;--card2:#ece9e2;--card3:#e2ded5;--line:#d6d2c7;--line2:#e4e0d7;--fg:#3a3935;--hd:#11110f;--muted:#6c695f;--acc:#11110f;--acc2:#000000;--accl:rgba(0,0,0,.05);--on-acc:#f3f1ec;--bar:#6c695f;--code:#ece9e2;--crit:#c42b2b;--high:#c2570c;--med:#946b00;--low:#6c695f;--info:#6c695f;--ok:#3f7a1f;--spike:rgba(196,43,43,.07);--shadow:none;--glass:#f3f1ec;--fl-text:#111}
html{scroll-padding-top:72px}
body{background:var(--bg);color:var(--fg);font:15px/1.6 Inter,system-ui,-apple-system,"Segoe UI",sans-serif;font-feature-settings:"cv11","ss03";-webkit-font-smoothing:antialiased}
body::before,.content::before{display:none!important}
::selection{background:var(--hd);color:var(--bg)}
a{color:var(--hd);text-decoration:underline;text-decoration-color:var(--muted);text-underline-offset:3px;text-decoration-thickness:1px}
a:hover{text-decoration-color:var(--hd)}
a:focus-visible,button:focus-visible,summary:focus-visible,select:focus-visible,[tabindex]:focus-visible,input:focus-visible,label:focus-within{outline:2px solid var(--hd);outline-offset:2px;border-radius:3px}
.shell{display:block;padding:0;gap:0;min-height:100vh}
.shell .side,body.noside .side{position:sticky;top:0;z-index:30;display:flex;flex-direction:row;align-items:center;gap:22px;width:auto;height:56px;flex:none;margin:0;padding:0 max(24px,env(safe-area-inset-left));background:var(--bg);border:0;border-bottom:1px solid var(--line);border-radius:0;overflow:hidden}
.side .brand{display:flex;align-items:center;gap:10px;border:0;padding:0;margin:0;flex:none;font-size:15px;font-weight:650;letter-spacing:-.01em;color:var(--hd);text-decoration:none;white-space:nowrap}
.side .logo{width:26px;height:26px}
.side .status{display:flex;align-items:center;gap:8px;margin:0;font-size:13px;color:var(--muted);white-space:nowrap;flex:none}
.side .status i{width:8px;height:8px;border-radius:0;background:var(--ok);box-shadow:none;animation:none}
.side .status.lag i{background:var(--crit)}
.side nav{display:flex;flex-direction:row;align-items:center;gap:2px;flex:1;min-width:0;margin:0;padding:0;border:0;overflow-x:auto;scrollbar-width:none}
.side nav::-webkit-scrollbar{display:none}
.side nav a{display:inline-flex;align-items:center;gap:0;flex:none;min-height:0;height:56px;padding:0 10px;border:0;border-bottom:2px solid transparent;border-radius:0;background:none;box-shadow:none;color:var(--muted);font-size:13.5px;font-weight:500;text-decoration:none;white-space:nowrap}
.side nav a svg{display:none}
.side nav a:hover{color:var(--hd);background:none}
.side nav a.on{color:var(--hd);background:none;border-bottom-color:var(--hd);box-shadow:none}
.side .sidefoot{display:flex;flex-direction:row;align-items:center;gap:8px;margin:0 0 0 auto;padding:0;border:0;background:none;flex:none}
.side .srv{display:flex;flex-direction:row;gap:10px;margin:0 6px 0 0;padding:0;font:12px "JetBrains Mono",ui-monospace,monospace;color:var(--muted);white-space:nowrap}
.side .srv b{font-weight:500;color:var(--fg)}
.ghost,.side .ghost{display:inline-grid;place-items:center;min-width:34px;height:34px;padding:0 8px;border:1px solid var(--line);border-radius:4px;background:none;color:var(--fg);font:600 12px Inter,sans-serif;box-shadow:none}
.ghost:hover{border-color:var(--hd);color:var(--hd);background:none}
.topbar{display:none}
.content{max-width:1120px;margin:0 auto;padding:44px max(24px,env(safe-area-inset-left)) 96px}
.btn{display:inline-flex;align-items:center;justify-content:center;gap:8px;height:42px;padding:0 20px;border:1px solid var(--hd);border-radius:4px;background:var(--hd);color:var(--bg);font:600 14px Inter,sans-serif;text-decoration:none;box-shadow:none;cursor:pointer}
.btn:hover{background:var(--fg);border-color:var(--fg);color:var(--bg);text-decoration:none}
.btn.sec{background:none;color:var(--hd);border-color:var(--line)}
.btn.sec:hover{background:none;border-color:var(--hd);color:var(--hd)}
.btn svg{width:15px;height:15px;flex:none}
.btn[disabled]{opacity:.4;cursor:not-allowed}
input[type=text],input:not([type]),input[type=search],input[type=url],textarea,select{background:var(--bg);color:var(--hd);border:1px solid var(--line);border-radius:4px;font:13.5px "JetBrains Mono",ui-monospace,monospace;box-shadow:none}
input:focus{border-color:var(--hd);box-shadow:none}
h1,h2,h3{color:var(--hd);text-wrap:balance}
.news{display:flex;align-items:baseline;gap:12px;margin:0 0 36px;padding:0 0 14px;border:0;border-bottom:1px solid var(--line);border-radius:0;background:none;font-size:13.5px;color:var(--muted);flex-wrap:wrap}
.news .nb{padding:0;border:0;border-radius:0;background:none;color:var(--hd);font:600 13.5px Inter,sans-serif;text-transform:none;letter-spacing:0}
.news .nt{flex:1;min-width:0;white-space:normal}
.news button{margin-left:auto;border:0;background:none;color:var(--muted);font-size:18px;line-height:1;cursor:pointer}
.hcard,.hcard.hcard{position:static;display:grid;grid-template-columns:minmax(0,1fr);gap:40px;margin:0 0 56px;padding:0;border:0;border-radius:0;background:none!important;box-shadow:none}
.hcard::before,.hcard::after,.hcard .wave{display:none!important}
.hcard .hmain{padding:0}
.hcard .hrow{display:block;margin:0}
.hcard .hlogo{display:none}
.hcard h1{margin:0;font-size:clamp(44px,7.4vw,84px);line-height:.98;font-weight:650;letter-spacing:-.045em;color:var(--hd);background:none;-webkit-text-fill-color:currentColor}
.hcard .htag{max-width:30em;margin:26px 0 0;font-size:19px;line-height:1.5;color:var(--fg)}
.hcard .chips{display:flex;flex-wrap:wrap;gap:4px 0;margin:28px 0 0}
.hcard .chips span{padding:0;border:0;border-radius:0;background:none;font:13px "JetBrains Mono",ui-monospace,monospace;color:var(--muted)}
.hcard .chips span+span::before{content:"/";margin:0 12px;color:var(--line)}
.hcard .hmain::after{content:"";display:block;height:30px;margin-top:40px;background:repeating-linear-gradient(90deg,var(--muted) 0 1px,transparent 1px 10px) left bottom/100% 9px no-repeat,repeating-linear-gradient(90deg,var(--hd) 0 1px,transparent 1px 50px) left bottom/100% 22px no-repeat;opacity:.55}
.hprev{display:block;border:1px solid var(--line);border-radius:4px;background:var(--card);padding:0;font-size:12.5px;box-shadow:none;overflow:hidden}
.hprev .pvh{display:flex;align-items:baseline;gap:12px;margin:0;padding:12px 16px;border:0;border-bottom:1px solid var(--line);border-radius:0;background:none;color:var(--muted)}
.hprev .pvh i,.hprev .pvw{display:none}
.hprev .pvh span{font-weight:600;color:var(--hd)}
.hprev .pvh em{border:0;padding:0;font:12px "JetBrains Mono",ui-monospace,monospace;font-style:normal}
.hprev .pvk{margin:0;padding:16px;border-bottom:1px solid var(--line)}
.hprev .pvc{margin:0;border:0;border-bottom:1px solid var(--line);border-radius:0;background:none;height:96px}
.hprev .pvf{margin:0;padding:11px 16px;border:0;border-bottom:1px solid var(--line);border-left:0;border-radius:0;background:none}
.hprev .pvf:last-child{border-bottom:0}
.hprev .pvf span{padding:0;background:none;border-radius:0;font:600 12px Inter,sans-serif;text-transform:lowercase;letter-spacing:0;color:var(--hd)}
.hprev .pvf span::first-letter{text-transform:uppercase}
.hprev .pvf span::before{content:"";display:inline-block;width:8px;height:8px;margin-right:8px;background:var(--crit)}
.hprev .pvf.h span::before{background:var(--high)}
@media(min-width:1000px){.hcard,.hcard.hcard{grid-template-columns:minmax(0,1fr) 400px;gap:72px;align-items:end}}
.modesel{margin:0 0 28px}
.seg.big,.modesel .seg{display:flex;gap:28px;padding:0;border:0;border-bottom:1px solid var(--line);border-radius:0;background:none}
.seg.big button,.modesel .seg button{height:auto;padding:0 0 12px;margin:0 0 -1px;border:0;border-bottom:2px solid transparent;border-radius:0;background:none;color:var(--muted);font:600 15px Inter,sans-serif;box-shadow:none}
.seg.big button.on,.modesel .seg button.on{color:var(--hd);border-bottom-color:var(--hd);background:none}
.seg:not(.big){display:inline-flex;border:1px solid var(--line);border-radius:4px;padding:2px;background:none}
.seg:not(.big) button{border:0;border-radius:3px;background:none;color:var(--muted);padding:4px 12px;font:12px "JetBrains Mono",ui-monospace,monospace}
.seg:not(.big) button.on{background:var(--hd);color:var(--bg)}
section.hero,#drop{padding:32px 0 0;border:0;border-radius:0;background:none;text-align:left;box-shadow:none}
section.hero .dicon,#drop .dicon{display:none}
section.hero h2,#drop h2{margin:0 0 22px;font-size:28px;font-weight:650;letter-spacing:-.03em;line-height:1.15}
.lrow{display:flex;gap:10px;align-items:stretch;max-width:760px}
.lrow .lin{flex:1;min-width:0;display:flex}
.lrow .lin span[aria-hidden]{display:none}
.lrow input{width:100%;height:46px;padding:0 14px}
#lform .btn,.slinkform .btn{height:46px;border-radius:4px;padding:0 26px;background:var(--hd);color:var(--bg);border-color:var(--hd)}
.slinkform .btn.sec{background:none;color:var(--hd);border-color:var(--line)}
.or{margin:20px 0;max-width:760px;color:var(--muted);font-size:13px;text-align:left}
.or::before,.or::after{display:none}
label.pick{height:auto;padding:12px 16px;justify-content:flex-start;gap:12px}
.pick .fmt{font:12px "JetBrains Mono",ui-monospace,monospace;color:var(--muted);border:0;padding:0}
.pick .fmt i{font:600 11px Inter,sans-serif;font-style:normal;color:var(--med);border:1px solid var(--med);border-radius:3px;padding:0 5px;margin-left:6px}
.hint{margin:22px 0 0;color:var(--muted);font-size:13px;text-align:left}
.hint span{display:block}
code{font-family:"JetBrains Mono",ui-monospace,monospace;font-size:.9em;background:var(--card2);border:0;border-radius:3px;padding:1px 5px;color:var(--hd)}
.slot,.drop{border:1px solid var(--line);border-radius:4px;background:var(--card);box-shadow:none}
.panel{margin:56px 0 0;padding:28px 0 0;border:0;border-top:1px solid var(--line);border-radius:0;background:none;box-shadow:none}
.panel>h2{display:flex;align-items:baseline;gap:14px;margin:0 0 20px;padding:0;border:0;background:none;font-size:24px;font-weight:650;letter-spacing:-.025em;line-height:1.2;color:var(--hd)}
.panel>h2::after{display:none!important}
.panel>h2 .hi{display:none}
.panel>h2>a{margin-left:auto;font:500 13px Inter,sans-serif}
.panel .note{color:var(--muted);font-size:14px;max-width:60em}
.top{display:block;margin:0 0 36px}
.top h1{margin:0;font-size:clamp(30px,4.6vw,52px);line-height:1.04;font-weight:650;letter-spacing:-.04em}
.top .sub{margin:14px 0 0;font:12.5px/1.6 "JetBrains Mono",ui-monospace,monospace;color:var(--muted);max-width:none}
.top .actions{margin-top:18px}
.unitbar{display:flex;align-items:center;gap:12px;margin:0 0 28px;color:var(--muted);font-size:13px}
.sumcard,.sumcard.bad,.sumcard.wrn{display:grid;grid-template-columns:auto minmax(0,1fr);gap:20px 44px;align-items:start;margin:0;padding:32px 0;border:0;border-top:2px solid var(--hd);border-bottom:1px solid var(--line);border-radius:0;background:none!important;box-shadow:none}
.sumcard .score{--c:var(--ok);display:block;width:auto;height:auto;border-radius:0;background:none;filter:none;animation:none}
.sumcard.wrn .score{--c:var(--med)}
.sumcard.bad .score{--c:var(--crit)}
.sumcard .score b{display:block;width:auto;height:auto;border-radius:0;background:none;font:600 clamp(72px,12vw,132px)/.9 "JetBrains Mono",ui-monospace,monospace;letter-spacing:-.06em;color:var(--c)}
.sumcard .score b::after{content:"/100";margin-left:8px;font:500 15px "JetBrains Mono",ui-monospace,monospace;letter-spacing:0;color:var(--muted)}
.sumtxt{min-width:0}
.sumtxt .l1{margin:0 0 14px;font:13px/1.5 "JetBrains Mono",ui-monospace,monospace;color:var(--muted)}
.sumtxt .ln{margin:0 0 8px;font-size:16px;line-height:1.5;color:var(--fg)}
.sumtxt .ln:nth-of-type(2){margin-bottom:12px;font-size:clamp(20px,2.4vw,28px);font-weight:600;letter-spacing:-.02em;line-height:1.25;color:var(--hd)}
.sumcard #copysum{grid-column:2;justify-self:start;margin-top:8px;height:36px;font-size:13px}
.kpis{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:0;margin:0;padding:0;border:0;border-bottom:1px solid var(--line);border-radius:0;background:none;box-shadow:none}
.kpi{padding:18px 20px 18px 0;margin:0;border:0;border-top:1px solid var(--line2);border-radius:0;background:none;box-shadow:none}
.kpi:nth-child(-n+4){border-top:0}
.kpi .sl{font:500 12.5px Inter,sans-serif;text-transform:none;letter-spacing:0;color:var(--muted)}
.kpi .sv{margin-top:4px;font:500 30px/1.1 "JetBrains Mono",ui-monospace,monospace;letter-spacing:-.03em;color:var(--hd)}
.kpi .sv small{font:12.5px "JetBrains Mono",ui-monospace,monospace;color:var(--muted);letter-spacing:0}
.kpi.bad .sv{color:var(--crit)}
.kpi.wrn .sv{color:var(--high)}
@media(max-width:800px){.kpis{grid-template-columns:repeat(2,minmax(0,1fr))}.kpi:nth-child(-n+4){border-top:1px solid var(--line2)}.kpi:nth-child(-n+2){border-top:0}.sumcard,.sumcard.bad,.sumcard.wrn{grid-template-columns:minmax(0,1fr)}.sumcard #copysum{grid-column:1}}
.finding{margin:0;padding:0;border:0;border-top:1px solid var(--line);border-radius:0;background:none!important;box-shadow:none;animation:none}
.finding:last-of-type{border-bottom:1px solid var(--line)}
.finding .ft,.finding>summary{padding:16px 0}
.finding .sev{display:inline-flex;align-items:center;gap:8px;padding:0;border:0;border-radius:0;background:none!important;font:600 12.5px Inter,sans-serif;text-transform:lowercase;letter-spacing:0;color:var(--hd)!important;animation:none}
.finding .sev::first-letter{text-transform:uppercase}
.finding .sev::before{content:"";display:inline-block;width:8px;height:8px;background:var(--info)}
.finding.crit .sev::before{background:var(--crit)}
.finding.high .sev::before{background:var(--high)}
.finding.med .sev::before{background:var(--med)}
.finding.low .sev::before,.finding.info .sev::before{background:var(--muted)}
.finding .area{border:0;background:none;padding:0;color:var(--muted);font:12px "JetBrains Mono",ui-monospace,monospace}
.sev,.lv{border-radius:0}
table{border-collapse:collapse}
th{font:500 12.5px Inter,sans-serif;text-transform:none;letter-spacing:0;color:var(--muted);border-bottom:1px solid var(--line)}
td{border-bottom:1px solid var(--line2)}
.chart{background:none;border:0;border-bottom:1px solid var(--line);border-radius:0}
.bar{border-radius:0}
.bar i{border-radius:0}
.cknote{border-radius:4px;box-shadow:none;background:var(--card)}
footer.copy{margin-top:72px;padding-top:20px;border-top:1px solid var(--line);color:var(--muted);font-size:13px}
.hcard .hmain,.hcard .hrow{background:none;border:0;box-shadow:none}
.news{max-width:none;width:auto}
.lrow{margin:0;max-width:760px}
section.hero h2,#drop h2{text-align:left}
section.hero .hint,#drop .hint{text-align:left}
.side nav{padding-right:40px}
@media(max-width:1360px){.side .srv{display:none}}
table,.panel table{background:none;border-radius:0;border-color:var(--line)}
.panel table thead th,.panel table th{background:none}
.panel table tbody tr:hover td{background:var(--card2)}
section.hero h2,#drop h2{display:block;justify-content:flex-start;margin-left:0;margin-right:0;width:auto;text-align:left}
section.hero,#drop{display:block;align-items:flex-start}
.side nav a span{display:inline}
.side nav{-webkit-mask-image:linear-gradient(90deg,#000 calc(100% - 36px),transparent);mask-image:linear-gradient(90deg,#000 calc(100% - 36px),transparent)}
@media(max-width:700px){
.shell .side,body.noside .side{gap:14px;padding:0 16px}
.side .brand span:last-child,.side .srv{display:none}
.content{padding:28px 16px 72px}
.hcard h1{font-size:44px}
.hcard .htag{font-size:17px}
.lrow{flex-direction:column}
#lform .btn,.slinkform .btn{width:100%}
.panel{margin-top:40px}
.panel>h2{font-size:21px;flex-wrap:wrap}
.kpi .sv{font-size:24px}
}
@media(prefers-reduced-motion:reduce){html{scroll-behavior:auto}}
"#;
