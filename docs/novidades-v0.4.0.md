# AURIX RX v0.4.0
**Mais fluidez e menos memória de vídeo, com o mesmo visual de sombras, luz e shaders.**

## Novidades da v0.4.0

**Desempenho**
- Texturas descomprimidas com AVX2 no processador, de 2,5 a 3,4 vezes mais rápido (volta sozinho ao caminho antigo em processador sem AVX2)
- Envio de dados para a placa mais leve, e a memória de envio parada volta ao sistema
- Quadro preparado mais rápido: o motor descarta de cara buscas que não podem bater e usa vários núcleos ao mesmo tempo
- Motor compilado como um programa só (LTO completo)

**Memória de vídeo**
- Na RX 5700 XT 8 GB, a memória de vídeo ficou em torno de 6 GB nos testes, sem mexer nos gráficos
- Ajuste por placa: o launcher sugere a configuração conforme a memória da sua placa

**Visual e controles**
- Menu **F10** e painel **F9** nas cores do AURIX: fundo escuro, vermelho como destaque, barra na opção escolhida e linha sob o título
- **F9** em três toques: só FPS, painel completo ou escondido
- Ícones dos botões que trocam na hora: no Automático, mudam para teclado, PlayStation ou Xbox conforme o que você usa, também com o controle ligado depois de abrir o jogo

Sombras, luz e shaders continuam os mesmos.

## Requisitos
- Windows 10 ou 11 de 64 bits, com driver de vídeo recente
- 16 GB de RAM (32 GB recomendado)
- Sua própria cópia do jogo: nenhum arquivo do jogo vem no projeto

## Como instalar
1. Baixe o **AURIX-RX-v0.4.0.zip** e extraia num SSD, fora do OneDrive
2. Abra o **AURIX Launcher.exe** e aceite baixar os componentes
3. Escolha a pasta do jogo e clique em **JOGAR**

**Já tem o AURIX?** Ferramentas > Procurar agora > Atualizar.

---
Projeto em desenvolvimento. Testou em outra placa? Abra uma issue com a placa, o processador e o FPS do F9.
Código aberto (GPL-3.0), baseado no LumeGX-RDNA1 e com partes do Vodka.
