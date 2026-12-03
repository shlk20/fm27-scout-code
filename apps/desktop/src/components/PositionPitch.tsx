import { POSITION_LABELS, type Positions } from "@/lib/types";
import { useI18n } from "@/lib/useI18n";
import { cn } from "@/lib/utils";

/** Position coordinates in percentages, attacking from left to right. */
const PITCH_POSITIONS: ReadonlyArray<{
  key: keyof Positions;
  x: number;
  y: number;
}> = [
  { key: "gk", x: 8, y: 50 },
  { key: "dl", x: 25, y: 22 },
  { key: "dc", x: 25, y: 50 },
  { key: "dr", x: 25, y: 78 },
  { key: "wbl", x: 42, y: 22 },
  { key: "dm", x: 42, y: 50 },
  { key: "wbr", x: 42, y: 78 },
  { key: "ml", x: 59, y: 22 },
  { key: "mc", x: 59, y: 50 },
  { key: "mr", x: 59, y: 78 },
  { key: "aml", x: 76, y: 22 },
  { key: "amc", x: 76, y: 50 },
  { key: "amr", x: 76, y: 78 },
  { key: "stc", x: 92, y: 50 },
];

export function PositionPitch({ positions }: { positions: Positions }) {
  const { t } = useI18n();

  return (
    <div
      role="list"
      aria-label={t("inspector.positionRatings")}
      className="relative aspect-[18/11] overflow-hidden rounded-[14px] border border-[#a8c8ba]/35"
      style={{
        background:
          "radial-gradient(circle at 50% 0%, #1c5241 0%, #143f33 52%, #0f3128 100%)",
      }}
    >
      <PitchMarkings />
      {PITCH_POSITIONS.map(({ key, x, y }) => {
        const rating = positions[key] ?? 1;
        const label = POSITION_LABELS[key];
        return (
          <div
            key={key}
            role="listitem"
            aria-label={`${label}: ${rating}`}
            title={`${label} · ${rating}`}
            className={cn(
              "absolute flex h-9 w-9 -translate-x-1/2 -translate-y-1/2 flex-col items-center justify-center rounded-full border font-mono leading-none shadow-[0_2px_5px_rgb(0_0_0/0.25)]",
              rating >= 18
                ? "border-white/65 bg-[var(--accent)] text-[var(--on-active)]"
                : rating >= 15
                  ? "border-white/40 bg-[var(--gold-raw)] text-[var(--gold-contrast)]"
                  : "border-white/10 bg-[#09271f]/90 text-[#a9bdb4]",
            )}
            style={{ left: `${x}%`, top: `${y}%` }}
          >
            <span className="text-[8px] font-semibold tracking-tight">{label}</span>
            <span className="mt-0.5 text-[11px] font-bold tabular-nums">{rating}</span>
          </div>
        );
      })}
    </div>
  );
}

function PitchMarkings() {
  return (
    <svg
      aria-hidden="true"
      className="absolute inset-0 h-full w-full"
      viewBox="0 0 360 220"
      fill="none"
    >
      <g stroke="white" strokeOpacity="0.3" strokeWidth="1.4">
        <rect x="4" y="4" width="352" height="212" rx="3" />
        <path d="M180 4V216" />
        <circle cx="180" cy="110" r="27" />
        <path d="M4 61H51V159H4M356 61H309V159H356" />
        <path d="M4 84H22V136H4M356 84H338V136H356" />
        <path d="M0 94H4V126H0M360 94H356V126H360" />
        <path d="M51 88C66 96 66 124 51 132M309 88C294 96 294 124 309 132" />
      </g>
      <g fill="white" fillOpacity="0.35">
        <circle cx="180" cy="110" r="1.8" />
        <circle cx="37" cy="110" r="1.5" />
        <circle cx="323" cy="110" r="1.5" />
      </g>
    </svg>
  );
}
