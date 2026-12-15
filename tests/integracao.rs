use ara508::exemplo::{demo_json, ROTINA_JSON};
use ara508::grafico::grafico_svg;
use ara508::json;
use ara508::nucleo::{
    data_de_dias, dias_desde_epoch, indice_dia_semana, lembretes_do_dia, minutos_da_hora, periodo,
    resumir, rotina_do_json, DATA_DEMO, HORA_DEMO,
};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

fn rotina_demo() -> ara508::nucleo::Rotina {
    rotina_do_json(&json::analisar(ROTINA_JSON).unwrap()).unwrap()
}

#[test]
fn horarios_e_periodos() {
    assert_eq!(minutos_da_hora("08:00").unwrap(), 480);
    assert_eq!(minutos_da_hora("23:59").unwrap(), 1439);
    assert!(minutos_da_hora("24:00").is_err());
    assert!(minutos_da_hora("8:00").is_err());
    assert!(minutos_da_hora("08h00").is_err());
    assert_eq!(periodo(300), "madrugada");
    assert_eq!(periodo(480), "manhã");
    assert_eq!(periodo(750), "tarde");
    assert_eq!(periodo(1290), "noite");
}

#[test]
fn datas_e_dia_da_semana() {
    assert_eq!(dias_desde_epoch("1970-01-01").unwrap(), 0);
    assert_eq!(data_de_dias(0), "1970-01-01");
    // 2026-12-15 é terça-feira (índice 1, com segunda = 0)
    assert_eq!(indice_dia_semana(DATA_DEMO).unwrap(), 1);
    assert_eq!(indice_dia_semana("2026-12-14").unwrap(), 0);
    assert_eq!(indice_dia_semana("2026-12-20").unwrap(), 6);
    assert!(dias_desde_epoch("2026-02-31").is_err());
    assert!(dias_desde_epoch("15/12/2026").is_err());
    for data in ["2024-02-29", "2026-12-15", "2030-01-01"] {
        assert_eq!(data_de_dias(dias_desde_epoch(data).unwrap()), data);
    }
}

#[test]
fn lembretes_da_terca_ordenados_e_marcados() {
    let rotina = rotina_demo();
    let lembretes = lembretes_do_dia(&rotina, DATA_DEMO).unwrap();
    let horarios: Vec<&str> = lembretes.iter().map(|l| l.horario.as_str()).collect();
    // B é seg/qua/sex (não entra na terça); D é ter/qui/sab (entra às 09:00)
    assert_eq!(horarios, vec!["08:00", "09:00", "12:30", "20:00", "21:30"]);
    assert!(lembretes[0].marcado, "tomada das 08:00 foi registrada");
    assert!(!lembretes[1].marcado);
    assert_eq!(lembretes[2].periodo, "tarde");
    assert_eq!(lembretes[4].periodo, "noite");
}

#[test]
fn resumo_da_demo() {
    let rotina = rotina_demo();
    let r = resumir(&rotina, DATA_DEMO, HORA_DEMO).unwrap();
    assert_eq!(r.dia_semana, "terça-feira");
    assert_eq!(r.lembretes_hoje.len(), 5);
    assert_eq!(r.marcados_hoje, 1);
    assert_eq!(r.pct_marcado_hoje, 20.0);
    // próximos a partir das 09:30: 12:30 (180 min), 20:00, 21:30
    let proximos: Vec<(&str, u32)> = r
        .proximos
        .iter()
        .map(|(l, m)| (l.horario.as_str(), *m))
        .collect();
    assert_eq!(
        proximos,
        vec![("12:30", 180), ("20:00", 630), ("21:30", 720)]
    );
    // 09:00 passou sem marcação; 08:00 passou mas está marcado
    assert_eq!(r.passados_sem_marcacao.len(), 1);
    assert_eq!(r.passados_sem_marcacao[0].horario, "09:00");
    // compromissos: caminhada amanhã, consulta em 3 dias, almoço em 5; 1 passado
    let dias: Vec<i64> = r.compromissos_proximos.iter().map(|(_, d)| *d).collect();
    assert_eq!(dias, vec![1, 3, 5]);
    assert_eq!(r.compromissos_passados, 1);
    // contatos na ordem de prioridade cadastrada
    let nomes: Vec<&str> = r.contatos.iter().map(|c| c.nome.as_str()).collect();
    assert_eq!(nomes[0], "Marina");
    assert_eq!(nomes[1], "Dona Cida");
    assert_eq!(r.tomadas_ultimos_7_dias, 5);
    // semana: manhã 13, tarde 7, noite 14, madrugada 0
    assert_eq!(r.semana_por_periodo, [0, 13, 7, 14]);
    // grade: segunda 2/1/2, terça 2/1/2 (manhã/tarde/noite)
    assert_eq!(r.grade_semana[0], [0, 2, 1, 2]);
    assert_eq!(r.grade_semana[1], [0, 2, 1, 2]);
    assert_eq!(r.grade_semana[6], [0, 1, 1, 2]); // domingo: só A e C
}

#[test]
fn referencia_no_horario_exato_entra_nos_proximos() {
    let rotina = rotina_demo();
    let r = resumir(&rotina, DATA_DEMO, "12:30").unwrap();
    assert_eq!(r.proximos[0].0.horario, "12:30");
    assert_eq!(r.proximos[0].1, 0);
    // às 23:59 não há próximo hoje; tudo sem marcação vira "confira"
    let r = resumir(&rotina, DATA_DEMO, "23:59").unwrap();
    assert!(r.proximos.is_empty());
    assert_eq!(r.passados_sem_marcacao.len(), 4);
}

#[test]
fn cadastros_invalidos_sao_erro_claro() {
    let casos = [
        // horário repetido
        r#"{"remedios":[{"nome":"X","horarios":["08:00","08:00"]}]}"#,
        // dia desconhecido
        r#"{"remedios":[{"nome":"X","horarios":["08:00"],"dias":["segunda"]}]}"#,
        // sem horário
        r#"{"remedios":[{"nome":"X","horarios":[]}]}"#,
        // sem nome
        r#"{"remedios":[{"horarios":["08:00"]}]}"#,
        // contato sem telefone
        r#"{"contatos":[{"nome":"Filha"}]}"#,
        // compromisso com data impossível
        r#"{"compromissos":[{"titulo":"Consulta","data":"2026-02-31"}]}"#,
    ];
    for caso in casos {
        let v = json::analisar(caso).unwrap();
        assert!(rotina_do_json(&v).is_err(), "deveria falhar: {caso}");
    }
}

#[test]
fn dias_vazios_significa_todos_os_dias() {
    let v = json::analisar(r#"{"remedios":[{"nome":"X","horarios":["07:00"]}]}"#).unwrap();
    let rotina = rotina_do_json(&v).unwrap();
    assert_eq!(rotina.remedios[0].dias.len(), 7);
    assert_eq!(lembretes_do_dia(&rotina, "2026-12-20").unwrap().len(), 1);
}

#[test]
fn json_parser_e_escape() {
    let v = json::analisar(r#"{"a":[1,2.5,"xç\n",true,null],"b":{"c":"d"}}"#).unwrap();
    assert_eq!(v.get("b").unwrap().get("c").unwrap().texto(), Some("d"));
    assert_eq!(json::escapar("a\"b\nç"), "\"a\\\"b\\nç\"");
    assert!(json::analisar("{invalido").is_err());
    assert!(json::analisar("[1,2] lixo").is_err());
}

#[test]
fn demo_e_grafico_deterministicos_com_ressalva() {
    assert_eq!(demo_json(), demo_json());
    let demo = demo_json();
    assert!(demo.contains("\"pct_marcado_hoje\":20"), "demo: {demo}");
    assert!(demo.contains("não orienta medicação nem dose"));
    assert!(demo.contains("192 (SAMU)"));
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    assert!(svg.contains("34 na semana"));
    let asset = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/grafico.svg"))
        .unwrap();
    assert_eq!(svg, asset);
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let porta = 15080;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara508"))
        .args(["serve", &porta.to_string()])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let _servidor = Servidor(filho);
    let mut health = String::new();
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            health = requisicao(
                porta,
                "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            );
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(health.contains("200 OK"), "health: {health}");
    assert!(health.contains("{\"ok\":true,\"agente\":\"ara508\",\"porta\":5080}"));

    let pagina = requisicao(
        porta,
        "GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert!(pagina.contains("caixa organizadora da semana"));
    assert!(pagina.contains("não orienta medicação nem dose"));

    let demo = requisicao(
        porta,
        "GET /api/demo HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert!(demo.contains("\"dia_semana\":\"terça-feira\""));

    let corpo = r#"{"rotina":{"pessoa":"Seu Jorge (fictício)","remedios":[{"nome":"Remédio X (como na receita)","horarios":["08:00","20:00"]}],"contatos":[{"nome":"Filho","relacao":"filho","telefone":"(11) 90000-0009","prioridade":1}]},"data":"2026-12-15","hora":"07:00"}"#;
    let pedido = format!(
        "POST /api/rotina HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    let resposta = requisicao(porta, &pedido);
    assert!(
        resposta.contains("\"total_hoje\":2"),
        "resposta: {resposta}"
    );
    assert!(resposta.contains("\"minutos_ate\":60"));

    // rotina inválida volta 400 com erro legível, sem derrubar o servidor
    let corpo = r#"{"rotina":{"remedios":[{"nome":"X","horarios":["25:00"]}]}}"#;
    let pedido = format!(
        "POST /api/rotina HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    let resposta = requisicao(porta, &pedido);
    assert!(resposta.contains("400"), "resposta: {resposta}");
    assert!(resposta.contains("horário fora do dia"));
}
