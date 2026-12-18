<p align="center"><img src="assets/demo.gif" alt="ARA 1491 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1491 logo" width="120"></p>

# ARA 1491 — Calendário do Céu

**O ano inteiro de céu numa roda só: luas, picos de meteoros e marcos das estações, pontuados e com lembretes — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1491/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1491 planeja um ano de observação do céu. Para qualquer ano de 2000 a 2100, calcula as luas nova e cheia a partir do ciclo sinódico (ancorado na lua nova de 2000-01-06), posiciona os picos típicos de nove chuvas de meteoros e os quatro marcos das estações, pontua cada evento para o seu hemisfério e para a interferência do luar no pico, aplica seus filtros (categorias, nota mínima) e calcula a data de lembrete de cada evento a partir da antecedência escolhida. O plano exporta para iCalendar (`.ics`) com alarmes, pela CLI, pela API ou pela página web.

- Roda-calendário do céu: cada evento plotado pelo dia do ano, clique para inspecionar
- Nota dos meteoros a partir do ZHR típico, bônus/penalidade de hemisfério e penalidade de luar
- Datas de lembrete + exportação `.ics` com `VALARM` na sua antecedência
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1491](assets/print.png)

## Gráfico gerado pelo próprio código

![grafico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1491 demo
./bin/ara1491 plan exemplo/ano.json
./bin/ara1491 ics exemplo/ano.json > ceu-2027.ics
./bin/ara1491 grafico assets/grafico.svg
./bin/ara1491 serve   # http://127.0.0.1:14910
make check
```

## Demo determinística

```text
ARA 1491 — Sky Calendar (demo, reference 2026-12-18) · year 2027 · south · lead 3d
- 2027-01-03 quadrantids        meteor  score  7.08 reminder 2026-12-31 moonlight 19%
- 2027-01-07 new_moon           moon    score  8.50 reminder 2027-01-04 moonlight 0%
- 2027-01-22 full_moon          moon    score  7.00 reminder 2027-01-19 moonlight 100%
34 events · best new_moon on 2027-01-07 (8.50) · by month [3, 2, 3, 2, 3, 3, 3, 4, 3, 2, 2, 4]
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. `{"year":2027,"lead_days":3,"min_score":5.0,"hemisphere":"south","categories":["moon","meteor","season"]}` — só `year` é obrigatório.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1491","porta":14910}` |
| GET | `/api/demo` | plano demo determinístico (2027, hemisfério sul) |
| POST | `/api/plan` | planeja um ano a partir do JSON acima |
| GET | `/api/ics` | plano demo em iCalendar com alarmes de lembrete |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:14910`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

As datas são aproximações de planejamento, não uma efeméride: as luas vêm da aritmética do ciclo sinódico, os picos de meteoros usam as datas típicas de calendário e os marcos das estações podem variar um dia. As notas são uma heurística local (ZHR típico, hemisfério, luar aproximado), não uma previsão de visibilidade — clima e poluição luminosa não são modelados. Confirme horários exatos e visibilidade local num almanaque oficial antes de viajar.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
