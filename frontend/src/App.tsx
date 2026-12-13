import { useEffect, useMemo, useState } from 'react';
import { RoomlyApiClient } from './api/client';
import type { AuthTokens, Room } from './api/types';
import { AuthView } from './components/AuthView';
import { DashboardView } from './components/DashboardView';
import { MeetingRoomView } from './components/MeetingRoomView';
import { PreJoinView, type PreJoinSelection } from './components/PreJoinView';
import { applyDocumentDirection, TRANSLATIONS, type Locale } from './i18n/translations';

export function App({ initialClient }: { initialClient?: RoomlyApiClient } = {}) {
  const api = useMemo(() => initialClient ?? new RoomlyApiClient(), [initialClient]);
  const [locale, setLocale] = useState<Locale>('en');
  const [auth, setAuth] = useState<AuthTokens | null>(null);
  const [preJoinRoom, setPreJoinRoom] = useState<Room | null>(null);
  const [activeRoom, setActiveRoom] = useState<{ room: Room; preJoin: PreJoinSelection } | null>(
    null
  );

  const t = TRANSLATIONS[locale];

  useEffect(() => {
    applyDocumentDirection(locale);
  }, [locale]);

  function toggleLocale() {
    setLocale((prev) => (prev === 'en' ? 'fa' : 'en'));
  }

  function handleSignOut() {
    api.setToken(null);
    setAuth(null);
    setPreJoinRoom(null);
    setActiveRoom(null);
  }

  if (auth && activeRoom) {
    return (
      <MeetingRoomView
        api={api}
        room={activeRoom.room}
        currentUserId={auth.user.user_id}
        preJoin={activeRoom.preJoin}
        t={t}
        onLeave={() => setActiveRoom(null)}
      />
    );
  }

  return (
    <>
      <a href="#main-content" className="skip-link visually-hidden">
        {t.skipToContent}
      </a>
      <header className="app-header">
        <div className="brand">
          <span className="brand-title">{t.appName}</span>
          <span style={{ color: 'var(--text-muted)', fontSize: '0.9rem' }}>{t.tagline}</span>
        </div>
        <div className="header-actions">
          <button type="button" className="btn" onClick={toggleLocale}>
            {t.languageToggle}
          </button>
          {auth && (
            <>
              <span style={{ fontSize: '0.9rem', color: 'var(--text-muted)' }}>
                {auth.user.display_name}
              </span>
              <button type="button" className="btn" onClick={handleSignOut}>
                {t.signOut}
              </button>
            </>
          )}
        </div>
      </header>

      {!auth ? (
        <AuthView
          api={api}
          t={t}
          locale={locale}
          onAuthenticated={(tokens) => {
            setAuth(tokens);
            if (tokens.user.locale === 'fa' || tokens.user.locale === 'en') {
              setLocale(tokens.user.locale);
            }
          }}
        />
      ) : preJoinRoom ? (
        <PreJoinView
          room={preJoinRoom}
          t={t}
          onCancel={() => setPreJoinRoom(null)}
          onConfirmJoin={(preJoin) => {
            const room = preJoinRoom;
            setPreJoinRoom(null);
            setActiveRoom({ room, preJoin });
          }}
        />
      ) : (
        <DashboardView
          api={api}
          t={t}
          currentUserId={auth.user.user_id}
          onSelectRoomForPreJoin={(room) => setPreJoinRoom(room)}
        />
      )}
    </>
  );
}

export default App;
