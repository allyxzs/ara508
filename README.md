# ARA 508 · Terceira Idade

![Demonstração do ARA 508](assets/demo.gif)

<img src="assets/logo.svg" alt="Logo do ARA 508" width="120" align="right">

**Cuidados, remédios, companhia e autonomia de idosos — a caixa
organizadora da semana, na parede da cozinha.**

Um agente local da família ARA 5xx (agentes de domínio) que organiza a
rotina de uma pessoa idosa do jeito que ela, a família ou o profissional
que acompanha o caso já anotaram: horários de remédios como cadastrados,
consultas, compromissos de companhia, contatos importantes e o registro
das tomadas marcadas. Letras grandes, contraste alto e nenhuma nuvem:
roda na sua máquina, em `127.0.0.1:5080`.

> ## ⚠️ Ressalva forte, sem rodeio
>
> **Este agente só organiza horários e anotações informados por você, pela
> família ou pelo profissional que acompanha o caso. Ele não orienta
> medicação nem dose, não diagnostica, não prescreve e não interpreta
> sintomas.** Nome e horário de remédio aparecem exatamente como foram
> cadastrados — o programa não sugere, não corrige e não completa nada de
> conteúdo de saúde. Quando um horário cadastrado já passou sem marcação,
> ele apenas pede para **conferir a caixinha**; o que fazer é decisão de
> quem acompanha o caso. Em dúvida sobre remédio, dose ou sintoma, fale
> com o médico, o farmacêutico ou o serviço de saúde — **em emergência,
> ligue 192 (SAMU)**.

## O que ele faz

- **Caixa organizadora semanal** — grade de 7 dias × manhã/tarde/noite
  (e madrugada, se houver cadastro), com a tampa de hoje destacada ao lado
  de um relógio de parede. Toque num dia para ver a tampa dele.
- **Lembretes do dia ordenados** — a partir dos remédios cadastrados
  (nome como está na receita, horários `HH:MM`, dias da semana), com a
  observação anotada pela família.
- **Próximos e passados** — a partir de uma data/hora de referência
  explícita: o próximo lembrete cadastrado (com os minutos até ele) e os
  horários que já passaram sem marcação, para conferir.
- **Consultas e companhia** — compromissos próximos ordenados, com local,
  acompanhante e quantos dias faltam ("é amanhã", "faltam 3 dias").
- **Contatos importantes** — na ordem de prioridade cadastrada, com o
  telefone em letras grandes.
- **Registro de tomadas** — marcações feitas pelo usuário (quem marcou,
  quando), contadas no dia e nos últimos 7 dias, sem julgar ninguém.
- **Validação honesta de formato** — horário fora do dia, dia da semana
  desconhecido, horário repetido ou data inexistente viram erro claro,
  nunca chute silencioso.

## Exemplo conferido (saída real)

A demo usa uma personagem fictícia (Dona Lúcia), remédios genéricos
("Remédio A — nome como está na receita"), telefones fictícios e referência
fixa: **terça-feira, 15/12/2026, às 09:30**. Saída real de
`./bin/ara508 rotina exemplo/rotina.json --data 2026-12-15 --hora 09:30`:

```text
Dona Lúcia (personagem fictícia) — terça-feira, 15/12/2026 (referência 09:30)
lembretes de hoje: 5 (1 marcados, 20,0%)
  ☑ 08:00 — Remédio A (nome como está na receita) (anotação da família: depois do café da manhã e depois do jantar)
  ☐ 09:00 — Remédio D (nome como está na receita) (anotação da família: conferir a tampa de terça)
  ☐ 12:30 — Remédio C (nome como está na receita) (anotação da família: no almoço e antes de dormir)
  ☐ 20:00 — Remédio A (nome como está na receita) (anotação da família: depois do café da manhã e depois do jantar)
  ☐ 21:30 — Remédio C (nome como está na receita) (anotação da família: no almoço e antes de dormir)
⚠ confira a caixinha: 09:00 — Remédio D (nome como está na receita) passou do horário cadastrado e não tem marcação
próximo lembrete cadastrado: 12:30 — Remédio C (nome como está na receita) (daqui a 180 min)
🗓 16/12/2026 08:30 — Caminhada na praça com a vizinha (praça da esquina; é amanhã)
🗓 18/12/2026 14:00 — Consulta de rotina (já anotada pela família) (posto do bairro (fictício); faltam 3 dias)
🗓 20/12/2026 12:00 — Almoço de domingo com a família (casa da Marina; faltam 5 dias)
☎ Marina (filha) — (11) 90000-0001
☎ Dona Cida (vizinha) — (11) 90000-0002
☎ Posto do bairro (fictício) (serviço de saúde anotado pela família) — (11) 3000-0000
tomadas marcadas nos últimos 7 dias: 5

Este agente só organiza horários e anotações informados por você, pela família ou pelo profissional que acompanha o caso. Ele não orienta medicação nem dose, não diagnostica e não prescreve. Em dúvida sobre remédio, dose ou sintoma, fale com o médico, o farmacêutico ou o serviço de saúde — em emergência, ligue 192 (SAMU).
```

![Print da caixinha da semana](assets/print.png)

## A semana em gráfico

![Gráfico da caixinha da semana](assets/grafico.svg)

O `grafico.svg` é gerado pelo próprio código (`./bin/ara508 grafico`),
determinístico byte a byte: na demo são 34 lembretes cadastrados na
semana — 13 de manhã, 7 à tarde e 14 à noite.

## Como rodar

Pré-requisito: Rust (cargo). Nenhuma crate externa é baixada — só a
biblioteca padrão.

```sh
./bin/ara508 demo                 # demonstração determinística (JSON)
./bin/ara508 rotina exemplo/rotina.json --data 2026-12-15 --hora 09:30
./bin/ara508 serve                # caixinha em http://127.0.0.1:5080/
./bin/ara508 grafico              # regera assets/grafico.svg
./bin/ara508 --version
```

Ou pelos atalhos do `Makefile`: `make build`, `make test`, `make demo`,
`make serve`, `make grafico`, `make assets`, `make check`, `make clean`.

### O arquivo de rotina

Um JSON cadastrado por você ou pela família — veja
[`exemplo/rotina.json`](exemplo/rotina.json). Campos principais:
`pessoa`, `remedios[]` (`nome`, `horarios`, `dias` com
`seg ter qua qui sex sab dom`, `observacao`), `compromissos[]` (`titulo`,
`tipo`, `data`, `hora`, `local`, `acompanhante`), `contatos[]` (`nome`,
`relacao`, `telefone`, `prioridade`) e `tomadas[]` (`remedio`, `data`,
`horario`, `marcado_por`). Sem `dias`, o remédio vale para a semana toda.
A referência (`--data`/`--hora`) pode vir no próprio arquivo, em
`referencia`.

## API local (JSON)

| Rota | O que devolve |
|---|---|
| `GET /` | a caixinha da semana com o relógio de parede |
| `GET /api/health` | `{"ok":true,"agente":"ara508","porta":5080}` |
| `GET /api/demo` | o resumo completo da demo (personagem fictícia) |
| `POST /api/rotina` | `{"rotina": {...}, "data": "AAAA-MM-DD", "hora": "HH:MM"}` → resumo do dia; rotina inválida volta `400` com o erro |

## Testes

```sh
make check   # testes + demo + rotina do exemplo + gráfico com diff
```

10 testes de integração cobrem o núcleo (horários, períodos, datas e dia
da semana, lembretes ordenados e marcados, próximos/passados, grade da
semana, cadastros inválidos), a demo e o gráfico determinísticos (com a
ressalva presente) e o servidor (health, demo, POST válido e inválido,
página).

## Privacidade

Tudo fica nesta máquina: o servidor escuta só em `127.0.0.1`, não há
conta, nuvem, CDN nem telemetria, e nenhum dado de saúde sai do arquivo
que você cadastrou. Os dados da demo são fictícios.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [`LICENSE`](LICENSE).
