import { AlertCircle } from "lucide-react";
import type { ReactNode } from "react";

export interface ErrorBoxProps {
  children: ReactNode;
  retry?: () => void;
}

export function ErrorBox({ children, retry }: ErrorBoxProps) {
  return (
    <div className="error-box" role="alert">
      <AlertCircle size={18} />
      <div>{children}</div>
      {retry && (
        <button type="button" className="btn small" onClick={retry}>
          Retry
        </button>
      )}
    </div>
  );
}
