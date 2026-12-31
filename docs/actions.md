# Actions · Действия · 操作

[English](README.md) · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

[config.example.json](config.example.json) · [Mapping.swift](../Sources/MouseCore/Mapping.swift)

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

The horizontal axis may be a separate wheel. Button positions vary. The optional `controlNames` object on each mouse maps control IDs to labels. Renaming `button6` leaves rules such as `shift+button6` unchanged.

За горизонтальную прокрутку может отвечать отдельное колесо. Расположение кнопок зависит от мыши. В необязательном поле `controlNames` каждой мыши хранятся названия по идентификаторам кнопок. При переименовании `button6` правила вроде `shift+button6` сохраняются.

横向滚动也可能来自独立的滚轮。按键位置因鼠标而异。每个鼠标的可选字段 `controlNames` 按控件 ID 保存名称。重命名 `button6` 不会改变 `shift+button6` 等规则。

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
| `custom` | Custom shortcut… | Сочетание клавиш… | 自定义快捷键… | `shortcut` |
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

Use one optional modifier before the control name. Only `custom` takes a `shortcut`. Its `modifiers` list can contain several distinct modifiers.

Перед названием кнопки можно указать один модификатор. Поле `shortcut` обязательно для `custom` и недопустимо для других действий. В `modifiers` можно указать несколько разных модификаторов.

按键名称前最多可以加一个修饰键。只有 `custom` 操作需要且允许使用 `shortcut` 字段。`modifiers` 列表可以包含多个不同的修饰键。

**⇧ + Middle click → ⇧⌘D**

```json
{
  "shift+middle": {
    "action": "custom",
    "shortcut": { "key": "D", "modifiers": ["command", "shift"] }
  }
}
```

[Edit the config file](README.md#edit-the-config-file) · [Файл настроек](README.ru.md#файл-настроек) · [编辑配置文件](README.zh-CN.md#编辑配置文件)
