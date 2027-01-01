# Actions · Действия · 操作

[English](README.md) · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

[config.example.json](config.example.json) · [Windows and Linux shortcuts](../crates/zbs-core/src/mapping.rs) · [macOS shortcuts](../crates/zbs-mouse/src/macos/keys.rs)

| System · Система · 系统 | Buttons · Кнопки · 按键 | Profile · Профиль · 配置 |
| --- | --- | --- |
| macOS | 3–32 | `com.apple.Safari` |
| Windows | 3–5 | `firefox.exe` |
| Linux · X11 | 3–8 | `WM_CLASS` · `Firefox` |
| Linux · Wayland | 3–8 | Manual · Вручную · 手动 |

All platforms support discrete horizontal scroll if the mouse and OS report it. The table lists the supported range. Each device may report fewer buttons.

Все три системы поддерживают пошаговую горизонтальную прокрутку, если мышь и ОС сообщают о ней. В таблице указан диапазон. У конкретной мыши кнопок может быть меньше.

只要鼠标和操作系统报告分步横向滚动，三个平台都能处理。表格列出可支持的按键范围，具体鼠标提供的按键可能更少。

## Mouse · Мышь · 鼠标

| JSON | English | Русский | 简体中文 |
| --- | --- | --- | --- |
| `tiltLeft` | Scroll left | Прокрутка влево | 向左滚动 |
| `tiltRight` | Scroll right | Прокрутка вправо | 向右滚动 |
| `middle` | Middle click | Нажатие на колесо | 按下滚轮 |
| `back` | Button 4 | Кнопка 4 | 按键 4 |
| `forward` | Button 5 | Кнопка 5 | 按键 5 |
| `button6` … `button32` | Buttons 6–32 | Кнопки 6–32 | 按键 6–32 |

**HID** · Button 3 → `middle` · Button 4 → `back` · Button 5 → `forward` · Consumer AC Pan → `tiltLeft` / `tiltRight`.

The horizontal axis may be a separate wheel. Button positions vary. On macOS, the `learnedControls` list records extra controls detected in the profiles window. The optional `controlNames` object on each mouse maps control IDs to labels. Renaming `button6` leaves rules such as `shift+button6` unchanged.

За горизонтальную прокрутку может отвечать отдельное колесо. Расположение кнопок зависит от мыши. В macOS в `learnedControls` приложение запоминает дополнительные кнопки и направления прокрутки, распознанные в окне профилей. В необязательном поле `controlNames` каждой мыши хранятся названия по идентификаторам кнопок. При переименовании `button6` правила вроде `shift+button6` сохраняются.

横向滚动也可能来自独立的滚轮。按键位置因鼠标而异。在 macOS 上，ZBS Mouse 将在配置窗口中额外识别到的按键和滚动方向保存在 `learnedControls` 中。每个鼠标的可选字段 `controlNames` 按控件 ID 保存名称。重命名 `button6` 不会改变 `shift+button6` 等规则。

## Actions · Действия · 操作

> **iTerm2** — `closeTab` sends ⌘W and closes the current session. В iTerm2 действие **Закрыть сеанс** отправляет ⌘W и закрывает текущий сеанс. 在 iTerm2 中，**关闭会话** 会发送 ⌘W 并关闭当前会话。

The iTerm2 menu hides browser navigation and zoom presets. Inherited rules still run. In iTerm2, `back` and `forward` switch panes.

В меню iTerm2 скрыты команды навигации в браузере и изменения масштаба. Унаследованные правила продолжают работать. В iTerm2 `back` и `forward` переключают панели.

iTerm2 菜单会隐藏浏览器导航和缩放预设。继承的规则仍然有效。在 iTerm2 中，`back` 和 `forward` 用于切换窗格。

**macOS · Tab shortcuts by app · Переключение вкладок · 切换标签页**

| JSON | Safari / Default · По умолчанию · 默认 | Google Chrome | iTerm2 |
| --- | --- | --- | --- |
| `previousTab` | ⌃⇧Tab | ⌥⌘← | ⇧⌘[ |
| `nextTab` | ⌃Tab | ⌥⌘→ | ⇧⌘] |

**Default shortcuts · Стандартные сочетания · 默认快捷键**

| JSON | English | Русский | 简体中文 | macOS | Windows · Linux |
| --- | --- | --- | --- | --- | --- |
| `passthrough` | System default | Без изменений | 系统默认 | — | — |
| `disabled` | Disable button | Отключить кнопку | 禁用按键 | — | — |
| `custom` | Custom shortcut… | Сочетание клавиш… | 自定义快捷键… | `shortcut` / `shortcutName` | `shortcut` / `shortcutName` |
| `previousTab` | Previous tab | Предыдущая вкладка | 上一个标签页 | ⌃⇧Tab | Ctrl+Shift+Tab |
| `nextTab` | Next tab | Следующая вкладка | 下一个标签页 | ⌃Tab | Ctrl+Tab |
| `newTab` | New tab | Новая вкладка | 新建标签页 | ⌘T | Ctrl+T |
| `closeTab` | Close tab | Закрыть вкладку | 关闭标签页 | ⌘W | Ctrl+W |
| `reopenTab` | Reopen closed tab | Вернуть вкладку | 重新打开关闭的标签页 | ⇧⌘T | Ctrl+Shift+T |
| `back` | Go back | Назад | 后退 | ⌘[ | Alt+← |
| `forward` | Go forward | Вперёд | 前进 | ⌘] | Alt+→ |
| `reload` | Reload page | Обновить страницу | 重新载入页面 | ⌘R | Ctrl+R |
| `address` | Focus address bar | Адресная строка | 聚焦地址栏 | ⌘L | Ctrl+L |
| `zoomIn` | Zoom in | Увеличить масштаб | 放大 | ⌘= | Ctrl+= |
| `zoomOut` | Zoom out | Уменьшить масштаб | 缩小 | ⌘- | Ctrl+- |
| `resetZoom` | Reset zoom | Сбросить масштаб | 重置缩放 | ⌘0 | Ctrl+0 |
| `previousPane` | Previous pane | Предыдущая панель | 上一个窗格 | ⌘[ | — |
| `nextPane` | Next pane | Следующая панель | 下一个窗格 | ⌘] | — |
| `splitVertical` | Split vertically | Разделить вертикально | 垂直分割 | ⌘D | — |
| `splitHorizontal` | Split horizontally | Разделить горизонтально | 水平分割 | ⇧⌘D | — |
| `copy` | Copy | Копировать | 拷贝 | ⌘C | Ctrl+C |
| `paste` | Paste | Вставить | 粘贴 | ⌘V | Ctrl+V |
| `cut` | Cut | Вырезать | 剪切 | ⌘X | Ctrl+X |
| `undo` | Undo | Отменить | 撤销 | ⌘Z | Ctrl+Z |
| `redo` | Redo | Повторить | 重做 | ⇧⌘Z | Ctrl+Shift+Z |
| `selectAll` | Select all | Выбрать всё | 全选 | ⌘A | Ctrl+A |
| `find` | Find | Найти | 查找 | ⌘F | Ctrl+F |
| `newWindow` | New window | Новое окно | 新建窗口 | ⌘N | Ctrl+N |
| `minimize` | Minimize | Свернуть | 最小化 | ⌘M | — |
| `fullscreen` | Toggle full screen | На весь экран | 切换全屏 | ⌃⌘F | F11 |
| `hide` | Hide application | Скрыть приложение | 隐藏应用 | ⌘H | — |

On Windows and Linux, actions without a desktop shortcut for panes, splits, minimize or hide pass through. Choose a custom shortcut if the target app supports one.

В Windows и Linux встроенные действия для панелей, разделения окна, сворачивания и скрытия недоступны. Кнопка сохранит обычное действие. Если программа поддерживает нужное сочетание, задай его вручную.

在 Windows 和 Linux 上，窗格切换、拆分、最小化和隐藏操作没有内置快捷键，按键会保留原有行为。若目标应用支持相应的快捷键，可以手动设置。

## Keys · Клавиши · 按键

| JSON | macOS | Windows | Linux | Mouse input · Нажатие мыши · 鼠标输入 |
| --- | --- | --- | --- | --- |
| `control` | ⌃ Control | Ctrl | Ctrl | `control+middle` |
| `option` | ⌥ Option | Alt | Alt | `option+middle` |
| `shift` | ⇧ Shift | Shift | Shift | `shift+middle` |
| `command` | ⌘ Command | Win | Super | `command+middle` |

On Wayland, modifiers work in outgoing shortcuts only. In saved shortcuts, `Delete` is the key labeled Backspace on Windows and Linux.

В Wayland модификаторы работают только в отправляемом сочетании. Клавиша `Delete` в файле настроек соответствует Backspace в Windows и Linux.

在 Wayland 上，修饰键仅适用于发出的快捷键。配置中的 `Delete` 对应 Windows 和 Linux 上的 Backspace 键。

**ANSI** · A–Z · 0–9 · F1–F12 · ← → ↑ ↓ · `Tab` · `Space` · `Delete` · `Esc` · `Return` · `Home` · `End` · `Page Up` · `Page Down`

`-` `=` `[` `]` `;` `'` `,` `.` `/` `\` `` ` ``

### Switch desktops · Переключение рабочих столов · 切换桌面

| System · Система · 系统 | Left · Влево · 左 | Right · Вправо · 右 |
| --- | --- | --- |
| macOS | ⌃← | ⌃→ |
| [Windows](https://support.microsoft.com/en-us/windows/experience/how-to-multitask-in-windows) | Win+Ctrl+← | Win+Ctrl+→ |
| [Linux · GNOME](https://help.gnome.org/gnome-help/shell-workspaces-switch.html) | Ctrl+Alt+← | Ctrl+Alt+→ |

Use **Custom shortcut…**. On macOS, [switching desktops](README.md#switch-desktops-on-macos) requires permission to control the whole Mac. On Linux, check the shortcut in your desktop settings.

Выбери **Сочетание клавиш…**. В macOS для [переключения рабочих столов](README.ru.md#переключение-рабочих-столов-в-macos) требуется разрешение на управление всем Mac. В Linux проверь сочетания в настройках рабочего окружения.

选择**自定义快捷键…**。在 macOS 中，[切换桌面](README.zh-CN.md#在-macos-中切换桌面)需要控制整台 Mac 的权限。在 Linux 中，请查看桌面环境的快捷键设置。

## JSON

Keep the `*` profile for common rules. macOS and Linux store settings by vendor and product ID, for example `046d:b03e`. Windows uses `0000:0000` for all mice. Use an app bundle ID on macOS, an executable name on Windows or the second string from `xprop WM_CLASS` on X11. On Wayland, choose a profile by name.

Оставь профиль `*` для общих правил. В macOS и Linux ключ мыши состоит из кодов производителя и модели, например `046d:b03e`. В Windows у всех мышей ключ `0000:0000`. Для приложения укажи bundle ID в macOS, имя исполняемого файла в Windows или вторую строку из `xprop WM_CLASS` в X11. В Wayland выбери профиль по имени.

请保留通用配置 `*`。macOS 和 Linux 使用厂商标识和产品标识，例如 `046d:b03e`。Windows 对所有鼠标使用 `0000:0000`。macOS 使用应用包标识符，Windows 使用可执行文件名，X11 使用 `xprop WM_CLASS` 返回的第二个字符串。在 Wayland 上按名称手动选择配置。

### Custom shortcuts · Свои сочетания клавиш · 自定义快捷键

Prefix the mouse control with at most one modifier. The output shortcut can use several distinct modifiers. For `custom`, specify either `shortcut` or `shortcutName`. Omit both for built-in actions.

Перед названием кнопки можно указать один модификатор. В самом сочетании клавиш их может быть несколько, без повторов. Для `custom` укажи ровно одно поле — `shortcut` или `shortcutName`. Для встроенных действий оба поля нужно опустить.

按键名称前最多加一个修饰键。发送的快捷键可以包含多个不同的修饰键。对于 `custom`，必须在 `shortcut` 和 `shortcutName` 中二选一。内置操作不使用这两个字段。

**macOS · Inside a profile · Внутри профиля · 配置内** · ⇧ + Middle click → ⇧⌘D

```json
{
  "shift+middle": {
    "action": "custom",
    "shortcut": { "key": "D", "modifiers": ["command", "shift"] }
  }
}
```

### Named actions · Действия с названием · 命名操作

Define reusable shortcuts in `namedShortcuts` beside `profiles` on the same mouse. The profile ID and action name must match exactly. The macOS example shows two fields of a mouse entry.

Добавь `namedShortcuts` рядом с `profiles` в настройках той же мыши. Идентификатор профиля и название действия должны совпадать в обоих полях. В примере для macOS показаны только эти два поля.

在同一鼠标的配置中，将 `namedShortcuts` 与 `profiles` 放在同一级。两处的配置标识和操作名称必须完全一致。以下 macOS 示例仅展示这两个字段。

```json
{
  "profiles": {
    "*": {},
    "com.microsoft.VSCode": {
      "middle": { "action": "custom", "shortcutName": "Command Palette" }
    }
  },
  "namedShortcuts": {
    "com.microsoft.VSCode": {
      "Command Palette": { "key": "P", "modifiers": ["command", "shift"] }
    }
  }
}
```

[Edit the config file](README.md#edit-the-config-file) · [Файл настроек](README.ru.md#файл-настроек) · [编辑配置文件](README.zh-CN.md#编辑配置文件)
