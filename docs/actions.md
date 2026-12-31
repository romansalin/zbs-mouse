# Actions · Действия · 操作

[English](README.md) · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

[JSON](config.example.json) · [Swift](../Sources/MouseCore/Mapping.swift)

## Mouse · Мышь · 鼠标

| JSON | English | Русский | 简体中文 |
| --- | --- | --- | --- |
| `tiltLeft` | Scroll left | Прокрутка влево | 向左滚动 |
| `tiltRight` | Scroll right | Прокрутка вправо | 向右滚动 |
| `middle` | Middle click | Нажатие на колесо | 按下滚轮 |
| `back` | Button 4 | Кнопка 4 | 按键 4 |
| `forward` | Button 5 | Кнопка 5 | 按键 5 |

## Actions · Действия · 操作

| JSON | English | Русский | 简体中文 |
| --- | --- | --- | --- |
| `passthrough` | System default | Без изменений | 系统默认 |
| `disabled` | Disable button | Отключить кнопку | 禁用按键 |
| `custom` | Custom shortcut… | Сочетание клавиш… | 自定义快捷键… |
| `previousTab` | Previous tab | Предыдущая вкладка | 上一个标签页 |
| `nextTab` | Next tab | Следующая вкладка | 下一个标签页 |
| `newTab` | New tab | Новая вкладка | 新建标签页 |
| `closeTab` | Close tab | Закрыть вкладку | 关闭标签页 |
| `reopenTab` | Reopen closed tab | Вернуть вкладку | 重新打开关闭的标签页 |
| `back` | Go back | Назад | 后退 |
| `forward` | Go forward | Вперёд | 前进 |
| `reload` | Reload page | Обновить страницу | 重新载入页面 |
| `address` | Focus address bar | Адресная строка | 聚焦地址栏 |
| `previousPane` | Previous pane | Предыдущая панель | 上一个窗格 |
| `nextPane` | Next pane | Следующая панель | 下一个窗格 |
| `splitVertical` | Split vertically | Разделить вертикально | 垂直分割 |
| `splitHorizontal` | Split horizontally | Разделить горизонтально | 水平分割 |
| `copy` | Copy | Копировать | 拷贝 |
| `paste` | Paste | Вставить | 粘贴 |
| `cut` | Cut | Вырезать | 剪切 |
| `undo` | Undo | Отменить | 撤销 |
| `redo` | Redo | Повторить | 重做 |
| `selectAll` | Select all | Выбрать всё | 全选 |
| `find` | Find | Найти | 查找 |
| `newWindow` | New window | Новое окно | 新建窗口 |
| `minimize` | Minimize | Свернуть | 最小化 |
| `fullscreen` | Toggle full screen | На весь экран | 切换全屏 |
| `hide` | Hide application | Скрыть приложение | 隐藏应用 |

## Keys · Клавиши · 按键

`command` ⌘ · `shift` ⇧ · `control` ⌃ · `option` ⌥

**ANSI** · A–Z · 0–9 · F1–F12 · ← → ↑ ↓ · Tab · Space · Delete · Esc · Return · Home · End · Page Up · Page Down · [punctuation / символы / 标点](../Sources/MouseCore/Mapping.swift)

**iTerm2** · `closeTab` sends ⌘W, which closes the current session. В iTerm2 действие `closeTab` закрывает текущий сеанс. 在 iTerm2 中，`closeTab` 会关闭当前会话。

**HID** · Button 3 → `middle` · Button 4 → `back` · Button 5 → `forward` · Consumer AC Pan → `tiltLeft` / `tiltRight`.

The horizontal axis may be a separate wheel. Buttons 4 and 5 may be on top or on the side.

Горизонтальная прокрутка может приходить от отдельного колеса. Кнопки 4 и 5 не обязательно находятся сбоку.

横向滚动也可能来自独立的滚轮。按键 4 和 5 的实际位置因鼠标而异。
