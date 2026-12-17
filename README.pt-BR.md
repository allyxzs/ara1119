# ARA 1119 · Plano de Saúde Mental

[English](README.md) · **Português** · [Español](README.es.md)

![ARA 1119 Plano de Saúde Mental demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1119 logo" width="96" align="left">

**Um caminho de pedras verde-musgo e dourado: planos semanais graduais de saúde mental que crescem cerca de 10% por semana, só na sua máquina.**

O ARA 1119 monta planos graduais, não prescrições: escolha um foco (sono, movimento, calma, pessoas ou rotina), semanas, minutos por sessão, dias por semana e nível inicial, e ele coloca pedras semana a semana — minutos crescendo cerca de 10% por semana com teto gentil, ações pequenas em rodízio, dias de descanso, pontos de revisão e marcos. Tudo roda localmente: sem conta, sem telemetria, zero dependências (só a biblioteca padrão do Rust).

<br clear="left">

![Plano de Saúde Mental](assets/print.png)

## O que faz

- **Caminho de pedras como herói** — uma pedra verde-musgo por semana subindo até o dourado, numerada com minutos por sessão.
- **Gradual por desenho** — nível inicial 1–2 começa em 60% da meta; crescimento de ~10% por semana, com teto de duas vezes a meta e 60 minutos.
- **Ações pequenas em rodízio** — quatro ações gentis por foco rodam semanalmente, com dias de descanso embutidos.
- **Revisões e marcos** — revisão a cada duas semanas, marcos da metade e final, notas gentis (perder um dia é dado, não fracasso).
- **Página trilíngue** — interface completa em inglês (padrão), português e espanhol, seletor EN/PT/ES visível, preferência salva em `localStorage`.

![Minutos por semana, gerados pelo agente](assets/grafico.svg)

## Exemplo real (demo determinística)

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

Rode com o seu próprio arquivo JSON (veja `exemplo/plano.json`):

```console
$ ./bin/ara1119 plan exemplo/plano.json
$ ./bin/ara1119 plan exemplo/plano.json --json
```

A entrada é um objeto JSON: `focus` (`sleep`, `movement`, `calm`, `social`, `routine`), `weeks` (2–12), `minutesPerDay` (5–60), `daysPerWeek` (1–7) e `startLevel` (1–5).

## Como rodar

Requer toolchain Rust (cargo). Sem crates externas.

```console
./bin/ara1119 demo          # demo offline (plano fictício)
./bin/ara1119 serve         # http://127.0.0.1:11190/
./bin/ara1119 grafico       # assets/grafico.svg
./bin/ara1119 --version
make test
make check
```

## API local

| Rota | Descrição |
|---|---|
| `GET /` | Página trilíngue (EN/PT/ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1119","porta":11190}` |
| `GET /api/demo` | Demo fictícia determinística |
| `POST /api/plan` | Corpo: objeto do plano → semanas, pedras, marcos |

Entrada inválida retorna HTTP 400 com uma mensagem `error` clara.

## Testes

```console
make test
```

9 testes cobrem as regras do núcleo, validação, determinismo da demo e do gráfico, o contrato HTTP e a regra trilíngue (dicionários EN/PT/ES com o mesmo conjunto de chaves, seletor + preferência salva + inglês padrão no HTML servido e os três READMEs linkados entre si).

## Privacidade

Local e privado por desenho: o servidor escuta só em `127.0.0.1:11190`, sem CDN, sem telemetria, sem conta e sem requisição externa. O que você digita nunca sai da máquina; a única preferência guardada é o idioma da interface no `localStorage` do navegador. Notas de saúde mental são sensíveis — guarde seus arquivos onde você confia.

## Limites honestos

**Se você está em crise ou pensando em se machucar, procure ajuda profissional ou o serviço de emergência local agora mesmo.** É um montador gradual de rotina com regras simples de crescimento — **não é terapia, diagnóstico, tratamento nem prescrição**. Ele não conhece sua saúde, medicação ou histórico, e um plano não é cuidado. Se os sintomas persistirem ou piorarem, fale com um profissional de saúde qualificado. O plano da demo é fictício, com data de referência fixa (2026-12-17).

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
