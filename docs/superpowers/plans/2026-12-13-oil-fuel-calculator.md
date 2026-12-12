# Oil & Fuel Calculator (Android) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build an offline Android calculator app reproducing all formulas and calibration tables from `docs/1.Калибровка финал.xlsx` 1-to-1, with a thumb-friendly mobile UI and local history/density presets.

**Architecture:** Clean layered Rust core (`domain` → `application` → `infrastructure` → `transport`) inside Tauri 2, paired with a layered Svelte 5 + TypeScript + Tailwind CSS frontend (`api` → `models` → `state` → `components` → `screens`). All cross-layer boundaries use Rust `trait`s and TypeScript `interface`s.

**Tech Stack:** Rust, Tauri 2 (Android), Svelte 5, TypeScript, Vite, Tailwind CSS v4, serde / serde_json.

**Strict Code Rules (from `AGENTS.md`):**
- Use `rtk` for terminal commands (`git`, `cargo`, `pnpm`) when it reduces noise.
- Mandatory abstract docstrings (`///` in Rust, `/** ... */` in TypeScript) on every public module, trait/interface, struct, and function.
- Zero explanatory comments inside function bodies.
- Concise git commits (`type: short description`), never add AI trailers.

---

## File Structure Map

- `package.json`, `vite.config.ts`, `tsconfig.json`, `svelte.config.js`, `index.html` — Frontend build & tooling.
- `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/build.rs`, `src-tauri/capabilities/default.json` — Tauri 2 Android/desktop configuration.
- `src-tauri/src/domain/`:
  - `mod.rs` — Public domain exports.
  - `models.rs` — Input/output structs, `HistoryEntry`, `DensityPresets`, `DomainError`, `FieldError`.
  - `ports.rs` — `CalibrationProvider`, `HistoryRepository`, `PresetRepository` traits.
  - `validation.rs` — Pure input validators (`validate_fuel_input`, `validate_oil_input`, `validate_receiver_input`).
  - `calculators.rs` — Pure Excel-faithful calculators (`calculate_fuel`, `calculate_oil`, `calculate_receiver`).
- `src-tauri/src/application/`:
  - `mod.rs` — Public application service exports.
  - `calculation_service.rs` — Coordinates domain validation & calculation via `CalibrationProvider`.
  - `history_service.rs` — Coordinates history persistence via `HistoryRepository`.
  - `preset_service.rs` — Coordinates density presets via `PresetRepository`.
- `src-tauri/src/infrastructure/`:
  - `mod.rs` — Public infrastructure exports.
  - `calibration_data.rs` — Static calibration arrays generated directly from `docs/1.Калибровка финал.xlsx`.
  - `embedded_calibration.rs` — `EmbeddedCalibrationProvider` implementing `CalibrationProvider`.
  - `json_storage.rs` — `JsonFileStorage` implementing `HistoryRepository` and `PresetRepository`.
- `src-tauri/src/transport/`:
  - `mod.rs` — Public transport exports.
  - `dto.rs` — Serializable IPC request/response/error DTOs.
  - `commands.rs` — Thin `#[tauri::command]` handlers & `AppState`.
- `src-tauri/src/lib.rs`, `src-tauri/src/main.rs` — Dependency wiring & Tauri entrypoint.
- `src/`:
  - `app.css` — Tailwind CSS v4 + mobile safe-area base styles.
  - `models/calculator.ts` — TypeScript contracts mirroring Rust DTOs.
  - `api/calculatorClient.ts` — `CalculatorClient` interface.
  - `api/tauriCalculatorClient.ts` — Tauri `invoke`-backed implementation.
  - `state/fuelState.svelte.ts`, `state/oilState.svelte.ts`, `state/receiverState.svelte.ts`, `state/historyState.svelte.ts` — Reactive screen state.
  - `components/NumericInput.svelte`, `components/TankCard.svelte`, `components/SummaryCard.svelte`, `components/BottomNav.svelte` — Reusable mobile UI primitives.
  - `screens/FuelScreen.svelte`, `screens/OilScreen.svelte`, `screens/ReceiverScreen.svelte`, `screens/HistoryScreen.svelte` — App screens.
  - `App.svelte`, `main.ts` — Root shell & mount.

---

### Task 1: Scaffold Tauri 2 + Svelte 5 + Tailwind Project

**Files:**
- Create: `.gitignore`
- Create: `package.json`
- Create: `tsconfig.json`
- Create: `svelte.config.js`
- Create: `vite.config.ts`
- Create: `index.html`
- Create: `src/app.css`
- Create: `src/main.ts`
- Create: `src/App.svelte`
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/build.rs`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/capabilities/default.json`
- Create: `src-tauri/src/lib.rs`
- Create: `src-tauri/src/main.rs`

- [ ] **Step 1: Ensure `pnpm` is available (via `corepack` or `npm`)**

Run: `corepack enable pnpm 2>/dev/null || npm install -g pnpm`
Verify: `pnpm -v`

- [ ] **Step 2: Create `.gitignore` and frontend config files**

Create `.gitignore`:
```gitignore
node_modules/
dist/
src-tauri/target/
src-tauri/gen/
.DS_Store
```

Create `package.json`:
```json
{
  "name": "oil-fuel-calculation",
  "private": true,
  "version": "0.1.0",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "vite build",
    "check": "svelte-check --tsconfig ./tsconfig.json",
    "tauri": "tauri"
  },
  "dependencies": {
    "@tauri-apps/api": "^2.5.0"
  },
  "devDependencies": {
    "@sveltejs/vite-plugin-svelte": "^5.0.3",
    "@tailwindcss/vite": "^4.1.0",
    "@tauri-apps/cli": "^2.5.0",
    "svelte": "^5.28.0",
    "svelte-check": "^4.1.6",
    "tailwindcss": "^4.1.0",
    "typescript": "^5.8.0",
    "vite": "^6.3.0"
  }
}
```

Create `tsconfig.json`:
```json
{
  "compilerOptions": {
    "target": "ES2022",
    "useDefineForClassFields": true,
    "module": "ESNext",
    "resolveJsonModule": true,
    "allowJs": false,
    "checkJs": false,
    "isolatedModules": true,
    "moduleDetection": "force",
    "moduleResolution": "bundler",
    "strict": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noFallthroughCasesInSwitch": true,
    "skipLibCheck": true,
    "noEmit": true
  },
  "include": ["src/**/*.ts", "src/**/*.svelte"]
}
```

Create `svelte.config.js`:
```js
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

export default {
  preprocess: vitePreprocess(),
};
```

Create `vite.config.ts`:
```ts
import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";

const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  plugins: [tailwindcss(), svelte()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
});
```

Create `index.html`:
```html
<!doctype html>
<html lang="ru">
  <head>
    <meta charset="UTF-8" />
    <meta
      name="viewport"
      content="width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=no, viewport-fit=cover"
    />
    <title>Калькулятор топлива и масла</title>
  </head>
  <body class="bg-slate-950 text-slate-100 antialiased selection:bg-sky-500/30">
    <div id="app"></div>
    <script type="module" src="/src/main.ts"></script>
  </body>
</html>
```

Create `src/app.css`:
```css
@import "tailwindcss";

@layer base {
  html,
  body,
  #app {
    height: 100%;
    margin: 0;
    padding: 0;
    overscroll-behavior-y: none;
    -webkit-tap-highlight-color: transparent;
  }
}
```

Create `src/main.ts`:
```ts
import { mount } from "svelte";
import "./app.css";
import App from "./App.svelte";

const target = document.getElementById("app");
if (!target) {
  throw new Error("Root element #app not found");
}

mount(App, { target });
```

Create `src/App.svelte`:
```svelte
<main class="flex min-h-screen items-center justify-center p-4">
  <h1 class="text-lg font-semibold text-slate-100">Калькулятор топлива и масла</h1>
</main>
```

- [ ] **Step 3: Create Tauri 2 Rust crate files**

Create `src-tauri/Cargo.toml`:
```toml
[package]
name = "oil_fuel_calculation"
version = "0.1.0"
edition = "2021"

[lib]
name = "oil_fuel_calculation_lib"
crate-type = ["staticlib", "cdylib", "rlib"]

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tauri = { version = "2", features = [] }

[dev-dependencies]
tempfile = "3"

[profile.release]
panic = "abort"
codegen-units = 1
lto = true
opt-level = "s"
strip = true
```

Create `src-tauri/build.rs`:
```rust
fn main() {
    tauri_build::build()
}
```

Create `src-tauri/tauri.conf.json`:
```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "Калькулятор ГСМ",
  "version": "0.1.0",
  "identifier": "com.oilfuel.calculator",
  "build": {
    "beforeDevCommand": "pnpm dev",
    "devUrl": "http://localhost:1420",
    "beforeBuildCommand": "pnpm build",
    "frontendDist": "../dist"
  },
  "app": {
    "windows": [
      {
        "title": "Калькулятор топлива и масла",
        "width": 412,
        "height": 892
      }
    ],
    "security": {
      "csp": null
    }
  },
  "bundle": {
    "active": true,
    "targets": "all"
  }
}
```

Create `src-tauri/capabilities/default.json`:
```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "Default mobile and desktop capability",
  "windows": ["main"],
  "permissions": ["core:default"]
}
```

Create `src-tauri/src/lib.rs`:
```rust
//! Application library entrypoint for Tauri runtime initialization.

/// Runs the Tauri application lifecycle.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

Create `src-tauri/src/main.rs`:
```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    oil_fuel_calculation_lib::run();
}
```

- [ ] **Step 4: Install frontend dependencies and verify build**

Run: `pnpm install && rtk pnpm check && rtk pnpm build`
Expected: PASS, `dist/` built cleanly.

- [ ] **Step 5: Verify Rust crate compiles**

Run: `rtk cargo check --manifest-path src-tauri/Cargo.toml`
Expected: PASS (0 errors).

- [ ] **Step 6: Commit scaffold**

```bash
git add .gitignore package.json pnpm-lock.yaml tsconfig.json svelte.config.js vite.config.ts index.html src/ src-tauri/
rtk git commit -m "chore: scaffold tauri 2 and svelte 5 project"
```

---

### Task 2: Domain Models, Ports, and Validation (TDD)

**Files:**
- Create: `src-tauri/src/domain/mod.rs`
- Create: `src-tauri/src/domain/models.rs`
- Create: `src-tauri/src/domain/ports.rs`
- Create: `src-tauri/src/domain/validation.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Create `src-tauri/src/domain/models.rs`**

```rust
//! Core domain data structures for fuel, oil, receiver calculations, presets, and history.

use serde::{Deserialize, Serialize};

/// Input measurement for a single calibrated tank.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TankMeasurementInput {
    pub level_cm: f64,
    pub density: f64,
}

/// Computed volume and mass for a single tank.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TankMeasurementResult {
    pub volume_l: f64,
    pub mass_kg: f64,
}

/// Input payload for fuel calculation across all four tanks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FuelCalculationInput {
    pub tank_1: TankMeasurementInput,
    pub tank_2: TankMeasurementInput,
    pub tank_3: TankMeasurementInput,
    pub tank_bottom: TankMeasurementInput,
    pub report_kg: Option<f64>,
}

/// Output result for fuel calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FuelCalculationResult {
    pub tank_1: TankMeasurementResult,
    pub tank_2: TankMeasurementResult,
    pub tank_3: TankMeasurementResult,
    pub tank_bottom: TankMeasurementResult,
    pub total_volume_l: f64,
    pub total_mass_kg: f64,
    pub diff_kg: Option<f64>,
}

/// Input payload for oil calculation across vacuum tanks and barrels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OilCalculationInput {
    pub left_vac: TankMeasurementInput,
    pub right_vac: TankMeasurementInput,
    pub barrels_kg: f64,
    pub report_kg: Option<f64>,
}

/// Output result for oil calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OilCalculationResult {
    pub left_vac: TankMeasurementResult,
    pub right_vac: TankMeasurementResult,
    pub barrels_kg: f64,
    pub total_volume_l: f64,
    pub total_mass_kg: f64,
    pub diff_kg: Option<f64>,
}

/// Input payload for fuel receiver intake calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReceiverCalculationInput {
    pub current_level_cm: f64,
    pub incoming_kg: f64,
    pub incoming_density: f64,
}

/// Output result for fuel receiver intake calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReceiverCalculationResult {
    pub current_volume_l: f64,
    pub incoming_volume_l: f64,
    pub total_volume_l: f64,
    pub result_level_cm: f64,
}

/// Persisted default densities for quick data entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DensityPresets {
    pub fuel_tank_1: f64,
    pub fuel_tank_2: f64,
    pub fuel_tank_3: f64,
    pub fuel_tank_bottom: f64,
    pub oil_left_vac: f64,
    pub oil_right_vac: f64,
    pub receiver_density: f64,
}

impl Default for DensityPresets {
    fn default() -> Self {
        Self {
            fuel_tank_1: 0.833,
            fuel_tank_2: 0.833,
            fuel_tank_3: 0.834,
            fuel_tank_bottom: 0.835,
            oil_left_vac: 0.91,
            oil_right_vac: 0.91,
            receiver_density: 0.833,
        }
    }
}

/// Tagged payload stored inside a calculation history entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HistoryPayload {
    Fuel {
        input: FuelCalculationInput,
        result: FuelCalculationResult,
    },
    Oil {
        input: OilCalculationInput,
        result: OilCalculationResult,
    },
    Receiver {
        input: ReceiverCalculationInput,
        result: ReceiverCalculationResult,
    },
}

/// Persisted snapshot of a completed calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub timestamp_ms: u64,
    pub payload: HistoryPayload,
}

/// Field-scoped validation failure descriptor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

/// Domain error variants returned by calculators and repositories.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "details", rename_all = "snake_case")]
pub enum DomainError {
    Validation(Vec<FieldError>),
    Storage(String),
}
```

- [ ] **Step 2: Create `src-tauri/src/domain/ports.rs`**

```rust
//! Abstract ports defining domain boundaries for calibration lookup and persistence.

use crate::domain::models::{DensityPresets, DomainError, HistoryEntry};

/// Abstraction over fuel and oil calibration lookup tables.
pub trait CalibrationProvider: Send + Sync {
    /// Returns the maximum supported fuel sounding level in centimeters.
    fn max_fuel_level_cm(&self) -> f64;

    /// Returns the maximum supported fuel tank volume in liters.
    fn max_fuel_volume_l(&self) -> f64;

    /// Returns the maximum supported oil sounding level in centimeters.
    fn max_oil_level_cm(&self) -> f64;

    /// Resolves fuel tank volume in liters using floor lookup matching Excel VLOOKUP.
    fn lookup_fuel_volume(&self, level_cm: f64) -> f64;

    /// Resolves fuel tank sounding level in centimeters by volume using floor lookup.
    fn lookup_fuel_level(&self, volume_l: f64) -> f64;

    /// Resolves oil tank volume in liters using piecewise linear interpolation.
    fn lookup_oil_volume(&self, level_cm: f64) -> f64;
}

/// Abstraction over local calculation history persistence.
pub trait HistoryRepository: Send + Sync {
    /// Returns all persisted history entries ordered newest first.
    fn list_entries(&self) -> Result<Vec<HistoryEntry>, DomainError>;

    /// Appends or updates a history entry in persistent storage.
    fn save_entry(&self, entry: HistoryEntry) -> Result<HistoryEntry, DomainError>;

    /// Removes a history entry by identifier.
    fn delete_entry(&self, id: &str) -> Result<(), DomainError>;
}

/// Abstraction over local density preset persistence.
pub trait PresetRepository: Send + Sync {
    /// Loads saved density presets or returns defaults if none exist.
    fn load_presets(&self) -> Result<DensityPresets, DomainError>;

    /// Persists density presets.
    fn save_presets(&self, presets: &DensityPresets) -> Result<(), DomainError>;
}
```

- [ ] **Step 3: Create `src-tauri/src/domain/validation.rs` with unit tests**

```rust
//! Pure validation rules for calculation inputs.

use crate::domain::models::{
    DomainError, FieldError, FuelCalculationInput, OilCalculationInput, ReceiverCalculationInput,
    TankMeasurementInput,
};
use crate::domain::ports::CalibrationProvider;

/// Validates all numeric inputs for a fuel calculation.
pub fn validate_fuel_input(
    input: &FuelCalculationInput,
    calibration: &dyn CalibrationProvider,
) -> Result<(), DomainError> {
    let mut errors = Vec::new();
    let max_level = calibration.max_fuel_level_cm();

    validate_calibrated_tank(&input.tank_1, "tank_1", max_level, &mut errors);
    validate_calibrated_tank(&input.tank_2, "tank_2", max_level, &mut errors);
    validate_calibrated_tank(&input.tank_3, "tank_3", max_level, &mut errors);
    validate_non_negative(input.tank_bottom.level_cm, "tank_bottom.level_cm", &mut errors);
    validate_non_negative(input.tank_bottom.density, "tank_bottom.density", &mut errors);

    if let Some(report) = input.report_kg {
        validate_non_negative(report, "report_kg", &mut errors);
    }

    finalize(errors)
}

/// Validates all numeric inputs for an oil calculation.
pub fn validate_oil_input(
    input: &OilCalculationInput,
    calibration: &dyn CalibrationProvider,
) -> Result<(), DomainError> {
    let mut errors = Vec::new();
    let max_level = calibration.max_oil_level_cm();

    validate_calibrated_tank(&input.left_vac, "left_vac", max_level, &mut errors);
    validate_calibrated_tank(&input.right_vac, "right_vac", max_level, &mut errors);
    validate_non_negative(input.barrels_kg, "barrels_kg", &mut errors);

    if let Some(report) = input.report_kg {
        validate_non_negative(report, "report_kg", &mut errors);
    }

    finalize(errors)
}

/// Validates all numeric inputs for a receiver intake calculation.
pub fn validate_receiver_input(
    input: &ReceiverCalculationInput,
    calibration: &dyn CalibrationProvider,
) -> Result<(), DomainError> {
    let mut errors = Vec::new();
    let max_level = calibration.max_fuel_level_cm();

    validate_range(
        input.current_level_cm,
        0.0,
        max_level,
        "current_level_cm",
        &mut errors,
    );
    validate_non_negative(input.incoming_kg, "incoming_kg", &mut errors);
    validate_non_negative(input.incoming_density, "incoming_density", &mut errors);

    if input.incoming_kg > 0.0 && input.incoming_density <= 0.0 {
        errors.push(FieldError {
            field: "incoming_density".to_string(),
            message: "Уд. вес должен быть больше 0".to_string(),
        });
    }

    finalize(errors)
}

fn validate_calibrated_tank(
    tank: &TankMeasurementInput,
    prefix: &str,
    max_level: f64,
    errors: &mut Vec<FieldError>,
) {
    validate_range(
        tank.level_cm,
        0.0,
        max_level,
        &format!("{prefix}.level_cm"),
        errors,
    );
    validate_non_negative(tank.density, &format!("{prefix}.density"), errors);
}

fn validate_non_negative(value: f64, field: &str, errors: &mut Vec<FieldError>) {
    if !value.is_finite() || value < 0.0 {
        errors.push(FieldError {
            field: field.to_string(),
            message: "Значение не может быть отрицательным".to_string(),
        });
    }
}

fn validate_range(value: f64, min: f64, max: f64, field: &str, errors: &mut Vec<FieldError>) {
    if !value.is_finite() || value < min {
        errors.push(FieldError {
            field: field.to_string(),
            message: "Значение не может быть отрицательным".to_string(),
        });
    } else if value > max {
        errors.push(FieldError {
            field: field.to_string(),
            message: format!("Максимум по таблице: {max} см"),
        });
    }
}

fn finalize(errors: Vec<FieldError>) -> Result<(), DomainError> {
    if errors.is_empty() {
        Ok(())
    } else {
        Err(DomainError::Validation(errors))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct StubCalibration;

    impl CalibrationProvider for StubCalibration {
        fn max_fuel_level_cm(&self) -> f64 { 380.0 }
        fn max_fuel_volume_l(&self) -> f64 { 43490.0 }
        fn max_oil_level_cm(&self) -> f64 { 165.0 }
        fn lookup_fuel_volume(&self, _level_cm: f64) -> f64 { 0.0 }
        fn lookup_fuel_level(&self, _volume_l: f64) -> f64 { 0.0 }
        fn lookup_oil_volume(&self, _level_cm: f64) -> f64 { 0.0 }
    }

    #[test]
    fn rejects_fuel_level_above_table_max() {
        let input = FuelCalculationInput {
            tank_1: TankMeasurementInput { level_cm: 381.0, density: 0.833 },
            tank_2: TankMeasurementInput { level_cm: 0.0, density: 0.0 },
            tank_3: TankMeasurementInput { level_cm: 0.0, density: 0.0 },
            tank_bottom: TankMeasurementInput { level_cm: 0.0, density: 0.0 },
            report_kg: None,
        };
        let err = validate_fuel_input(&input, &StubCalibration).unwrap_err();
        match err {
            DomainError::Validation(list) => {
                assert_eq!(list.len(), 1);
                assert_eq!(list[0].field, "tank_1.level_cm");
            }
            _ => panic!("expected validation error"),
        }
    }

    #[test]
    fn rejects_zero_density_when_incoming_mass_positive() {
        let input = ReceiverCalculationInput {
            current_level_cm: 100.0,
            incoming_kg: 500.0,
            incoming_density: 0.0,
        };
        let err = validate_receiver_input(&input, &StubCalibration).unwrap_err();
        match err {
            DomainError::Validation(list) => {
                assert_eq!(list[0].field, "incoming_density");
            }
            _ => panic!("expected validation error"),
        }
    }

    #[test]
    fn allows_zero_density_when_incoming_mass_is_zero() {
        let input = ReceiverCalculationInput {
            current_level_cm: 100.0,
            incoming_kg: 0.0,
            incoming_density: 0.0,
        };
        assert!(validate_receiver_input(&input, &StubCalibration).is_ok());
    }
}
```

- [ ] **Step 4: Create `src-tauri/src/domain/mod.rs` and wire into `lib.rs`**

Create `src-tauri/src/domain/mod.rs`:
```rust
//! Pure domain layer containing calculation models, ports, validation, and formulas.

pub mod models;
pub mod ports;
pub mod validation;
```

Add `pub mod domain;` to `src-tauri/src/lib.rs`.

- [ ] **Step 5: Run domain validation tests**

Run: `rtk cargo test --manifest-path src-tauri/Cargo.toml`
Expected: 3 tests PASS.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/domain/ src-tauri/src/lib.rs
rtk git commit -m "feat: add domain models, ports, and validation"
```

---

### Task 3: Domain Calculators (TDD)

**Files:**
- Create: `src-tauri/src/domain/calculators.rs`
- Modify: `src-tauri/src/domain/mod.rs`

- [ ] **Step 1: Create `src-tauri/src/domain/calculators.rs` with formulas and unit tests**

```rust
//! Pure calculation functions reproducing Excel formulas for fuel, oil, and receiver sheets.

use crate::domain::models::{
    DomainError, FieldError, FuelCalculationInput, FuelCalculationResult, OilCalculationInput,
    OilCalculationResult, ReceiverCalculationInput, ReceiverCalculationResult,
    TankMeasurementResult,
};
use crate::domain::ports::CalibrationProvider;
use crate::domain::validation::{
    validate_fuel_input, validate_oil_input, validate_receiver_input,
};

const BOTTOM_TANK_LITERS_PER_CM: f64 = 11.8;

/// Computes fuel volumes, masses, rounded totals, and report discrepancy.
pub fn calculate_fuel(
    input: &FuelCalculationInput,
    calibration: &dyn CalibrationProvider,
) -> Result<FuelCalculationResult, DomainError> {
    validate_fuel_input(input, calibration)?;

    let tank_1 = build_tank_result(
        calibration.lookup_fuel_volume(input.tank_1.level_cm),
        input.tank_1.density,
    );
    let tank_2 = build_tank_result(
        calibration.lookup_fuel_volume(input.tank_2.level_cm),
        input.tank_2.density,
    );
    let tank_3 = build_tank_result(
        calibration.lookup_fuel_volume(input.tank_3.level_cm),
        input.tank_3.density,
    );
    let tank_bottom = build_tank_result(
        input.tank_bottom.level_cm * BOTTOM_TANK_LITERS_PER_CM,
        input.tank_bottom.density,
    );

    let total_volume_l =
        (tank_1.volume_l + tank_2.volume_l + tank_3.volume_l + tank_bottom.volume_l).round();
    let total_mass_kg =
        (tank_1.mass_kg + tank_2.mass_kg + tank_3.mass_kg + tank_bottom.mass_kg).round();
    let diff_kg = input.report_kg.map(|report| total_mass_kg - report);

    Ok(FuelCalculationResult {
        tank_1,
        tank_2,
        tank_3,
        tank_bottom,
        total_volume_l,
        total_mass_kg,
        diff_kg,
    })
}

/// Computes oil volumes, masses, rounded totals including barrels, and report discrepancy.
pub fn calculate_oil(
    input: &OilCalculationInput,
    calibration: &dyn CalibrationProvider,
) -> Result<OilCalculationResult, DomainError> {
    validate_oil_input(input, calibration)?;

    let left_vac = build_tank_result(
        calibration.lookup_oil_volume(input.left_vac.level_cm),
        input.left_vac.density,
    );
    let right_vac = build_tank_result(
        calibration.lookup_oil_volume(input.right_vac.level_cm),
        input.right_vac.density,
    );

    let total_volume_l = (left_vac.volume_l + right_vac.volume_l).round();
    let total_mass_kg = (left_vac.mass_kg + right_vac.mass_kg + input.barrels_kg).round();
    let diff_kg = input.report_kg.map(|report| total_mass_kg - report);

    Ok(OilCalculationResult {
        left_vac,
        right_vac,
        barrels_kg: input.barrels_kg,
        total_volume_l,
        total_mass_kg,
        diff_kg,
    })
}

/// Computes resulting tank volume and sounding level after receiving incoming fuel.
pub fn calculate_receiver(
    input: &ReceiverCalculationInput,
    calibration: &dyn CalibrationProvider,
) -> Result<ReceiverCalculationResult, DomainError> {
    validate_receiver_input(input, calibration)?;

    let current_volume_l = calibration.lookup_fuel_volume(input.current_level_cm);
    let incoming_volume_l = if input.incoming_kg == 0.0 {
        0.0
    } else {
        input.incoming_kg / input.incoming_density
    };
    let total_volume_l = (current_volume_l + incoming_volume_l).round();

    if total_volume_l > calibration.max_fuel_volume_l() {
        return Err(DomainError::Validation(vec![FieldError {
            field: "incoming_kg".to_string(),
            message: format!(
                "Превышен макс. объём танка ({} л)",
                calibration.max_fuel_volume_l()
            ),
        }]));
    }

    let result_level_cm = calibration.lookup_fuel_level(total_volume_l);

    Ok(ReceiverCalculationResult {
        current_volume_l,
        incoming_volume_l,
        total_volume_l,
        result_level_cm,
    })
}

fn build_tank_result(volume_l: f64, density: f64) -> TankMeasurementResult {
    TankMeasurementResult {
        volume_l,
        mass_kg: volume_l * density,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::models::TankMeasurementInput;

    struct MockCalibration;

    impl CalibrationProvider for MockCalibration {
        fn max_fuel_level_cm(&self) -> f64 { 380.0 }
        fn max_fuel_volume_l(&self) -> f64 { 43490.0 }
        fn max_oil_level_cm(&self) -> f64 { 165.0 }
        fn lookup_fuel_volume(&self, level_cm: f64) -> f64 {
            match level_cm {
                x if (x - 302.0).abs() < 1e-9 => 36575.4,
                x if (x - 273.5).abs() < 1e-9 => 32437.2,
                x if (x - 134.0).abs() < 1e-9 => 12181.8,
                _ => 0.0,
            }
        }
        fn lookup_fuel_level(&self, volume_l: f64) -> f64 {
            if (volume_l - 14583.0).abs() < 1e-9 {
                150.5
            } else {
                0.0
            }
        }
        fn lookup_oil_volume(&self, level_cm: f64) -> f64 {
            if (level_cm - 122.0).abs() < 1e-9 {
                3894.0
            } else {
                0.0
            }
        }
    }

    #[test]
    fn calculates_fuel_matching_excel_reference() {
        let input = FuelCalculationInput {
            tank_1: TankMeasurementInput { level_cm: 0.0, density: 0.0 },
            tank_2: TankMeasurementInput { level_cm: 302.0, density: 0.833 },
            tank_3: TankMeasurementInput { level_cm: 273.5, density: 0.834 },
            tank_bottom: TankMeasurementInput { level_cm: 114.0, density: 0.835 },
            report_kg: Some(58761.0),
        };
        let res = calculate_fuel(&input, &MockCalibration).unwrap();
        assert_eq!(res.total_volume_l, 70358.0);
        assert_eq!(res.total_mass_kg, 58643.0);
        assert_eq!(res.diff_kg, Some(-118.0));
    }

    #[test]
    fn calculates_oil_matching_excel_reference() {
        let input = OilCalculationInput {
            left_vac: TankMeasurementInput { level_cm: 0.0, density: 0.91 },
            right_vac: TankMeasurementInput { level_cm: 122.0, density: 0.91 },
            barrels_kg: 0.0,
            report_kg: Some(3336.0),
        };
        let res = calculate_oil(&input, &MockCalibration).unwrap();
        assert_eq!(res.total_volume_l, 3894.0);
        assert_eq!(res.total_mass_kg, 3544.0);
        assert_eq!(res.diff_kg, Some(208.0));
    }

    #[test]
    fn calculates_receiver_matching_excel_reference() {
        let input = ReceiverCalculationInput {
            current_level_cm: 134.0,
            incoming_kg: 2000.0,
            incoming_density: 0.833,
        };
        let res = calculate_receiver(&input, &MockCalibration).unwrap();
        assert_eq!(res.current_volume_l, 12181.8);
        assert!((res.incoming_volume_l - 2400.9603841536615).abs() < 1e-6);
        assert_eq!(res.total_volume_l, 14583.0);
        assert_eq!(res.result_level_cm, 150.5);
    }

    #[test]
    fn rejects_receiver_tank_overflow() {
        let input = ReceiverCalculationInput {
            current_level_cm: 302.0,
            incoming_kg: 10000.0,
            incoming_density: 0.8,
        };
        let err = calculate_receiver(&input, &MockCalibration).unwrap_err();
        match err {
            DomainError::Validation(list) => assert_eq!(list[0].field, "incoming_kg"),
            _ => panic!("expected overflow validation error"),
        }
    }
}
```

- [ ] **Step 2: Export `calculators` from `src-tauri/src/domain/mod.rs`**

Add `pub mod calculators;` to `src-tauri/src/domain/mod.rs`.

- [ ] **Step 3: Run tests**

Run: `rtk cargo test --manifest-path src-tauri/Cargo.toml`
Expected: 7 tests PASS.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/domain/
rtk git commit -m "feat: add fuel, oil, and receiver calculators"
```

---

### Task 4: Infrastructure — Embedded Calibration Tables from Excel + JSON Storage (TDD)

**Files:**
- Create: `src-tauri/src/infrastructure/mod.rs`
- Create: `src-tauri/src/infrastructure/calibration_data.rs` (generated from `docs/1.Калибровка финал.xlsx`)
- Create: `src-tauri/src/infrastructure/embedded_calibration.rs`
- Create: `src-tauri/src/infrastructure/json_storage.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Generate `src-tauri/src/infrastructure/calibration_data.rs` directly from `docs/1.Калибровка финал.xlsx`**

Run a one-shot Python generator reading `xl/worksheets/sheet4.xml` (`Таблицы`) and writing:
- `pub const FUEL_LEVEL_TO_VOLUME: &[(f64, f64)]` (752 rows `A2:B753`)
- `pub const FUEL_VOLUME_TO_LEVEL: &[(f64, f64)]` (751 rows `D3:E753`, plus `(0.0, 0.0)` from `D2:E2`)
- `pub const OIL_LEVEL_TO_VOLUME: &[(f64, f64)]` (162 rows `G2:H163`)

Verify generated array lengths: `FUEL_LEVEL_TO_VOLUME.len() == 752`, `OIL_LEVEL_TO_VOLUME.len() == 162`.

- [ ] **Step 2: Create `src-tauri/src/infrastructure/embedded_calibration.rs` with full Excel reference integration tests**

```rust
//! Calibration provider backed by compile-time embedded tables extracted from Excel.

use crate::domain::ports::CalibrationProvider;
use crate::infrastructure::calibration_data::{
    FUEL_LEVEL_TO_VOLUME, FUEL_VOLUME_TO_LEVEL, OIL_LEVEL_TO_VOLUME,
};

/// Static calibration provider using embedded vessel calibration tables.
#[derive(Debug, Default, Clone, Copy)]
pub struct EmbeddedCalibrationProvider;

impl CalibrationProvider for EmbeddedCalibrationProvider {
    fn max_fuel_level_cm(&self) -> f64 {
        FUEL_LEVEL_TO_VOLUME.last().map(|p| p.0).unwrap_or(0.0)
    }

    fn max_fuel_volume_l(&self) -> f64 {
        FUEL_LEVEL_TO_VOLUME.last().map(|p| p.1).unwrap_or(0.0)
    }

    fn max_oil_level_cm(&self) -> f64 {
        OIL_LEVEL_TO_VOLUME.last().map(|p| p.0).unwrap_or(0.0)
    }

    fn lookup_fuel_volume(&self, level_cm: f64) -> f64 {
        lookup_floor(FUEL_LEVEL_TO_VOLUME, level_cm)
    }

    fn lookup_fuel_level(&self, volume_l: f64) -> f64 {
        if volume_l < FUEL_VOLUME_TO_LEVEL[1].0 {
            return 0.0;
        }
        lookup_floor(&FUEL_VOLUME_TO_LEVEL[1..], volume_l)
    }

    fn lookup_oil_volume(&self, level_cm: f64) -> f64 {
        let base = lookup_floor(OIL_LEVEL_TO_VOLUME, level_cm);
        let frac = level_cm.rem_euclid(1.0);
        if frac == 0.0 {
            return base;
        }
        let next = lookup_floor(OIL_LEVEL_TO_VOLUME, level_cm + 1.0);
        base + (next - base) * frac
    }
}

fn lookup_floor(table: &[(f64, f64)], key: f64) -> f64 {
    let idx = table.partition_point(|&(k, _)| k <= key);
    if idx == 0 {
        0.0
    } else {
        table[idx - 1].1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::calculators::{calculate_fuel, calculate_oil, calculate_receiver};
    use crate::domain::models::{
        FuelCalculationInput, OilCalculationInput, ReceiverCalculationInput, TankMeasurementInput,
    };

    #[test]
    fn matches_excel_fuel_sheet_end_to_end() {
        let provider = EmbeddedCalibrationProvider;
        let input = FuelCalculationInput {
            tank_1: TankMeasurementInput { level_cm: 0.0, density: 0.0 },
            tank_2: TankMeasurementInput { level_cm: 302.0, density: 0.833 },
            tank_3: TankMeasurementInput { level_cm: 273.5, density: 0.834 },
            tank_bottom: TankMeasurementInput { level_cm: 114.0, density: 0.835 },
            report_kg: Some(58761.0),
        };
        let res = calculate_fuel(&input, &provider).unwrap();
        assert_eq!(res.tank_2.volume_l, 36575.4);
        assert_eq!(res.tank_3.volume_l, 32437.2);
        assert_eq!(res.tank_bottom.volume_l, 1345.2);
        assert_eq!(res.total_volume_l, 70358.0);
        assert_eq!(res.total_mass_kg, 58643.0);
        assert_eq!(res.diff_kg, Some(-118.0));
    }

    #[test]
    fn matches_excel_oil_sheet_end_to_end() {
        let provider = EmbeddedCalibrationProvider;
        let input = OilCalculationInput {
            left_vac: TankMeasurementInput { level_cm: 0.0, density: 0.91 },
            right_vac: TankMeasurementInput { level_cm: 122.0, density: 0.91 },
            barrels_kg: 0.0,
            report_kg: Some(3336.0),
        };
        let res = calculate_oil(&input, &provider).unwrap();
        assert_eq!(res.right_vac.volume_l, 3894.0);
        assert_eq!(res.total_volume_l, 3894.0);
        assert_eq!(res.total_mass_kg, 3544.0);
        assert_eq!(res.diff_kg, Some(208.0));
    }

    #[test]
    fn interpolates_fractional_oil_level_like_excel() {
        let provider = EmbeddedCalibrationProvider;
        let vol = provider.lookup_oil_volume(5.5);
        assert!((vol - 47.6).abs() < 1e-9);
    }

    #[test]
    fn uses_floor_vlookup_for_fractional_fuel_level() {
        let provider = EmbeddedCalibrationProvider;
        assert_eq!(provider.lookup_fuel_volume(273.3), provider.lookup_fuel_volume(273.0));
        assert_eq!(provider.lookup_fuel_volume(4.9), 0.0);
    }

    #[test]
    fn matches_excel_receiver_sheet_end_to_end() {
        let provider = EmbeddedCalibrationProvider;
        let input = ReceiverCalculationInput {
            current_level_cm: 134.0,
            incoming_kg: 2000.0,
            incoming_density: 0.833,
        };
        let res = calculate_receiver(&input, &provider).unwrap();
        assert_eq!(res.current_volume_l, 12181.8);
        assert_eq!(res.total_volume_l, 14583.0);
        assert_eq!(res.result_level_cm, 150.5);
    }
}
```

- [ ] **Step 3: Create `src-tauri/src/infrastructure/json_storage.rs` with unit tests**

```rust
//! Local JSON file repository for calculation history and density presets.

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use crate::domain::models::{DensityPresets, DomainError, HistoryEntry};
use crate::domain::ports::{HistoryRepository, PresetRepository};

const HISTORY_FILE: &str = "history.json";
const PRESETS_FILE: &str = "presets.json";

/// Thread-safe JSON file storage rooted in the application data directory.
pub struct JsonFileStorage {
    base_dir: PathBuf,
    lock: Mutex<()>,
}

impl JsonFileStorage {
    /// Creates a new storage instance targeting the given directory.
    pub fn new(base_dir: PathBuf) -> Self {
        Self {
            base_dir,
            lock: Mutex::new(()),
        }
    }

    fn ensure_dir(&self) -> Result<(), DomainError> {
        fs::create_dir_all(&self.base_dir)
            .map_err(|e| DomainError::Storage(format!("Failed to create data dir: {e}")))
    }

    fn read_json<T: serde::de::DeserializeOwned + Default>(
        &self,
        filename: &str,
    ) -> Result<T, DomainError> {
        let path = self.base_dir.join(filename);
        if !path.exists() {
            return Ok(T::default());
        }
        let content = fs::read_to_string(&path)
            .map_err(|e| DomainError::Storage(format!("Failed to read {filename}: {e}")))?;
        serde_json::from_str(&content)
            .map_err(|e| DomainError::Storage(format!("Failed to parse {filename}: {e}")))
    }

    fn write_json<T: serde::Serialize>(&self, filename: &str, value: &T) -> Result<(), DomainError> {
        self.ensure_dir()?;
        let path = self.base_dir.join(filename);
        let serialized = serde_json::to_string_pretty(value)
            .map_err(|e| DomainError::Storage(format!("Failed to serialize {filename}: {e}")))?;
        fs::write(&path, serialized)
            .map_err(|e| DomainError::Storage(format!("Failed to write {filename}: {e}")))
    }
}

impl HistoryRepository for JsonFileStorage {
    fn list_entries(&self) -> Result<Vec<HistoryEntry>, DomainError> {
        let _guard = self.lock.lock().map_err(|e| DomainError::Storage(e.to_string()))?;
        let mut entries: Vec<HistoryEntry> = self.read_json(HISTORY_FILE)?;
        entries.sort_by(|a, b| b.timestamp_ms.cmp(&a.timestamp_ms));
        Ok(entries)
    }

    fn save_entry(&self, entry: HistoryEntry) -> Result<HistoryEntry, DomainError> {
        let _guard = self.lock.lock().map_err(|e| DomainError::Storage(e.to_string()))?;
        let mut entries: Vec<HistoryEntry> = self.read_json(HISTORY_FILE)?;
        entries.retain(|item| item.id != entry.id);
        entries.insert(0, entry.clone());
        self.write_json(HISTORY_FILE, &entries)?;
        Ok(entry)
    }

    fn delete_entry(&self, id: &str) -> Result<(), DomainError> {
        let _guard = self.lock.lock().map_err(|e| DomainError::Storage(e.to_string()))?;
        let mut entries: Vec<HistoryEntry> = self.read_json(HISTORY_FILE)?;
        entries.retain(|item| item.id != id);
        self.write_json(HISTORY_FILE, &entries)
    }
}

impl PresetRepository for JsonFileStorage {
    fn load_presets(&self) -> Result<DensityPresets, DomainError> {
        let _guard = self.lock.lock().map_err(|e| DomainError::Storage(e.to_string()))?;
        self.read_json(PRESETS_FILE)
    }

    fn save_presets(&self, presets: &DensityPresets) -> Result<(), DomainError> {
        let _guard = self.lock.lock().map_err(|e| DomainError::Storage(e.to_string()))?;
        self.write_json(PRESETS_FILE, presets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::models::{
        HistoryPayload, ReceiverCalculationInput, ReceiverCalculationResult,
    };

    #[test]
    fn persists_and_deletes_history_entries() {
        let dir = tempfile::tempdir().unwrap();
        let storage = JsonFileStorage::new(dir.path().to_path_buf());

        let entry = HistoryEntry {
            id: "entry-1".to_string(),
            timestamp_ms: 1_700_000_000_000,
            payload: HistoryPayload::Receiver {
                input: ReceiverCalculationInput {
                    current_level_cm: 134.0,
                    incoming_kg: 2000.0,
                    incoming_density: 0.833,
                },
                result: ReceiverCalculationResult {
                    current_volume_l: 12181.8,
                    incoming_volume_l: 2400.96,
                    total_volume_l: 14583.0,
                    result_level_cm: 150.5,
                },
            },
        };

        storage.save_entry(entry.clone()).unwrap();
        assert_eq!(storage.list_entries().unwrap(), vec![entry]);

        storage.delete_entry("entry-1").unwrap();
        assert!(storage.list_entries().unwrap().is_empty());
    }

    #[test]
    fn returns_default_presets_and_persists_updates() {
        let dir = tempfile::tempdir().unwrap();
        let storage = JsonFileStorage::new(dir.path().to_path_buf());

        assert_eq!(storage.load_presets().unwrap(), DensityPresets::default());

        let mut custom = DensityPresets::default();
        custom.fuel_tank_2 = 0.84;
        storage.save_presets(&custom).unwrap();
        assert_eq!(storage.load_presets().unwrap().fuel_tank_2, 0.84);
    }
}
```

- [ ] **Step 4: Create `src-tauri/src/infrastructure/mod.rs` and wire into `lib.rs`**

```rust
//! Concrete infrastructure implementations of domain ports.

pub mod calibration_data;
pub mod embedded_calibration;
pub mod json_storage;
```

- [ ] **Step 5: Run all Rust tests**

Run: `rtk cargo test --manifest-path src-tauri/Cargo.toml`
Expected: All 14 tests PASS (including exact Excel end-to-end checks).

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/infrastructure/ src-tauri/src/lib.rs
rtk git commit -m "feat: add embedded calibration tables and json storage"
```

---

### Task 5: Application Services & Transport IPC Layer

**Files:**
- Create: `src-tauri/src/application/mod.rs`
- Create: `src-tauri/src/application/calculation_service.rs`
- Create: `src-tauri/src/application/history_service.rs`
- Create: `src-tauri/src/application/preset_service.rs`
- Create: `src-tauri/src/transport/mod.rs`
- Create: `src-tauri/src/transport/dto.rs`
- Create: `src-tauri/src/transport/commands.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Create `src-tauri/src/application/` services**

`calculation_service.rs`:
```rust
//! Application service coordinating domain calculations via calibration abstractions.

use std::sync::Arc;

use crate::domain::calculators::{calculate_fuel, calculate_oil, calculate_receiver};
use crate::domain::models::{
    DomainError, FuelCalculationInput, FuelCalculationResult, OilCalculationInput,
    OilCalculationResult, ReceiverCalculationInput, ReceiverCalculationResult,
};
use crate::domain::ports::CalibrationProvider;

/// Use-case facade executing validated fuel, oil, and receiver calculations.
pub struct CalculationService {
    calibration: Arc<dyn CalibrationProvider>,
}

impl CalculationService {
    /// Creates a new calculation service backed by the given calibration provider.
    pub fn new(calibration: Arc<dyn CalibrationProvider>) -> Self {
        Self { calibration }
    }

    /// Executes the fuel calculation scenario.
    pub fn compute_fuel(
        &self,
        input: &FuelCalculationInput,
    ) -> Result<FuelCalculationResult, DomainError> {
        calculate_fuel(input, self.calibration.as_ref())
    }

    /// Executes the oil calculation scenario.
    pub fn compute_oil(
        &self,
        input: &OilCalculationInput,
    ) -> Result<OilCalculationResult, DomainError> {
        calculate_oil(input, self.calibration.as_ref())
    }

    /// Executes the receiver intake calculation scenario.
    pub fn compute_receiver(
        &self,
        input: &ReceiverCalculationInput,
    ) -> Result<ReceiverCalculationResult, DomainError> {
        calculate_receiver(input, self.calibration.as_ref())
    }
}
```

`history_service.rs`:
```rust
//! Application service coordinating calculation history persistence.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::domain::models::{DomainError, HistoryEntry, HistoryPayload};
use crate::domain::ports::HistoryRepository;

/// Use-case facade managing saved calculation snapshots.
pub struct HistoryService {
    repository: Arc<dyn HistoryRepository>,
}

impl HistoryService {
    /// Creates a new history service backed by the given repository.
    pub fn new(repository: Arc<dyn HistoryRepository>) -> Self {
        Self { repository }
    }

    /// Returns all saved history entries ordered newest first.
    pub fn list(&self) -> Result<Vec<HistoryEntry>, DomainError> {
        self.repository.list_entries()
    }

    /// Records a new calculation snapshot with a generated identifier and timestamp.
    pub fn record(&self, payload: HistoryPayload) -> Result<HistoryEntry, DomainError> {
        let timestamp_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let entry = HistoryEntry {
            id: format!("calc-{timestamp_ms}"),
            timestamp_ms,
            payload,
        };
        self.repository.save_entry(entry)
    }

    /// Deletes a saved history entry by identifier.
    pub fn delete(&self, id: &str) -> Result<(), DomainError> {
        self.repository.delete_entry(id)
    }
}
```

`preset_service.rs`:
```rust
//! Application service coordinating default density presets.

use std::sync::Arc;

use crate::domain::models::{DensityPresets, DomainError};
use crate::domain::ports::PresetRepository;

/// Use-case facade for reading and saving density presets.
pub struct PresetService {
    repository: Arc<dyn PresetRepository>,
}

impl PresetService {
    /// Creates a new preset service backed by the given repository.
    pub fn new(repository: Arc<dyn PresetRepository>) -> Self {
        Self { repository }
    }

    /// Loads persisted density presets.
    pub fn load(&self) -> Result<DensityPresets, DomainError> {
        self.repository.load_presets()
    }

    /// Saves updated density presets.
    pub fn save(&self, presets: &DensityPresets) -> Result<(), DomainError> {
        self.repository.save_presets(presets)
    }
}
```

`application/mod.rs`:
```rust
//! Application layer orchestrating domain logic and persistence ports.

pub mod calculation_service;
pub mod history_service;
pub mod preset_service;
```

- [ ] **Step 2: Create `src-tauri/src/transport/` DTOs and commands**

`transport/dto.rs`:
```rust
//! Serializable transport DTOs and error payloads for Tauri IPC commands.

use serde::Serialize;

use crate::domain::models::{DomainError, FieldError};

/// Error structure serialized across the Tauri IPC boundary.
#[derive(Debug, Clone, Serialize)]
pub struct CommandErrorDto {
    pub kind: String,
    pub message: String,
    pub fields: Vec<FieldError>,
}

impl From<DomainError> for CommandErrorDto {
    fn from(error: DomainError) -> Self {
        match error {
            DomainError::Validation(fields) => Self {
                kind: "validation".to_string(),
                message: "Проверьте введённые значения".to_string(),
                fields,
            },
            DomainError::Storage(message) => Self {
                kind: "storage".to_string(),
                message,
                fields: Vec::new(),
            },
        }
    }
}
```

`transport/commands.rs`:
```rust
//! Thin Tauri IPC command handlers delegating to application services.

use tauri::State;

use crate::application::calculation_service::CalculationService;
use crate::application::history_service::HistoryService;
use crate::application::preset_service::PresetService;
use crate::domain::models::{
    DensityPresets, FuelCalculationInput, FuelCalculationResult, HistoryEntry, HistoryPayload,
    OilCalculationInput, OilCalculationResult, ReceiverCalculationInput, ReceiverCalculationResult,
};
use crate::transport::dto::CommandErrorDto;

/// Shared application container managed by Tauri state.
pub struct AppContainer {
    pub calculations: CalculationService,
    pub history: HistoryService,
    pub presets: PresetService,
}

/// Computes fuel tank volumes, masses, totals, and report difference.
#[tauri::command]
pub fn compute_fuel(
    input: FuelCalculationInput,
    state: State<'_, AppContainer>,
) -> Result<FuelCalculationResult, CommandErrorDto> {
    state.calculations.compute_fuel(&input).map_err(Into::into)
}

/// Computes oil tank volumes, masses, totals, and report difference.
#[tauri::command]
pub fn compute_oil(
    input: OilCalculationInput,
    state: State<'_, AppContainer>,
) -> Result<OilCalculationResult, CommandErrorDto> {
    state.calculations.compute_oil(&input).map_err(Into::into)
}

/// Computes receiver intake volume and resulting sounding level.
#[tauri::command]
pub fn compute_receiver(
    input: ReceiverCalculationInput,
    state: State<'_, AppContainer>,
) -> Result<ReceiverCalculationResult, CommandErrorDto> {
    state
        .calculations
        .compute_receiver(&input)
        .map_err(Into::into)
}

/// Lists all persisted calculation history entries.
#[tauri::command]
pub fn list_history(state: State<'_, AppContainer>) -> Result<Vec<HistoryEntry>, CommandErrorDto> {
    state.history.list().map_err(Into::into)
}

/// Saves a calculation snapshot to local history.
#[tauri::command]
pub fn save_history(
    payload: HistoryPayload,
    state: State<'_, AppContainer>,
) -> Result<HistoryEntry, CommandErrorDto> {
    state.history.record(payload).map_err(Into::into)
}

/// Deletes a saved history entry by identifier.
#[tauri::command]
pub fn delete_history(id: String, state: State<'_, AppContainer>) -> Result<(), CommandErrorDto> {
    state.history.delete(&id).map_err(Into::into)
}

/// Loads persisted density presets.
#[tauri::command]
pub fn load_presets(state: State<'_, AppContainer>) -> Result<DensityPresets, CommandErrorDto> {
    state.presets.load().map_err(Into::into)
}

/// Persists updated density presets.
#[tauri::command]
pub fn save_presets(
    presets: DensityPresets,
    state: State<'_, AppContainer>,
) -> Result<(), CommandErrorDto> {
    state.presets.save(&presets).map_err(Into::into)
}
```

`transport/mod.rs`:
```rust
//! Transport layer exposing Tauri IPC commands and serializable DTOs.

pub mod commands;
pub mod dto;
```

- [ ] **Step 3: Wire DI container and commands in `src-tauri/src/lib.rs`**

```rust
//! Application library entrypoint assembling layers and Tauri runtime.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod transport;

use std::sync::Arc;
use tauri::Manager;

use crate::application::calculation_service::CalculationService;
use crate::application::history_service::HistoryService;
use crate::application::preset_service::PresetService;
use crate::infrastructure::embedded_calibration::EmbeddedCalibrationProvider;
use crate::infrastructure::json_storage::JsonFileStorage;
use crate::transport::commands::{
    compute_fuel, compute_oil, compute_receiver, delete_history, list_history, load_presets,
    save_history, save_presets, AppContainer,
};

/// Initializes dependencies and runs the Tauri application lifecycle.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let calibration = Arc::new(EmbeddedCalibrationProvider);
            let storage = Arc::new(JsonFileStorage::new(data_dir));

            let container = AppContainer {
                calculations: CalculationService::new(calibration),
                history: HistoryService::new(storage.clone()),
                presets: PresetService::new(storage),
            };
            app.manage(container);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            compute_fuel,
            compute_oil,
            compute_receiver,
            list_history,
            save_history,
            delete_history,
            load_presets,
            save_presets,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 4: Run `cargo test` and `cargo check`**

Run: `rtk cargo test --manifest-path src-tauri/Cargo.toml`
Expected: All tests PASS, 0 compiler warnings.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/application/ src-tauri/src/transport/ src-tauri/src/lib.rs
rtk git commit -m "feat: add application services and tauri ipc commands"
```

---

### Task 6: Frontend Models, API Client Interface, and Reactive State

**Files:**
- Create: `src/models/calculator.ts`
- Create: `src/api/calculatorClient.ts`
- Create: `src/api/tauriCalculatorClient.ts`
- Create: `src/utils/numberFormat.ts`
- Create: `src/state/appState.svelte.ts`

- [ ] **Step 1: Create `src/models/calculator.ts`**

Typed interfaces matching Rust DTOs (`TankMeasurementInput`, `TankMeasurementResult`, `FuelCalculationInput`, `FuelCalculationResult`, `OilCalculationInput`, `OilCalculationResult`, `ReceiverCalculationInput`, `ReceiverCalculationResult`, `DensityPresets`, `HistoryPayload`, `HistoryEntry`, `FieldError`, `CommandErrorDto`, `AppTab`), each with JSDoc docstrings.

- [ ] **Step 2: Create `src/api/calculatorClient.ts` and `src/api/tauriCalculatorClient.ts`**

`calculatorClient.ts` exports `interface CalculatorClient` with methods `computeFuel`, `computeOil`, `computeReceiver`, `listHistory`, `saveHistory`, `deleteHistory`, `loadPresets`, `savePresets`.
`tauriCalculatorClient.ts` implements `CalculatorClient` via `invoke` from `@tauri-apps/api/core`.

- [ ] **Step 3: Create `src/utils/numberFormat.ts`**

Pure parsing/formatting helpers (`parseNumericText` normalizing `,` → `.` and empty string → `0`, `formatDecimal`, `formatInteger`, `formatSignedInteger`, `formatTimestamp`), each with JSDoc.

- [ ] **Step 4: Create `src/state/appState.svelte.ts`**

Svelte 5 rune-based reactive store holding active tab, fuel/oil/receiver form strings, latest results, field errors, presets, history list, and actions (`recalculateFuel`, `recalculateOil`, `recalculateReceiver`, `saveCurrentToHistory`, `loadHistoryEntry`, `deleteHistoryEntry`, `resetActiveTab`). Uses `CalculatorClient` via constructor injection.

- [ ] **Step 5: Verify TypeScript & Svelte types**

Run: `rtk pnpm check`
Expected: 0 errors, 0 warnings.

- [ ] **Step 6: Commit**

```bash
git add src/models/ src/api/ src/utils/ src/state/
rtk git commit -m "feat: add frontend models, ipc client, and reactive state"
```

---

### Task 7: Mobile UI Components & 4 Screens

**Files:**
- Create: `src/components/NumericInput.svelte`
- Create: `src/components/TankCard.svelte`
- Create: `src/components/SummaryCard.svelte`
- Create: `src/components/BottomNav.svelte`
- Create: `src/screens/FuelScreen.svelte`
- Create: `src/screens/OilScreen.svelte`
- Create: `src/screens/ReceiverScreen.svelte`
- Create: `src/screens/HistoryScreen.svelte`
- Modify: `src/App.svelte`

- [ ] **Step 1: Build mobile-first reusable components**

- `NumericInput.svelte`: `type="text"`, `inputmode="decimal"`, large touch target (`min-h-11`), inline error display, optional unit suffix (`см`, `кг`, `л`), selects text on focus for fast one-hand editing.
- `TankCard.svelte`: compact dark-surface card showing tank title, side-by-side `Взлив, см` and `Уд. вес` inputs, and live `Объём, л` + `Кол-во, кг` readouts.
- `SummaryCard.svelte`: prominent totals card (`Итого объём, л`, `Итого кол-во, кг`), optional `По отчёту, кг` input, color-coded `Разница, кг` badge, and `Сохранить` / `Сбросить` buttons.
- `BottomNav.svelte`: fixed bottom bar with `pb-[env(safe-area-inset-bottom)]` and 4 thumb-friendly tabs (`Топливо`, `Масло`, `Приёмник`, `История`).

- [ ] **Step 2: Build the 4 screens**

- `FuelScreen.svelte`: 4 `TankCard`s (`Танк 1`, `Танк 2`, `Танк 3`, `Низ`) + `SummaryCard`.
- `OilScreen.svelte`: 2 `TankCard`s (`Лев.вак`, `Прав.вак`) + `Бочки (кг)` card + `SummaryCard`.
- `ReceiverScreen.svelte`: 3 structured cards (`Груз в наличии`, `Принимаемый груз`, `Итог` with highlighted `Объём, л` and `Взлив, см`) + `Сохранить` / `Сбросить`.
- `HistoryScreen.svelte`: chronological cards showing timestamp, badge (`Топливо` / `Масло` / `Приёмник`), key summary numbers, `Открыть` (loads entry back into its calculator screen), and `Удалить`.

- [ ] **Step 3: Wire screens and initialization in `src/App.svelte`**

Load presets & history on mount, render header with `pt-[env(safe-area-inset-top)]`, active screen in scrollable viewport with bottom padding for `BottomNav`, and toast feedback on save.

- [ ] **Step 4: Verify TypeScript check & production Vite build**

Run: `rtk pnpm check && rtk pnpm build`
Expected: 0 errors, clean `dist/` bundle.

- [ ] **Step 5: Commit**

```bash
git add src/components/ src/screens/ src/App.svelte
rtk git commit -m "feat: add mobile calculator screens and components"
```

---

### Task 8: macOS Android Toolchain Setup & USB Device Launch

**Files:**
- Generated by Tauri CLI: `src-tauri/gen/android/` (gitignored)

- [ ] **Step 1: Prepare macOS toolchain for Tauri 2 Android**

Required tools on macOS (missing on initial check):
1. `rustup` + Android Rust target: `rustup target add aarch64-linux-android` (replaces Homebrew `rustc` in PATH so cross-targets work).
2. JDK 17: `brew install openjdk@17` and set `JAVA_HOME`.
3. Android SDK + NDK + `adb`: install Android Command-line Tools (`brew install --cask android-commandlinetools` or Android Studio), then install `platform-tools`, `platforms;android-34`, `build-tools;34.0.0`, `ndk;27.0.12077973`, and export `ANDROID_HOME` & `NDK_HOME`.

- [ ] **Step 2: Connect Android phone via USB and verify `adb`**

1. On phone: enable *Developer Options* → *USB Debugging*.
2. Connect USB cable to Mac and tap *Allow USB debugging* on phone.
3. Run: `adb devices`
Expected: device serial listed as `device` (not `unauthorized`).

- [ ] **Step 3: Initialize Tauri Android project and launch on phone**

Run:
```bash
pnpm tauri android init
pnpm tauri android dev
```
Expected: App builds, installs on connected Android phone via USB, and opens live with hot-reload.

- [ ] **Step 4: Build release APK and verify size**

Run: `pnpm tauri android build --apk --target aarch64`
Expected: Universal/arm64 release APK generated under `src-tauri/gen/android/app/build/outputs/apk/`.
