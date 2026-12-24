/** The text of an error from `invoke()`, which rejects with the backend's message as a string. */
export function errorMessage(err: unknown): string {
  return typeof err === "string" ? err : err instanceof Error ? err.message : String(err);
}

/** An error shown in the banner, with the action it came from. */
export interface SourcedError {
  source: string;
  message: string;
}

/**
 * The banner's error after `source` succeeded: a success only clears its own
 * error, so a background reload never hides another action's failure.
 */
export function afterSuccess(current: SourcedError | null, source: string): SourcedError | null {
  return current?.source === source ? null : current;
}
