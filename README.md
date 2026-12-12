# Калибровка

Офлайн Android-приложение для расчёта остатков топлива, масла и приёмки груза по калибровочным таблицам. Полностью воспроизводит формулы и округление исходной Excel-таблицы без риска случайно повредить формулы при работе с телефона.

## Возможности
- **Топливо:** расчёт по танкам 1–3 (калибровочная таблица) и «Низ» (`× 11.8 л/см`), итоги объёма и веса, сверка с отчётом.
- **Масло:** расчёт по «Лев.вак» и «Прав.вак» с линейной интерполяцией по таблице, итоги и сверка с отчётом.
- **Приёмник:** расчёт итогового объёма и обратный поиск итогового взлива при приёмке топлива.
- **История и кэш:** 100% офлайн хранение истории замеров, плотностей и последнего состояния экранов в памяти приложения.

## Стек
- **Ядро:** Rust + Tauri 2 (послойная архитектура: `domain` → `application` → `infrastructure` → `transport`).
- **UI:** Svelte 5 + TypeScript + Tailwind CSS.

## Установка APK
Готовый подписанный релизный APK для Android (`arm64`):
- **Из раздела Releases:** [Последний релиз (v1.0.0)](https://github.com/xxMelkorxx/oil-fuel-calculation/releases/latest)
- **Прямая загрузка в один клик:** [`kalibrovka-v1.0.0-arm64.apk`](https://github.com/xxMelkorxx/oil-fuel-calculation/raw/main/assets/kalibrovka-v1.0.0-arm64.apk)

## Разработка и тесты
```bash
npm install
cargo test --manifest-path src-tauri/Cargo.toml
npm run check
npx tauri android dev
npx tauri android build --apk --target aarch64
```
