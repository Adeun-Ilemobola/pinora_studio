export interface CountPillProps {
  value: number;
  label: string;
}

export function CountPill({ value, label }: CountPillProps) {
  return (
    <span className="count-pill">
      <b>{value}</b>
      {label}
    </span>
  );
}
