# Спецификация: Калькулятор топлива и масла (Android)

## 1. Цель и ограничения
Мобильное Android-приложение для 100% офлайн-расчётов остатков топлива, масла и приёмки груза по калибровочным таблицам, полностью воспроизводящее формулы из [1.Калибровка финал.xlsx](file:///Users/user/Documents/MyProjects/oil-fuel-calculation/docs/1.Калибровка%20финал.xlsx) без риска повредить формулы при работе с телефона.

- **Целевая платформа:** Android (минимальный размер APK, 100% офлайн).
- **Стек:** Rust + Tauri 2 (ядро) + Svelte 5 + TypeScript + Tailwind CSS (UI).
- **Отладка UI:** запуск на физическом Android-устройстве по USB с macOS (`tauri android dev`).
- **Архитектурные стандарты:** строгое разделение слоёв, абстракции на границах (`trait` / `interface`), обязательные docstrings, отсутствие поясняющих комментариев в теле кода (см. [AGENTS.md](file:///Users/user/Documents/MyProjects/oil-fuel-calculation/AGENTS.md)).

---

## 2. Доменная логика и формулы (1-в-1 с Excel)

### 2.1 Калибровочные таблицы
Данные из листа `Таблицы` встраиваются в слой `infrastructure` в виде статических отсортированных массивов `(key, value)`:
- **Топливо (прямая таблица):** `Взлив, см -> Объём, л` (752 точки: `0.0 -> 0.0`, далее `5.0..380.0` с шагом `0.5 см`, максимум `43490.0 л`).
- **Топливо (обратная таблица):** `Объём, л -> Взлив, см` (752 точки: `0.0 -> 0.0`, `10.0 -> 5.0`, ..., `43490.0 -> 380.0`).
- **Масло (прямая таблица):** `Взлив, см -> Объём, л` (162 точки: `0.0 -> 0.0`, далее `5.0..165.0` с шагом `1.0 см`, максимум `5015.0 л`).

**Правила поиска:**
- **Приближённый поиск вниз (`lookup_floor` — аналог `VLOOKUP(..., TRUE)`):** возвращает значение для наибольшего ключа `<= x`. Для `0 <= x < 5.0` возвращает `0.0`.
- **Линейная интерполяция масла (`lookup_oil_volume`):** для взлива `x`:
  - `base = lookup_floor(x)`
  - `next = lookup_floor(x + 1.0)`
  - `frac = x - x.floor()`
  - `volume = base + (next - base) * frac`
  *(При `x == 165.0` значение `frac == 0.0`, результат равен `5015.0`.)*

### 2.2 Экран «Топливо»
Входные данные:
- Танки `1`, `2`, `3` и `Низ`: для каждого `level_cm: f64` (взлив, см) и `density: f64` (уд. вес).
- `report_kg: Option<f64>` (кол-во по отчёту, кг).

Расчёт:
- Танки `1`, `2`, `3`: `volume_l = lookup_fuel_volume(level_cm)`.
- Танк `Низ`: `volume_l = level_cm * 11.8`.
- Для каждого танка: `mass_kg = volume_l * density`.
- `total_volume_l = (sum(volume_l)).round()` (округление до целого, half-away-from-zero, как `ROUND(..., 0)` в Excel).
- `total_mass_kg = (sum(mass_kg)).round()`.
- `diff_kg = report_kg.map(|r| total_mass_kg - r)`.

Эталонная проверка по Excel:
- Вход: `1: (0, 0)`, `2: (302.0, 0.833)`, `3: (273.5, 0.834)`, `Низ: (114.0, 0.835)`, отчёт `58761`.
- Выход: объёмы `0`, `36575.4`, `32437.2`, `1345.2`; массы `0`, `30467.3082`, `27052.6248`, `1123.242`; итого `70358 л`, `58643 кг`; разница `-118 кг`.

### 2.3 Экран «Масло»
Входные данные:
- Танки `Лев.вак`, `Прав.вак`: `level_cm: f64`, `density: f64`.
- `barrels_kg: f64` (бочки, кг).
- `report_kg: Option<f64>` (кол-во по отчёту, кг).

Расчёт:
- Танки `Лев.вак`, `Прав.вак`: `volume_l = lookup_oil_volume(level_cm)`, `mass_kg = volume_l * density`.
- `total_volume_l = (left.volume_l + right.volume_l).round()`.
- `total_mass_kg = (left.mass_kg + right.mass_kg + barrels_kg).round()`.
- `diff_kg = report_kg.map(|r| total_mass_kg - r)`.

Эталонная проверка по Excel:
- Вход: `Лев.вак: (0, 0.91)`, `Прав.вак: (122.0, 0.91)`, `Бочки: 0`, отчёт `3336`.
- Выход: объём `3894 л`, масса `3544 кг`, разница `+208 кг`.

### 2.4 Экран «Приёмник»
Входные данные:
- `current_level_cm: f64` (взлив в наличии, см).
- `incoming_kg: f64` (принимаемый груз, кг).
- `incoming_density: f64` (уд. вес принимаемого груза).

Расчёт:
- `current_volume_l = lookup_fuel_volume(current_level_cm)`.
- `incoming_volume_l = incoming_kg / incoming_density`.
- `total_volume_l = (current_volume_l + incoming_volume_l).round()`.
- `result_level_cm = lookup_fuel_level_by_volume(total_volume_l)` (обратный `VLOOKUP` по `D3:E753`; если `total_volume_l < 10.0`, возвращает `0.0`).

Эталонная проверка по Excel:
- Вход: взлив `134.0`, принимаемый груз `2000.0 кг`, уд. вес `0.833`.
- Выход: в наличии `12181.8 л`, принимаемый `2400.960384 л`, итого `14583 л`, итоговый взлив `150.5 см`.

---

## 3. Архитектура и слои

### 3.1 Rust (`src-tauri/src/`)
```
src-tauri/src/
├── domain/
│   ├── mod.rs
│   ├── models.rs         # Входы, выходы, HistoryEntry, DensityPresets, DomainError
│   ├── ports.rs          # Трейты: CalibrationProvider, HistoryRepository, PresetRepository
│   ├── validation.rs     # Валидация диапазонов, NaN/Inf, деления на ноль
│   └── calculators.rs    # calculate_fuel, calculate_oil, calculate_receiver
├── application/
│   ├── mod.rs
│   ├── calculation_service.rs
│   ├── history_service.rs
│   └── preset_service.rs
├── infrastructure/
│   ├── mod.rs
│   ├── calibration_data.rs     # Сгенерированные статические таблицы из Excel
│   ├── embedded_calibration.rs # Реализация CalibrationProvider
│   └── json_storage.rs         # Реализация HistoryRepository и PresetRepository (app_data_dir)
├── transport/
│   ├── mod.rs
│   ├── dto.rs            # Сериализуемые DTO запросов, ответов и ошибок
│   └── commands.rs       # Тонкие #[tauri::command] обработчики
├── lib.rs                # Сборка зависимостей (DI) и регистрация команд Tauri
└── main.rs               # Точка входа
```

### 3.2 Frontend (`src/` — Svelte 5 + TypeScript + Tailwind CSS)
```
src/
├── api/
│   ├── calculatorClient.ts      # Интерфейс CalculatorClient
│   └── tauriCalculatorClient.ts # Реализация через @tauri-apps/api/core invoke
├── models/
│   └── calculator.ts            # Типы, соответствующие Rust DTO
├── state/
│   ├── fuelState.svelte.ts
│   ├── oilState.svelte.ts
│   ├── receiverState.svelte.ts
│   └── historyState.svelte.ts
├── components/
│   ├── NumericInput.svelte      # Поле ввода (inputmode="decimal", запятая -> точка)
│   ├── TankCard.svelte          # Карточка танка (ввод + объём/масса)
│   ├── SummaryCard.svelte       # Итоги и сверка с отчётом
│   └── BottomNav.svelte         # Нижняя навигация под большой палец
├── screens/
│   ├── FuelScreen.svelte
│   ├── OilScreen.svelte
│   ├── ReceiverScreen.svelte
│   └── HistoryScreen.svelte
├── App.svelte
└── main.ts
```

---

## 4. Обработка ошибок и UX-детали
- **Валидация на уровне `domain`:**
  - Отрицательные взливы, массы, плотности и нечисловые значения (`NaN`/`Inf`) возвращают `DomainError::Validation(Vec<FieldError>)` с кодом поля и понятным сообщением.
  - Взлив выше максимума таблицы (`> 380.0 см` для топлива, `> 165.0 см` для масла) возвращает ошибку выхода за пределы таблицы.
  - В «Приёмнике» при `incoming_kg > 0` и `incoming_density <= 0` возвращается ошибка по полю `incoming_density` (защита от деления на ноль).
  - Превышение итогового объёма в «Приёмнике» сверх `43490.0 л` возвращает предупреждение/ошибку переполнения танка.
- **Офлайн-пресеты:** последние введённые значения `Уд. вес` сохраняются локально и подставляются при следующем открытии приложения.
- **История расчётов:** сохранение снимка расчёта (timestamp, тип, входы, итоги) в JSON-файл в `app_data_dir`, просмотр списка, загрузка записи обратно в форму и удаление.
- **Мобильная эргономика:** `inputmode="decimal"`, нормализация `,` → `.`, отступы `env(safe-area-inset-*)`, крупные зоны нажатия (минимум 44×44 px), мгновенный пересчёт при вводе.

---

## 5. Верификация и тесты
- **Rust unit-тесты (`cargo test`):**
  - Эталонные тесты по всем 3 листам из `1.Калибровка финал.xlsx`.
  - Граничные случаи: нули, значения `0 < x < 5.0`, дробные взливы топлива (проверка `VLOOKUP` вниз), дробные взливы масла (линейная интерполяция), верхние границы (`380.0 см`, `165.0 см`), переполнение приёмника, деление на ноль.
  - Тесты `JsonStorage` во временной директории (сохранение/чтение/удаление истории и пресетов).
- **Проверка сборки и UI:**
  - `pnpm check` / `pnpm build` без ошибок TypeScript и Svelte.
  - Запуск на подключённом Android-устройстве через `pnpm tauri android dev` и проверка всех 4 экранов.
