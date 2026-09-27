import { Component, type ErrorInfo, type ReactNode } from 'react';
import { ErrorState } from '@/components/Page';

interface ErrorBoundaryState {
  error: Error | null;
}

export class ErrorBoundary extends Component<
  { children: ReactNode },
  ErrorBoundaryState
> {
  state: ErrorBoundaryState = { error: null };

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error(error, info.componentStack);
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
