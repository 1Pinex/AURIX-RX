<p align="center"><img src="launcher/assets/icone.png" width="96" alt="AURIX RX"></p>

<h1 align="center">AURIX RX</h1>
<p align="center"><b>by Pinex</b> · launcher e camada gráfica ajustados para placas <b>AMD Radeon (RDNA)</b></p>

<p align="center"><img src="docs/tela-jogo.png" width="720" alt="Tela do launcher"></p>

---

O AURIX RX deixa o jogo jogável numa **AMD Radeon RX 5700 XT (8 GB)**, placa sem mesh shaders e sem
ray tracing, com uma configuração já testada: imagem limpa, sem estourar a memória de vídeo e sem
travar. É um projeto em andamento: novas versões saem aqui e o próprio launcher se atualiza.

> Nenhum arquivo do jogo vem neste projeto. Você precisa da sua própria cópia.

## O que o AURIX traz
- **Ajuste por placa:** o launcher lê a placa e a RAM e sugere a configuração que cabe nelas,
  com a memória de vídeo em cerca de 6 GB numa placa de 8 GB e menos em placas menores.
- **Texturas mais rápidas:** a descompressão das texturas usa AVX2 no processador, de 2,5 a 3,4
  vezes mais rápida, e volta sozinha ao caminho antigo em processador sem AVX2.
- **Envio leve para a placa:** cópias que já chegam em ordem vão direto, e a memória de envio
  parada volta ao sistema.
- **Quadro preparado mais rápido:** o motor descarta de cara as buscas de descritores que não
  podem bater e deixa vários núcleos lerem os descritores guardados ao mesmo tempo.
- **Compilação otimizada:** o motor é compilado como um programa só (LTO completo).
- **Painel F9 em três toques:** só FPS, painel completo ou escondido.
- **Menu F10 e painel F9 nas cores do AURIX:** fundo escuro, vermelho do AURIX como destaque,
  barra vermelha na opção escolhida e linha vermelha sob o título.
- **Botões que trocam na hora:** com os ícones em Automático, os botões na tela mudam para
  teclado, PlayStation ou Xbox conforme o que você usa por último, também com o controle ligado
  depois de abrir o jogo.
- Sombras, luz e shaders são os do código-base, sem mudança.

Feito sobre o LumeGX-RDNA1 e com partes do Vodka NoMesh, ambos software livre GPL-3.0.

## Requisitos
- Windows 10 ou 11, 64 bits, driver de vídeo recente
- RAM: **mínimo 16 GB**, recomendado **32 GB** (de preferência em dois pentes)

### Placas
| Linha | Situação |
|---|---|
| AMD RX 5700 XT | ✅ Testada |
| AMD RX 5500 / 5600 (4 a 6 GB) | Roda, mas com FPS baixo na v0.3.0. Use **Qualidade > Placa leve** (v0.3.1, ainda sem medição nessas placas) |
| AMD RX 6000 / 7000 / 9000 | Deve funcionar, e melhor |
| NVIDIA RTX 20 a 50 | Deve funcionar (com DLSS) |
| GTX 16 / RX 500 / Vega e mais antigas | Provavelmente não |

Testou noutra placa? Abra uma [issue](../../issues) com a placa e o resultado.
- A pasta do jogo (a que tem `game_scarlett_master.exe`)

## Instalação
1. Baixe o `AURIX-RX-vX.Y.Z.zip` da [última versão](../../releases/latest).
2. Extraia num SSD, **fora** do OneDrive (ex.: `C:\Jogos\AURIX-RX`).
3. Abra o `AURIX Launcher.exe`.
4. Na primeira abertura ele oferece baixar o DirectX 12 Agility SDK e o FSR das fontes oficiais
   (uns 95 MB, uma vez só). Aceite.
5. Em **Jogo > Pasta do jogo**, aponte para a pasta do jogo.
6. Aperte **JOGAR**. A primeira partida demora mais, enquanto os shaders são preparados.

Feche programas de papel de parede animado e o navegador com vídeo antes de jogar: eles ocupam
memória de vídeo que faz falta numa placa de 8 GB.

## Atualizações
O launcher procura uma versão nova ao abrir. Quando houver, aparece **Atualizar para vX.Y.Z** na
página Jogo: ele baixa, instala por cima da pasta e abre de novo. Suas configurações, saves e o
cache de shaders ficam como estão.

## Configuração AURIX (padrão)
| Opção | Valor |
|---|---|
| Resolução | 1920x1080, tela cheia sem bordas |
| Upscaler | FSR Qualidade, nitidez 0,6 |
| Texturas | 2 níveis abaixo (cabe nos 8 GB) |
| Distância, pedestres e trânsito | 50% cada (a partir da v0.3.1 o launcher já aplica) |
| Geração de quadros | desligada (na RX 5700 XT ela tira FPS real) |
| Luz de interiores | ligada (sem ray tracing os interiores ficariam escuros) |

Resultado medido na RX 5700 XT + Ryzen 7 5700X: **17 a 25 FPS reais na cidade**, sem estouro de
memória de vídeo numa partida de 49 minutos.

## Ajuste automático por placa
Na primeira abertura, e no botão **Configurações recomendadas** da página Jogo, o launcher lê a
placa, a tela e a RAM e propõe as opções. A ideia é o jogo ocupar no máximo uns 3/4 da memória
de vídeo (uns 6 GB numa placa de 8 GB). **Restaurar padrão** volta para essa mesma configuração.

| Memória da placa | Texturas | Streaming | Distância / pedestres / trânsito |
|---|---|---|---|
| 9 GB ou mais | completas | padrão da camada | 50% / 50% / 50% |
| 7 a 9 GB (8 GB) | 2 níveis abaixo | 2000 MB | 50% / 50% / 50% |
| 5 a 7 GB (6 GB) | 2 níveis abaixo | 2000 MB | 40% / 25% / 25% |
| menos de 5 GB (4 GB) | 2 níveis abaixo | 2000 MB | 30% / 25% / 25% |

Com menos de 24 GB de RAM, a distância fica em no máximo 40% e pedestres e trânsito em 25%.
Placas sem mesh shaders (RX 5000, Vega, GTX) não usam o modo nativo: no máximo FSR Qualidade.
Só a linha de 8 GB foi medida (RX 5700 XT); as outras ainda precisam de teste.

## Placa leve (RX 5500, RX 5600 e parecidas)
Em **Qualidade**, clique em **Placa leve**: FSR Desempenho, texturas 2 níveis abaixo, distância em
40%, pedestres e trânsito em 25%. A imagem fica mais simples em troca de menos peso na placa, no
processador e na memória de vídeo.

## Teclas no jogo
| Tecla | O que faz |
|---|---|
| **F9** | 1º toque: só FPS · 2º toque: painel completo (VRAM, RAM, GPU, upscaler) · 3º toque: esconde |
| **F10** | Menu da camada (gráficos, upscaler, desempenho), com o jogo aberto |

## Problemas comuns
- **Chão embaçado ou rua piscando:** memória de vídeo cheia. Deixe as texturas em "2 níveis abaixo"
  e feche outros programas.
- **O jogo fechou com erro:** o launcher oferece um zip com os logs (sem o seu usuário do Windows)
  para você anexar numa [issue](../../issues).

## Compilar (para quem quer mexer)
O AURIX RX é uma versão modificada de uma camada de compatibilidade de código aberto
(LumeGX-RDNA1, versão `1.0.8-beta.2`).
- `launcher/`: o código do AURIX Launcher. Copie para `apps/aurix-launcher` do código-base e
  adicione ao `members` do `Cargo.toml` da raiz. `cargo build --release -p aurix-launcher`.
- `patches/larp-f9-overlay.patch`: o painel do F9 em três estados.
- `patches/larp-bcpack-avx2.patch`: descompressão das texturas (BCPack) com AVX2, de 2,5 a 3,4
  vezes mais rápida no processador, com volta automática ao caminho antigo em CPU sem AVX2.
  Adaptada do Vodka NoMesh (cgz12345/vodka-legacy v0.8.6), que a trouxe do Vodka (skuza-oss),
  ambos GPL-3.0-or-later.
- `patches/larp-envio-leve.patch`: envio de dados para a placa mais leve. As cópias que já chegam
  em ordem vão direto para a fila de cópia, sem reordenar, e a memória de envio que ficou parada
  por 5 segundos é devolvida (no máximo 4 blocos sobrando). Adaptado do Vodka NoMesh
  (cgz12345/vodka-legacy v0.8.6), GPL-3.0-or-later.
- `patches/larp-quadro-rapido.patch`: cada conjunto de descritores do quadro guarda um filtro dos
  endereços que usa, e uma mudança de memória que não pode tocar nele pula o conjunto sem trancar.
  Os descritores guardados entre quadros são lidos com trava de leitura, então vários núcleos leem
  juntos. Adaptado do Vodka NoMesh (cgz12345/vodka-legacy v0.8.6), GPL-3.0-or-later.
- `patches/larp-compilacao-otimizada.patch`: o perfil `release` passa a LTO completo com uma unidade
  de código (como o perfil `vodka-perf` do Vodka NoMesh). Compila mais devagar.
- `patches/larp-visual-aurix.patch`: o menu F10 e o painel F9 na paleta do AURIX (vermelho como
  destaque, barra na opção escolhida, linha sob o título), na organização do Vodka.
- `patches/larp-botoes-ao-vivo.patch`: os ícones dos botões trocam na hora pelo último aparelho
  usado (teclado e mouse, controle PlayStation ou Xbox). Adaptado do Vodka (skuza-oss, 0.4.6),
  GPL-3.0-or-later.
- `scripts/montar_release.ps1`: monta os zips de uma versão nova.

Aplique os patches com `git apply` no código-base (LumeGX-RDNA1 `v1.0.8-beta.2`) e compile com
`cargo build --release --locked -p larp`.

## Licença
GPL-3.0-or-later, como o código em que é baseado. Veja [LICENSE](LICENSE).
