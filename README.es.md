# ARA 1119 · Plan de Salud Mental

[English](README.md) · [Português](README.pt-BR.md) · **Español**

![ARA 1119 Plan de Salud Mental demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1119 logo" width="96" align="left">

**Un camino de piedras verde musgo y dorado: planes semanales graduales de salud mental que crecen cerca de 10% por semana, solo en tu máquina.**

ARA 1119 construye planes graduales, no prescripciones: elige un foco (sueño, movimiento, calma, personas o rutina), semanas, minutos por sesión, días por semana y nivel inicial, y coloca piedras semana a semana: minutos creciendo cerca de 10% por semana con un tope amable, acciones pequeñas en rotación, días de descanso, puntos de revisión e hitos. Todo funciona localmente: sin cuenta, sin telemetría, cero dependencias (solo la biblioteca estándar de Rust).

<br clear="left">

![Plan de Salud Mental](assets/print.png)

## Qué hace

- **Camino de piedras como héroe** — una piedra verde musgo por semana subiendo hacia el dorado, numerada con minutos por sesión.
- **Gradual por diseño** — nivel inicial 1–2 empieza en 60% de la meta; crecimiento de ~10% por semana, con tope de dos veces la meta y 60 minutos.
- **Acciones pequeñas en rotación** — cuatro acciones amables por foco rotan semanalmente, con días de descanso incorporados.
- **Revisiones e hitos** — revisión cada dos semanas, hitos de mitad y final, notas amables (perder un día es un dato, no un fracaso).
- **Página trilingüe** — interfaz completa en inglés (por defecto), portugués y español, selector EN/PT/ES visible, preferencia guardada en `localStorage`.

![Minutos por semana, generados por el agente](assets/grafico.svg)

## Ejemplo real (demo determinista)

```console
$ ./bin/ara1119 demo
ARA 1119 Mental Health Plan — demo (fictional plan) (2026-12-17)
Focus: calm · 6 weeks · 4 days/week · start level 2
Total: 204 minutes in 24 sessions · final step 11 min

Stepping stones:
  week  1   6 min x 4  calm_breathing         rest 3  intensity 2
  week  2   7 min x 4  calm_grounding         rest 3  intensity 2  [review]
  week  3   8 min x 4  calm_pause             rest 3  intensity 3  [halfway]
  week  4   9 min x 4  calm_nature            rest 3  intensity 3  [review]
  week  5  10 min x 4  calm_breathing         rest 3  intensity 4
  week  6  11 min x 4  calm_grounding         rest 3  intensity 4  [review]  [final]
Notes: gentle, rest, review, professional
  ...
```

Ejecútalo con tu propio archivo JSON (ver `exemplo/plano.json`):

```console
$ ./bin/ara1119 plan exemplo/plano.json
$ ./bin/ara1119 plan exemplo/plano.json --json
```

La entrada es un objeto JSON: `focus` (`sleep`, `movement`, `calm`, `social`, `routine`), `weeks` (2–12), `minutesPerDay` (5–60), `daysPerWeek` (1–7) y `startLevel` (1–5).

## Cómo ejecutarlo

Requiere toolchain de Rust (cargo). Sin crates externas.

```console
./bin/ara1119 demo          # demo sin conexión (plan ficticio)
./bin/ara1119 serve         # http://127.0.0.1:11190/
./bin/ara1119 grafico       # assets/grafico.svg
./bin/ara1119 --version
make test
make check
```

## API local

| Ruta | Descripción |
|---|---|
| `GET /` | Página trilingüe (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1119","porta":11190}` |
| `GET /api/demo` | Demo ficticia determinista |
| `POST /api/plan` | Cuerpo: objeto del plan → semanas, piedras, hitos |

Una entrada inválida devuelve HTTP 400 con un mensaje `error` claro.

## Pruebas

```console
make test
```

9 pruebas cubren las reglas del núcleo, la validación, el determinismo de la demo y del gráfico, el contrato HTTP y la regla trilingüe (diccionarios EN/PT/ES con el mismo conjunto de claves, selector + preferencia guardada + inglés por defecto en el HTML servido y los tres README enlazados entre sí).

## Privacidad

Local y privado por diseño: el servidor escucha solo en `127.0.0.1:11190`, sin CDN, sin telemetría, sin cuenta y sin peticiones externas. Lo que escribes nunca sale de la máquina; la única preferencia guardada es el idioma de la interfaz en el `localStorage` del navegador. Las notas de salud mental son sensibles: guarda tus archivos donde confíes.

## Límites honestos

**Si estás en crisis o pensando en hacerte daño, busca ayuda profesional o los servicios de emergencia locales ahora mismo.** Es un constructor gradual de rutina con reglas simples de crecimiento: **no es terapia, diagnóstico, tratamiento ni prescripción**. No conoce tu salud, medicación ni historia, y un plan no es atención. Si los síntomas persisten o empeoran, habla con un profesional de salud calificado. El plan de la demo es ficticio, con fecha de referencia fija (2026-12-17).

## Licencia

MIT © 2026 allyxzs — ver [LICENSE](LICENSE).
