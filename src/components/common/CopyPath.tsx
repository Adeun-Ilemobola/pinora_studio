import { Copy } from "lucide-react";
import { useState } from "react";
import { bridge } from "@/services/bridge";

export interface CopyPathProps {
  value: string;
}

export function CopyPath({ value }: CopyPathProps) {
  const [status, setStatus] = useState("");

  async function handleCopy() {
    try {
      await bridge.copy(value);
      setStatus("Copied");
    } catch (err) {
      setStatus(String(err));
    }
  }

  return (
    <div className="copy-path">
      <code title={value}>{value}</code>
      <button
        type="button"
        className="icon-btn"
        aria-label={`Copy ${value}`}
        title="Copy path"
        onClick={() => void handleCopy()}
      >
        <Copy size={14} />
      </button>
      <span className="sr-only" role="status">
        {status}
      </span>
    </div>
  );
}
