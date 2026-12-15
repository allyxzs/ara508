//! Dados da demo = `exemplo/rotina.json` embutido, referência fixa
//! (terça-feira 2026-12-15, 09:30): determinística e 100% offline.
//! Personagem, remédios genéricos e telefones são fictícios.

use crate::json;
use crate::nucleo::{resumir, rotina_do_json, DATA_DEMO, HORA_DEMO};

pub const ROTINA_JSON: &str = include_str!("../exemplo/rotina.json");

pub fn demo_json() -> String {
    let valor = json::analisar(ROTINA_JSON).expect("exemplo/rotina.json válido");
    let rotina = rotina_do_json(&valor).expect("rotina da demo válida");
    resumir(&rotina, DATA_DEMO, HORA_DEMO)
        .expect("resumo da demo")
        .json()
}
