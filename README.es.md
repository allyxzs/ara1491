<p align="center"><img src="assets/demo.gif" alt="ARA 1491 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1491 logo" width="120"></p>

# ARA 1491 — Calendario del Cielo

**Todo el año de cielo en una sola rueda: lunas, picos de meteoros y marcadores de estación, puntuados y con recordatorios — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1491/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1491 planifica un año de observación del cielo. Para cualquier año de 2000 a 2100 calcula las lunas nueva y llena desde el ciclo sinódico (anclado en la luna nueva del 2000-01-06), ubica los picos típicos de nueve lluvias de meteoros y los cuatro marcadores de estación, puntúa cada evento para tu hemisferio y para la interferencia de la luz lunar en el pico, aplica tus filtros (categorías, nota mínima) y calcula la fecha de recordatorio de cada evento según la anticipación elegida. El plan se exporta a iCalendar (`.ics`) con alarmas, desde la CLI, la API o la página web.

- Rueda-calendario del cielo: cada evento trazado por su día del año, clic para inspeccionar
- Nota de meteoros desde el ZHR típico, bono/penalización de hemisferio y penalización por luz lunar
- Fechas de recordatorio + exportación `.ics` con `VALARM` en tu anticipación
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1491](assets/print.png)

## Gráfico generado por el propio código

![grafico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1491 demo
./bin/ara1491 plan exemplo/ano.json
./bin/ara1491 ics exemplo/ano.json > cielo-2027.ics
./bin/ara1491 grafico assets/grafico.svg
./bin/ara1491 serve   # http://127.0.0.1:14910
make check
```

## Demo determinista

```text
ARA 1491 — Sky Calendar (demo, reference 2026-12-18) · year 2027 · south · lead 3d
- 2027-01-03 quadrantids        meteor  score  7.08 reminder 2026-12-31 moonlight 19%
- 2027-01-07 new_moon           moon    score  8.50 reminder 2027-01-04 moonlight 0%
- 2027-01-22 full_moon          moon    score  7.00 reminder 2027-01-19 moonlight 100%
34 events · best new_moon on 2027-01-07 (8.50) · by month [3, 2, 3, 2, 3, 3, 3, 4, 3, 2, 2, 4]
```

## Ejemplo de entrada

Mira [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. `{"year":2027,"lead_days":3,"min_score":5.0,"hemisphere":"south","categories":["moon","meteor","season"]}` — solo `year` es obligatorio.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1491","porta":14910}` |
| GET | `/api/demo` | plan demo determinista (2027, hemisferio sur) |
| POST | `/api/plan` | planifica un año desde el JSON anterior |
| GET | `/api/ics` | plan demo en iCalendar con alarmas de recordatorio |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

## Privacidad

Se ejecuta solo en `127.0.0.1:14910`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Las fechas son aproximaciones de planificación, no una efeméride: las lunas vienen de la aritmética del ciclo sinódico, los picos de meteoros usan sus fechas típicas de calendario y los marcadores de estación pueden variar un día. Las notas son una heurística local (ZHR típico, hemisferio, luz lunar aproximada), no un pronóstico de visibilidad: no se modelan el clima ni la contaminación lumínica. Confirma horarios exactos y visibilidad local en un almanaque oficial antes de viajar.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
