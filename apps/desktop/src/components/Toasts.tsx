import { AlertCircle, CheckCircle2, Info, X } from "lucide-react";
import { useI18n } from "@/lib/useI18n";
import { useAppStore } from "@/store/app";
import { cn } from "@/lib/utils";

export function Toasts() {
  const toasts = useAppStore((state) => state.toasts);
  const dismiss = useAppStore((state) => state.dismissToast);
  const { t } = useI18n();
  return (
    <div className="pointer-events-none fixed bottom-4 right-4 z-[70] flex w-[340px] flex-col gap-2">
      {toasts.map((toast) => (
        <div
          key={toast.id}
          className={cn(
            "toast-enter pointer-events-auto flex items-start gap-3 rounded-[24px] border bg-[var(--surface)] px-4 py-3 shadow-[var(--shadow-pop)]",
            toast.tone === "error"
              ? "border-[var(--danger-line)]"
              : toast.tone === "success"
                ? "border-[var(--success-line)]"
                : "border-[var(--line)]",
          )}
        >
          <span
            className={cn(
              "mt-0.5 flex h-6 w-6 shrink-0 items-center justify-center rounded-full",
              toast.tone === "error"
                ? "bg-[var(--danger-soft)] text-[var(--danger)]"
                : toast.tone === "success"
                  ? "bg-[var(--success-soft)] text-[var(--success)]"
                  : "bg-[var(--accent-soft)] text-[var(--accent-strong)]",
            )}
          >
            {toast.tone === "error" ? (
              <AlertCircle size={13} />
            ) : toast.tone === "success" ? (
              <CheckCircle2 size={13} />
            ) : (
              <Info size={13} />
            )}
          </span>
          <div className="min-w-0 flex-1">
            <div className="text-[11px] font-semibold text-[var(--ink)]">{toast.title}</div>
            {toast.description && (
              <div className="mt-0.5 break-words text-[10px] leading-relaxed text-[var(--body)]">
                {toast.description}
              </div>
            )}
          </div>
          <button
            type="button"
            onClick={() => dismiss(toast.id)}
            className="rounded-full p-1 text-[var(--muted)] hover:bg-[var(--surface-2)]"
            aria-label={t("toast.close")}
          >
            <X size={12} />
          </button>
        </div>
      ))}
    </div>
  );
}
