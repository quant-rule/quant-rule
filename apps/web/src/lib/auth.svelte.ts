/**
 * The browser account state.
 *
 * The browser session is an HttpOnly cookie. This store never holds the token:
 * it reads `/auth/session`, sends the email request, completes the code or link,
 * and clears the profile scope on sign-out.
 */
import { ApiError, call, callVoid, errorText, setProfile } from "./api";
import type { AuthStatus, SessionView } from "./types";

export interface AuthState {
  status: AuthStatus | null;
  session: SessionView | null;
  loading: boolean;
  error: string | null;
}

let current = $state<AuthState>({
  status: null,
  session: null,
  loading: false,
  error: null,
});

/** Read the current auth state. */
export function auth(): AuthState {
  return current;
}

/** Load the public mode report. */
export async function loadStatus(): Promise<AuthStatus | null> {
  try {
    const status = await call<AuthStatus>("/auth/status");
    current = { ...current, status, error: null };
    return status;
  } catch (error) {
    current = { ...current, status: null, error: errorText(error) };
    return null;
  }
}

/** Load the signed-in session. A 401 is signed out, not an error. */
export async function loadSession(): Promise<boolean> {
  try {
    const session = await call<SessionView>("/auth/session");
    current = { ...current, session, error: null };
    return true;
  } catch (error) {
    if (error instanceof ApiError && error.status === 401) {
      current = { ...current, session: null, error: null };
      return false;
    }
    current = { ...current, session: null, error: errorText(error) };
    return false;
  }
}

/** Ask the gateway to email a link and code. */
export async function request(email: string): Promise<boolean> {
  current = { ...current, loading: true, error: null };
  try {
    await call<{ requested: boolean }>("/auth/request", {
      method: "POST",
      body: JSON.stringify({ email: email.trim() }),
    });
    current = { ...current, loading: false };
    return true;
  } catch (error) {
    current = { ...current, loading: false, error: errorText(error) };
    return false;
  }
}

/** Complete a sign-in with the link token or the short code. */
export async function verify(input: {
  token?: string;
  code?: string;
  email?: string;
}): Promise<boolean> {
  current = { ...current, loading: true, error: null };
  try {
    const session = await call<SessionView>("/auth/verify", {
      method: "POST",
      body: JSON.stringify({
        token: input.token ?? null,
        code: input.code ?? null,
        email: input.email ?? null,
        client: "browser",
      }),
    });
    current = { ...current, session, loading: false };
    setProfile(session.default_profile);
    return true;
  } catch (error) {
    current = { ...current, loading: false, error: errorText(error) };
    return false;
  }
}

/** Sign out. Returns false when the server did not confirm the sign-out. */
export async function logout(): Promise<boolean> {
  current = { ...current, loading: true, error: null };
  try {
    await callVoid("/auth/logout", { method: "POST" });
  } catch (error) {
    // A lost session is already signed out. Any other failure leaves the
    // server session live, so keep the local view and let the operator retry.
    if (!(error instanceof ApiError && error.status === 401)) {
      current = { ...current, loading: false, error: errorText(error) };
      return false;
    }
  }
  current = { ...current, session: null, loading: false };
  return true;
}

/** Clear a sign-in error when the reader edits the form or tries again. */
export function clearError(): void {
  if (current.error !== null) {
    current = { ...current, error: null };
  }
}

/**
 * Clear the account state when a new deployment refuses the old session.
 *
 * The mode report stays: it is public and it tells the login screen why it is
 * being shown. The session, any in-flight indicator, and the last error do not
 * survive, so a later 401 routed here cannot leave a stale error or spinner on
 * the sign-in screen.
 */
export function clear(): void {
  current = {
    status: current.status,
    session: null,
    loading: false,
    error: null,
  };
}
