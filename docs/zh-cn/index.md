---
title: ARGVUS Wellness
description: 私密的本地提醒，帮你护眼、补水和活动，可在窗口或终端中使用。
---

# ARGVUS Wellness

ARGVUS Wellness 提醒你休息眼睛、补充水分和活动身体。它只在你的电脑上运行，没有网络访问权限，也不发送遥测数据。默认时间只是起点，并非医疗建议。

ARGVUS Wellness 不依赖 ARGVUS 桌面也能运行。与 ARGVUS 桌面一起使用时，它的颜色来自当前主题，`argvus wellness` 则运行相同的命令。

```bash
argvus-wellness            # 窗口；没有可用显示时为终端界面
argvus-wellness --gui      # 窗口
argvus-wellness --tui      # 终端界面
argvus-wellness status     # 今天的计时器和饮水量
```

## 提醒

共有三种提醒：

- **护眼**：每 20 分钟一次，休息 20 秒。看看远处的物体。
- **补水**：每 45 分钟一次。喝一杯水（250 ml）。没有休息时间。
- **活动**：每 60 分钟一次，休息 2 分钟。站起来活动身体。

每种提醒都有各自的倒计时。屏幕上同一时间只显示一条提醒，两条提醒之间间隔一分钟。提醒只有在被回应或过期之后，才会重新计时。

用 **完成**、**推迟** 或 **跳过** 回应提醒。护眼和活动提醒还有 **开始休息** 按钮。对于补水，**完成** 会记录一杯水。两分钟内无人回应的提醒计为未回应。

## 提醒的显示方式

**提醒的显示方式** 设置决定提醒的样式：

- **通知**：提醒以桌面通知的形式出现，并附带相同的回应按钮。休息仍会以卡片形式打开，因为休息需要倒计时。
- **屏幕卡片**（默认）：一张浮动卡片，上面有回应按钮。
- **全屏休息**：护眼和活动会立即打开全屏休息。补水使用卡片。

如果无法打开卡片，则改用桌面通知。按 **Escape** 或关闭卡片即可跳过。

## 休息与离开

如果电脑休眠了 5 分钟或更长时间，护眼和活动会从头开始倒计时，因为你已经离开了屏幕。如果提醒到期后服务停止了 5 分钟或更长时间，也会发生同样的情况。补水计时不会被重置。

## 窗口

当有可用的显示时，运行 `argvus-wellness` 或 `argvus-wellness --gui` 即可打开窗口。再次启动会把已打开的窗口置于前台。

窗口共有五个页面：**概览**、**护眼**、**补水**、**活动** 和 **设置**。概览显示即将到来的提醒、今天的饮水量和快捷操作。补水页面可以添加一杯或其他水量，也可以编辑或删除当天的记录。

| 按键 | 操作 |
|---|---|
| Ctrl+1 至 Ctrl+5 | 切换页面 |
| Tab | 在控件之间移动 |
| Enter | 选择 |
| Ctrl+P | 暂停或恢复提醒 |
| F5 | 刷新 |
| Escape | 关闭对话框，或关闭窗口 |

## 终端界面

`argvus-wellness --tui` 打开终端界面。它与窗口拥有相同的页面和操作。

| 按键 | 操作 |
|---|---|
| Tab、Shift+Tab、1 至 5 | 切换页面 |
| 上、下、j、k | 移动 |
| 左、右、h、l | 更改设置 |
| Enter、空格 | 选择 |
| P | 暂停或恢复提醒 |
| Delete、D | 删除所选的饮水记录 |
| F5 | 刷新 |
| ? 或 F1 | 显示按键 |
| Q、Esc | 在页面上退出；Esc 在其他屏幕上返回 |
| Ctrl+C | 退出 |

如果在终端之外启动（例如从应用菜单启动），它会通过 `argvus tui-terminal` 在终端窗口中打开。这需要安装 `argvus` 软件包。

## 选择界面

不带参数运行 `argvus-wellness` 时，按以下顺序选择界面：

1. `--gui` 或 `--tui` 参数。
2. 没有显示（`WAYLAND_DISPLAY` 或 `DISPLAY`）时，终端界面。
3. 已安装 ARGVUS 时，在 ARGVUS 控制中心中的选择：外观 → 应用程序样式 → 应用程序界面。
4. 否则为窗口。

## 暂停与勿扰

**暂停** 会停止所有提醒并冻结倒计时。可以使用快捷操作中的 **暂停 1 小时**，也可以运行 `argvus-wellness pause --duration 30m`。不指定时长时，暂停会持续到你恢复为止。运行 `argvus-wellness resume` 即可结束暂停。

启用 **勿扰期间等待**（默认）时，只要勿扰模式处于开启状态，提醒就会等待。ARGVUS Wellness 只能在 Dunst 中检测勿扰模式。如果使用其他通知服务器，它会假定勿扰模式已关闭。

## 任务栏图标

任务栏图标默认关闭。请在 Control Center → 外观 → 任务栏 → 图标 → 可选模块 → ARGVUS Wellness（`/taskbar/icons/wellness_enabled`）中启用。该选项仅在安装了可选包 `argvus-wellness` 时出现。

图标颜色取自主题：提醒运行时为普通颜色，屏幕上有提醒时为强调色，暂停时为暂停颜色，服务停止时为淡化颜色。提示信息显示下一次提醒及其时间、屏幕上的提醒（或暂停、停止状态）以及今天的饮水量。左键在所选界面中打开 ARGVUS Wellness。右键暂停或继续提醒；服务停止时，右键会启动服务。为图标读取状态不会启动服务。

## 随会话启动

自动启动默认关闭。首次打开界面时，它会询问：**要随会话启动提醒吗？** 选择 **暂不** 即可保持关闭。

**随会话启动** 设置会启用 systemd 用户服务 `argvus-wellness.service`。即使不启用，当界面或命令行需要时，服务也会启动。

## 设置

设置保存在 `config.toml` 中。请在窗口或终端界面的设置页面中修改。未写入的键使用默认值。如果文件无效，或某个值超出允许范围，则使用默认值，并保留该文件。

**清除历史**（设置，数据）会删除所有饮水记录和已回应的提醒。你的设置会保留。

| 设置 | 键 | 默认值 | 允许的值 |
|---|---|---|---|
| 提醒的显示方式 | `delivery` | `overlay` | `gentle`、`overlay`、`immersive` |
| 推迟时长 | `snooze_minutes` | 5 | 1 至 120 分钟 |
| 勿扰期间等待 | `respect_do_not_disturb` | `true` | `true`、`false` |
| 护眼 | `eye.enabled`、`eye.interval_minutes`、`eye.break_seconds` | `true`、20、20 | 间隔 1 至 480 分钟；休息 5 至 3600 秒 |
| 补水 | `hydration.enabled`、`hydration.interval_minutes`、`hydration.glass_ml`、`hydration.goal_ml` | `true`、45、250、0 | 间隔 1 至 480 分钟；每杯 10 至 5000 ml；目标 0（无目标）至 20000 ml |
| 活动 | `movement.enabled`、`movement.interval_minutes`、`movement.break_seconds` | `true`、60、120 | 间隔 1 至 480 分钟；休息 5 至 3600 秒 |

## 数据位置

| 数据 | 位置 |
|---|---|
| 设置 | `~/.config/argvus/wellness/config.toml` |
| 历史：回应和饮水 | `~/.local/share/argvus/wellness/wellness.db` |
| 计时器：每条提醒的下次到期时间 | `~/.local/state/argvus/wellness/timers.json` |

这些文件夹属于你的用户账户。数据不会离开你的电脑。当 `XDG_CONFIG_HOME`、`XDG_DATA_HOME` 和 `XDG_STATE_HOME` 包含绝对路径时，它们会改变这些文件夹的位置。

## 命令行参考

时长的写法例如 `90s`、`25m` 或 `1h30m`。最长为 24 小时。`--day` 接受 `YYYY-MM-DD` 格式的日期。运行 `argvus-wellness --help` 可查看完整列表。

| 命令 | 用途 |
|---|---|
| `argvus-wellness status [--json \| --taskbar] [--follow]` | 今天的计时器和饮水量。不会启动服务。使用 `--taskbar` 时，输出一行用于任务栏图标的 JSON，包含 `text`、`tooltip` 和 `class`（`running`、`reminder`、`paused` 或 `stopped`）；不能与 `--json` 同时使用。 |
| `argvus-wellness done` | 将屏幕上的提醒标记为已完成。对于饮水，记录一杯水。 |
| `argvus-wellness snooze [--duration 时长]` | 稍后再次显示屏幕上的提醒。不指定时长则使用设定的推迟时间。 |
| `argvus-wellness skip` | 跳过屏幕上的提醒。 |
| `argvus-wellness pause [--duration 时长 \| --toggle]` | 暂停提醒，直到 `resume`，或持续一段时间。使用 `--toggle` 时，暂停正在进行的提醒，或在已暂停时继续；已停止的服务只会启动，并保持提醒开启。不能与 `--duration` 同时使用。 |
| `argvus-wellness resume` | 暂停后继续。 |
| `argvus-wellness break start eye\|movement` | 立即开始一次休息。 |
| `argvus-wellness hydration add [ML]` | 记录饮水量。不指定水量时记录一杯。 |
| `argvus-wellness hydration list [--json]` | 列出今天的饮水记录。 |
| `argvus-wellness hydration edit ID ML` | 修改一条记录的水量。 |
| `argvus-wellness hydration remove ID` | 删除一条记录。 |
| `argvus-wellness stats [--today \| --day YYYY-MM-DD] [--json]` | 显示某一天完成的事项。 |
| `argvus-wellness completions SHELL` | 输出某个 shell 的补全脚本。 |

## 退出代码

| 代码 | 含义 |
|---|---|
| 0 | 成功 |
| 1 | 失败 |
| 2 | 用法错误 |
| 3 | 服务不可用 |
| 4 | 无需操作：屏幕上没有提醒，或该提醒已被回应，或已不存在 |

## 尚未包含

番茄钟计时器、空闲和全屏检测、声音、配置文件、屏幕使用时间、呼吸练习以及眨眼提醒，都不包含在此版本中。
