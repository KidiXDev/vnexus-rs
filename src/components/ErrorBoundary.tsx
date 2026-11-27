import { Component, type ErrorInfo, type ReactNode } from 'react';

import { ErrorState } from '@/components/Page';
import { describeError, logToFile } from '@/lib/log';

interface ErrorBoundaryProps {
  resetKey?: unknown;
  children: ReactNode;
}

interface ErrorBoundaryState {
  error: Error | null;
  resetKey: unknown;
}

export class ErrorBoundary extends Component<
  ErrorBoundaryProps,
  ErrorBoundaryState
> {
  state: ErrorBoundaryState = { error: null, resetKey: this.props.resetKey };

  static getDerivedStateFromError(error: Error): Partial<ErrorBoundaryState> {
    return { error };
  }

  static getDerivedStateFromProps(
    props: ErrorBoundaryProps,
    state: ErrorBoundaryState
  ): Partial<ErrorBoundaryState> | null {
    return props.resetKey === state.resetKey
      ? null
      : { error: null, resetKey: props.resetKey };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error(error, info.componentStack);
    logToFile(
      'error',
      'Render error',
      `${describeError(error)}${info.componentStack ?? ''}`
    );
  }

  render() {
    if (!this.state.error) return this.props.children;
    return (
      <div className="h-full bg-background">
        <ErrorState
          message={this.state.error.message}
          retry={() => this.setState({ error: null })}
        />
      </div>
    );
  }
}
