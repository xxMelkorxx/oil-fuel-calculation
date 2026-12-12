/** Parses user-entered decimal text supporting both comma and dot separators. */
export function parseNumericText(raw: string): number | null {
  const normalized = raw.trim().replace(/,/g, ".");
  if (normalized === "") {
    return 0;
  }
  const value = Number(normalized);
  return Number.isFinite(value) ? value : null;
}

/** Parses optional decimal text, returning null when the field is blank. */
export function parseOptionalNumericText(raw: string): number | null | "invalid" {
  const normalized = raw.trim().replace(/,/g, ".");
  if (normalized === "") {
    return null;
  }
  const value = Number(normalized);
  return Number.isFinite(value) ? value : "invalid";
}

/** Formats a numeric value with up to the specified decimal places for display. */
export function formatDecimal(value: number, maxFractionDigits = 1): string {
  return new Intl.NumberFormat("ru-RU", {
    minimumFractionDigits: 0,
    maximumFractionDigits: maxFractionDigits,
  }).format(value);
}

/** Formats a rounded whole number with locale thousand separators. */
export function formatInteger(value: number): string {
  return new Intl.NumberFormat("ru-RU", {
    maximumFractionDigits: 0,
  }).format(Math.round(value));
}

/** Formats a signed whole number with explicit plus sign for positive values. */
export function formatSignedInteger(value: number): string {
  const rounded = Math.round(value);
  const formatted = formatInteger(Math.abs(rounded));
  if (rounded > 0) {
    return `+${formatted}`;
  }
  if (rounded < 0) {
    return `−${formatted}`;
  }
  return "0";
}

/** Formats a Unix millisecond timestamp into a compact local date and time string. */
export function formatTimestamp(timestampMs: number): string {
  return new Intl.DateTimeFormat("ru-RU", {
    day: "2-digit",
    month: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  }).format(new Date(timestampMs));
}
