---
title: ARGVUS Wellness
description: Lembretes privados e locais para pausas dos olhos, água e movimento, numa janela ou no terminal.
---

# ARGVUS Wellness

O ARGVUS Wellness lembra-o de descansar os olhos, beber água e mexer-se. Funciona apenas no seu computador. Não tem acesso à rede e não envia telemetria. Os tempos predefinidos são pontos de partida, não um conselho médico.

O ARGVUS Wellness funciona sem o ambiente de trabalho ARGVUS. Com o ambiente ARGVUS, as cores vêm do tema ativo, e `argvus wellness` executa os mesmos comandos.

```bash
argvus-wellness            # janela, ou a interface de terminal quando não há ecrã disponível
argvus-wellness --gui      # janela
argvus-wellness --tui      # interface de terminal
argvus-wellness status     # temporizadores e água de hoje
```

## Lembretes

Há três lembretes:

- **Cuidado dos olhos**: a cada 20 minutos, uma pausa de 20 segundos. Olhe para algo distante.
- **Hidratação**: a cada 45 minutos. Beba um copo de água (250 ml). Não tem pausa.
- **Movimento**: a cada 60 minutos, uma pausa de 2 minutos. Levante-se e mexa-se.

Cada lembrete tem a sua própria contagem. Só um lembrete está no ecrã de cada vez, e há um minuto de intervalo entre dois deles. Um lembrete volta a contar apenas depois de respondido ou de expirar.

Responda a um lembrete com **Feito**, **Adiar** ou **Ignorar**. Cuidado dos olhos e Movimento têm também **Iniciar pausa**. Na água, **Feito** regista um copo. Um lembrete a que ninguém responde em dois minutos conta como sem resposta.

## Como os lembretes aparecem

A definição **Como aparecem os lembretes** escolhe o estilo:

- **Notificação**: os lembretes são notificações do ambiente de trabalho, com as mesmas respostas como botões. As pausas continuam a abrir como cartão, porque uma pausa precisa de contagem.
- **Cartão no ecrã** (predefinido): um cartão flutuante com as respostas.
- **Pausa em ecrã inteiro**: Cuidado dos olhos e Movimento abrem a pausa em ecrã inteiro de imediato. Hidratação usa o cartão.

Se um cartão não puder abrir, é usada uma notificação do ambiente de trabalho. Prima **Esc** ou feche o cartão para o ignorar.

## Pausas e tempo longe do computador

Se o computador suspender durante 5 minutos ou mais, Cuidado dos olhos e Movimento recomeçam a contagem, porque esteve longe do ecrã. O mesmo acontece se o serviço esteve parado durante 5 minutos ou mais depois de um lembrete ter vencido. Hidratação não é reposta.

## Janela

A janela abre com `argvus-wellness` quando há um ecrã disponível, ou com `argvus-wellness --gui`. Iniciá-la outra vez traz a janela aberta para a frente.

A janela tem cinco páginas: **Resumo**, **Cuidado dos olhos**, **Hidratação**, **Movimento** e **Definições**. O resumo mostra os próximos lembretes, a água de hoje e ações rápidas. A página de Hidratação acrescenta um copo ou outra quantidade, e edita ou remove os registos do dia.

| Tecla | Ação |
|---|---|
| Ctrl+1 a Ctrl+5 | Mudar de página |
| Tab | Mover entre os controlos |
| Enter | Selecionar |
| Ctrl+P | Pausar ou retomar os lembretes |
| F5 | Atualizar |
| Esc | Fechar uma caixa de diálogo, ou fechar a janela |

## Interface de terminal

`argvus-wellness --tui` abre a interface de terminal. Tem as mesmas páginas e ações da janela.

| Tecla | Ação |
|---|---|
| Tab, Shift+Tab, 1 a 5 | Mudar de página |
| Cima, Baixo, j, k | Mover |
| Esquerda, Direita, h, l | Alterar uma definição |
| Enter, Espaço | Selecionar |
| P | Pausar ou retomar os lembretes |
| Del, D | Remover o registo de água selecionado |
| F5 | Atualizar |
| ? ou F1 | Mostrar as teclas |
| Q, Esc | Sair a partir de uma página; Esc volta atrás nos outros ecrãs |
| Ctrl+C | Sair |

Quando é iniciada fora de um terminal, por exemplo a partir do menu de aplicações, abre numa janela de terminal através de `argvus tui-terminal`. Isso exige o pacote `argvus`.

## Escolher a interface

`argvus-wellness` sem opções escolhe a interface por esta ordem:

1. A opção `--gui` ou `--tui`.
2. Sem ecrã (`WAYLAND_DISPLAY` ou `DISPLAY`), a interface de terminal.
3. Com o ARGVUS instalado, a escolha no Centro de Controlo do ARGVUS: Aspeto → Estilo das aplicações → Interfaces das aplicações.
4. Caso contrário, a janela.

## Pausa e não incomodar

**Pausar** interrompe todos os lembretes e congela as contagens. Use **Pausar durante 1 hora** nas ações rápidas, ou execute `argvus-wellness pause --duration 30m`. Sem duração, a pausa dura até retomar. Execute `argvus-wellness resume` para a terminar.

Com **Esperar durante o não incomodar** ativo (predefinido), os lembretes esperam enquanto o modo não incomodar estiver ligado. O ARGVUS Wellness só deteta o modo não incomodar no Dunst. Com outro servidor de notificações, assume que o modo não incomodar está desligado.

## Ícone da barra de tarefas

O ícone da barra de tarefas está desativado por predefinição. Ative-o em Control Center → Aparência → Barra de tarefas → Ícones → Módulos opcionais → ARGVUS Wellness (`/taskbar/icons/wellness_enabled`). A opção só aparece quando o pacote opcional `argvus-wellness` está instalado.

O ícone usa as cores do tema: normal enquanto os lembretes estão ativos, destaque enquanto um lembrete está no ecrã, cor de pausa quando em pausa e discreta quando o serviço está parado. A sugestão mostra o próximo lembrete e a hora, o lembrete no ecrã (ou o estado de pausa ou paragem) e a água de hoje. O clique com o botão esquerdo abre o ARGVUS Wellness na interface escolhida. O clique com o botão direito pausa ou retoma os lembretes e inicia o serviço quando está parado. Ler o estado para o ícone nunca inicia o serviço.

## Iniciar com a sessão

O arranque automático vem desligado por predefinição. Na primeira vez que uma interface abre, pergunta: **Iniciar os lembretes com a sua sessão?** Escolha **Agora não** para o manter desligado.

A definição **Iniciar com a sessão** liga o serviço de utilizador do systemd `argvus-wellness.service`. Sem ela, o serviço continua a arrancar quando uma interface ou a linha de comandos o pedir.

## Definições

As definições são guardadas em `config.toml`. Altere-as na página Definições da janela ou da interface de terminal. Uma chave que não está escrita usa o valor predefinido. Se o ficheiro não for válido, ou um valor estiver fora do intervalo, são usados os valores predefinidos e o ficheiro é mantido.

**Limpar histórico** (Definições, Dados) remove todos os registos de água e todos os lembretes respondidos. As definições mantêm-se.

| Definição | Chave | Predefinição | Valores aceites |
|---|---|---|---|
| Como aparecem os lembretes | `delivery` | `overlay` | `gentle`, `overlay`, `immersive` |
| Tempo ao adiar | `snooze_minutes` | 5 | 1 a 120 minutos |
| Esperar durante o não incomodar | `respect_do_not_disturb` | `true` | `true`, `false` |
| Cuidado dos olhos | `eye.enabled`, `eye.interval_minutes`, `eye.break_seconds` | `true`, 20, 20 | intervalo de 1 a 480 minutos; pausa de 5 a 3600 segundos |
| Hidratação | `hydration.enabled`, `hydration.interval_minutes`, `hydration.glass_ml`, `hydration.goal_ml` | `true`, 45, 250, 0 | intervalo de 1 a 480 minutos; copo de 10 a 5000 ml; objetivo de 0 (sem objetivo) a 20000 ml |
| Movimento | `movement.enabled`, `movement.interval_minutes`, `movement.break_seconds` | `true`, 60, 120 | intervalo de 1 a 480 minutos; pausa de 5 a 3600 segundos |

## Onde estão os seus dados

| Dados | Localização |
|---|---|
| Definições | `~/.config/argvus/wellness/config.toml` |
| Histórico: respostas e água | `~/.local/share/argvus/wellness/wellness.db` |
| Temporizadores: quando cada lembrete vence | `~/.local/state/argvus/wellness/timers.json` |

As pastas pertencem ao seu utilizador. Os dados nunca saem do seu computador. As variáveis `XDG_CONFIG_HOME`, `XDG_DATA_HOME` e `XDG_STATE_HOME` alteram estas pastas quando contêm caminhos absolutos.

## Referência da linha de comandos

As durações escrevem-se, por exemplo, como `90s`, `25m` ou `1h30m`. A mais longa é de 24 horas. `--day` recebe uma data no formato `AAAA-MM-DD`. Execute `argvus-wellness --help` para ver a lista completa.

| Comando | Finalidade |
|---|---|
| `argvus-wellness status [--json \| --taskbar] [--follow]` | Temporizadores e água de hoje. Não inicia o serviço. Com `--taskbar`, uma linha JSON com `text`, `tooltip` e `class` (`running`, `reminder`, `paused` ou `stopped`) para o ícone da barra; não pode ser combinado com `--json`. |
| `argvus-wellness done` | Marca como feito o lembrete no ecrã. Na água, regista um copo. |
| `argvus-wellness snooze [--duration TEMPO]` | Volta a mostrar o lembrete no ecrã mais tarde. Sem duração, usa o atraso definido. |
| `argvus-wellness skip` | Ignora o lembrete no ecrã. |
| `argvus-wellness pause [--duration TEMPO \| --toggle]` | Interrompe os lembretes até `resume`, ou durante um tempo. Com `--toggle`, pausa os lembretes em curso ou retoma-os se estiverem em pausa; um serviço parado só é iniciado, com os lembretes ativos. Não pode ser combinado com `--duration`. |
| `argvus-wellness resume` | Continua depois de uma pausa. |
| `argvus-wellness break start eye\|movement` | Inicia uma pausa agora. |
| `argvus-wellness hydration add [ML]` | Regista água. Sem quantidade, um copo. |
| `argvus-wellness hydration list [--json]` | Lista os registos de água de hoje. |
| `argvus-wellness hydration edit ID ML` | Altera a quantidade de um registo. |
| `argvus-wellness hydration remove ID` | Remove um registo. |
| `argvus-wellness stats [--today \| --day AAAA-MM-DD] [--json]` | Mostra o que foi feito num dia. |
| `argvus-wellness completions SHELL` | Imprime o script de complemento de uma shell. |

## Códigos de saída

| Código | Significado |
|---|---|
| 0 | Sucesso |
| 1 | Falha |
| 2 | Utilização incorreta |
| 3 | O serviço não está disponível |
| 4 | Nada a fazer: nenhum lembrete está no ecrã, ou o lembrete já foi respondido ou deixou de existir |

## Ainda não incluído

Temporizador Pomodoro, deteção de inatividade e de ecrã inteiro, sons, perfis, tempo de ecrã, exercícios de respiração e um lembrete para piscar não estão incluídos nesta versão.
