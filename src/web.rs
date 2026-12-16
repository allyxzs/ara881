//! UI-objeto do ARA 881: o mapa do tesouro enrolado sobre a mesa do
//! capitão — rolos de pergaminho nas bordas, ilha pirata desenhada à
//! mão, trilha tracejada, X vermelho, bússola de latão que gira,
//! navio, palmeiras e caveira. Tudo inline, sem CDN.

use crate::nucleo;
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 881 · Caça ao Tesouro — mapa da ilha</title>
<style>
*{box-sizing:border-box}body{margin:0;padding:26px 14px;color:#3d2c14;
font-family:Georgia,'Times New Roman',serif;
background:repeating-linear-gradient(90deg,#4a3220 0 118px,#523a25 118px 122px,#43301e 122px 240px)}
.mesa{max-width:1020px;margin:0 auto}
h1{color:#f2dfae;margin:0 0 4px;font-size:30px;letter-spacing:1px;text-shadow:0 2px 0 #0008}
.sub{color:#d8bc82;font-style:italic;margin-bottom:16px}
.mapa-wrap{position:relative;padding:0 34px}
.rolo{position:absolute;top:-14px;bottom:-14px;width:52px;border-radius:26px;z-index:3;
background:linear-gradient(90deg,#8a6a35,#e8d29a 30%,#f7ead0 50%,#d9bd7f 75%,#7a5a28);
box-shadow:0 10px 22px #000a,inset 0 0 0 3px #0003}
.rolo.esq{left:0}.rolo.dir{right:0}
.rolo::before,.rolo::after{content:"";position:absolute;left:8px;right:8px;height:26px;border-radius:50%;
background:radial-gradient(ellipse at center,#a97f3f 0 30%,#e8d29a 32% 58%,#8a6a35 60%)}
.rolo::before{top:-8px}.rolo::after{bottom:-8px}
.mapa{background:#ecd9a8;border:3px solid #8a6a35;box-shadow:0 18px 40px #000b,inset 0 0 90px #b98d4a88;
padding:14px 18px 8px;position:relative;overflow:hidden}
.mapa::after{content:"";position:absolute;inset:0;pointer-events:none;
background:radial-gradient(circle at 12% 88%,#8a5a2040 0 60px,transparent 90px),
radial-gradient(circle at 90% 8%,#8a5a2038 0 46px,transparent 76px)}
svg{width:100%;height:auto;display:block}
.trilha{stroke-dasharray:13 11;animation:marcha 1.6s linear infinite}
@keyframes marcha{to{stroke-dashoffset:-24}}
.xis{transform-origin:center;animation:pulsa 1.8s ease-in-out infinite}
@keyframes pulsa{0%,100%{transform:scale(1)}50%{transform:scale(1.14)}}
.bussola{position:absolute;right:52px;top:26px;width:118px;height:118px;z-index:4;
border-radius:50%;background:radial-gradient(circle at 38% 32%,#f7ead0,#e3c98d 62%,#b98d4a);
border:7px solid #8a6a35;box-shadow:0 10px 24px #000a,inset 0 0 0 3px #5d4a26}
.bussola .agulha{position:absolute;left:50%;top:50%;width:0;height:0;transition:transform 1.2s cubic-bezier(.2,1.6,.4,1)}
.bussola .agulha::before{content:"";position:absolute;left:-9px;top:-46px;border:9px solid transparent;border-bottom:46px solid #b3231b}
.bussola .agulha::after{content:"";position:absolute;left:-9px;top:0;border:9px solid transparent;border-top:46px solid #5d4a26}
.bussola b{position:absolute;left:50%;top:6px;transform:translateX(-50%);color:#b3231b;font-size:17px}
.bussola i{position:absolute;left:50%;top:50%;width:15px;height:15px;transform:translate(-50%,-50%);
border-radius:50%;background:#8a6a35;box-shadow:inset 0 2px 3px #fff9}
.painel{display:flex;gap:14px;flex-wrap:wrap;align-items:end;margin:20px 0 6px;color:#f2dfae}
.painel label{font-size:13px;color:#d8bc82;display:flex;flex-direction:column;gap:4px}
input,select{background:#2e2013;color:#f2dfae;border:1px solid #b98d4a;border-radius:6px;padding:8px;font:inherit}
button{background:linear-gradient(180deg,#c63a2e,#9c241c);color:#fbeed2;border:2px solid #4a0f0b;
border-radius:9px;padding:11px 18px;font:inherit;font-weight:bold;cursor:pointer;box-shadow:0 4px 0 #4a0f0b}
button:active{transform:translateY(3px);box-shadow:0 1px 0 #4a0f0b}
button.secundario{background:linear-gradient(180deg,#e8c97e,#c39a4a);color:#4a3410;border-color:#6e5220;box-shadow:0 4px 0 #6e5220}
.relogio{font-size:30px;font-weight:bold;color:#f7ead0;background:#2e2013;border:2px solid #b98d4a;
border-radius:10px;padding:4px 16px;font-variant-numeric:tabular-nums}
.pistas{display:grid;grid-template-columns:repeat(auto-fill,minmax(290px,1fr));gap:16px;margin-top:18px}
.pista{background:#f7ead0;padding:16px 18px;transform:rotate(-.7deg);position:relative;
box-shadow:0 8px 18px #0009;clip-path:polygon(1% 3%,98% 0,100% 96%,96% 100%,3% 99%,0 95%)}
.pista:nth-child(even){transform:rotate(.8deg)}
.pista h3{margin:0 0 6px;font-size:17px;color:#7a2e1d}
.pista p{margin:5px 0;font-size:15px;line-height:1.45}
.pista .cod{font-family:ui-monospace,monospace;background:#3d2c14;color:#f2dfae;
padding:2px 8px;border-radius:4px;font-size:13px}
.pista .dica{display:none;font-style:italic;color:#6e5220}
.pista.aberta .dica{display:block}
.pista .pts{position:absolute;right:14px;top:12px;font-weight:bold;color:#b3231b}
.pista button{padding:6px 12px;font-size:13px;margin-top:6px}
.placar{display:flex;gap:14px;flex-wrap:wrap;margin-top:18px}
.equipe{background:#2e2013;color:#f2dfae;border:2px solid #b98d4a;border-radius:12px;
padding:12px 18px;min-width:190px}
.equipe b{font-size:18px}.equipe .pontos{font-size:28px;color:#e8c97e;font-weight:bold}
.equipe button{padding:5px 10px;font-size:13px;margin:6px 4px 0 0}
.rodape{color:#d8bc82;font-style:italic;margin-top:18px;font-size:14px}
code{background:#2e2013;padding:1px 6px;border-radius:4px}
</style></head><body>
<div class="mesa">
 <h1>☠ Caça ao Tesouro · ARA 881</h1>
 <div class="sub" id="sub">desenrolando o mapa… · 127.0.0.1:8810 · tudo local, sem nuvem</div>
 <div class="mapa-wrap">
  <div class="rolo esq"></div><div class="rolo dir"></div>
  <div class="mapa" id="mapa"></div>
  <div class="bussola" title="clique para girar a agulha"><b>N</b><div class="agulha" id="agulha"></div><i></i></div>
 </div>
 <div class="painel">
  <label>tema <input id="tema" value="Ilha do Papagaio" style="width:190px"></label>
  <label>semente <input id="semente" type="number" value="42" min="0" style="width:90px"></label>
  <label>paradas <select id="paradas"><option>4</option><option>5</option><option selected>6</option><option>8</option><option>10</option></select></label>
  <label>equipes (vírgula) <input id="equipes" value="Tubarões, Sereias, Piratas do Quintal" style="width:250px"></label>
  <label>tempo (min) <input id="tempo" type="number" value="60" min="10" max="240" style="width:80px"></label>
  <button id="gerar">DESENHAR NOVA TRILHA</button>
  <button class="secundario" id="cronometro">▶ LARGADA!</button>
  <div class="relogio" id="relogio">60:00</div>
 </div>
 <div class="pistas" id="pistas"></div>
 <div class="placar" id="placar"></div>
 <div class="rodape">cada pista traz charada, código textual para conferir na chegada e dica escondida
 (dica extra custa 30 pontos no placar da CLI). O gabarito sai só no terminal do organizador:
 <code>ara881 gerar exemplo/caca.json --gabarito</code> — não mostre esta página às equipes com as dicas abertas!</div>
</div>
<script>
const $=id=>document.getElementById(id);
let caca=null,restante=3600,timer=null,achadas={},dicas={};
const px=x=>60+x*8, py=y=>40+y*5;
function desenharMapa(){
  const pts=caca.paradas.map(p=>px(p.x)+","+py(p.y)).join(" ");
  let ondas="";for(let i=0;i<22;i++){const x=26+(i*149)%850,y=22+(i*83)%520;
    ondas+=`<path d="M${x} ${y} q10 -8 20 0 q10 8 20 0" fill="none" stroke="#4e7a8a" stroke-width="2" opacity=".5"/>`;}
  let marcas="";
  for(const p of caca.paradas){
    if(p.tesouro){const x=px(p.x),y=py(p.y);
      marcas+=`<g class="xis" style="transform-origin:${x}px ${y}px"><path d="M${x-21} ${y-21} L${x+21} ${y+21} M${x+21} ${y-21} L${x-21} ${y+21}" stroke="#b3231b" stroke-width="12" stroke-linecap="round"/></g>`;}
    else marcas+=`<circle cx="${px(p.x)}" cy="${py(p.y)}" r="17" fill="#f7ead0" stroke="#7a2e1d" stroke-width="3"/><text x="${px(p.x)}" y="${py(p.y)+7}" text-anchor="middle" font-size="19" font-weight="bold" fill="#5d2413">${p.ordem}</text>`;
    marcas+=`<text x="${px(p.x)}" y="${py(p.y)+40}" text-anchor="middle" font-size="15" fill="#3d2c14">${p.local}</text>`;
  }
  $("mapa").innerHTML=`<svg viewBox="0 0 920 590" role="img" aria-label="mapa da ilha">
   <rect width="920" height="590" fill="#a8c8c4"/>${ondas}
   <path d="M150 300 L215 165 L335 100 L525 76 L705 118 L805 232 L782 402 L640 522 L420 556 L240 500 L140 410 Z" fill="#e8d29a" stroke="#8a6a35" stroke-width="5" stroke-linejoin="round"/>
   <path d="M208 300 L258 192 L358 136 L518 114 L668 150 L748 242 L726 386 L612 486 L426 512 L276 464 L196 390 Z" fill="#8fbc62" stroke="#4e7a35" stroke-width="3" stroke-linejoin="round"/>
   <path d="M428 302 L500 188 L572 302 Z" fill="#9a8a76" stroke="#6e5f4c" stroke-width="3"/>
   <path d="M476 228 L500 188 L524 228 L508 216 L500 230 L490 216 Z" fill="#f4efe2"/>
   <g stroke="#3e7a2e" stroke-width="5" fill="none" stroke-linecap="round">
     <path d="M252 214 q4 -34 16 -50 M268 164 q-34 -18 -52 -4 M268 164 q-10 -30 8 -42 M268 164 q26 -24 44 -12"/>
     <path d="M646 452 q4 -34 16 -50 M662 402 q-34 -18 -52 -4 M662 402 q26 -24 44 -12"/></g>
   <path d="M252 214 q4 -34 16 -50 M646 452 q4 -34 16 -50" stroke="#6b4a26" stroke-width="6" fill="none"/>
   <g transform="translate(96,120)"><path d="M-34 26 L34 26 L22 44 L-22 44 Z" fill="#6b4a26"/>
     <path d="M0 26 L0 -38 M0 -38 L30 8 L0 8 M0 -30 L-26 8 L0 8" stroke="#4a3410" stroke-width="3" fill="#f7ead0"/>
     <path d="M0 -38 L22 -32 L0 -25" fill="#26221e"/></g>
   <g transform="translate(842,478)"><ellipse rx="26" ry="30" fill="#f4efe2" stroke="#8a7a5a" stroke-width="3"/>
     <circle cx="-10" cy="-4" r="7" fill="#26221e"/><circle cx="10" cy="-4" r="7" fill="#26221e"/>
     <path d="M0 4 L-5 16 L5 16 Z" fill="#26221e"/><path d="M-12 26 L12 26 M-8 20 L-8 30 M0 20 L0 30 M8 20 L8 30" stroke="#8a7a5a" stroke-width="3"/></g>
   <polyline class="trilha" points="${pts}" fill="none" stroke="#7a2e1d" stroke-width="4" stroke-linecap="round"/>
   ${marcas}
   <text x="460" y="36" text-anchor="middle" font-size="27" font-weight="bold" fill="#5d2413">${caca.tema}</text>
  </svg>`;
  $("sub").textContent=`${caca.tema} · semente ${caca.semente} · ${caca.paradas.length} paradas · ${caca.distancia_passos} passos de pirata · ${caca.pontos_total} pontos · o X marca o tesouro · 127.0.0.1:8810`;
}
function desenharPistas(){
  $("pistas").innerHTML=caca.paradas.map(p=>`<article class="pista" id="pista-${p.ordem}">
    <span class="pts">${p.pontos} pts</span>
    <h3>Pista ${p.ordem}${p.tesouro?" — o tesouro!":""}</h3>
    <p>${p.charada}</p>
    <p><span class="cod">${p.codigo}</span></p>
    <p class="dica">dica: ${p.dica}</p>
    <button class="secundario" onclick="document.getElementById('pista-${p.ordem}').classList.toggle('aberta')">abrir dica (organizador)</button>
  </article>`).join("");
}
function desenharPlacar(){
  $("placar").innerHTML=caca.equipes.map((e,i)=>{
    const n=achadas[i]||0, pts=caca.paradas.slice(0,n).reduce((s,p)=>s+p.pontos,0);
    return `<div class="equipe"><b>${e}</b><div class="pontos">${pts} pts</div>
      <div>${n}/${caca.paradas.length} pistas achadas</div>
      <button onclick="marcar(${i},1)">+ achou pista</button>
      <button class="secundario" onclick="marcar(${i},-1)">− desfazer</button></div>`;
  }).join("");
}
window.marcar=(i,d)=>{achadas[i]=Math.max(0,Math.min(caca.paradas.length,(achadas[i]||0)+d));desenharPlacar();};
function mostrarRelogio(){$("relogio").textContent=
  String(Math.floor(restante/60)).padStart(2,"0")+":"+String(restante%60).padStart(2,"0");}
async function gerar(){
  const r=await fetch("/api/gerar",{method:"POST",headers:{"Content-Type":"application/json"},
    body:JSON.stringify({tema:$("tema").value,semente:+$("semente").value,
      paradas:+$("paradas").value,tempo_min:+$("tempo").value,
      equipes:$("equipes").value.split(",").map(s=>s.trim()).filter(Boolean)})});
  const dados=await r.json();
  if(dados.erro){$("sub").textContent="erro: "+dados.erro;return;}
  caca=dados;achadas={};restante=caca.tempo_min*60;
  desenharMapa();desenharPistas();desenharPlacar();mostrarRelogio();
  $("agulha").style.transform=`rotate(${(caca.semente*37)%360}deg)`;
}
$("gerar").onclick=gerar;
document.querySelector(".bussola").onclick=()=>{
  $("agulha").style.transform=`rotate(${Math.floor(Math.random()*720)}deg)`;};
$("cronometro").onclick=()=>{
  if(timer){clearInterval(timer);timer=null;$("cronometro").textContent="▶ LARGADA!";return;}
  $("cronometro").textContent="■ PAUSAR";
  timer=setInterval(()=>{if(restante>0){restante--;mostrarRelogio();}
    else{clearInterval(timer);timer=null;$("relogio").textContent="FIM!";}},1000);};
(async()=>{caca=await (await fetch("/api/demo")).json();
  restante=caca.tempo_min*60;desenharMapa();desenharPistas();desenharPlacar();mostrarRelogio();})();
</script></body></html>
"##;

/// Roteador puro (testável sem socket): (status, tipo, corpo).
pub fn tratar(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    match (metodo, caminho) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara881\",\"porta\":8810}".into(),
        ),
        ("GET", "/api/demo") => (
            200,
            "application/json; charset=utf-8",
            nucleo::caca_json(&nucleo::demo()),
        ),
        ("POST", "/api/gerar") => match nucleo::de_json(corpo) {
            Ok(c) => (200, "application/json; charset=utf-8", nucleo::caca_json(&c)),
            Err(e) => (
                400,
                "application/json; charset=utf-8",
                format!("{{\"erro\":\"{}\"}}", nucleo::esc(&e)),
            ),
        },
        _ => (
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}".into(),
        ),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 881 Caça ao Tesouro em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        let mut fluxo = match fluxo {
            Ok(f) => f,
            Err(_) => continue,
        };
        std::thread::spawn(move || {
            let mut buf = [0u8; 16384];
            let lidos = fluxo.read(&mut buf).unwrap_or(0);
            let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
            let mut linhas = pedido.lines();
            let primeira = linhas.next().unwrap_or("");
            let mut partes = primeira.split_whitespace();
            let metodo = partes.next().unwrap_or("GET");
            let caminho = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
            let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("");
            let (status, tipo, resposta) = tratar(metodo, caminho, corpo);
            let cabecalho = format!(
                "HTTP/1.1 {status} OK\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                resposta.len()
            );
            let _ = fluxo.write_all(cabecalho.as_bytes());
            let _ = fluxo.write_all(resposta.as_bytes());
        });
    }
    Ok(())
}
