//! Núcleo do ARA 508 Terceira Idade.
//!
//! Organiza APENAS o que a pessoa, a família ou o profissional já
//! informaram: nomes e horários de remédios como cadastrados, consultas e
//! compromissos anotados, contatos importantes e o registro de tomadas
//! marcadas pelo usuário. Não orienta medicação nem dose, não diagnostica,
//! não prescreve e não interpreta sintomas.

use crate::json::{escapar, lista_textos, Valor};

pub const VERSAO: &str = "1.0.0";
pub const DATA_DEMO: &str = "2026-12-15";
pub const HORA_DEMO: &str = "09:30";
pub const RESSALVA: &str = "Este agente só organiza horários e anotações informados por você, pela família ou pelo profissional que acompanha o caso. Ele não orienta medicação nem dose, não diagnostica e não prescreve. Em dúvida sobre remédio, dose ou sintoma, fale com o médico, o farmacêutico ou o serviço de saúde — em emergência, ligue 192 (SAMU).";

pub const DIAS: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sab", "dom"];
pub const DIAS_LONGOS: [&str; 7] = [
    "segunda-feira",
    "terça-feira",
    "quarta-feira",
    "quinta-feira",
    "sexta-feira",
    "sábado",
    "domingo",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Remedio {
    pub nome: String,
    pub horarios: Vec<String>,
    pub dias: Vec<String>,
    pub observacao: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Compromisso {
    pub titulo: String,
    pub tipo: String,
    pub data: String,
    pub hora: String,
    pub local: String,
    pub acompanhante: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Contato {
    pub nome: String,
    pub relacao: String,
    pub telefone: String,
    pub prioridade: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tomada {
    pub remedio: String,
    pub data: String,
    pub horario: String,
    pub marcado_por: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rotina {
    pub pessoa: String,
    pub remedios: Vec<Remedio>,
    pub compromissos: Vec<Compromisso>,
    pub contatos: Vec<Contato>,
    pub tomadas: Vec<Tomada>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lembrete {
    pub horario: String,
    pub minutos: u32,
    pub remedio: String,
    pub observacao: String,
    pub periodo: &'static str,
    pub marcado: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resumo {
    pub pessoa: String,
    pub data: String,
    pub dia_semana: String,
    pub hora_referencia: String,
    pub lembretes_hoje: Vec<Lembrete>,
    pub proximos: Vec<(Lembrete, u32)>, // lembrete, minutos até ele
    pub passados_sem_marcacao: Vec<Lembrete>,
    pub marcados_hoje: usize,
    pub pct_marcado_hoje: f64,
    pub compromissos_proximos: Vec<(Compromisso, i64)>, // compromisso, dias até
    pub compromissos_passados: usize,
    pub contatos: Vec<Contato>,
    pub tomadas_ultimos_7_dias: usize,
    /// Lembretes da semana inteira por período: [madrugada, manhã, tarde, noite].
    pub semana_por_periodo: [usize; 4],
    /// Grade da caixinha: para cada dia (seg..dom), contagem por período.
    pub grade_semana: [[usize; 4]; 7],
}

/// "HH:MM" -> minutos desde 00:00. Rejeita qualquer outro formato.
pub fn minutos_da_hora(hora: &str) -> Result<u32, String> {
    let partes: Vec<&str> = hora.split(':').collect();
    if partes.len() != 2 || partes[0].len() != 2 || partes[1].len() != 2 {
        return Err(format!(
            "horário inválido: {hora:?} (use HH:MM, ex.: 08:00)"
        ));
    }
    let h: u32 = partes[0]
        .parse()
        .map_err(|_| format!("horário inválido: {hora:?}"))?;
    let m: u32 = partes[1]
        .parse()
        .map_err(|_| format!("horário inválido: {hora:?}"))?;
    if h > 23 || m > 59 {
        return Err(format!("horário fora do dia: {hora:?}"));
    }
    Ok(h * 60 + m)
}

pub fn periodo(minutos: u32) -> &'static str {
    match minutos {
        0..=359 => "madrugada",
        360..=719 => "manhã",
        720..=1079 => "tarde",
        _ => "noite",
    }
}

fn indice_periodo(minutos: u32) -> usize {
    match minutos {
        0..=359 => 0,
        360..=719 => 1,
        720..=1079 => 2,
        _ => 3,
    }
}

/// Dias desde 1970-01-01 para "AAAA-MM-DD" (algoritmo civil de Hinnant).
pub fn dias_desde_epoch(data: &str) -> Result<i64, String> {
    let p: Vec<&str> = data.split('-').collect();
    if p.len() != 3 {
        return Err(format!("data inválida: {data:?} (use AAAA-MM-DD)"));
    }
    let ano: i64 = p[0]
        .parse()
        .map_err(|_| format!("data inválida: {data:?}"))?;
    let mes: i64 = p[1]
        .parse()
        .map_err(|_| format!("data inválida: {data:?}"))?;
    let dia: i64 = p[2]
        .parse()
        .map_err(|_| format!("data inválida: {data:?}"))?;
    if !(1..=12).contains(&mes) || !(1..=31).contains(&dia) {
        return Err(format!("data inválida: {data:?}"));
    }
    let a = if mes <= 2 { ano - 1 } else { ano };
    let era = if a >= 0 { a } else { a - 399 } / 400;
    let yoe = a - era * 400;
    let mp = (mes + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let dias = era * 146097 + doe - 719468;
    // ida e volta para rejeitar 31 de fevereiro e afins
    if data_de_dias(dias) != data {
        return Err(format!("data inexistente no calendário: {data:?}"));
    }
    Ok(dias)
}

/// Inverso de `dias_desde_epoch`.
pub fn data_de_dias(dias: i64) -> String {
    let z = dias + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let ano = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    let ano = if mes <= 2 { ano + 1 } else { ano };
    format!("{ano:04}-{mes:02}-{dia:02}")
}

/// Índice 0=segunda .. 6=domingo. 1970-01-01 foi uma quinta-feira.
pub fn indice_dia_semana(data: &str) -> Result<usize, String> {
    let dias = dias_desde_epoch(data)?;
    Ok(((dias % 7 + 7 + 3) % 7) as usize)
}

fn texto_obrigatorio(v: &Valor, chave: &str, contexto: &str) -> Result<String, String> {
    v.get(chave)
        .and_then(|x| x.texto())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("{contexto}: falta o campo de texto {chave:?}"))
}

fn texto_opcional(v: &Valor, chave: &str) -> String {
    v.get(chave)
        .and_then(|x| x.texto())
        .unwrap_or("")
        .trim()
        .to_string()
}

/// Lê e valida a rotina do JSON informado pelo usuário. Nomes e horários
/// são guardados exatamente como cadastrados — nada é sugerido ou corrigido
/// em conteúdo de saúde; só formato (HH:MM, AAAA-MM-DD, dia da semana).
pub fn rotina_do_json(v: &Valor) -> Result<Rotina, String> {
    let pessoa = texto_opcional(v, "pessoa");
    let mut remedios = Vec::new();
    for (i, r) in v
        .get("remedios")
        .and_then(|x| x.lista())
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        let nome = texto_obrigatorio(r, "nome", &format!("remedios[{i}]"))?;
        let horarios = r.get("horarios").map(|x| x.textos()).unwrap_or_default();
        if horarios.is_empty() {
            return Err(format!("remédio {nome:?}: informe ao menos um horário"));
        }
        for h in &horarios {
            minutos_da_hora(h)?;
        }
        let mut ordenados = horarios.clone();
        ordenados.sort();
        ordenados.dedup();
        if ordenados.len() != horarios.len() {
            return Err(format!(
                "remédio {nome:?}: horário repetido na lista — confira o cadastro"
            ));
        }
        let dias = r.get("dias").map(|x| x.textos()).unwrap_or_default();
        let dias = if dias.is_empty() {
            DIAS.iter().map(|d| d.to_string()).collect()
        } else {
            for d in &dias {
                if !DIAS.contains(&d.as_str()) {
                    return Err(format!(
                        "remédio {nome:?}: dia desconhecido {d:?} (use seg, ter, qua, qui, sex, sab, dom)"
                    ));
                }
            }
            dias
        };
        remedios.push(Remedio {
            nome,
            horarios: ordenados,
            dias,
            observacao: texto_opcional(r, "observacao"),
        });
    }
    let mut compromissos = Vec::new();
    for (i, c) in v
        .get("compromissos")
        .and_then(|x| x.lista())
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        let titulo = texto_obrigatorio(c, "titulo", &format!("compromissos[{i}]"))?;
        let data = texto_obrigatorio(c, "data", &format!("compromissos[{i}]"))?;
        dias_desde_epoch(&data)?;
        let hora = texto_opcional(c, "hora");
        if !hora.is_empty() {
            minutos_da_hora(&hora)?;
        }
        compromissos.push(Compromisso {
            titulo,
            tipo: {
                let t = texto_opcional(c, "tipo");
                if t.is_empty() {
                    "compromisso".into()
                } else {
                    t
                }
            },
            data,
            hora,
            local: texto_opcional(c, "local"),
            acompanhante: texto_opcional(c, "acompanhante"),
        });
    }
    let mut contatos = Vec::new();
    for (i, c) in v
        .get("contatos")
        .and_then(|x| x.lista())
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        let prioridade = match c.get("prioridade") {
            Some(Valor::Numero(n)) => *n as i64,
            _ => 99,
        };
        contatos.push(Contato {
            nome: texto_obrigatorio(c, "nome", &format!("contatos[{i}]"))?,
            relacao: texto_opcional(c, "relacao"),
            telefone: texto_obrigatorio(c, "telefone", &format!("contatos[{i}]"))?,
            prioridade,
        });
    }
    let mut tomadas = Vec::new();
    for (i, t) in v
        .get("tomadas")
        .and_then(|x| x.lista())
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        let data = texto_obrigatorio(t, "data", &format!("tomadas[{i}]"))?;
        dias_desde_epoch(&data)?;
        let horario = texto_obrigatorio(t, "horario", &format!("tomadas[{i}]"))?;
        minutos_da_hora(&horario)?;
        tomadas.push(Tomada {
            remedio: texto_obrigatorio(t, "remedio", &format!("tomadas[{i}]"))?,
            data,
            horario,
            marcado_por: texto_opcional(t, "marcado_por"),
        });
    }
    Ok(Rotina {
        pessoa,
        remedios,
        compromissos,
        contatos,
        tomadas,
    })
}

/// Lembretes de um dia, ordenados por horário (e nome, para desempatar),
/// com a marcação do usuário quando ela existe para aquele dia/horário.
pub fn lembretes_do_dia(rotina: &Rotina, data: &str) -> Result<Vec<Lembrete>, String> {
    let dia = DIAS[indice_dia_semana(data)?];
    let mut lembretes = Vec::new();
    for r in &rotina.remedios {
        if !r.dias.iter().any(|d| d == dia) {
            continue;
        }
        for h in &r.horarios {
            let minutos = minutos_da_hora(h)?;
            let marcado = rotina
                .tomadas
                .iter()
                .any(|t| t.remedio == r.nome && t.data == data && &t.horario == h);
            lembretes.push(Lembrete {
                horario: h.clone(),
                minutos,
                remedio: r.nome.clone(),
                observacao: r.observacao.clone(),
                periodo: periodo(minutos),
                marcado,
            });
        }
    }
    lembretes.sort_by(|a, b| {
        a.minutos
            .cmp(&b.minutos)
            .then_with(|| a.remedio.cmp(&b.remedio))
    });
    Ok(lembretes)
}

/// Resumo do dia a partir de uma data/hora de referência explícita
/// (determinístico: quem chama diz "agora", o núcleo não lê o relógio).
pub fn resumir(rotina: &Rotina, data: &str, hora_referencia: &str) -> Result<Resumo, String> {
    let hoje = dias_desde_epoch(data)?;
    let referencia = minutos_da_hora(hora_referencia)?;
    let lembretes_hoje = lembretes_do_dia(rotina, data)?;
    let proximos: Vec<(Lembrete, u32)> = lembretes_hoje
        .iter()
        .filter(|l| l.minutos >= referencia)
        .map(|l| (l.clone(), l.minutos - referencia))
        .collect();
    let passados_sem_marcacao: Vec<Lembrete> = lembretes_hoje
        .iter()
        .filter(|l| l.minutos < referencia && !l.marcado)
        .cloned()
        .collect();
    let marcados_hoje = lembretes_hoje.iter().filter(|l| l.marcado).count();
    let pct_marcado_hoje = if lembretes_hoje.is_empty() {
        0.0
    } else {
        (1000.0 * marcados_hoje as f64 / lembretes_hoje.len() as f64).round() / 10.0
    };

    let mut proximos_comp: Vec<(Compromisso, i64)> = Vec::new();
    let mut passados = 0usize;
    for c in &rotina.compromissos {
        let dias_ate = dias_desde_epoch(&c.data)? - hoje;
        if dias_ate >= 0 {
            proximos_comp.push((c.clone(), dias_ate));
        } else {
            passados += 1;
        }
    }
    proximos_comp.sort_by(|a, b| {
        a.0.data
            .cmp(&b.0.data)
            .then_with(|| a.0.hora.cmp(&b.0.hora))
            .then_with(|| a.0.titulo.cmp(&b.0.titulo))
    });

    let mut contatos = rotina.contatos.clone();
    contatos.sort_by(|a, b| {
        a.prioridade
            .cmp(&b.prioridade)
            .then_with(|| a.nome.cmp(&b.nome))
    });

    let tomadas_ultimos_7_dias = rotina
        .tomadas
        .iter()
        .filter(|t| {
            dias_desde_epoch(&t.data)
                .map(|d| (0..=6).contains(&(hoje - d)))
                .unwrap_or(false)
        })
        .count();

    let mut grade_semana = [[0usize; 4]; 7];
    let mut semana_por_periodo = [0usize; 4];
    for r in &rotina.remedios {
        for d in &r.dias {
            let indice = DIAS.iter().position(|x| x == d).unwrap_or(0);
            for h in &r.horarios {
                let p = indice_periodo(minutos_da_hora(h)?);
                grade_semana[indice][p] += 1;
                semana_por_periodo[p] += 1;
            }
        }
    }

    Ok(Resumo {
        pessoa: rotina.pessoa.clone(),
        data: data.to_string(),
        dia_semana: DIAS_LONGOS[indice_dia_semana(data)?].to_string(),
        hora_referencia: hora_referencia.to_string(),
        lembretes_hoje,
        proximos,
        passados_sem_marcacao,
        marcados_hoje,
        pct_marcado_hoje,
        compromissos_proximos: proximos_comp,
        compromissos_passados: passados,
        contatos,
        tomadas_ultimos_7_dias,
        semana_por_periodo,
        grade_semana,
    })
}

pub fn fmt_numero(n: f64) -> String {
    if n.fract() == 0.0 {
        format!("{}", n as i64)
    } else {
        format!("{n:.1}")
    }
}

fn lembrete_json(l: &Lembrete, minutos_ate: Option<u32>) -> String {
    let extra = match minutos_ate {
        Some(m) => format!(",\"minutos_ate\":{m}"),
        None => String::new(),
    };
    format!(
        "{{\"horario\":{},\"remedio\":{},\"observacao\":{},\"periodo\":{},\"marcado\":{}{extra}}}",
        escapar(&l.horario),
        escapar(&l.remedio),
        escapar(&l.observacao),
        escapar(l.periodo),
        l.marcado
    )
}

impl Resumo {
    pub fn json(&self) -> String {
        let lembretes: Vec<String> = self
            .lembretes_hoje
            .iter()
            .map(|l| lembrete_json(l, None))
            .collect();
        let proximos: Vec<String> = self
            .proximos
            .iter()
            .map(|(l, m)| lembrete_json(l, Some(*m)))
            .collect();
        let passados: Vec<String> = self
            .passados_sem_marcacao
            .iter()
            .map(|l| lembrete_json(l, None))
            .collect();
        let compromissos: Vec<String> = self
            .compromissos_proximos
            .iter()
            .map(|(c, dias)| {
                format!(
                    "{{\"titulo\":{},\"tipo\":{},\"data\":{},\"hora\":{},\"local\":{},\"acompanhante\":{},\"dias_ate\":{dias}}}",
                    escapar(&c.titulo),
                    escapar(&c.tipo),
                    escapar(&c.data),
                    escapar(&c.hora),
                    escapar(&c.local),
                    escapar(&c.acompanhante)
                )
            })
            .collect();
        let contatos: Vec<String> = self
            .contatos
            .iter()
            .map(|c| {
                format!(
                    "{{\"nome\":{},\"relacao\":{},\"telefone\":{},\"prioridade\":{}}}",
                    escapar(&c.nome),
                    escapar(&c.relacao),
                    escapar(&c.telefone),
                    c.prioridade
                )
            })
            .collect();
        let grade: Vec<String> = self
            .grade_semana
            .iter()
            .map(|dia| {
                format!(
                    "{{\"madrugada\":{},\"manha\":{},\"tarde\":{},\"noite\":{}}}",
                    dia[0], dia[1], dia[2], dia[3]
                )
            })
            .collect();
        format!(
            "{{\"pessoa\":{},\"data\":{},\"dia_semana\":{},\"hora_referencia\":{},\
             \"lembretes_hoje\":[{}],\"proximos\":[{}],\"passados_sem_marcacao\":[{}],\
             \"marcados_hoje\":{},\"total_hoje\":{},\"pct_marcado_hoje\":{},\
             \"compromissos_proximos\":[{}],\"compromissos_passados\":{},\
             \"contatos\":[{}],\"tomadas_ultimos_7_dias\":{},\
             \"semana_por_periodo\":{{\"madrugada\":{},\"manha\":{},\"tarde\":{},\"noite\":{}}},\
             \"grade_semana\":[{}],\"ressalva\":{}}}",
            escapar(&self.pessoa),
            escapar(&self.data),
            escapar(&self.dia_semana),
            escapar(&self.hora_referencia),
            lembretes.join(","),
            proximos.join(","),
            passados.join(","),
            self.marcados_hoje,
            self.lembretes_hoje.len(),
            fmt_numero(self.pct_marcado_hoje),
            compromissos.join(","),
            self.compromissos_passados,
            contatos.join(","),
            self.tomadas_ultimos_7_dias,
            self.semana_por_periodo[0],
            self.semana_por_periodo[1],
            self.semana_por_periodo[2],
            self.semana_por_periodo[3],
            grade.join(","),
            escapar(RESSALVA)
        )
    }
}

/// Nomes dos dias para a grade da caixinha (usado pela UI e pelos testes).
pub fn dias_json() -> String {
    lista_textos(&DIAS.iter().map(|d| d.to_string()).collect::<Vec<_>>())
}
