---
name: technical-writing
description: Write or review ZBS Mouse guides, setup steps, troubleshooting, configuration examples and contributor instructions. Keep the product READMEs conversational.
---

# Write ZBS Mouse documentation

Use the clarity principles of [ASD-STE100](https://www.asd-ste100.org/) without claiming formal compliance. Write in the language of the file.

## Choose where the answer belongs

- In the [product README](../../../README.md), start with something the reader can do with their mouse. Keep the voice informal and localize examples naturally. Link to the relevant task for detailed steps.
- In the [user guide](../../../docs/README.md), organize instructions by the reader's goal. Keep behavior, warnings and recovery steps consistent across English, Russian and Simplified Chinese. Update the corresponding `.ru.md` and `.zh-CN.md` files when shared behavior changes.
- Keep platform-specific steps in the relevant section of each guide. Distinguish Windows, X11, Wayland and macOS. Keep CLI commands and cross-build requirements in the [development guide](../../../docs/development.md).
- Keep action IDs and shortcuts in the [shared reference](../../../docs/actions.md). Keep the [release procedure](../zbs-mouse-release/SKILL.md) in English. Link to these sources instead of maintaining copies.

## Make the task reproducible

1. State the required app version, device capability, permission or file only when it affects the task. Put the condition before the action.
2. Use one action per step. Aim for 20 words or fewer. Separate what the reader does from what the app or script does automatically.
3. Give the working directory for commands. Keep dependent commands in order and variables in the same shell. Preserve paths, bundle IDs, JSON keys and key names such as `Tab`.
4. Explain what success looks like. For example, a highlighted row confirms mouse input. Opening a tab in Safari also tests shortcut delivery.
5. Before a change that can lose settings, explain how to back up and restore them. State when to stop after a failure.

## Check the result

- Compare labels with the matching `Resources/*.lproj/Localizable.strings` file. The UI has both `zh-Hans` and `zh-Hant`. Use `zh-Hans` for the Simplified Chinese guide.
- When the profile window changes, compare the [localized screenshots](../../../docs/images) and their README alt text with the current app. Keep the sidebar visible in each screenshot.
- Trace claims about permissions, saved data and update traffic through [the app sources](../../../crates/zbs-mouse/src) and [Info.plist](../../../Resources/Info.plist). Distinguish Debug from installed builds and defaults from saved preferences.
- Follow commands through [the scripts](../../../Scripts) and [CI](../../../.github/workflows/checks.yml). Check shell syntax with `bash -n`. For the [JSON example](../../../docs/config.example.json), run `Scripts/test.sh documented_configuration` from the repository root.
- Search for obsolete instructions and broken links, including translated anchors. Check examples with fixtures when running them would change user data or publish a release.
