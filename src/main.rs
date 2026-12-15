//! CLI do ARA 508 Terceira Idade: demo, rotina, grafico, serve.
//! Só organiza o que foi informado — não orienta medicação nem dose,
//! não diagnostica e não prescreve.

use std::process::ExitCode;

use ara508::exemplo::demo_json;
use ara508::grafico::grafico_svg;
use ara508::json;
use ara508::nucleo::{resumir, rotina_do_json, DATA_DEMO, HORA_DEMO, RESSALVA, VERSAO};
use ara508::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 508 · Terceira Idade — cuidados, remédios, companhia e autonomia de idosos
A caixa organizadora da semana: horários informados por você, consultas,
companhia, contatos importantes e o registro das tomadas marcadas.

Uso:
  ara508 demo                    demonstração determinística offline (JSON)
  ara508 rotina <arquivo.json> [--data AAAA-MM-DD] [--hora HH:MM]
                                 monta o dia a partir da rotina cadastrada
  ara508 grafico [caminho]       gera o SVG da caixinha (padrão: assets/grafico.svg)
  ara508 serve [porta]           caixinha na parede em http://127.0.0.1:5080/
  ara508 --version | --help

Exemplo:
  ara508 rotina exemplo/rotina.json --data 2026-12-15 --hora 09:30

ATENÇÃO: este agente só organiza horários e anotações informados por você,
pela família ou pelo profissional que acompanha o caso. Ele não orienta
medicação nem dose, não diagnostica e não prescreve. Em dúvida sobre
remédio, dose ou sintoma, fale com o médico, o farmacêutico ou o serviço
de saúde — em emergência, ligue 192 (SAMU).

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1.
Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {msg}");
    ExitCode::FAILURE
}

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2).find(|j| j[0] == nome).map(|j| j[1].clone())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match comando {
        "demo" => {
            println!("{}", demo_json());
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("ara508 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args
                .get(1)
                .map(|s| s.as_str())
                .unwrap_or("assets/grafico.svg");
            match std::fs::write(caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não gravei {caminho}: {e}")),
            }
        }
        "serve" => {
            let porta: u16 = args
                .get(1)
                .map(|s| s.parse().unwrap_or(PORTA_PADRAO))
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&e),
            }
        }
        "rotina" => {
            let Some(caminho) = args.get(1) else {
                return erro(
                    "uso: ara508 rotina <arquivo.json> [--data AAAA-MM-DD] [--hora HH:MM]",
                );
            };
            let data = opcao(&args, "--data").unwrap_or_else(|| DATA_DEMO.to_string());
            let hora = opcao(&args, "--hora").unwrap_or_else(|| HORA_DEMO.to_string());
            let resultado = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))
                .and_then(|t| json::analisar(&t))
                .and_then(|v| {
                    // a referência pode vir no próprio arquivo
                    let data = if opcao(&args, "--data").is_none() {
                        v.get("referencia")
                            .and_then(|r| r.get("data"))
                            .and_then(|x| x.texto())
                            .map(str::to_string)
                            .unwrap_or(data.clone())
                    } else {
                        data.clone()
                    };
                    let hora = if opcao(&args, "--hora").is_none() {
                        v.get("referencia")
                            .and_then(|r| r.get("hora"))
                            .and_then(|x| x.texto())
                            .map(str::to_string)
                            .unwrap_or(hora.clone())
                    } else {
                        hora.clone()
                    };
                    rotina_do_json(&v).and_then(|r| resumir(&r, &data, &hora))
                });
            match resultado {
                Ok(r) => {
                    println!(
                        "{} — {}, {} (referência {})",
                        if r.pessoa.is_empty() {
                            "Rotina"
                        } else {
                            &r.pessoa
                        },
                        r.dia_semana,
                        r.data.split('-').rev().collect::<Vec<_>>().join("/"),
                        r.hora_referencia
                    );
                    println!(
                        "lembretes de hoje: {} ({} marcados, {}%)",
                        r.lembretes_hoje.len(),
                        r.marcados_hoje,
                        format!("{:.1}", r.pct_marcado_hoje).replace('.', ",")
                    );
                    for l in &r.lembretes_hoje {
                        println!(
                            "  {} {} — {}{}",
                            if l.marcado { "☑" } else { "☐" },
                            l.horario,
                            l.remedio,
                            if l.observacao.is_empty() {
                                String::new()
                            } else {
                                format!(" ({})", l.observacao)
                            }
                        );
                    }
                    for l in &r.passados_sem_marcacao {
                        println!(
                            "⚠ confira a caixinha: {} — {} passou do horário cadastrado e não tem marcação",
                            l.horario, l.remedio
                        );
                    }
                    if let Some((l, minutos)) = r.proximos.first() {
                        println!(
                            "próximo lembrete cadastrado: {} — {} (daqui a {minutos} min)",
                            l.horario, l.remedio
                        );
                    }
                    for (c, dias) in &r.compromissos_proximos {
                        println!(
                            "🗓 {} {} — {} ({}; {})",
                            c.data.split('-').rev().collect::<Vec<_>>().join("/"),
                            c.hora,
                            c.titulo,
                            c.local,
                            if *dias == 0 {
                                "é hoje".to_string()
                            } else if *dias == 1 {
                                "é amanhã".to_string()
                            } else {
                                format!("faltam {dias} dias")
                            }
                        );
                    }
                    for c in &r.contatos {
                        println!("☎ {} ({}) — {}", c.nome, c.relacao, c.telefone);
                    }
                    println!(
                        "tomadas marcadas nos últimos 7 dias: {}",
                        r.tomadas_ultimos_7_dias
                    );
                    println!("\n{RESSALVA}");
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        outro => erro(&format!("comando desconhecido: {outro} (tente --help)")),
    }
}
