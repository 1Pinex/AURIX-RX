# AURIX RX v0.4.1
**Gráfico de volta ao nível do Vodka, ruas que carregam inteiras e mapa que abre e fecha na hora.**

## Novidades da v0.4.1

**Mapa e streaming**
- Streaming elástico: quando o jogo pede muita memória de uma vez (abrir ou fechar o mapa, voltar por uma rua) e a placa tem espaço, o limite cresce na hora e depois volta ao normal
- O streaming volta ao tamanho do próprio jogo nas placas de 8 GB (era 2000 MB, o mínimo), que deixava a rua carregando aos poucos e o mapa lento
- Quando o jogo é recusado muitas vezes seguidas, ele cede a vez para o que libera memória, em vez de girar em vão

**Placas com pouca memória de vídeo**
- Abaixo de 10 GB, as texturas ficam em blocos de 32 MB em vez de 64 MB: sobra menos espaço vazio na placa
- RX 5500 XT, RX 5300 e RX 400/500: a recomendação dá mundo mais leve, um passo a mais de FSR e filtro 4×, mesmo com 8 GB
- Processadores de 9 a 16 threads (como o Ryzen 7 5700X): 8 tarefas de leitura de disco em vez de uma por thread, para sobrar processador para o jogo

**Gráfico**
- Placas de 8 GB: texturas 1 nível abaixo (eram 2), distância 80% (era 50%), pedestres e trânsito 65%, como o perfil Desempenho do Vodka
- Se a placa encher, a camada baixa mais um nível de textura sozinha
- Texturas com os dois ajustes de detalhe que o jogo pede, como no console (antes um era ignorado)
- Novo **Filtro de textura** (4×, 8×, 16× ou o do jogo): chão e ruas mais nítidos vistos de lado. 8× por padrão
- Quem estava com a configuração de fábrica da 0.4.0 passa para a nova sozinho, uma vez. Quem mudou esses valores mantém os seus

**Launcher**
- Atualizar pelo aviso: clique em "vX.Y.Z disponível" no canto e depois em **Atualizar e reiniciar**. Ele baixa, instala e abre de novo sozinho

Sombras, luz e shaders continuam os mesmos.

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
