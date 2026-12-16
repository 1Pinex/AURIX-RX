# AURIX RX v0.4.1
**Mais FPS na linha RX, gráfico de volta ao nível do Vodka, ruas que carregam inteiras e mapa que abre e fecha na hora.**

## Novidades da v0.4.1

**Desempenho**
- Motor novo: o AURIX agora sai da versão mais recente do LumeGX-RDNA1, com os ganhos medidos na RX 5700 XT (sombras do sol de 4,3 para 0,65 ms por quadro, luz dos postes na neblina fora, luz das sondas de tela sem ray tracing, shaders mais leves de iluminação, tecido e sombras, menos espera do processador)
- Lotes de 128 desenhos de malha (eram 32): de 1,5 a 2,5 FPS a mais nas ruas mais pesadas
- Placas de 8 GB: distância de desenho 60%, pedestres e trânsito 50%, mais leve que o teste anterior
- Na primeira vez que abrir, o jogo monta os shaders de novo: o carregamento demora mais só nessa vez

**Mapa e streaming**
- Streaming elástico: quando o jogo pede muita memória de uma vez (abrir ou fechar o mapa, voltar por uma rua) e a placa tem espaço, o limite cresce na hora e depois volta ao normal
- O streaming volta ao tamanho do próprio jogo nas placas de 8 GB (era 2000 MB, o mínimo), que deixava a rua carregando aos poucos e o mapa lento
- Quando o jogo é recusado muitas vezes seguidas, ele cede a vez para o que libera memória, em vez de girar em vão
- Mapa, menu de pausa e carregar jogo mais rápidos (a tela preta e cinza antes de abrir), como no Vodka:
  - a memória que o jogo devolve fica pronta para o próximo uso (até 512 MB), em vez de ir ao Windows e voltar zerada
  - o que o jogo já descompactou fica guardado na RAM (até 512 MB com 32 GB), e abrir o mapa de novo não refaz o trabalho
  - processadores de 9 a 16 threads (como o Ryzen 7 5700X): 8 tarefas de leitura de disco na rua, como no teste da 0.4.1, e uma por thread quando o jogo pede muito de uma vez (mapa, menu, carregar jogo), como no Vodka

**Placas com pouca memória de vídeo**
- Abaixo de 10 GB, as texturas ficam em blocos de 32 MB em vez de 64 MB: sobra menos espaço vazio na placa
- RX 5500 XT, RX 5300 e RX 400/500: a recomendação dá mundo mais leve, um passo a mais de FSR e filtro 4×, mesmo com 8 GB

**Gráfico**
- Placas de 8 GB: texturas 1 nível abaixo (eram 2)
- Se a placa encher, a camada baixa mais um nível de textura sozinha
- Texturas com os dois ajustes de detalhe que o jogo pede, como no console (antes um era ignorado)
- Novo **Filtro de textura** (4×, 8×, 16× ou o do jogo): chão e ruas mais nítidos vistos de lado. 8× por padrão
- Nitidez do FSR em 0,4 (era 0,6), para suavizar o contorno na borda das sombras
- Nova opção **Luz dentro de casa à noite**: Suave por padrão, com um pouco mais de luz num cômodo com a luz apagada e cantos menos escuros
- Quem estava com a configuração de fábrica da versão anterior passa para a nova sozinho, uma vez. Quem mudou esses valores mantém os seus

**Launcher**
- Novo **painel de desempenho** na tela inicial e em Qualidade, como o do Vodka:
  - **FPS estimado** para as configurações escolhidas, que muda na hora quando você mexe em algo. Depois da primeira partida de mais de um minuto, ele passa a se basear no FPS que a sua placa fez de verdade
  - **Última sessão**: a média de FPS, o 1% mais baixo e quanto tempo você jogou, lidos do registro do jogo
  - **Ao vivo**: com o launcher aberto durante o jogo, o FPS e o tempo por quadro a cada 5 segundos, com um gráfico dos últimos minutos
  - **Memória de vídeo**: quanto as configurações ocupam, parte por parte, contra o que a placa tem. Se passar do limite, **Ajustar para caber** alivia as opções mais pesadas, e **Desfazer** volta como estava
- Em Qualidade, a linha embaixo das predefinições explica a que está escolhida
- O destaque na tela inicial mostra a sua placa e a memória dela, em vez de um nome fixo
- O brilho do botão JOGAR ficou vermelho (estava verde)
- DLSS pelo HelixSR nas RX 5000: o aviso agora diz o certo. Em Qualidade ele roda com o FPS do FSR Equilibrado e imagem mais limpa; o modo Nativo (DLAA) aparece marcado como muito lento
- Atualizar pelo aviso: clique em "vX.Y.Z disponível" no canto e depois em **Atualizar e reiniciar**. Ele baixa, instala e abre de novo sozinho

## Requisitos
- Windows 10 ou 11 de 64 bits, com driver de vídeo recente
- 16 GB de RAM (32 GB recomendado)
- Sua própria cópia do jogo: nenhum arquivo do jogo vem no projeto

## Como instalar
1. Baixe o **AURIX-RX-v0.4.1.zip** e extraia num SSD, fora do OneDrive
2. Abra o **AURIX Launcher.exe** e aceite baixar os componentes
3. Escolha a pasta do jogo e clique em **JOGAR**

**Já tem o AURIX?** Ferramentas > Procurar agora > Atualizar.

---
Projeto em desenvolvimento. Testou em outra placa? Abra uma issue com a placa, o processador e o FPS do F9.
Código aberto (GPL-3.0), baseado no LumeGX-RDNA1 e com partes do Vodka e do VIctory Bogdy.
