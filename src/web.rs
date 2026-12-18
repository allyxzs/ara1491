//! Trilingual page for ARA 1491 (EN default, PT, ES) — calendar sky wheel.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1491 — Sky Calendar</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 85% -10%,#0c4a6e,transparent),radial-gradient(760px 500px at -10% 110%,#082f49,transparent),#030b14;color:#e0f2fe}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(125,211,252,.10);border:1px solid rgba(125,211,252,.28);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#bae6fd;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#7dd3fc,#38bdf8);color:#082f49}
h1{font-size:clamp(32px,5vw,56px);margin:18px 0 4px}.sub{color:#a5d8f5;max-width:740px;line-height:1.55}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:18px;margin-top:18px}
.card{background:rgba(125,211,252,.07);border:1px solid rgba(125,211,252,.22);border-radius:28px;padding:22px;backdrop-filter:blur(14px)}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:12px}
.stat{background:rgba(255,255,255,.06);border-radius:20px;padding:16px}.stat b{font-size:38px;display:block;color:#7dd3fc}
.stat span{color:#bae6fd;font-size:13px;text-transform:uppercase;letter-spacing:.06em}
#wheel{width:100%;max-width:460px;display:block;margin:auto}
.dot{cursor:pointer}.dot:hover{stroke:#fff;stroke-width:2}
.row{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;padding:11px 14px;border-radius:16px;background:rgba(255,255,255,.05);margin-top:8px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#7dd3fc}.tag{border-radius:999px;padding:2px 10px;font-size:12px;font-weight:800}
.moon{background:#e0f2fe;color:#082f49}.meteor{background:#7dd3fc;color:#082f49}.season{background:#fbbf24;color:#451a03}
label{display:block;margin-top:12px;color:#bae6fd;font-weight:700}input,select{width:100%;margin-top:6px;border-radius:14px;border:1px solid rgba(125,211,252,.35);background:#04121f;color:#e0f2fe;padding:11px}
.checks{display:flex;flex-wrap:wrap;gap:14px;margin-top:8px}.checks label{display:flex;gap:6px;align-items:center;margin:0}.checks input{width:auto;margin:0}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#7dd3fc,#38bdf8);color:#082f49;cursor:pointer;margin-top:16px;margin-right:8px}
.btn.ghost{background:transparent;color:#7dd3fc;border:1px solid #7dd3fc}
.note{color:#93c5e8;font-size:14px;line-height:1.55;margin-top:16px}.detail b{font-size:30px;color:#7dd3fc}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1491</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="wheel"></h2><svg id="wheel" viewBox="0 0 440 440" role="img"></svg>
<p class="note" data-i18n="wheelhint"></p></section>
<section class="card"><div class="stats">
<div class="stat"><span data-i18n="events"></span><b id="st-count">–</b></div>
<div class="stat"><span data-i18n="year"></span><b id="st-year">–</b></div>
<div class="stat"><span data-i18n="lead"></span><b id="st-lead">–</b></div>
<div class="stat"><span data-i18n="bestscore"></span><b id="st-best">–</b></div></div>
<div class="detail" id="detail" style="margin-top:18px"></div></section>
</div>
<div class="grid">
<section class="card"><h2 data-i18n="plan"></h2>
<label><span data-i18n="year"></span><input id="in-year" type="number" min="2000" max="2100" value="2027"></label>
<label><span data-i18n="lead"></span><input id="in-lead" type="number" min="0" max="30" value="3"></label>
<label><span data-i18n="minscore"></span><input id="in-min" type="number" min="0" max="10" step="0.5" value="5"></label>
<label><span data-i18n="hemisphere"></span><select id="in-hemi"><option value="south"></option><option value="north"></option></select></label>
<div class="checks">
<label><input type="checkbox" class="cat" value="moon" checked><span data-i18n="moon"></span></label>
<label><input type="checkbox" class="cat" value="meteor" checked><span data-i18n="meteor"></span></label>
<label><input type="checkbox" class="cat" value="season" checked><span data-i18n="season"></span></label></div>
<button class="btn" id="run" data-i18n="build"></button>
<button class="btn ghost" id="ics" data-i18n="download"></button>
<p id="msg" class="note"></p></section>
<section class="card"><h2 data-i18n="calendar"></h2><div id="rows"></div></section>
</div>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Sky Calendar",subtitle:"The whole year of sky on one wheel: new and full moons, meteor shower peaks and season markers, scored for your hemisphere and moonlight, with reminder dates — private and offline.",wheel:"Calendar sky wheel",wheelhint:"Each dot is an event placed by its day of the year. Click a dot or a row to inspect it.",events:"Events",year:"Year",lead:"Reminder lead (days)",bestscore:"Best score",plan:"Plan your year",minscore:"Minimum score (0–10)",hemisphere:"Hemisphere",south:"Southern",north:"Northern",moon:"Moon",meteor:"Meteor shower",season:"Season marker",build:"Build calendar",download:"Download .ics reminders",calendar:"Annual calendar",score:"score",reminder:"reminder",moonlight:"moonlight",ok:"Calendar updated.",err:"Invalid options or no events match.",limits:"Honest limits: dates are planning approximations (moon cycle arithmetic, typical meteor peaks, season markers ±1 day), not an ephemeris. Confirm exact times and local visibility with an official almanac before travelling.",new_moon:"New moon (dark sky)",full_moon:"Full moon",quadrantids:"Quadrantids peak",lyrids:"Lyrids peak",eta_aquariids:"Eta Aquariids peak",delta_aquariids:"Delta Aquariids peak",perseids:"Perseids peak",orionids:"Orionids peak",leonids:"Leonids peak",geminids:"Geminids peak",ursids:"Ursids peak",march_equinox:"March equinox",june_solstice:"June solstice",september_equinox:"September equinox",december_solstice:"December solstice",months:"Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec"},
pt:{title:"Calendário do Céu",subtitle:"O ano inteiro de céu numa roda só: luas nova e cheia, picos de chuvas de meteoros e marcos das estações, pontuados para o seu hemisfério e para o luar, com datas de lembrete — privado e offline.",wheel:"Roda-calendário do céu",wheelhint:"Cada ponto é um evento posicionado pelo dia do ano. Clique num ponto ou numa linha para inspecionar.",events:"Eventos",year:"Ano",lead:"Antecedência do lembrete (dias)",bestscore:"Melhor nota",plan:"Planeje seu ano",minscore:"Nota mínima (0–10)",hemisphere:"Hemisfério",south:"Sul",north:"Norte",moon:"Lua",meteor:"Chuva de meteoros",season:"Marco de estação",build:"Montar calendário",download:"Baixar lembretes .ics",calendar:"Calendário anual",score:"nota",reminder:"lembrete",moonlight:"luar",ok:"Calendário atualizado.",err:"Opções inválidas ou nenhum evento corresponde.",limits:"Limites honestos: as datas são aproximações de planejamento (aritmética do ciclo lunar, picos típicos de meteoros, marcos de estação ±1 dia), não uma efeméride. Confirme horários exatos e visibilidade local num almanaque oficial antes de viajar.",new_moon:"Lua nova (céu escuro)",full_moon:"Lua cheia",quadrantids:"Pico das Quadrântidas",lyrids:"Pico das Líridas",eta_aquariids:"Pico das Eta Aquáridas",delta_aquariids:"Pico das Delta Aquáridas",perseids:"Pico das Perseidas",orionids:"Pico das Oriônidas",leonids:"Pico das Leônidas",geminids:"Pico das Geminídeas",ursids:"Pico das Úrsidas",march_equinox:"Equinócio de março",june_solstice:"Solstício de junho",september_equinox:"Equinócio de setembro",december_solstice:"Solstício de dezembro",months:"jan fev mar abr mai jun jul ago set out nov dez"},
es:{title:"Calendario del Cielo",subtitle:"Todo el año de cielo en una sola rueda: lunas nueva y llena, picos de lluvias de meteoros y marcadores de estación, puntuados para tu hemisferio y la luz lunar, con fechas de recordatorio — privado y sin conexión.",wheel:"Rueda-calendario del cielo",wheelhint:"Cada punto es un evento ubicado por su día del año. Haz clic en un punto o una fila para inspeccionarlo.",events:"Eventos",year:"Año",lead:"Anticipación del recordatorio (días)",bestscore:"Mejor nota",plan:"Planifica tu año",minscore:"Nota mínima (0–10)",hemisphere:"Hemisferio",south:"Sur",north:"Norte",moon:"Luna",meteor:"Lluvia de meteoros",season:"Marcador de estación",build:"Crear calendario",download:"Descargar recordatorios .ics",calendar:"Calendario anual",score:"nota",reminder:"recordatorio",moonlight:"luz lunar",ok:"Calendario actualizado.",err:"Opciones no válidas o ningún evento coincide.",limits:"Límites honestos: las fechas son aproximaciones de planificación (aritmética del ciclo lunar, picos típicos de meteoros, marcadores de estación ±1 día), no una efeméride. Confirma horarios exactos y visibilidad local en un almanaque oficial antes de viajar.",new_moon:"Luna nueva (cielo oscuro)",full_moon:"Luna llena",quadrantids:"Pico de las Cuadrántidas",lyrids:"Pico de las Líridas",eta_aquariids:"Pico de las Eta Acuáridas",delta_aquariids:"Pico de las Delta Acuáridas",perseids:"Pico de las Perseidas",orionids:"Pico de las Oriónidas",leonids:"Pico de las Leónidas",geminids:"Pico de las Gemínidas",ursids:"Pico de las Úrsidas",march_equinox:"Equinoccio de marzo",june_solstice:"Solsticio de junio",september_equinox:"Equinoccio de septiembre",december_solstice:"Solsticio de diciembre",months:"ene feb mar abr may jun jul ago sep oct nov dic"}};
let lang=localStorage.getItem("ara1491-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
const COLORS={moon:"#e0f2fe",meteor:"#7dd3fc",season:"#fbbf24"};
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 const h=document.getElementById("in-hemi");
 h.options[0].textContent=I18N[lang].south; h.options[1].textContent=I18N[lang].north;
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("st-count").textContent=data.count;
 document.getElementById("st-year").textContent=data.year;
 document.getElementById("st-lead").textContent=data.lead_days;
 document.getElementById("st-best").textContent=data.best.score.toFixed(2);
 const months=t.months.split(" ");let svg="";
 [70,120,170,205].forEach(r=>{svg+='<circle cx="220" cy="220" r="'+r+'" fill="none" stroke="rgba(125,211,252,.25)"/>';});
 for(let m=0;m<12;m++){const a=(m/12)*2*Math.PI-Math.PI/2;
  svg+='<line x1="220" y1="220" x2="'+(220+205*Math.cos(a))+'" y2="'+(220+205*Math.sin(a))+'" stroke="rgba(125,211,252,.18)"/>';
  const la=a+Math.PI/12;
  svg+='<text x="'+(220+188*Math.cos(la))+'" y="'+(224+188*Math.sin(la))+'" fill="#bae6fd" font-size="13" font-weight="700" text-anchor="middle">'+months[m]+'</text>';}
 data.events.forEach((e,i)=>{const a=(e.day_of_year/365)*2*Math.PI-Math.PI/2;
  const r=e.category==="moon"?95:e.category==="meteor"?145:170;
  svg+='<circle class="dot" data-i="'+i+'" cx="'+(220+r*Math.cos(a))+'" cy="'+(220+r*Math.sin(a))+'" r="'+(i===sel?9:6)+'" fill="'+COLORS[e.category]+'"/>';});
 document.getElementById("wheel").innerHTML=svg;
 const e=data.events[sel];
 document.getElementById("detail").innerHTML='<span class="tag '+e.category+'">'+t[e.category]+'</span><br><b>'+t[e.name]+'</b><p class="note">'+e.date+' · '+t.score+' '+e.score.toFixed(2)+' · '+t.reminder+' '+e.reminder+' · '+t.moonlight+' '+Math.round(e.moon_illum*100)+'%</p>';
 document.getElementById("rows").innerHTML=data.events.map((r,i)=>'<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><span><strong>'+r.date+'</strong> '+t[r.name]+'</span><span class="tag '+r.category+'">'+t.score+' '+r.score.toFixed(2)+'</span></div>').join("");
 document.querySelectorAll("[data-i]").forEach(el=>el.onclick=()=>{sel=+el.dataset.i;render();});}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1491-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{
 const body={year:+document.getElementById("in-year").value,lead_days:+document.getElementById("in-lead").value,
  min_score:+document.getElementById("in-min").value,hemisphere:document.getElementById("in-hemi").value,
  categories:[...document.querySelectorAll(".cat:checked")].map(c=>c.value)};
 const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render();
 document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("ics").onclick=()=>{if(!data)return;const t=I18N[lang];
 let ics="BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//ARA 1491 Sky Calendar//EN\r\n";
 data.events.forEach(e=>{const d=e.date.replaceAll("-","");
  ics+="BEGIN:VEVENT\r\nUID:"+e.name+"-"+d+"@ara1491.local\r\nDTSTART;VALUE=DATE:"+d+"\r\nSUMMARY:"+t[e.name]+"\r\nBEGIN:VALARM\r\nTRIGGER:-P"+data.lead_days+"D\r\nACTION:DISPLAY\r\nDESCRIPTION:"+t.reminder+"\r\nEND:VALARM\r\nEND:VEVENT\r\n";});
 ics+="END:VCALENDAR\r\n";
 const a=document.createElement("a");a.href=URL.createObjectURL(new Blob([ics],{type:"text/calendar"}));
 a.download="ara1491-sky-"+data.year+".ics";a.click();};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
apply();
</script></body></html>
"##;
