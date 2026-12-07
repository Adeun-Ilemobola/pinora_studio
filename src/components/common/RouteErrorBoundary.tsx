import { Component, type ErrorInfo, type ReactNode } from "react";
import { ErrorBox } from "./ErrorBox";

export interface RouteErrorBoundaryProps {
  routeKey: string;
  children: ReactNode;
}

interface RouteErrorBoundaryState {
  error: Error | null;
}

/**
 * Isolates lazy route chunk loading and render errors so a failing view
 * never takes down the Studio navigation shell.
 */
export class RouteErrorBoundary extends Component<
  RouteErrorBoundaryProps,
  RouteErrorBoundaryState
> {
  state: RouteErrorBoundaryState = { error: null };

  static getDerivedStateFromError(error: Error): RouteErrorBoundaryState {
    return { error };
  }

  componentDidUpdate(prevProps: RouteErrorBoundaryProps): void {
    if (prevProps.routeKey !== this.props.routeKey && this.state.error) {
      this.setState({ error: null });
    }
  }

  componentDidCatch(_error: Error, _info: ErrorInfo): void {
    // Error is rendered cleanly via ErrorBox without leaking raw stack traces.
  }

  private handleRetry = (): void => {
    this.setState({ error: null });
  };

  render(): ReactNode {
    if (this.state.error) {
      return (
        <ErrorBox retry={this.handleRetry}>
          <strong>This view could not be loaded</strong>
          <p>{this.state.error.message || "Unexpected rendering error."}</p>
          <p>
            Your workspace data is safe. Retry loading this view or choose
            another section from the sidebar.
          </p>
        </ErrorBox>
      );
    }
    return this.props.children;
  }
}
