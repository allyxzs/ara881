<p align="center"><img src="assets/demo.gif" alt="ARA 881 — a trilha tracejada se desenhando até o X do tesouro" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 881" width="120"></p>

# ARA 881 · Caça ao Tesouro

**Pistas, mapas e equipes — a caça inteira desenhada na sua máquina, sem nuvem.**

Parte da família ARA 8xx (Criação & Mídia). Um agente local e privado, em
Rust só com a biblioteca padrão (zero crates externas), que monta uma caça
ao tesouro completa: trilha de pistas com charadas, códigos textuais para
conferir na chegada, mapa da ilha em SVG, equipes, tempo, placar e o
gabarito que só o organizador vê.

## O que faz

- **Trilha determinística por semente** — a mesma semente sempre embaralha
  os esconderijos do mesmo jeito; troque a semente e a caça muda inteira.
- **Catálogo de 12 esconderijos da ilha** (Pedra da Caveira, Caverna do
  Eco, Farol Quebrado…) cada um com charada e dica próprias — ou **locais
  seus** (quintal, escola, escritório) informados no JSON.
- **3 a 10 paradas**, pontos crescentes e **300 pontos no tesouro** final.
- **Código textual por pista** (`ARA881-XQBI28-5`) com dígito de
  conferência e uma grade 11×11 estilo QR para imprimir e colar no local.
- **Mapa SVG da ilha** gerado pelo próprio código: costa, mata, montanha,
  palmeiras, trilha tracejada, X vermelho e rosa dos ventos.
- **Equipes e tempo**: até 8 equipes, cronômetro da largada na página e
  placar com bônus de 2 pontos por minuto restante e −30 por dica extra.
- **Gabarito separado** (`--gabarito`): locais e dicas, só no terminal de
  quem organiza.

## Demo (saída real, determinística)

```console
$ ./bin/ara881 demo
ARA 881 · Caça ao Tesouro — demo determinística
Ilha do Papagaio · semente 42 · 6 paradas · 2164 passos de pirata · 1000 pontos · 60 min
Equipes: Tubarões, Sereias, Piratas do Quintal
  Pista 1 (100 pts): Sorrio sem lábios e vigio a ilha com olhos vazios.
      código ARA881-XQBI28-5
      #.##..#.#.#
      .#.......#.
      #.#..##.#.#
      ...
  Pista 6 (300 pts) ★: Onde o navio dorme sem cama e a areia guarda pegadas de ferro?
      código ARA881-UZGKSU-5
```

E o gabarito da demo (`./bin/ara881 demo --gabarito`), que as equipes não veem:

```console
GABARITO — Ilha do Papagaio (semente 42)
1. Pedra da Caveira [ARA881-XQBI28-5] — Na cavidade do olho esquerdo da pedra.
2. Baía dos Caranguejos [ARA881-0IBYIW-8] — Sob a pedra com algas, na maré baixa.
3. Caverna do Eco [ARA881-HX5H8E-3] — Atrás da pedra lisa na entrada da caverna.
4. Floresta dos Sussurros [ARA881-5I10BV-9] — No oco da árvore mais grossa da clareira.
5. Palmeira Torta [ARA881-EA09XX-0] — Na sombra da palmeira inclinada, entre as raízes.
6. Praia da Âncora [ARA881-UZGKSU-5] ★ TESOURO — Perto da âncora enferrujada, sob a concha grande.
```

<p align="center"><img src="assets/print.png" alt="O mapa enrolado da Ilha do Papagaio sobre a mesa do capitão" width="820"></p>

<p align="center"><img src="assets/grafico.svg" alt="Mapa SVG da caça gerado pelo código" width="820"></p>

## Como rodar

Requer apenas Rust (cargo). Nada é baixado: zero dependências.

```bash
./bin/ara881 demo                                   # demonstração fixa
./bin/ara881 gerar exemplo/caca.json --mapa mapa.svg --gabarito
./bin/ara881 pontuar exemplo/caca.json --achadas 6 --dicas 1 --restam 12
# Placar: 1000 pts de pistas + 24 de bônus de tempo − 30 de dicas = 994 pts
./bin/ara881 grafico assets/grafico.svg             # mapa SVG da demo
./bin/ara881 serve                                  # http://127.0.0.1:8810
make check                                          # testes + gráfico byte a byte
```

O arquivo de configuração (`exemplo/caca.json`) aceita `tema`, `semente`,
`paradas`, `tempo_min`, `equipes` e, opcionalmente, `locais` com os
esconderijos reais da sua festa:

```json
{"tema": "Festa no Quintal", "semente": 3, "paradas": 4, "tempo_min": 40,
 "equipes": ["Azul", "Verde"],
 "locais": ["Garagem", "Jardim", "Varanda", "Cozinha", "Portão"]}
```

## A página: o mapa enrolado

`serve` abre em `127.0.0.1:8810` o mapa do tesouro enrolado sobre a mesa
do capitão: rolos de pergaminho nas bordas, ilha pirata desenhada à mão
com navio, palmeiras, montanha e caveira, trilha tracejada animada, X
vermelho pulsante e uma bússola de latão cuja agulha gira ao clicar.
Abaixo, os cartões de pista rasgados (dica escondida, para o organizador),
o cronômetro da largada e o placar das equipes.

## API JSON (local)

| Rota | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara881","porta":8810}` |
| `GET /api/demo` | a caça da demo em JSON |
| `POST /api/gerar` | corpo JSON de configuração → caça gerada (ou `400 {"erro": …}`) |

## Testes

```bash
cargo test   # núcleo, determinismo, códigos/QR, placar, gabarito, gráfico e rotas
```

## Privacidade

Tudo roda na sua máquina: o servidor escuta só em `127.0.0.1`, sem rede
externa, sem CDN, sem telemetria e sem contas. Nomes de equipes e locais
nunca saem do computador.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
