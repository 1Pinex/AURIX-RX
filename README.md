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
  jogo.
- **Menos memória perdida em placas pequenas:** abaixo de 10 GB, as texturas ficam em blocos menores.
- **Texturas mais rápidas:** descompressão com AVX2 no processador, com volta automática ao caminho
  antigo em processador sem AVX2.
- **Envio leve para a placa** e **quadro preparado mais rápido**.
- **Upscalers:** FSR, Intel XeSS e DLSS (com a placa ou o runtime que cada um precisa).
- **Geração de quadros:** FSR, MVFG (2×, 3× e 4× em qualquer placa) e Intel XeSS.
- **Painel F9 em três toques:** só FPS, painel completo ou escondido.
- **Menu F10 completo** nas cores do AURIX, com exportar e importar configurações.
- **Atualizar pelo aviso:** clique no aviso de versão nova no canto e depois em **Atualizar e
  reiniciar**.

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
- `launcher/`: o código do AURIX Launcher (Rust, egui).
- `patches/`: as mudanças do AURIX no motor, aplicadas em ordem de nome com `git apply` sobre o
  código-base indicado em `.github/workflows/release.yml`.
- `scripts/montar_release.ps1`: monta os zips de uma versão nova.

A compilação completa (motor, shaders e launcher) roda em **Actions > Publicar versão**.

## Licença
GPL-3.0-or-later. Veja [LICENSE](LICENSE) e [NOTICE](NOTICE).
