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
- **Ajuste por placa:** o launcher lê a placa e a RAM e sugere a configuração que cabe nelas.
- **Streaming elástico:** quando o jogo pede mais memória de streaming de uma vez (abrir ou fechar
  o mapa, voltar por uma rua) e a placa tem espaço, o limite cresce na hora e depois volta ao do
  jogo. Ruas carregam inteiras e o mapa abre e fecha sem ficar esperando. Se o jogo for recusado
  muitas vezes seguidas, ele cede a vez para as tarefas que liberam memória, em vez de girar em vão.
- **Menos memória perdida em placas pequenas:** abaixo de 10 GB, as texturas ficam em blocos de
  32 MB em vez de 64 MB, o que sobra menos espaço vazio na placa.
- **Texturas mais rápidas:** a descompressão das texturas usa AVX2 no processador, de 2,5 a 3,4
  vezes mais rápida, e volta sozinha ao caminho antigo em processador sem AVX2.
- **Envio leve para a placa:** cópias que já chegam em ordem vão direto, e a memória de envio
  parada volta ao sistema.
- **Quadro preparado mais rápido:** o motor descarta de cara as buscas de descritores que não
  podem bater e deixa vários núcleos lerem os descritores guardados ao mesmo tempo.
- **Compilação otimizada:** o motor é compilado como um programa só (LTO completo).
- **Painel F9 em três toques:** só FPS, painel completo ou escondido.
- **Atualizar pelo aviso:** clique no aviso de versão nova no canto e depois em **Atualizar e
  reiniciar**.
- **Menu F10 e painel F9 nas cores do AURIX:** fundo escuro, vermelho do AURIX como destaque,
  barra vermelha na opção escolhida e linha vermelha sob o título.
- **Botões que trocam na hora:** com os ícones em Automático, os botões na tela mudam para
  teclado, PlayStation ou Xbox conforme o que você usa por último, também com o controle ligado
  depois de abrir o jogo.
- Sombras, luz e shaders são os do código-base, sem mudança.

Feito sobre o LumeGX-RDNA1 e com partes do Vodka NoMesh e do VIctory Bogdy, todos software livre GPL-3.0.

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
O launcher procura uma versão nova ao abrir. Quando houver, o aviso no canto mostra **vX.Y.Z
disponível · clique para atualizar**: clique nele e em **Atualizar e reiniciar**. Ele baixa,
instala por cima da pasta e abre de novo. Suas configurações, saves e o
cache de shaders ficam como estão.

## Configuração AURIX (padrão)
| Opção | Valor |
|---|---|
| Resolução | 1920x1080, tela cheia sem bordas |
| Upscaler | FSR Qualidade, nitidez 0,6 |
| Texturas | 1 nível abaixo (a camada baixa mais um sozinha se a placa encher) |
| Streaming | padrão do jogo, elástico |
| Distância | 80% |
| Pedestres e trânsito | 65% cada |
| Geração de quadros | desligada (na RX 5700 XT ela tira FPS real) |
| Luz de interiores | ligada (sem ray tracing os interiores ficariam escuros) |
| Espera por pipeline | 4 ms por quadro |

Na v0.4.0 (streaming em 2000 MB, texturas 2 níveis abaixo, distância 50%) a RX 5700 XT + Ryzen 7
5700X fez **17 a 25 FPS reais na cidade** com uns 6 GB de memória de vídeo, mas com ruas carregando
aos poucos e o mapa lento. A v0.4.1 volta o streaming ao do jogo e a distância perto da do Vodka;
quem estava com a configuração de fábrica da 0.4.0 passa para a nova sozinho, uma vez. Quem mudou
algum desses valores mantém os seus.

A partir da v0.4.4, um objeto cujo pipeline ainda não ficou pronto espera no máximo 4 ms por
quadro e aparece um ou dois quadros depois, em vez de segurar o quadro até o pipeline ficar pronto
(eram as quedas curtas para 1 FPS ao entrar numa área nova). Mais threads preparam os pipelines
ao lado do jogo em processadores de 12 threads ou mais. Quem já usava 8 ou 16 ms mantém o seu.

A v0.4.5 deixa a geração de quadros com um ritmo mais estável em movimento rápido, suaviza o
brilho do sol na lente (opção **Brilho do sol na lente**, também no F10 > Imagem), completa o
menu F10 com as opções do launcher e traz um visual novo para o launcher, com fundo translúcido
(desligável em Ferramentas > Este launcher).

## Ajuste automático por placa
Na primeira abertura, e no botão **Configurações recomendadas** da página Jogo, o launcher lê a
placa, a tela e a RAM e propõe as opções. A ideia é o jogo ocupar no máximo uns 3/4 da memória
de vídeo. **Restaurar padrão** volta para a configuração de 8 GB.

| Memória da placa | Texturas | Streaming | Distância / pedestres / trânsito |
|---|---|---|---|
| 9 GB ou mais | completas | padrão do jogo, elástico | 100% / 75% / 75% |
| 7 a 9 GB (8 GB) | 1 nível abaixo | padrão do jogo, elástico | 80% / 65% / 65% |
| 5 a 7 GB (6 GB) | 2 níveis abaixo | 2500 MB | 60% / 40% / 40% |
| menos de 5 GB (4 GB) | 2 níveis abaixo | 2000 MB | 40% / 25% / 25% |

Com menos de 24 GB de RAM, a distância fica em no máximo 60% e pedestres e trânsito em 40%.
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
(LumeGX-RDNA1, a `main` depois do PR #45, commit `e9e35c8`).
- `launcher/`: o código do AURIX Launcher. Copie para `apps/aurix-launcher` do código-base e
  adicione ao `members` do `Cargo.toml` da raiz. `cargo build --release -p aurix-launcher`.
  O painel de desempenho do launcher (`launcher/src/perf.rs`: FPS medido no `logs\play.log`,
  FPS estimado e uso de memória de vídeo com "Ajustar para caber") segue a ideia do medidor de
  memória de vídeo do Vodka (skuza-oss, `budget.ts`), GPL-3.0-or-later.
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
- `patches/larp-orcamento-elastico.patch`: o orçamento de streaming do jogo cresce em passos de
  32 MB enquanto ele é recusado e a placa tem espaço abaixo da meta, e volta ao do jogo depois de
  300 quadros calmos ou com a placa cheia. Só com o orçamento do próprio jogo (sem
  `--stream-budget`); `LARP_STREAM_ELASTIC=0` desliga. Depois de 16 recusas seguidas sem nada
  liberado, cada nova recusa cede a vez da thread (larpcity #6659). Adaptado do Vodka (LarpCity PR
  #5691), GPL-3.0-or-later.
- `patches/larp-pouca-vram.patch`: blocos de textura de 32 MB em placas com menos de 10 GB (ou com
  menos de 4 GB livres abaixo da meta na primeira textura); `LARP_TEXHEAP_BLOCK_MB` escolhe outro
  tamanho. Adaptado do Vodka (#871), GPL-3.0-or-later.
- `patches/larp-nitidez.patch`: as texturas usam os dois ajustes de detalhe que o jogo dá a cada
  amostrador (o segundo era ignorado), como no console; `LARP_SECONDARY_BIAS=0` volta ao antigo. E
  `LARP_ANISOTROPY=<2..16>` dá um mínimo de filtro anisotrópico aos amostradores anisotrópicos do
  jogo (o launcher escolhe 8× em placas de 8 GB). Adaptado do Vodka (PR #1578) e do VIctory Bogdy
  (ByBogdy/victory-bogdy v2.4.0), GPL-3.0-or-later.
- `patches/larp-volta-rapida.patch`: mapa, menu de pausa e carregar jogo mais rápidos. Os blocos
  zlib já descompactados ficam na RAM para o mesmo pedido (até 512 MB com 32 GB;
  `LARP_INFLATE_CACHE_MB`). Com `LARP_ARENA_KEEP=<MB>` (desligado por padrão: com ele, partes do
  mundo piscaram em movimento numa RX 5700 XT), a memória de streaming devolvida fica reservada
  para o próximo pedido do mesmo tamanho.
  Com `LARP_DSTORAGE_STEADY=<n>`, só as `n` primeiras tarefas de leitura pegam pedidos sempre; as
  outras entram quando mais de 2×`n` pedidos esperam (o launcher põe 8 em processadores de 9 a 16
  threads). Adaptado do Vodka (skuza-oss: warm pool do larpcity #6758 e `inflate_cache`),
  GPL-3.0-or-later.
- `patches/larp-marca-aurix.patch`: o nome AURIX no lugar de LARP no que aparece para quem joga:
  título da janela, título do menu F10 e textos que citam o programa. Numa instalação, o
  `larp.exe` compilado vai como `bin\aurix.exe` (o launcher ainda aceita o `larp.exe` da 0.4.1 e o
  apaga depois de atualizar). O código, os créditos e a licença continuam os do LumeGX-RDNA1.
- `patches/larp-xess-no-menu.patch`: no menu F10, a geração de quadros Intel XeSS (2x a 4x) em
  Quadros e a versão do FSR em Upscaling, guardadas no arquivo do menu e lidas pelo launcher, que
  mostra o mesmo que o F10.
- `patches/larp-z-barra-vermelha.patch`: a barra de "Compilando pipelines" no vermelho do launcher.
- `patches/larp-z-pouca-ram.patch`: em PCs com menos de 24 GB de RAM, o cache de blocos já
  descomprimidos guarda até 128 MB (eram 192) e a fila de gravação do cache em disco até 64 MB
  (eram 256). Em PCs de 24 GB ou mais nada muda.
- `scripts/montar_release.ps1`: monta os zips de uma versão nova (`bin\aurix.exe`).

Aplique os patches com `git apply` no código-base (LumeGX-RDNA1 `e9e35c8`) e compile com
`cargo build --release --locked -p larp`. O build também compila os shaders de substituição em
`target\shader-replace`; numa instalação, eles vão para `bin\shader-replace-aurix`, e o
`target\release\larp.exe` vai como `bin\aurix.exe`.

## Licença
GPL-3.0-or-later, como o código em que é baseado. Veja [LICENSE](LICENSE).
