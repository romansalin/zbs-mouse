# Actions · Действия · 操作

[English](README.md) · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

[config.example.json](config.example.json) · [JSON and desktop shortcuts](../crates/zbs-core/src/mapping.rs) · [macOS shortcuts](../crates/zbs-mouse/src/macos/keys.rs)

The shortcuts and button range below apply to macOS. [Linux and Windows](desktop-preview.md) use the same JSON names with different device limits and shortcuts.

Сочетания клавиш и диапазон кнопок в таблицах относятся к macOS. В [Linux и Windows](desktop-preview.ru.md) те же идентификаторы JSON, но другие сочетания и ограничения устройств.

下面的快捷键和按键范围适用于 macOS。[Linux 和 Windows](desktop-preview.md) 使用相同的 JSON 标识符，快捷键及支持的按键范围有所不同。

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

The horizontal axis may be a separate wheel. Button positions vary. The `learnedControls` list records extra controls detected in the profiles window. The optional `controlNames` object on each mouse maps control IDs to labels. Renaming `button6` leaves rules such as `shift+button6` unchanged.

За горизонтальную прокрутку может отвечать отдельное колесо. Расположение кнопок зависит от мыши. В `learnedControls` приложение запоминает дополнительные кнопки и направления прокрутки, распознанные в окне профилей. В необязательном поле `controlNames` каждой мыши хранятся названия по идентификаторам кнопок. При переименовании `button6` правила вроде `shift+button6` сохраняются.

横向滚动也可能来自独立的滚轮。按键位置因鼠标而异。ZBS Mouse 将在配置窗口中额外识别到的按键和滚动方向保存在 `learnedControls` 中。每个鼠标的可选字段 `controlNames` 按控件 ID 保存名称。重命名 `button6` 不会改变 `shift+button6` 等规则。

## Actions · Действия · 操作

> **iTerm2** — `closeTab` sends ⌘W and closes the current session. В iTerm2 действие **Закрыть сеанс** отправляет ⌘W и закрывает текущий сеанс. 在 iTerm2 中，**关闭会话** 会发送 ⌘W 并关闭当前会话。

**Tab shortcuts by app · Переключение вкладок · 切换标签页**

| JSON | Safari / Default · По умолчанию · 默认 | Google Chrome | iTerm2 |
| --- | --- | --- | --- |
| `previousTab` | ⌃⇧Tab | ⌥⌘← | ⇧⌘[ |
| `nextTab` | ⌃Tab | ⌥⌘→ | ⇧⌘] |

**Default shortcuts · Стандартные сочетания · 默认快捷键**

| JSON | English | Русский | 简体中文 | Shortcut · Клавиши · 快捷键 |
| --- | --- | --- | --- | --- |
| `passthrough` | System default | Без изменений | 系统默认 | — |
| `disabled` | Disable button | Отключить кнопку | 禁用按键 | — |
| `custom` | Custom shortcut… | Сочетание клавиш… | 自定义快捷键… | `shortcut` / `shortcutName` |
| `previousTab` | Previous tab | Предыдущая вкладка | 上一个标签页 | ⌃⇧Tab |
| `nextTab` | Next tab | Следующая вкладка | 下一个标签页 | ⌃Tab |
| `newTab` | New tab | Новая вкладка | 新建标签页 | ⌘T |
| `closeTab` | Close tab | Закрыть вкладку | 关闭标签页 | ⌘W |
| `reopenTab` | Reopen closed tab | Вернуть вкладку | 重新打开关闭的标签页 | ⇧⌘T |
| `back` | Go back | Назад | 后退 | ⌘[ |
| `forward` | Go forward | Вперёд | 前进 | ⌘] |
| `reload` | Reload page | Обновить страницу | 重新载入页面 | ⌘R |
| `address` | Focus address bar | Адресная строка | 聚焦地址栏 | ⌘L |
| `previousPane` | Previous pane | Предыдущая панель | 上一个窗格 | ⌘[ |
| `nextPane` | Next pane | Следующая панель | 下一个窗格 | ⌘] |
| `splitVertical` | Split vertically | Разделить вертикально | 垂直分割 | ⌘D |
| `splitHorizontal` | Split horizontally | Разделить горизонтально | 水平分割 | ⇧⌘D |
| `copy` | Copy | Копировать | 拷贝 | ⌘C |
| `paste` | Paste | Вставить | 粘贴 | ⌘V |
| `cut` | Cut | Вырезать | 剪切 | ⌘X |
| `undo` | Undo | Отменить | 撤销 | ⌘Z |
| `redo` | Redo | Повторить | 重做 | ⇧⌘Z |
| `selectAll` | Select all | Выбрать всё | 全选 | ⌘A |
| `find` | Find | Найти | 查找 | ⌘F |
| `newWindow` | New window | Новое окно | 新建窗口 | ⌘N |
| `minimize` | Minimize | Свернуть | 最小化 | ⌘M |
| `fullscreen` | Toggle full screen | На весь экран | 切换全屏 | ⌃⌘F |
| `hide` | Hide application | Скрыть приложение | 隐藏应用 | ⌘H |

## Keys · Клавиши · 按键

| Key · Клавиша · 按键 | JSON | Mouse input · Нажатие мыши · 鼠标输入 |
| --- | --- | --- |
| ⌃ Control | `control` | `control+middle` |
| ⌥ Option | `option` | `option+middle` |
| ⇧ Shift | `shift` | `shift+middle` |
| ⌘ Command | `command` | `command+middle` |

**ANSI** · A–Z · 0–9 · F1–F12 · ← → ↑ ↓ · `Tab` · `Space` · `Delete` · `Esc` · `Return` · `Home` · `End` · `Page Up` · `Page Down`

`-` `=` `[` `]` `;` `'` `,` `.` `/` `\` `` ` ``

## JSON

Keep your mouse ID in `mice`. It combines the vendor and product IDs in lowercase hexadecimal, such as `046d:b03e`. Keep the `*` profile for common rules. Use an app’s bundle ID for overrides.

В `mice` сохрани идентификатор своей мыши. Он состоит из шестнадцатеричных кодов производителя и модели в нижнем регистре, например `046d:b03e`. Профиль `*` обязателен. В нём хранятся общие правила. Для исключений используй идентификатор приложения (bundle ID).

请保留 `mice` 中自己的鼠标标识。它由厂商和产品标识组成，使用小写十六进制，例如 `046d:b03e`。必须保留通用配置 `*`。要为某个应用设置例外，请使用应用的包标识符（bundle ID）。

### Custom shortcuts · Свои сочетания клавиш · 自定义快捷键

Prefix the mouse control with at most one modifier. The output shortcut can use several distinct modifiers. For `custom`, specify either `shortcut` or `shortcutName`. Omit both for built-in actions.

Перед названием кнопки можно указать один модификатор. В самом сочетании клавиш их может быть несколько, без повторов. Для `custom` укажи ровно одно поле — `shortcut` или `shortcutName`. Для встроенных действий оба поля нужно опустить.

按键名称前最多加一个修饰键。发送的快捷键可以包含多个不同的修饰键。对于 `custom`，必须在 `shortcut` 和 `shortcutName` 中二选一。内置操作不使用这两个字段。

**Inside a profile · Внутри профиля · 配置内** · ⇧ + Middle click → ⇧⌘D

```json
{
  "shift+middle": {
    "action": "custom",
    "shortcut": { "key": "D", "modifiers": ["command", "shift"] }
  }
}
```

### Named actions · Действия с названием · 命名操作

Define reusable shortcuts in `namedShortcuts` beside `profiles` on the same mouse. The profile ID and action name must match exactly. The example shows two fields of a mouse entry.

Добавь `namedShortcuts` рядом с `profiles` в настройках той же мыши. Идентификатор профиля и название действия должны совпадать в обоих полях. В примере показаны только эти два поля.

在同一鼠标的配置中，将 `namedShortcuts` 与 `profiles` 放在同一级。两处的配置标识和操作名称必须完全一致。以下示例仅展示这两个字段。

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
