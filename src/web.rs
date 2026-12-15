//! UI-objeto do ARA 508: uma caixa organizadora de remédios semanal
//! (7 colunas de dias × tampas de manhã/tarde/noite) pendurada numa parede
//! de azulejos de cozinha, ao lado de um relógio de parede redondo.
//! Letras grandes e contraste alto, pensando em quem vai usar todo dia.
//! Servidor HTTP mínimo só com stdlib, apenas em 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::exemplo::demo_json;
use crate::json::{self, escapar};
use crate::nucleo::{resumir, rotina_do_json, DATA_DEMO, HORA_DEMO};

pub const PORTA_PADRAO: u16 = 5080;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 508 — Terceira Idade · caixa organizadora da semana</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:Verdana,Geneva,sans-serif;color:#33240f;font-size:18px;
background:
 repeating-linear-gradient(0deg,transparent 0 62px,#b9c9bd 62px 64px),
 repeating-linear-gradient(90deg,transparent 0 62px,#b9c9bd 62px 64px),
 linear-gradient(#e9f0e6,#dbe7d8);
min-height:100vh;padding:22px 14px 44px}
h1{text-align:center;margin:0;font-family:Georgia,serif;font-size:34px;color:#2e4a38}
.sub{text-align:center;margin:6px 0 16px;font-size:18px;color:#47614f}
.ressalva{max-width:980px;margin:0 auto 18px;background:#fff3d6;border:3px solid #b3402e;
border-radius:10px;padding:14px 18px;font-size:17px;line-height:1.5}
.ressalva b{color:#8f2f20}
.parede{max-width:980px;margin:0 auto;display:flex;gap:22px;align-items:flex-start;flex-wrap:wrap}
.caixa{flex:1 1 640px;background:linear-gradient(#f4ead2,#e7d7b4);border:4px solid #8a6a3d;
border-radius:18px;padding:16px 16px 18px;box-shadow:0 16px 34px rgba(60,45,20,.35)}
.etiqueta{background:#fffaf0;border:2px dashed #8a6a3d;border-radius:8px;text-align:center;
padding:8px;font-family:Georgia,serif;font-size:19px;letter-spacing:1px;margin-bottom:14px}
.grade{display:grid;grid-template-columns:repeat(7,1fr);gap:8px}
.dia{text-align:center;font-weight:bold;font-size:17px;padding:6px 0;border-radius:8px;
background:#d8c69c;color:#5d4429;cursor:pointer;border:2px solid transparent}
.dia.hoje{background:#2e6f5e;color:#fff;border-color:#1f4d40}
.dia.selecionado{outline:3px solid #b3402e;outline-offset:1px}
.periodo{grid-column:1/-1;font-family:Georgia,serif;font-size:16px;letter-spacing:2px;
color:#7a5c33;margin-top:8px}
.tampa{min-height:74px;border-radius:12px 12px 8px 8px;cursor:pointer;position:relative;
background:linear-gradient(rgba(255,255,255,.75),rgba(214,232,222,.55));
border:3px solid #7fa08d;box-shadow:inset 0 -12px 0 rgba(127,160,141,.35),0 3px 0 rgba(0,0,0,.18);
display:flex;flex-direction:column;align-items:center;justify-content:center;gap:3px;
transition:transform .25s;transform-origin:top center;font:inherit}
.tampa:hover{transform:rotateX(14deg)}
.tampa.aberta{transform:rotateX(38deg);background:linear-gradient(#fff8e6,#f3e2ba);border-color:#b3402e}
.tampa .n{font-size:26px;font-weight:bold;color:#2e4a38}
.tampa .rot{font-size:12px;color:#47614f;letter-spacing:1px}
.tampa.vazia{opacity:.45}
.pontos{font-size:13px;color:#b3402e;letter-spacing:3px;min-height:16px}
.relogio{flex:0 0 230px;text-align:center}
.relogio .aro{background:#fdfbf4;border:12px solid #6d4c2f;border-radius:50%;width:220px;height:220px;
margin:0 auto;box-shadow:0 14px 30px rgba(60,45,20,.4),inset 0 0 0 3px #d8c69c;position:relative}
.ponteiro{position:absolute;left:50%;bottom:50%;transform-origin:bottom center;border-radius:6px}
#hora{width:9px;height:56px;margin-left:-4px;background:#33240f}
#minuto{width:6px;height:84px;margin-left:-3px;background:#2e6f5e}
.centro{position:absolute;left:50%;top:50%;width:16px;height:16px;margin:-8px;border-radius:50%;
background:#b3402e}
.num{position:absolute;font-family:Georgia,serif;font-weight:bold;font-size:20px;color:#5d4429;
transform:translate(-50%,-50%)}
.embaixo{font-family:Georgia,serif;font-size:18px;margin-top:12px;color:#2e4a38}
.caderneta{max-width:980px;margin:22px auto 0;background:#fffaf0;border:3px solid #8a6a3d;
border-radius:6px 16px 16px 6px;padding:20px 26px;box-shadow:4px 6px 0 rgba(60,45,20,.25);
background-image:repeating-linear-gradient(#fffaf0 0 33px,#e8dfc8 33px 34px)}
.caderneta h2{font-family:Georgia,serif;font-size:24px;margin:18px 0 8px;color:#2e4a38}
.caderneta h2:first-child{margin-top:0}
.item{display:flex;align-items:center;gap:14px;padding:9px 2px;font-size:19px;line-height:1.4}
.item .quando{font-weight:bold;font-size:22px;color:#2e6f5e;min-width:82px}
.item small{display:block;color:#6b5636;font-size:15px}
.item input{width:30px;height:30px;flex:0 0 auto;accent-color:#2e6f5e;cursor:pointer}
.item.feito .nome{text-decoration:line-through;color:#7a6a4d}
.aviso{background:#fdecea;border-left:8px solid #b3402e;padding:10px 14px;border-radius:6px;
font-size:18px;line-height:1.5}
.proximo{background:#e6f2ea;border-left:8px solid #2e6f5e;padding:10px 14px;border-radius:6px;
font-size:20px;line-height:1.5}
.contato{display:flex;justify-content:space-between;gap:14px;flex-wrap:wrap;padding:9px 2px;font-size:19px}
.contato .tel{font-weight:bold;font-size:23px;color:#2e4a38;letter-spacing:1px}
textarea{width:100%;height:150px;font:14px/1.5 monospace;padding:10px;border:2px solid #b89b6a;
border-radius:8px;background:rgba(255,255,255,.8)}
.linha-form{display:flex;gap:12px;flex-wrap:wrap;align-items:center;margin-top:10px}
.linha-form input{font:inherit;font-size:18px;padding:8px;border:2px solid #b89b6a;border-radius:8px}
button.acao{font:inherit;font-size:19px;font-weight:bold;padding:12px 26px;cursor:pointer;
background:#2e6f5e;color:#fff;border:3px solid #1f4d40;border-radius:26px}
.rodape{text-align:center;margin-top:22px;font-size:15px;color:#47614f}
@media(max-width:700px){.grade{gap:4px}.tampa{min-height:58px}.tampa .n{font-size:20px}
.dia{font-size:14px}.item .quando{min-width:66px}}
</style></head><body>
<h1>ARA 508 — Terceira Idade</h1>
<p class="sub">cuidados, remédios, companhia e autonomia — a caixinha da semana, na parede da cozinha · 100% local</p>
<div class="ressalva"><b>Atenção, com carinho e sem rodeio:</b> esta caixinha só organiza
horários e anotações informados por você, pela família ou pelo profissional que acompanha
o caso. <b>Ela não orienta medicação nem dose, não diagnostica e não prescreve.</b>
Em dúvida sobre remédio, dose ou sintoma, fale com o médico, o farmacêutico ou o serviço
de saúde — em emergência, ligue <b>192 (SAMU)</b>.</div>
<div class="parede">
  <div class="caixa">
    <div class="etiqueta" id="etiqueta">caixa organizadora da semana</div>
    <div class="grade" id="grade"></div>
    <p style="margin:14px 2px 0;font-size:16px">Toque num dia para ver a tampa dele em detalhe
    na caderneta. O número é quantos lembretes foram cadastrados naquele período.</p>
  </div>
  <div class="relogio"><div class="aro" id="aro">
    <div class="ponteiro" id="hora"></div><div class="ponteiro" id="minuto"></div>
    <div class="centro"></div></div>
    <div class="embaixo" id="embaixo"></div></div>
</div>
<div class="caderneta" id="caderneta">abrindo a caixinha…</div>
<p class="rodape">nada sai desta máquina: sem nuvem, sem conta, sem telemetria ·
os dados são os que você cadastra</p>
<script>
const DIAS=["seg","ter","qua","qui","sex","sab","dom"];
const DIAS_L=["segunda","terça","quarta","quinta","sexta","sábado","domingo"];
const PERIODOS=[["manha","MANHÃ"],["tarde","TARDE"],["noite","NOITE"],["madrugada","MADRUGADA"]];
let dados=null, diaSel=null, marcados=new Set();
const $=id=>document.getElementById(id);
const esc=s=>String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;");
function indiceHoje(){return DIAS_L.findIndex(d=>dados.dia_semana.startsWith(d));}
async function carregar(){
  dados=await (await fetch("/api/demo")).json();
  preparar(); desenhar();
}
function preparar(){
  diaSel=indiceHoje();
  marcados=new Set(dados.lembretes_hoje.filter(l=>l.marcado).map(l=>l.horario+"|"+l.remedio));
}
function desenhar(){ desenharRelogio(); desenharGrade(); desenharCaderneta(); }
function desenharRelogio(){
  const [h,m]=dados.hora_referencia.split(":").map(Number);
  $("hora").style.transform=`rotate(${(h%12)*30+m/2}deg)`;
  $("minuto").style.transform=`rotate(${m*6}deg)`;
  document.querySelectorAll(".num").forEach(n=>n.remove());
  for(let n=1;n<=12;n++){
    const a=n*Math.PI/6, el=document.createElement("span");
    el.className="num"; el.textContent=n;
    el.style.left=(50+40*Math.sin(a))+"%"; el.style.top=(50-40*Math.cos(a))+"%";
    $("aro").appendChild(el);
  }
  $("embaixo").innerHTML=`<b>${dados.dia_semana}</b><br>${dados.data.split("-").reverse().join("/")} · ${dados.hora_referencia}`;
  $("etiqueta").textContent="caixa da semana · "+(dados.pessoa||"rotina cadastrada");
}
function desenharGrade(){
  let html=DIAS.map((d,i)=>`<button class="dia ${i===indiceHoje()?"hoje":""} ${i===diaSel?"selecionado":""}" data-dia="${i}">${d.toUpperCase()}</button>`).join("");
  for(const [chave,rotulo] of PERIODOS){
    if(chave==="madrugada"&&dados.grade_semana.every(g=>g.madrugada===0)) continue;
    html+=`<div class="periodo">${rotulo}</div>`;
    html+=dados.grade_semana.map((g,i)=>{
      const n=g[chave];
      return `<button class="tampa ${n===0?"vazia":""} ${i===diaSel?"aberta":""}" data-dia="${i}">
        <span class="n">${n}</span><span class="pontos">${"●".repeat(Math.min(n,5))}</span>
        <span class="rot">${n===1?"lembrete":n===0?"vazia":"lembretes"}</span></button>`;
    }).join("");
  }
  $("grade").innerHTML=html;
  document.querySelectorAll("[data-dia]").forEach(b=>b.onclick=()=>{
    diaSel=Number(b.dataset.dia); desenharGrade(); desenharCaderneta();
    $("caderneta").scrollIntoView({behavior:"smooth",block:"start"});
  });
}
function desenharCaderneta(){
  const hoje=diaSel===indiceHoje();
  const total=dados.lembretes_hoje.length;
  const feitos=dados.lembretes_hoje.filter(l=>marcados.has(l.horario+"|"+l.remedio)).length;
  let html=`<h2>${hoje?"Hoje":"Tampa de "+DIAS_L[diaSel]} — ${dados.dia_semana}, ${dados.data.split("-").reverse().join("/")}</h2>`;
  if(!hoje){
    const g=dados.grade_semana[diaSel];
    html+=`<p style="font-size:19px;line-height:1.6">Na tampa de ${DIAS_L[diaSel]} foram cadastrados
    <b>${g.manha+g.tarde+g.noite+g.madrugada} lembretes</b>:
    ${g.manha} de manhã, ${g.tarde} à tarde, ${g.noite} à noite${g.madrugada?`, ${g.madrugada} de madrugada`:""}.
    A lista com horários de hoje está na tampa de ${DIAS_L[indiceHoje()]}.</p>`;
  } else {
    if(dados.passados_sem_marcacao.length){
      html+=`<div class="aviso"><b>Confira a caixinha:</b> ${dados.passados_sem_marcacao.map(l=>
        `${l.horario} — ${esc(l.remedio)}`).join("; ")} já passou do horário cadastrado e
        não tem marcação registrada. Se tiver dúvida sobre o que fazer, pergunte ao médico,
        ao farmacêutico ou a quem acompanha o caso — esta caixinha não orienta dose.</div>`;
    }
    if(dados.proximos.length){
      const p=dados.proximos[0];
      html+=`<div class="proximo" style="margin-top:10px">Próximo lembrete cadastrado:
      <b>${p.horario} — ${esc(p.remedio)}</b> (daqui a ${p.minutos_ate} min, pelo horário de referência ${dados.hora_referencia}).</div>`;
    }
    html+=`<h2>Lembretes de hoje (${feitos} de ${total} marcados)</h2>`;
    html+=dados.lembretes_hoje.map(l=>{
      const chave=l.horario+"|"+l.remedio, feito=marcados.has(chave);
      return `<label class="item ${feito?"feito":""}"><input type="checkbox" data-chave="${esc(chave)}" ${feito?"checked":""}>
      <span class="quando">${l.horario}</span>
      <span class="nome">${esc(l.remedio)} <small>${l.periodo}${l.observacao?" · "+esc(l.observacao):""}</small></span></label>`;
    }).join("")||"<p>nenhum lembrete cadastrado para hoje.</p>";
    html+=`<p style="font-size:16px">Marcar aqui é só o registro de quem tomou e conferiu —
    a marcação desta tela não muda nenhum cadastro.</p>`;
  }
  html+=`<h2>Consultas e companhia que vêm aí</h2>`;
  html+=dados.compromissos_proximos.map(c=>`<div class="item"><span class="quando">${c.data.split("-").reverse().slice(0,2).join("/")}</span>
    <span>${esc(c.titulo)} <small>${c.hora?c.hora+" · ":""}${esc(c.local)}${c.acompanhante?" · com "+esc(c.acompanhante):""} · ${c.dias_ate===0?"é hoje":c.dias_ate===1?"é amanhã":"faltam "+c.dias_ate+" dias"}</small></span></div>`).join("")
    ||"<p>nenhum compromisso próximo cadastrado.</p>";
  html+=`<h2>Contatos importantes (na ordem cadastrada)</h2>`;
  html+=dados.contatos.map(c=>`<div class="contato"><span><b>${esc(c.nome)}</b>${c.relacao?" · "+esc(c.relacao):""}</span>
    <span class="tel">${esc(c.telefone)}</span></div>`).join("")||"<p>nenhum contato cadastrado.</p>";
  html+=`<h2>Registro da semana</h2><p style="font-size:19px">${dados.tomadas_ultimos_7_dias}
  tomadas marcadas nos últimos 7 dias, do jeito que foram registradas.</p>`;
  html+=`<h2>Trocar a rotina (JSON cadastrado por você)</h2>
  <textarea id="rotina" placeholder='{"pessoa":"...","remedios":[{"nome":"como está na receita","horarios":["08:00"],"dias":["seg","ter"]}],"compromissos":[],"contatos":[],"tomadas":[]}'></textarea>
  <div class="linha-form"><label>data <input type="date" id="data" value="${dados.data}"></label>
  <label>hora <input type="time" id="hora-ref" value="${dados.hora_referencia}"></label>
  <button class="acao" id="aplicar">Montar a caixinha</button></div>
  <p id="erro" style="color:#8f2f20;font-weight:bold"></p>`;
  $("caderneta").innerHTML=html;
  document.querySelectorAll("input[data-chave]").forEach(c=>c.onchange=()=>{
    c.checked?marcados.add(c.dataset.chave):marcados.delete(c.dataset.chave);
    desenharCaderneta();
  });
  $("aplicar").onclick=async()=>{
    let rotina;
    try{ rotina=JSON.parse($("rotina").value); }
    catch(e){ $("erro").textContent="JSON inválido: "+e.message; return; }
    const r=await fetch("/api/rotina",{method:"POST",headers:{"Content-Type":"application/json"},
      body:JSON.stringify({rotina,data:$("data").value,hora:$("hora-ref").value})});
    const corpo=await r.json();
    if(!r.ok){ $("erro").textContent=corpo.erro||"não consegui montar"; return; }
    dados=corpo; preparar(); desenhar();
  };
}
carregar();
</script></body></html>
"##;

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = if codigo == 200 {
        "200 OK"
    } else if codigo == 404 {
        "404 Not Found"
    } else {
        "400 Bad Request"
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn tratar(mut stream: std::net::TcpStream) {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 8192];
    let mut corpo_inicio = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&pedaco[..n]);
                if corpo_inicio.is_none() {
                    if let Some(pos) = buf.windows(4).position(|j| j == b"\r\n\r\n") {
                        corpo_inicio = Some(pos + 4);
                        let cabecalhos = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for linha in cabecalhos.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(inicio) = corpo_inicio {
                    if buf.len() >= inicio + tamanho_corpo {
                        break;
                    }
                }
                if buf.len() > 2_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buf);
    let mut partes = texto.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes
        .next()
        .unwrap_or("/")
        .split('?')
        .next()
        .unwrap_or("/");
    let corpo = corpo_inicio.map(|i| &texto[i..]).unwrap_or("");

    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara508\",\"porta\":5080}",
        ),
        ("GET", "/api/demo") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            &demo_json(),
        ),
        ("POST", "/api/rotina") => {
            let resultado = json::analisar(corpo).and_then(|v| {
                // aceita {"rotina": {...}, "data": ..., "hora": ...} ou a rotina direto
                let (rotina_valor, data, hora) = match v.get("rotina") {
                    Some(r) => (
                        r.clone(),
                        v.get("data")
                            .and_then(|x| x.texto())
                            .unwrap_or(DATA_DEMO)
                            .to_string(),
                        v.get("hora")
                            .and_then(|x| x.texto())
                            .unwrap_or(HORA_DEMO)
                            .to_string(),
                    ),
                    None => (v.clone(), DATA_DEMO.to_string(), HORA_DEMO.to_string()),
                };
                let rotina = rotina_do_json(&rotina_valor)?;
                resumir(&rotina, &data, &hora).map(|r| r.json())
            });
            match resultado {
                Ok(j) => responder(&mut stream, 200, "application/json; charset=utf-8", &j),
                Err(e) => responder(
                    &mut stream,
                    400,
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", escapar(&e)),
                ),
            }
        }
        _ => responder(
            &mut stream,
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 508 Terceira Idade em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for conexao in ouvinte.incoming() {
        match conexao {
            Ok(stream) => {
                std::thread::spawn(move || tratar(stream));
            }
            Err(_) => break,
        }
    }
    Ok(())
}
