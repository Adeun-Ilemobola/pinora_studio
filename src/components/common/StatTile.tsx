import { AlertCircle, CheckCircle2, Circle } from "lucide-react";

export interface StatTileProps {
  value: number;
  label: string;
  tone: "ok" | "warn" | "quiet";
}

export function StatTile({ value, label, tone }: StatTileProps) {
  const Icon = tone === "ok" ? CheckCircle2 : tone === "warn" ? AlertCircle : Circle;

  return (
    <div className={`stat-tile tone-${tone}`}>
      <div>
        <Icon size={20} />
        <span>{label}</span>
      </div>
      <strong>{value}</strong>
    </div>
  );
}
