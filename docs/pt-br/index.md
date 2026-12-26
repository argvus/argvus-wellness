---
title: ARGVUS Wellness
description: Lembretes privados e locais para pausas dos olhos, água e movimento, em janela ou no terminal.
---

# ARGVUS Wellness

O ARGVUS Wellness lembra você de descansar os olhos, beber água e se movimentar. Ele funciona somente no seu computador. Não tem acesso à rede e não envia telemetria. Os tempos padrão são pontos de partida, não uma recomendação médica.

O ARGVUS Wellness funciona sem o desktop ARGVUS. Com o desktop ARGVUS, as cores vêm do tema ativo, e `argvus wellness` executa os mesmos comandos.

```bash
argvus-wellness            # janela, ou a interface de terminal quando não há tela disponível
argvus-wellness --gui      # janela
argvus-wellness --tui      # interface de terminal
argvus-wellness status     # temporizadores e água de hoje
```

## Lembretes

Há três lembretes:

- **Cuidado com os olhos**: a cada 20 minutos, uma pausa de 20 segundos. Olhe para algo distante.
- **Hidratação**: a cada 45 minutos. Beba um copo de água (250 ml). Não tem pausa.
- **Movimento**: a cada 60 minutos, uma pausa de 2 minutos. Levante-se e movimente-se.

Cada lembrete tem sua própria contagem. Só um lembrete fica na tela por vez, e há um minuto de intervalo entre dois deles. Um lembrete volta a contar somente depois de respondido ou de expirar.

Responda a um lembrete com **Feito**, **Adiar** ou **Pular**. Cuidado com os olhos e Movimento também têm **Iniciar pausa**. Na água, **Feito** registra um copo. Um lembrete que ninguém responde em dois minutos conta como sem resposta.

## Como os lembretes aparecem

A configuração **Como os lembretes aparecem** escolhe o estilo:

- **Notificação**: os lembretes são notificações da área de trabalho, com as mesmas respostas como botões. As pausas continuam abrindo como um cartão, porque uma pausa precisa de contagem.
- **Cartão na tela** (padrão): um cartão flutuante com as respostas.
- **Pausa em tela cheia**: Cuidado com os olhos e Movimento abrem a pausa em tela cheia imediatamente. Hidratação usa o cartão.

Se um cartão não puder abrir, é usada uma notificação da área de trabalho. Pressione **Esc** ou feche o cartão para pulá-lo.

## Pausas e tempo longe do computador

Se o computador suspender por 5 minutos ou mais, Cuidado com os olhos e Movimento recomeçam a contagem, porque você estava longe da tela. O mesmo acontece se o serviço ficou parado por 5 minutos ou mais depois que um lembrete venceu. Hidratação não é reiniciada.

## Janela

A janela abre com `argvus-wellness` quando há uma tela disponível, ou com `argvus-wellness --gui`. Iniciá-la de novo traz a janela aberta para a frente.

A janela tem cinco páginas: **Visão geral**, **Cuidado com os olhos**, **Hidratação**, **Movimento** e **Configurações**. A visão geral mostra os próximos lembretes, a água de hoje e ações rápidas. A página de Hidratação adiciona um copo ou outra quantidade, e edita ou remove os registros do dia.

| Tecla | Ação |
|---|---|
| Ctrl+1 a Ctrl+5 | Trocar de página |
| Tab | Mover entre os controles |
| Enter | Selecionar |
| Ctrl+P | Pausar ou retomar os lembretes |
| F5 | Atualizar |
| Esc | Fechar uma caixa de diálogo, ou fechar a janela |

## Interface de terminal

`argvus-wellness --tui` abre a interface de terminal. Ela tem as mesmas páginas e ações da janela.

| Tecla | Ação |
|---|---|
| Tab, Shift+Tab, 1 a 5 | Trocar de página |
| Cima, Baixo, j, k | Mover |
| Esquerda, Direita, h, l | Alterar uma configuração |
| Enter, Espaço | Selecionar |
| P | Pausar ou retomar os lembretes |
| Del, D | Remover o registro de água selecionado |
| F5 | Atualizar |
| ? ou F1 | Mostrar as teclas |
| Q, Esc | Sair a partir de uma página; Esc volta nas outras telas |
| Ctrl+C | Sair |

Quando é iniciada fora de um terminal, por exemplo pelo menu de aplicativos, abre-se em uma janela de terminal pelo `argvus tui-terminal`. Isso exige o pacote `argvus`.

## Escolher a interface

`argvus-wellness` sem opções escolhe a interface nesta ordem:

1. A opção `--gui` ou `--tui`.
2. Sem tela (`WAYLAND_DISPLAY` ou `DISPLAY`), a interface de terminal.
3. Com o ARGVUS instalado, a escolha no Centro de Controle do ARGVUS: Aparência → Estilo de aplicativos → Interfaces de aplicativos.
4. Caso contrário, a janela.

## Pausa e não perturbe

**Pausar** interrompe todos os lembretes e congela as contagens. Use **Pausar por 1 hora** nas ações rápidas, ou execute `argvus-wellness pause --duration 30m`. Sem duração, a pausa dura até você retomar. Execute `argvus-wellness resume` para encerrá-la.

Com **Esperar durante o não perturbe** ativado (padrão), os lembretes esperam enquanto o modo não perturbe estiver ligado. O ARGVUS Wellness só detecta o modo não perturbe no Dunst. Com outro servidor de notificações, ele considera que o modo não perturbe está desligado.

## Ícone da barra de tarefas

O ícone da barra de tarefas fica desativado por padrão. Ative-o em Control Center → Aparência → Barra de tarefas → Ícones → Módulos opcionais → ARGVUS Wellness (`/taskbar/icons/wellness_enabled`). A opção só aparece quando o pacote opcional `argvus-wellness` está instalado.

O ícone usa as cores do tema: normal enquanto os lembretes estão ativos, destaque enquanto um lembrete está na tela, cor de pausa quando pausado e discreta quando o serviço está parado. A dica mostra o próximo lembrete e o horário, o lembrete na tela (ou o estado de pausa ou parada) e a água de hoje. O clique com o botão esquerdo abre o ARGVUS Wellness na interface escolhida. O clique com o botão direito pausa ou retoma os lembretes e inicia o serviço quando ele está parado. Ler o estado para o ícone nunca inicia o serviço.

## Iniciar com a sessão

O início automático vem desligado por padrão. Na primeira vez que uma interface é aberta, ela pergunta: **Iniciar os lembretes com a sua sessão?** Escolha **Agora não** para mantê-lo desligado.

A configuração **Iniciar com a sessão** liga o serviço de usuário do systemd `argvus-wellness.service`. Sem ela, o serviço ainda inicia quando uma interface ou a linha de comando precisa dele.

## Configurações

As configurações são salvas em `config.toml`. Altere-as na página Configurações da janela ou da interface de terminal. Uma chave que não está escrita usa o valor padrão. Se o arquivo não for válido, ou se um valor estiver fora do intervalo, os valores padrão são usados e o arquivo é mantido.

**Limpar histórico** (Configurações, Dados) remove todo registro de água e todo lembrete respondido. Suas configurações continuam.

| Configuração | Chave | Padrão | Valores aceitos |
|---|---|---|---|
| Como os lembretes aparecem | `delivery` | `overlay` | `gentle`, `overlay`, `immersive` |
| Tempo ao adiar | `snooze_minutes` | 5 | 1 a 120 minutos |
| Esperar durante o não perturbe | `respect_do_not_disturb` | `true` | `true`, `false` |
| Cuidado com os olhos | `eye.enabled`, `eye.interval_minutes`, `eye.break_seconds` | `true`, 20, 20 | intervalo de 1 a 480 minutos; pausa de 5 a 3600 segundos |
| Hidratação | `hydration.enabled`, `hydration.interval_minutes`, `hydration.glass_ml`, `hydration.goal_ml` | `true`, 45, 250, 0 | intervalo de 1 a 480 minutos; copo de 10 a 5000 ml; meta de 0 (sem meta) a 20000 ml |
| Movimento | `movement.enabled`, `movement.interval_minutes`, `movement.break_seconds` | `true`, 60, 120 | intervalo de 1 a 480 minutos; pausa de 5 a 3600 segundos |

## Onde estão seus dados

| Dados | Local |
|---|---|
| Configurações | `~/.config/argvus/wellness/config.toml` |
| Histórico: respostas e água | `~/.local/share/argvus/wellness/wellness.db` |
| Temporizadores: quando cada lembrete vence | `~/.local/state/argvus/wellness/timers.json` |

As pastas pertencem ao seu usuário. Os dados nunca saem do seu computador. As variáveis `XDG_CONFIG_HOME`, `XDG_DATA_HOME` e `XDG_STATE_HOME` mudam essas pastas quando contêm caminhos absolutos.

## Referência da linha de comando

As durações são escritas, por exemplo, como `90s`, `25m` ou `1h30m`. A mais longa é de 24 horas. `--day` recebe uma data no formato `AAAA-MM-DD`. Execute `argvus-wellness --help` para ver a lista completa.

| Comando | Finalidade |
|---|---|
| `argvus-wellness status [--json \| --taskbar] [--follow]` | Temporizadores e água de hoje. Não inicia o serviço. Com `--taskbar`, uma linha JSON com `text`, `tooltip` e `class` (`running`, `reminder`, `paused` ou `stopped`) para o ícone da barra; não pode ser combinado com `--json`. |
| `argvus-wellness done` | Marca como feito o lembrete na tela. Na água, registra um copo. |
| `argvus-wellness snooze [--duration TEMPO]` | Mostra o lembrete na tela de novo, mais tarde. Sem duração, usa o atraso configurado. |
| `argvus-wellness skip` | Pula o lembrete na tela. |
| `argvus-wellness pause [--duration TEMPO \| --toggle]` | Interrompe os lembretes até `resume`, ou por um tempo. Com `--toggle`, pausa os lembretes em andamento ou os retoma se estiverem pausados; um serviço parado só é iniciado, com os lembretes ativos. Não pode ser combinado com `--duration`. |
| `argvus-wellness resume` | Continua depois de uma pausa. |
| `argvus-wellness break start eye\|movement` | Inicia uma pausa agora. |
| `argvus-wellness hydration add [ML]` | Registra água. Sem quantidade, um copo. |
| `argvus-wellness hydration list [--json]` | Lista os registros de água de hoje. |
| `argvus-wellness hydration edit ID ML` | Altera a quantidade de um registro. |
| `argvus-wellness hydration remove ID` | Remove um registro. |
| `argvus-wellness stats [--today \| --day AAAA-MM-DD] [--json]` | Mostra o que foi feito em um dia. |
| `argvus-wellness completions SHELL` | Imprime o script de complemento de um shell. |

## Códigos de saída

| Código | Significado |
|---|---|
| 0 | Sucesso |
| 1 | Falha |
| 2 | Uso incorreto |
| 3 | O serviço não está disponível |
| 4 | Nada a fazer: nenhum lembrete está na tela, ou o lembrete já foi respondido ou não existe mais |

## Ainda não incluído

Temporizador Pomodoro, detecção de ociosidade e de tela cheia, sons, perfis, tempo de tela, exercícios de respiração e um lembrete de piscar não estão incluídos nesta versão.
