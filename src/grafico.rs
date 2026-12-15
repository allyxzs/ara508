//! Gráfico SVG da caixinha da semana (lembretes por período do dia),
//! gerado pelo próprio código, determinístico byte a byte.

use crate::json;
use crate::nucleo::{resumir, rotina_do_json, DATA_DEMO, HORA_DEMO};

pub fn grafico_svg() -> String {
    let rotina = rotina_do_json(&json::analisar(crate::exemplo::ROTINA_JSON).expect("exemplo"))
        .expect("rotina da demo");
    let resumo = resumir(&rotina, DATA_DEMO, HORA_DEMO).expect("resumo da demo");
    let rotulos = ["madrugada", "manhã", "tarde", "noite"];
    let cores = ["#5b6b8c", "#d9a441", "#c96f3b", "#3d5a80"];
    let maior = *resumo.semana_por_periodo.iter().max().unwrap_or(&1);
    let maior = maior.max(1);
    let mut svg = String::new();
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"380\" viewBox=\"0 0 820 380\">\n");
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#fdf6e9\"/>\n");
    svg.push_str("<text x=\"410\" y=\"36\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"23\" fill=\"#43301c\">ARA 508 Terceira Idade — a caixinha da semana</text>\n");
    svg.push_str(&format!("<text x=\"410\" y=\"60\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#7a5c33\">lembretes cadastrados por período do dia · {} na semana · gerado pelo próprio código</text>\n", resumo.semana_por_periodo.iter().sum::<usize>()));
    for (i, (rotulo, n)) in rotulos.iter().zip(resumo.semana_por_periodo).enumerate() {
        let y = 92 + i * 58;
        let largura = 500.0 * n as f64 / maior as f64;
        svg.push_str(&format!("<text x=\"168\" y=\"{}\" text-anchor=\"end\" font-family=\"Georgia,serif\" font-size=\"17\" fill=\"#43301c\">{rotulo}</text>\n", y + 24));
        // compartimento da caixinha: tampa arredondada + corpo
        svg.push_str(&format!("<rect x=\"180\" y=\"{y}\" width=\"520\" height=\"36\" rx=\"9\" fill=\"#efe3cb\" stroke=\"#b89b6a\"/>\n"));
        if largura > 0.0 {
            svg.push_str(&format!("<rect x=\"180\" y=\"{y}\" width=\"{largura:.1}\" height=\"36\" rx=\"9\" fill=\"{}\"/>\n", cores[i]));
        }
        svg.push_str(&format!("<text x=\"712\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"18\" font-weight=\"bold\" fill=\"#43301c\">{n}</text>\n", y + 24));
    }
    svg.push_str("<text x=\"410\" y=\"356\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"12\" fill=\"#7a5c33\">só organiza horários informados — não orienta medicação nem dose</text>\n");
    svg.push_str("</svg>\n");
    svg
}
