---
title: ARGVUS Wellness
description: Recordatorios privados y locales para descansar la vista, beber agua y moverse, en una ventana o en la terminal.
---

# ARGVUS Wellness

ARGVUS Wellness te recuerda descansar la vista, beber agua y moverte. Funciona solo en tu ordenador. No tiene acceso a la red y no envía telemetría. Los tiempos por defecto son puntos de partida, no un consejo médico.

ARGVUS Wellness funciona sin el escritorio ARGVUS. Con el escritorio ARGVUS, sus colores vienen del tema activo, y `argvus wellness` ejecuta los mismos comandos.

```bash
argvus-wellness            # ventana, o la interfaz de terminal si no hay pantalla disponible
argvus-wellness --gui      # ventana
argvus-wellness --tui      # interfaz de terminal
argvus-wellness status     # temporizadores y agua de hoy
```

## Recordatorios

Hay tres recordatorios:

- **Cuidado de los ojos**: cada 20 minutos, una pausa de 20 segundos. Mira algo lejano.
- **Hidratación**: cada 45 minutos. Bebe un vaso de agua (250 ml). No tiene pausa.
- **Movimiento**: cada 60 minutos, una pausa de 2 minutos. Levántate y muévete.

Cada recordatorio tiene su propia cuenta atrás. Solo hay un recordatorio en pantalla a la vez, y entre dos de ellos hay un minuto de espera. Un recordatorio vuelve a contar solo después de que se respondió o caducó.

Responde a un recordatorio con **Hecho**, **Posponer** u **Omitir**. Cuidado de los ojos y Movimiento también tienen **Iniciar pausa**. En el caso del agua, **Hecho** registra un vaso. Un recordatorio al que nadie responde en dos minutos cuenta como sin respuesta.

## Cómo aparecen los recordatorios

El ajuste **Cómo aparecen los recordatorios** elige el estilo:

- **Notificación**: los recordatorios son notificaciones del escritorio, con las mismas respuestas como botones. Las pausas se abren igualmente como una tarjeta, porque una pausa necesita una cuenta atrás.
- **Tarjeta en pantalla** (por defecto): una tarjeta flotante con las respuestas.
- **Pausa a pantalla completa**: Cuidado de los ojos y Movimiento abren una pausa a pantalla completa de inmediato. Hidratación usa la tarjeta.

Si una tarjeta no puede abrirse, se usa una notificación del escritorio. Pulsa **Escape** o cierra la tarjeta para omitirla.

## Pausas y tiempo fuera del ordenador

Si el ordenador se suspende durante 5 minutos o más, Cuidado de los ojos y Movimiento reinician su cuenta atrás, porque estuviste lejos de la pantalla. Lo mismo ocurre si el servicio estuvo detenido 5 minutos o más después de que un recordatorio venciera. Hidratación no se reinicia.

## Ventana

La ventana se abre con `argvus-wellness` cuando hay una pantalla disponible, o con `argvus-wellness --gui`. Iniciarla otra vez trae al frente la ventana abierta.

La ventana tiene cinco páginas: **Resumen**, **Cuidado de los ojos**, **Hidratación**, **Movimiento** y **Configuración**. El Resumen muestra los próximos recordatorios, el agua de hoy y las acciones rápidas. La página de Hidratación añade un vaso u otra cantidad, y edita o elimina los registros del día.

| Tecla | Acción |
|---|---|
| Ctrl+1 a Ctrl+5 | Cambiar de página |
| Tab | Moverse entre controles |
| Enter | Seleccionar |
| Ctrl+P | Pausar o reanudar los recordatorios |
| F5 | Actualizar |
| Escape | Cerrar un diálogo, o cerrar la ventana |

## Interfaz de terminal

`argvus-wellness --tui` abre la interfaz de terminal. Tiene las mismas páginas y acciones que la ventana.

| Tecla | Acción |
|---|---|
| Tab, Mayús+Tab, 1 a 5 | Cambiar de página |
| Arriba, Abajo, j, k | Moverse |
| Izquierda, Derecha, h, l | Cambiar un ajuste |
| Enter, Espacio | Seleccionar |
| P | Pausar o reanudar los recordatorios |
| Supr, D | Eliminar el registro de agua seleccionado |
| F5 | Actualizar |
| ? o F1 | Mostrar las teclas |
| Q, Esc | Salir desde una página; Esc vuelve atrás en otras pantallas |
| Ctrl+C | Salir |

Cuando se inicia fuera de una terminal, por ejemplo desde el menú de aplicaciones, se abre en una ventana de terminal a través de `argvus tui-terminal`. Eso requiere el paquete `argvus`.

## Elegir la interfaz

`argvus-wellness` sin opciones elige la interfaz en este orden:

1. La opción `--gui` o `--tui`.
2. Sin pantalla (`WAYLAND_DISPLAY` o `DISPLAY`), la interfaz de terminal.
3. Con ARGVUS instalado, la elección del Centro de control de ARGVUS: Apariencia → Estilo de aplicaciones → Interfaces de aplicaciones.
4. Si no, la ventana.

## Pausa y no molestar

**Pausar** detiene todos los recordatorios y congela las cuentas atrás. Usa **Pausar durante 1 hora** en las acciones rápidas, o ejecuta `argvus-wellness pause --duration 30m`. Sin duración, la pausa dura hasta que reanudes. Ejecuta `argvus-wellness resume` para terminarla.

Cuando **Esperar durante no molestar** está activado (por defecto), los recordatorios esperan mientras el modo no molestar está activo. ARGVUS Wellness solo detecta el modo no molestar en Dunst. Con otro servidor de notificaciones, supone que el modo no molestar está desactivado.

## Icono en la barra de tareas

El icono de la barra de tareas está desactivado de forma predeterminada. Actívalo en Control Center → Apariencia → Barra de tareas → Iconos → Módulos opcionales → ARGVUS Wellness (`/taskbar/icons/wellness_enabled`). La opción solo aparece si está instalado el paquete opcional `argvus-wellness`.

El icono toma sus colores del tema: normal mientras los recordatorios funcionan, acento mientras hay un recordatorio en pantalla, el color de pausa cuando están en pausa y un color apagado cuando el servicio está detenido. Su información emergente muestra el siguiente recordatorio y su hora, el recordatorio en pantalla (o que están en pausa o detenidos) y el agua de hoy. El clic izquierdo abre ARGVUS Wellness en la interfaz que elijas. El clic derecho pausa o reanuda los recordatorios e inicia el servicio si estaba detenido. Leer el estado para el icono nunca inicia el servicio.

## Iniciar con la sesión

El inicio automático está desactivado por defecto. La primera vez que se abre una interfaz, pregunta **¿Iniciar los recordatorios con tu sesión?**. Elige **Ahora no** para mantenerlo desactivado.

El ajuste **Iniciar con la sesión** activa el servicio de usuario de systemd `argvus-wellness.service`. Sin él, el servicio se inicia igualmente cuando una interfaz o la línea de comandos lo necesitan.

## Configuración

Los ajustes se guardan en `config.toml`. Cámbialos en la página Configuración de la ventana o de la interfaz de terminal. Una clave que no está escrita usa su valor por defecto. Si el archivo no es válido, o un valor está fuera de su rango, se usan los valores por defecto y el archivo se conserva.

**Borrar historial** (Configuración, Datos) elimina cada registro de agua y cada recordatorio respondido. Tus ajustes se mantienen.

| Ajuste | Clave | Por defecto | Valores permitidos |
|---|---|---|---|
| Cómo aparecen los recordatorios | `delivery` | `overlay` | `gentle`, `overlay`, `immersive` |
| Tiempo al posponer | `snooze_minutes` | 5 | 1 a 120 minutos |
| Esperar durante no molestar | `respect_do_not_disturb` | `true` | `true`, `false` |
| Cuidado de los ojos | `eye.enabled`, `eye.interval_minutes`, `eye.break_seconds` | `true`, 20, 20 | intervalo de 1 a 480 minutos; pausa de 5 a 3600 segundos |
| Hidratación | `hydration.enabled`, `hydration.interval_minutes`, `hydration.glass_ml`, `hydration.goal_ml` | `true`, 45, 250, 0 | intervalo de 1 a 480 minutos; vaso de 10 a 5000 ml; objetivo 0 (sin objetivo) a 20000 ml |
| Movimiento | `movement.enabled`, `movement.interval_minutes`, `movement.break_seconds` | `true`, 60, 120 | intervalo de 1 a 480 minutos; pausa de 5 a 3600 segundos |

## Dónde están tus datos

| Datos | Ubicación |
|---|---|
| Configuración | `~/.config/argvus/wellness/config.toml` |
| Historial: respuestas y agua | `~/.local/share/argvus/wellness/wellness.db` |
| Temporizadores: cuándo vence cada recordatorio | `~/.local/state/argvus/wellness/timers.json` |

Las carpetas pertenecen a tu usuario. Los datos nunca salen de tu ordenador. Las variables `XDG_CONFIG_HOME`, `XDG_DATA_HOME` y `XDG_STATE_HOME` cambian estas carpetas cuando contienen rutas absolutas.

## Referencia de la línea de comandos

Las duraciones se escriben, por ejemplo, como `90s`, `25m` o `1h30m`. La más larga es de 24 horas. `--day` recibe una fecha con el formato `AAAA-MM-DD`. Ejecuta `argvus-wellness --help` para ver la lista completa.

| Comando | Propósito |
|---|---|
| `argvus-wellness status [--json \| --taskbar] [--follow]` | Temporizadores y agua de hoy. No inicia el servicio. Con `--taskbar`, una línea JSON con `text`, `tooltip` y `class` (`running`, `reminder`, `paused` o `stopped`) para el icono de la barra de tareas; no se puede combinar con `--json`. |
| `argvus-wellness done` | Marca como hecho el recordatorio en pantalla. En el caso del agua, registra un vaso. |
| `argvus-wellness snooze [--duration TIEMPO]` | Vuelve a mostrar más tarde el recordatorio en pantalla. Sin duración, usa el retraso configurado. |
| `argvus-wellness skip` | Omite el recordatorio en pantalla. |
| `argvus-wellness pause [--duration TIEMPO \| --toggle]` | Detiene los recordatorios hasta `resume`, o durante un tiempo. Con `--toggle`, pausa los recordatorios en marcha o los reanuda si están en pausa; un servicio detenido solo se inicia, con recordatorios activos. No se puede combinar con `--duration`. |
| `argvus-wellness resume` | Continúa después de una pausa. |
| `argvus-wellness break start eye\|movement` | Inicia una pausa ahora. |
| `argvus-wellness hydration add [ML]` | Registra agua. Sin cantidad, un vaso. |
| `argvus-wellness hydration list [--json]` | Muestra los registros de agua de hoy. |
| `argvus-wellness hydration edit ID ML` | Cambia la cantidad de un registro. |
| `argvus-wellness hydration remove ID` | Elimina un registro. |
| `argvus-wellness stats [--today \| --day AAAA-MM-DD] [--json]` | Muestra lo hecho en un día. |
| `argvus-wellness completions SHELL` | Imprime el script de autocompletado de una shell. |

## Códigos de salida

| Código | Significado |
|---|---|
| 0 | Éxito |
| 1 | Fallo |
| 2 | Uso incorrecto |
| 3 | El servicio no está disponible |
| 4 | Nada que hacer: no hay ningún recordatorio en pantalla, o el recordatorio ya fue respondido o ya no existe |

## Aún no incluido

Temporizadores Pomodoro, detección de inactividad y de pantalla completa, sonidos, perfiles, tiempo de pantalla, ejercicios de respiración y un recordatorio de parpadeo no están incluidos en esta versión.
