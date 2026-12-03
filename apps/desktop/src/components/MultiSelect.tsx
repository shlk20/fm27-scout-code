import { useEffect, useMemo, useRef, useState } from "react";
import { ChevronDown, Search, X } from "lucide-react";
import { CheckboxBox, Input } from "./ui";
import { useI18n } from "@/lib/useI18n";
import { cn } from "@/lib/utils";
import type { FilterOption } from "@/lib/types";

export function MultiSelect({
  options,
  selected,
  onChange,
  placeholder,
  searchable = true,
  maxLabel = 1,
  single = false,
}: {
  options: FilterOption[];
  selected: number[];
  onChange: (selected: number[]) => void;
  placeholder: string;
  searchable?: boolean;
  maxLabel?: number;
  single?: boolean;
}) {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const handler = (event: MouseEvent) => {
      if (!rootRef.current?.contains(event.target as Node)) setOpen(false);
    };
    window.addEventListener("mousedown", handler);
    return () => window.removeEventListener("mousedown", handler);
  }, [open]);

  const filtered = useMemo(() => {
    if (!query.trim()) return options;
    const needle = query.trim().toLowerCase();
    return options.filter((option) => option.name.toLowerCase().includes(needle));
  }, [options, query]);

  const label = useMemo(() => {
    if (selected.length === 0) return placeholder;
    const names = selected.map(
      (id) => options.find((option) => option.id === id)?.name ?? `#${id}`,
    );
    if (names.length <= maxLabel) return names.join(", ");
    return `${names.slice(0, maxLabel).join(", ")} +${names.length - maxLabel}`;
  }, [selected, options, placeholder, maxLabel]);

  const toggle = (id: number) => {
    if (single) {
      onChange([id]);
      setOpen(false);
      return;
    }
    onChange(
      selected.includes(id)
        ? selected.filter((value) => value !== id)
        : [...selected, id],
    );
  };

  return (
    <div ref={rootRef} className="relative">
      <button
        type="button"
        onClick={() => setOpen((value) => !value)}
        className={cn(
          "focus-ring flex h-8 w-full items-center justify-between gap-2 rounded-[12px] border bg-[var(--surface)] px-3 text-left text-xs transition-colors hover:border-[var(--ink)]",
          selected.length
            ? "border-[var(--ink)] font-medium text-[var(--ink)]"
            : "border-[var(--line-strong)] text-[var(--muted)]",
        )}
      >
        <span className="truncate">{label}</span>
        <span className="flex items-center gap-1">
          {selected.length > 0 && (
            <span
              role="button"
              tabIndex={0}
              aria-label={t("common.clear")}
              className="rounded-full p-0.5 text-[var(--muted)] hover:bg-[var(--surface-3)] hover:text-[var(--ink)]"
              onClick={(event) => {
                event.stopPropagation();
                onChange([]);
              }}
              onKeyDown={(event) => {
                if (event.key === "Enter" || event.key === " ") {
                  event.preventDefault();
                  event.stopPropagation();
                  onChange([]);
                }
              }}
            >
              <X size={11} />
            </span>
          )}
          <ChevronDown size={13} />
        </span>
      </button>
      {open && (
        <div className="absolute left-0 right-0 top-[calc(100%+4px)] z-40 overflow-hidden rounded-[16px] border border-[var(--line)] bg-[var(--surface)] shadow-[var(--shadow-pop)]">
          {searchable && (
            <div className="border-b border-[var(--line)] p-2">
              <div className="relative">
                <Search
                  size={13}
                  className="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 text-[var(--muted)]"
                />
                <Input
                  autoFocus
                  value={query}
                  onChange={(event) => setQuery(event.target.value)}
                  placeholder={t("multiSelect.search")}
                  className="h-7 pl-7 text-[11px]"
                />
              </div>
            </div>
          )}
          <div className="thin-scroll max-h-56 overflow-auto p-1.5">
            {filtered.length === 0 && (
              <div className="px-2 py-3 text-center text-[11px] text-[var(--muted)]">
                {t("multiSelect.noMatches")}
              </div>
            )}
            {filtered.slice(0, 250).map((option) => {
              const checked = selected.includes(option.id);
              return (
                <label
                  key={option.id}
                  className="flex cursor-pointer items-center justify-between gap-2 rounded-[10px] px-2 py-1.5 hover:bg-[var(--surface-2)] has-[:focus-visible]:outline has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-[var(--focus)]"
                >
                  <span className="flex min-w-0 items-center gap-2">
                    <input
                      type="checkbox"
                      className="peer sr-only"
                      checked={checked}
                      onChange={() => toggle(option.id)}
                    />
                    <CheckboxBox
                      checked={checked}
                      className="peer-focus-visible:ring-2 peer-focus-visible:ring-[var(--focus)] peer-focus-visible:ring-offset-1 peer-focus-visible:ring-offset-[var(--surface)]"
                    />
                    <span className="truncate text-[11px] text-[var(--ink)]">{option.name}</span>
                  </span>
                  <span className="shrink-0 font-mono text-[10px] text-[var(--muted)]">
                    {option.count}
                  </span>
                </label>
              );
            })}
            {filtered.length > 250 && (
              <div className="px-2 py-2 text-center text-[9px] text-[var(--muted)]">
                {t("multiSelect.limit", { total: filtered.length })}
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
