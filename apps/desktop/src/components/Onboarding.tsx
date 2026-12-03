import { useEffect, useState } from "react";
import {
  Database,
  Eye,
  FolderOpen,
  HardDrive,
  LockKeyhole,
  ShieldCheck,
  Sparkles,
  Upload,
  WifiOff,
} from "lucide-react";
import { isTauri } from "@/lib/api";
import { useSaves } from "@/lib/query";
import { relativeTime } from "@/lib/utils";
import { formatNumber } from "@/lib/i18n";
import { useI18n } from "@/lib/useI18n";
import { useOpenSave } from "@/lib/openSave";
import { useAppStore } from "@/store/app";
import { Badge, Button } from "./ui";

export function Onboarding() {
  const { t, locale } = useI18n();
  const { chooseAndOpen, openPath } = useOpenSave();
  const { data: saves = [] } = useSaves();
  const parsing = useAppStore((state) => state.parsing);
  const [dragging, setDragging] = useState(false);

  useEffect(() => {
    if (!isTauri) return;
    let unlisten: (() => void) | undefined;
    void import("@tauri-apps/api/webview").then(async ({ getCurrentWebview }) => {
      unlisten = await getCurrentWebview().onDragDropEvent((event) => {
        if (event.payload.type === "over") setDragging(true);
        if (event.payload.type === "drop") {
          setDragging(false);
          const path = event.payload.paths.find((item) => item.toLowerCase().endsWith(".fm"));
          if (path) void openPath(path);
        }
        if (event.payload.type === "leave") setDragging(false);
      });
    });
    return () => unlisten?.();
  }, [openPath]);

  return (
    <div
      className="app-bg flex h-full min-w-0 flex-1 items-center justify-center overflow-auto px-8 py-12"
      onDragOver={(event) => {
        event.preventDefault();
        setDragging(true);
      }}
      onDragLeave={() => setDragging(false)}
      onDrop={(event) => {
        event.preventDefault();
        setDragging(false);
        const file = event.dataTransfer.files?.[0];
        if (file) {
          const path = (file as File & { path?: string }).path;
          if (path) void openPath(path);
        }
      }}
    >
      <div className="w-full max-w-[1040px]">
        <div className="grid items-start gap-8 lg:grid-cols-[1.05fr_0.95fr]">
          <div>
            <div className="flex flex-wrap items-center gap-2">
              <div className="flex h-10 w-10 items-center justify-center rounded-full bg-[var(--mark-bg)] text-[var(--mark-ink)]">
                <Sparkles size={18} />
              </div>
              <Badge tone="accent">
                <ShieldCheck size={10} /> {t("onboarding.readOnly")}
              </Badge>
              <Badge tone="default">
                <WifiOff size={10} /> {t("onboarding.offline")}
              </Badge>
              <Badge tone="default">
                <LockKeyhole size={10} /> {t("onboarding.localCache")}
              </Badge>
            </div>

            <h1 className="font-display mt-5 text-[52px] leading-[0.88] tracking-tight text-[var(--ink)] xl:text-[64px]">
              FM27 Scout
            </h1>
            <p className="mt-3 max-w-md text-[15px] leading-relaxed text-[var(--body)]">
              {t("onboarding.subtitle")}
            </p>

            <div className="mt-6 grid grid-cols-3 gap-2.5">
              <div className="rounded-[24px] bg-[var(--surface)] p-4">
                <HardDrive size={16} className="text-[var(--ink)]" />
                <div className="mt-2 text-xs font-semibold text-[var(--ink)]">
                  {t("onboarding.autoDetect")}
                </div>
              </div>
              <div className="rounded-[24px] bg-[var(--accent-soft)] p-4">
                <Eye size={16} className="text-[var(--accent-strong)]" />
                <div className="mt-2 text-xs font-semibold text-[var(--accent-strong)]">
                  {t("onboarding.hiddenAlwaysOn")}
                </div>
              </div>
              <div className="card-dark p-4">
                <WifiOff size={16} />
                <div className="mt-2 text-xs font-semibold">
                  {t("onboarding.fullyOffline")}
                </div>
              </div>
            </div>
          </div>

          <div
            className={`rounded-[24px] border bg-[var(--surface)] p-8 text-center transition-colors ${
              dragging
                ? "border-2 border-[var(--active)] bg-[var(--accent-soft)]"
                : "border-[var(--ink)]"
            }`}
          >
            <div className="mx-auto flex h-16 w-16 items-center justify-center rounded-full bg-[var(--mark-bg)] text-[var(--mark-ink)]">
              <Upload size={26} />
            </div>
            <h2 className="font-display mt-5 text-[24px] leading-tight tracking-tight text-[var(--ink)]">
              {dragging ? t("onboarding.dropToOpen") : t("onboarding.openSave")}
            </h2>
            <p className="mx-auto mt-2 max-w-md text-xs leading-relaxed text-[var(--body)]">
              {t("onboarding.description")}
            </p>
            <div className="mt-6 flex flex-wrap items-center justify-center gap-2.5">
              <Button variant="primary" size="lg" onClick={() => void chooseAndOpen()} disabled={parsing}>
                <FolderOpen size={16} />
                {t("onboarding.choose")}
              </Button>
              {saves[0] && (
                <Button variant="secondary" size="lg" onClick={() => void openPath(saves[0].path)} disabled={parsing}>
                  <Database size={15} />
                  {t("onboarding.openLast")}
                </Button>
              )}
            </div>
          </div>
        </div>

        {saves.length > 0 && (
          <div className="mt-8">
            <div className="mb-3 flex items-center justify-between">
              <h3 className="text-xs font-semibold uppercase tracking-wider text-[var(--ink)]">
                {t("onboarding.recentSaves")}
              </h3>
              <span className="text-[11px] text-[var(--muted)]">{t("onboarding.cachedHint")}</span>
            </div>
            <div className="grid gap-2.5 md:grid-cols-2">
              {saves.slice(0, 4).map((save) => (
                <button
                  key={save.id}
                  type="button"
                  onClick={() => void openPath(save.path)}
                  className="group flex items-center gap-3.5 rounded-[24px] border border-transparent bg-[var(--surface)] px-4 py-3.5 text-left transition-colors hover:border-[var(--ink)]"
                >
                  <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-[var(--accent-soft)] text-[var(--accent-strong)] transition-colors group-hover:bg-[var(--active)] group-hover:text-[var(--on-active)]">
                    <Database size={16} />
                  </div>
                  <div className="min-w-0 flex-1">
                    <div className="truncate text-[13px] font-semibold text-[var(--ink)]">
                      {save.file_name}
                    </div>
                    <div className="mt-0.5 flex items-center gap-2 text-[10px] text-[var(--muted)]">
                      <span>{save.build}</span>
                      <span>·</span>
                      <span>{save.game_date ?? t("common.unknownDate")}</span>
                      <span>·</span>
                      <span>
                        {t("common.playersCount", {
                          count: formatNumber(save.players, locale),
                        })}
                      </span>
                    </div>
                  </div>
                  <div className="text-right text-[10px] text-[var(--muted)]">
                    <div>{relativeTime(save.parsed_at, locale)}</div>
                    <div className="mt-0.5 font-mono font-semibold text-[var(--ink)]">
                      {t("common.clubsCount", {
                        count: formatNumber(save.clubs, locale),
                      })}
                    </div>
                  </div>
                </button>
              ))}
            </div>
          </div>
        )}

        <p className="mt-8 text-center text-[11px] leading-relaxed text-[var(--muted)]">
          {t("onboarding.disclaimer")}
        </p>
      </div>
    </div>
  );
}
