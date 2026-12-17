//! Embedded trilingual page (EN default, PT, ES): library-green reading
//! trail with winding path, stop cards, glass control panel and big numbers.
//! No external assets, no CDN; talks only to this agent's local API.

pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1331 · Literature Guide</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#f2ead8;
background:radial-gradient(900px 500px at 85% -10%,#14532d66,transparent 60%),
radial-gradient(700px 500px at -10% 30%,#e3b95922,transparent 55%),#07130e;min-height:100vh}
.wrap{max-width:1080px;margin:0 auto;padding:28px 20px 56px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
.kicker{letter-spacing:.22em;font-size:12px;color:#e3b959;text-transform:uppercase;font-family:sans-serif}
h1{margin:6px 0 8px;font-size:clamp(30px,5vw,52px);line-height:1.05;font-weight:600}
.sub{color:#b9cdbd;max-width:620px;font-size:17px;line-height:1.5;margin:0}
.langs{display:flex;gap:6px;background:#ffffff14;border:1px solid #ffffff26;border-radius:999px;padding:5px;backdrop-filter:blur(8px)}
.langs button{border:0;background:transparent;color:#b9cdbd;padding:7px 14px;border-radius:999px;cursor:pointer;font-family:sans-serif;font-weight:700}
.langs button.on{background:#34d399;color:#06281a}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px;margin:26px 0}
.stat{background:linear-gradient(160deg,#ffffff17,#ffffff07);border:1px solid #ffffff22;border-radius:20px;padding:18px;backdrop-filter:blur(10px)}
.stat b{display:block;font-size:40px;line-height:1;color:#a7f3c9;font-weight:600}
.stat span{font-family:sans-serif;font-size:13px;color:#9db8a6;text-transform:uppercase;letter-spacing:.08em}
.panel{background:#0c2418cc;border:1px solid #ffffff22;border-radius:22px;padding:20px;margin-bottom:30px;backdrop-filter:blur(10px)}
.panel h2{margin:0 0 14px;font-size:21px}
.controls{display:flex;flex-wrap:wrap;gap:22px;align-items:center}
.controls label{font-family:sans-serif;font-size:14px;color:#b9cdbd;display:flex;flex-wrap:wrap;gap:10px;align-items:center}
input[type=range]{accent-color:#34d399;width:190px}
.pills{display:flex;flex-wrap:wrap;gap:6px}
.pills button{border:1px solid #ffffff2e;background:#ffffff10;color:#e8dfc9;padding:8px 15px;border-radius:999px;cursor:pointer;font-family:sans-serif;font-weight:600}
.pills button.on{background:#e3b959;border-color:#e3b959;color:#2a1e05}
.trail{position:relative;margin-top:8px}
.trail:before{content:"";position:absolute;left:27px;top:8px;bottom:8px;width:3px;border-radius:3px;
background:repeating-linear-gradient(#2f6b4a 0 7px,transparent 7px 14px)}
.stop{position:relative;display:flex;gap:20px;margin:0 0 18px}
.node{flex:0 0 56px;width:56px;height:56px;border-radius:50%;border:2px solid #e3b959;background:#0a2015;
display:flex;align-items:center;justify-content:center;font-size:21px;color:#e3b959;z-index:1}
.card{flex:1;min-width:0;background:linear-gradient(150deg,#ffffff15,#ffffff06);border:1px solid #ffffff20;
border-radius:20px;padding:18px 20px;backdrop-filter:blur(8px)}
.card h3{margin:0 0 4px;font-size:23px}
.meta{font-family:sans-serif;color:#9db8a6;font-size:14px;display:flex;flex-wrap:wrap;gap:8px;align-items:center}
.tag{border:1px solid #34d39966;color:#a7f3c9;border-radius:999px;padding:2px 10px;font-size:12px;text-transform:uppercase;letter-spacing:.06em}
.bar{height:10px;background:#ffffff14;border-radius:99px;margin:14px 0 8px;overflow:hidden}
.bar i{display:block;height:100%;border-radius:99px;background:linear-gradient(90deg,#14532d,#34d399)}
.narr{color:#d8e4d2;line-height:1.55;margin:8px 0 0;font-style:italic}
.when{font-family:sans-serif;font-size:13px;color:#e3b959}
footer{color:#6f8a79;font-family:sans-serif;font-size:13px;margin-top:34px;line-height:1.6}
@media(max-width:560px){.stop{gap:12px}.node{flex-basis:44px;width:44px;height:44px;font-size:17px}.trail:before{left:21px}.card{padding:15px}}
</style>
</head>
<body>
<div class="wrap">
<header>
<div>
<div class="kicker" id="kicker"></div>
<h1 id="heading"></h1>
<p class="sub" id="subtitle"></p>
</div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button>
</nav>
</header>

<section class="stats">
<div class="stat"><b id="stDays">–</b><span id="lbDays"></span></div>
<div class="stat"><b id="stPages">–</b><span id="lbPages"></span></div>
<div class="stat"><b id="stHours">–</b><span id="lbHours"></span></div>
<div class="stat"><b id="stSpan">–</b><span id="lbSpan"></span></div>
</section>

<section class="panel">
<h2 id="panelTitle"></h2>
<div class="controls">
<label><span id="paceLabel"></span>
<input type="range" id="pace" min="10" max="120" step="5" value="35">
<strong id="paceVal"></strong></label>
<div class="pills" id="orders">
<button data-order="thematic"></button>
<button data-order="chronological"></button>
<button data-order="difficulty"></button>
<button data-order="input"></button>
</div>
</div>
</section>

<main class="trail" id="trail"></main>
<footer id="foot"></footer>
</div>
<script>
const I18N = {
en:{kicker:"ARA 1331 · Family 13xx · Culture, Memory & Future",heading:"Literature Guide",
subtitle:"Stories and literary routes: turn a shelf of books into a guided reading trail, with stops, estimated time and a narrator for every work.",
days:"days on the trail",pages:"pages in total",hours:"hours of reading",span:"years of literature",
panel:"Shape your trail",pace:"Reading pace",perDay:"min/day",
thematic:"Thematic order",chronological:"Chronological order",difficulty:"By difficulty",input:"Shelf order",
stop:"Stop",dayRange:"days",minutes:"min",pageWord:"pages",level:"difficulty",
narrOpen:"The trail opens with",narrNext:"Next stop:",narrClose:"The trail closes with",
narrTail:"— read slowly, noting how its voice answers the stops before it.",
theme_adventure:"adventure",theme_creation:"creation",theme_love:"love",theme_memory:"memory",
foot:"Local and private: this page talks only to 127.0.0.1:13310. Reading times are a transparent heuristic (1.8 min/page + 0.4 per difficulty level), not a promise — your pace is yours.",
error:"Could not reach the local agent. Is it running on 127.0.0.1:13310?"},
pt:{kicker:"ARA 1331 · Família 13xx · Cultura, Memória & Futuro",heading:"Guia de Literatura",
subtitle:"Histórias e roteiros de literatura: transforme uma estante de livros numa trilha de leitura guiada, com paradas, tempo estimado e um narrador para cada obra.",
days:"dias de trilha",pages:"páginas no total",hours:"horas de leitura",span:"anos de literatura",
panel:"Desenhe a sua trilha",pace:"Ritmo de leitura",perDay:"min/dia",
thematic:"Ordem temática",chronological:"Ordem cronológica",difficulty:"Por dificuldade",input:"Ordem da estante",
stop:"Parada",dayRange:"dias",minutes:"min",pageWord:"páginas",level:"dificuldade",
narrOpen:"A trilha começa com",narrNext:"Próxima parada:",narrClose:"A trilha termina com",
narrTail:"— leia devagar, reparando como a voz dela responde às paradas anteriores.",
theme_adventure:"aventura",theme_creation:"criação",theme_love:"amor",theme_memory:"memória",
foot:"Local e privado: esta página fala só com 127.0.0.1:13310. Os tempos de leitura são uma heurística transparente (1,8 min/página + 0,4 por nível de dificuldade), não uma promessa — o seu ritmo é seu.",
error:"Não consegui falar com o agente local. Ele está rodando em 127.0.0.1:13310?"},
es:{kicker:"ARA 1331 · Familia 13xx · Cultura, Memoria y Futuro",heading:"Guía de Literatura",
subtitle:"Historias y rutas literarias: convierte una estantería de libros en una ruta de lectura guiada, con paradas, tiempo estimado y un narrador para cada obra.",
days:"días de ruta",pages:"páginas en total",hours:"horas de lectura",span:"años de literatura",
panel:"Diseña tu ruta",pace:"Ritmo de lectura",perDay:"min/día",
thematic:"Orden temático",chronological:"Orden cronológico",difficulty:"Por dificultad",input:"Orden de la estantería",
stop:"Parada",dayRange:"días",minutes:"min",pageWord:"páginas",level:"dificultad",
narrOpen:"La ruta comienza con",narrNext:"Siguiente parada:",narrClose:"La ruta termina con",
narrTail:"— lee despacio, observando cómo su voz responde a las paradas anteriores.",
theme_adventure:"aventura",theme_creation:"creación",theme_love:"amor",theme_memory:"memoria",
foot:"Local y privado: esta página habla solo con 127.0.0.1:13310. Los tiempos de lectura son una heurística transparente (1,8 min/página + 0,4 por nivel de dificultad), no una promesa: tu ritmo es tuyo.",
error:"No pude contactar al agente local. ¿Está ejecutándose en 127.0.0.1:13310?"}
};
const BOOKS = [
["Dom Casmurro","Machado de Assis",1899,256,"love",3],
["The Odyssey","Homer",-750,541,"adventure",5],
["Pride and Prejudice","Jane Austen",1813,432,"love",3],
["Frankenstein","Mary Shelley",1818,280,"creation",3],
["Grande Sertão: Veredas","João Guimarães Rosa",1956,624,"adventure",5],
["One Hundred Years of Solitude","Gabriel García Márquez",1967,417,"memory",4]
];
let lang = localStorage.getItem("ara1331-lang") || "en";
if (!I18N[lang]) lang = "en";
let order = "thematic";
const $ = id => document.getElementById(id);
const t = () => I18N[lang];

function payload(){
  return JSON.stringify({minutes_per_day:Number($("pace").value),order:order,
    books:BOOKS.map(b=>({title:b[0],author:b[1],year:b[2],pages:b[3],theme:b[4],difficulty:b[5]}))});
}
function yearLabel(y){ return y < 0 ? (lang==="en" ? (-y)+" BC" : (-y)+" a.C.") : ""+y; }
function render(d){
  const L = t(), max = Math.max(...d.stops.map(s=>s.minutes));
  $("stDays").textContent = d.total_days;
  $("stPages").textContent = d.total_pages;
  $("stHours").textContent = d.total_hours;
  $("stSpan").textContent = d.span_years;
  $("trail").innerHTML = d.stops.map((s,i)=>{
    const open = i===0 ? L.narrOpen : (i===d.stops.length-1 ? L.narrClose : L.narrNext);
    const theme = L["theme_"+s.theme] || s.theme;
    return `<article class="stop"><div class="node">${s.position}</div><div class="card">
      <h3>${s.title}</h3>
      <div class="meta"><span>${s.author} · ${yearLabel(s.year)}</span>
      <span class="tag">${theme}</span>
      <span>${s.pages} ${L.pageWord} · ${L.level} ${s.difficulty}/5</span></div>
      <div class="bar"><i style="width:${Math.round(100*s.minutes/max)}%"></i></div>
      <div class="when">${L.stop} ${s.position} · ${L.dayRange} ${s.start_day}–${s.end_day} · ${s.minutes} ${L.minutes}</div>
      <p class="narr">${open} ${s.title} (${yearLabel(s.year)}) ${L.narrTail}</p>
      </div></article>`;
  }).join("");
}
async function refresh(){
  try{
    const r = await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:payload()});
    if(!r.ok) throw new Error(r.status);
    render(await r.json());
  }catch(e){ $("trail").innerHTML = `<p class="narr">${t().error}</p>`; }
}
function applyLang(){
  const L = t();
  document.documentElement.lang = lang==="pt" ? "pt-BR" : lang;
  document.title = "ARA 1331 · " + L.heading;
  $("kicker").textContent = L.kicker;
  $("heading").textContent = L.heading;
  $("subtitle").textContent = L.subtitle;
  $("lbDays").textContent = L.days;
  $("lbPages").textContent = L.pages;
  $("lbHours").textContent = L.hours;
  $("lbSpan").textContent = L.span;
  $("panelTitle").textContent = L.panel;
  $("paceLabel").textContent = L.pace;
  $("paceVal").textContent = $("pace").value + " " + L.perDay;
  document.querySelectorAll("#orders button").forEach(b=>{ b.textContent = L[b.dataset.order]; });
  $("foot").textContent = L.foot;
  document.querySelectorAll(".langs button").forEach(b=>b.classList.toggle("on", b.dataset.lang===lang));
  document.querySelectorAll("#orders button").forEach(b=>b.classList.toggle("on", b.dataset.order===order));
}
document.querySelectorAll(".langs button").forEach(b=>b.addEventListener("click",()=>{
  lang = b.dataset.lang; localStorage.setItem("ara1331-lang", lang); applyLang(); refresh();
}));
document.querySelectorAll("#orders button").forEach(b=>b.addEventListener("click",()=>{
  order = b.dataset.order; applyLang(); refresh();
}));
$("pace").addEventListener("input",()=>{ applyLang(); refresh(); });
applyLang(); refresh();
</script>
</body>
</html>
"##;
