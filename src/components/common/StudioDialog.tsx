import { Dialog } from "radix-ui";
import { X } from "lucide-react";
import type { ReactNode } from "react";

export interface StudioDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description: string;
  children: ReactNode;
  className?: string;
}

export function StudioDialog({
  open,
  onOpenChange,
  title,
  description,
  children,
  className = "",
}: StudioDialogProps) {
  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="studio-overlay" />
        <Dialog.Content className={`studio-dialog ${className}`}>
          <div className="dialog-heading">
            <div>
              <span className="eyebrow">PINORA STUDIO</span>
              <Dialog.Title>{title}</Dialog.Title>
              <Dialog.Description>{description}</Dialog.Description>
            </div>
            <Dialog.Close className="icon-btn" aria-label="Close dialog">
              <X size={19} />
            </Dialog.Close>
          </div>
          {children}
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
