import { useId, useState, type FormEvent } from 'react';
import type { RoomlyApiClient } from '../api/client';
import type { AuthTokens } from '../api/types';
import type { Dictionary, Locale } from '../i18n/translations';

interface AuthViewProps {
  api: RoomlyApiClient;
  t: Dictionary;
  locale: Locale;
  onAuthenticated: (tokens: AuthTokens) => void;
}

export function AuthView({ api, t, locale, onAuthenticated }: AuthViewProps) {
  const [mode, setMode] = useState<'login' | 'register'>('login');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [displayName, setDisplayName] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const headingId = useId();
  const emailId = useId();
  const passwordId = useId();
  const nameId = useId();

  async function handleSubmit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault();
    setError(null);
    setSubmitting(true);
    try {
      const tokens =
        mode === 'login'
          ? await api.login({ email, password })
          : await api.register({
              email,
              password,
              display_name: displayName,
              locale,
            });
      api.setToken(tokens.access_token);
      onAuthenticated(tokens);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Authentication failed');
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <main id="main-content" className="container" style={{ maxWidth: 460 }}>
      <div className="card">
        <div className="tabs-row" style={{ marginBlockEnd: '1.25rem' }}>
          <button
            type="button"
            className="tab-btn"
            aria-selected={mode === 'login'}
            onClick={() => {
              setMode('login');
              setError(null);
            }}
          >
            {t.signIn}
          </button>
          <button
            type="button"
            className="tab-btn"
            aria-selected={mode === 'register'}
            onClick={() => {
              setMode('register');
              setError(null);
            }}
          >
            {t.signUp}
          </button>
        </div>

        <h1 id={headingId} tabIndex={-1} style={{ marginTop: 0, fontSize: '1.35rem' }}>
          {mode === 'login' ? t.signIn : t.signUp}
        </h1>

        {error && (
          <div role="alert" className="error-banner">
            {error}
          </div>
        )}

        <form aria-labelledby={headingId} onSubmit={handleSubmit}>
          {mode === 'register' && (
            <div className="field">
              <label htmlFor={nameId}>{t.displayName}</label>
              <input
                id={nameId}
                name="display_name"
                type="text"
                required
                minLength={2}
                maxLength={80}
                autoComplete="name"
                value={displayName}
                onChange={(e) => setDisplayName(e.target.value)}
              />
            </div>
          )}

          <div className="field">
            <label htmlFor={emailId}>{t.email}</label>
            <input
              id={emailId}
              name="email"
              type="email"
              required
              autoComplete="email"
              autoCorrect="off"
              autoCapitalize="none"
              spellCheck={false}
              value={email}
              onChange={(e) => setEmail(e.target.value)}
            />
          </div>

          <div className="field">
            <label htmlFor={passwordId}>{t.password}</label>
            <input
              id={passwordId}
              name="password"
              type="password"
              required
              minLength={8}
              autoComplete={mode === 'login' ? 'current-password' : 'new-password'}
              value={password}
              onChange={(e) => setPassword(e.target.value)}
            />
          </div>

          <button type="submit" className="btn btn-primary" style={{ width: '100%' }} disabled={submitting}>
            {mode === 'login' ? t.submitSignIn : t.submitSignUp}
          </button>
        </form>
      </div>
    </main>
  );
}
