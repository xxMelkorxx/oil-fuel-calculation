<script lang="ts">
  interface Props {
    label: string;
    value: string;
    unit?: string;
    placeholder?: string;
    error?: string;
    onInput: (nextValue: string) => void;
  }

  let { label, value, unit = "", placeholder = "0", error, onInput }: Props = $props();

  function handleInput(event: Event): void {
    const target = event.currentTarget as HTMLInputElement;
    onInput(target.value);
  }

  function handleFocus(event: FocusEvent): void {
    const target = event.currentTarget as HTMLInputElement;
    target.select();
  }
</script>

<label class="flex flex-col gap-1">
  <span class="text-xs font-medium text-slate-400">{label}</span>
  <div class="relative flex items-center">
    <input
      type="text"
      inputmode="decimal"
      autocomplete="off"
      spellcheck="false"
      {value}
      {placeholder}
      oninput={handleInput}
      onfocus={handleFocus}
      class="min-h-11 w-full rounded-xl border bg-slate-950/80 px-3 py-2 text-lg font-semibold tabular-nums text-slate-100 placeholder:text-slate-600 focus:outline-none focus:ring-2 {error
        ? 'border-rose-500/80 focus:ring-rose-500/40'
        : 'border-slate-700/80 focus:border-sky-500 focus:ring-sky-500/30'} {unit ? 'pr-10' : ''}"
    />
    {#if unit}
      <span class="pointer-events-none absolute right-3 text-xs font-medium text-slate-500">
        {unit}
      </span>
    {/if}
  </div>
  {#if error}
    <span class="text-xs text-rose-400">{error}</span>
  {/if}
</label>
