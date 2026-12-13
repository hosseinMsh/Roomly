import { useEffect, useId, useRef, useState, type FormEvent } from 'react';
import type { RoomlyApiClient } from '../api/client';
import type { MediaNode, Organization, Room, RoomMode } from '../api/types';
import type { Dictionary } from '../i18n/translations';

interface DashboardViewProps {
  api: RoomlyApiClient;
  t: Dictionary;
  currentUserId: string;
  onSelectRoomForPreJoin: (room: Room) => void;
}

export function DashboardView({
  api,
  t,
  currentUserId,
  onSelectRoomForPreJoin,
}: DashboardViewProps) {
  const [orgs, setOrgs] = useState<Organization[]>([]);
  const [selectedOrgId, setSelectedOrgId] = useState<string>('');
  const [rooms, setRooms] = useState<Room[]>([]);
  const [nodes, setNodes] = useState<MediaNode[]>([]);
  const [error, setError] = useState<string | null>(null);

  const [newTitle, setNewTitle] = useState('');
  const [newMode, setNewMode] = useState<RoomMode>('large_classroom');
  const [creating, setCreating] = useState(false);

  const dialogRef = useRef<HTMLDialogElement>(null);
  const dialogTitleId = useId();
  const roomTitleInputId = useId();
  const roomModeInputId = useId();
  const orgSelectId = useId();

  useEffect(() => {
    let active = true;
    (async () => {
      try {
        const [orgList, nodeList] = await Promise.all([
          api.listOrganizations(),
          api.listMediaNodes().catch(() => []),
        ]);
        if (!active) return;
        setOrgs(orgList);
        setNodes(nodeList);
        if (orgList.length > 0) {
          setSelectedOrgId(orgList[0].org_id);
        }
      } catch (err) {
        if (active) setError(err instanceof Error ? err.message : 'Failed to load workspace');
      }
    })();
    return () => {
      active = false;
    };
  }, [api]);

  useEffect(() => {
    if (!selectedOrgId) return;
    let active = true;
    api
      .listRooms(selectedOrgId)
      .then((list) => {
        if (active) setRooms(list);
      })
      .catch((err) => {
        if (active) setError(err instanceof Error ? err.message : 'Failed to load rooms');
      });
    return () => {
      active = false;
    };
  }, [api, selectedOrgId]);

  async function handleCreateRoom(e: FormEvent<HTMLFormElement>) {
    e.preventDefault();
    if (!selectedOrgId) return;
    setCreating(true);
    setError(null);
    try {
      const created = await api.createRoom(selectedOrgId, {
        title: newTitle,
        mode: newMode,
      });
      setRooms((prev) => [created, ...prev]);
      setNewTitle('');
      dialogRef.current?.close();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not create room');
    } finally {
      setCreating(false);
    }
  }

  async function handleStartRoom(roomId: string) {
    setError(null);
    try {
      const updated = await api.startRoom(roomId);
      setRooms((prev) => prev.map((r) => (r.room_id === roomId ? updated : r)));
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not start room');
    }
  }

  async function handleEndRoom(roomId: string) {
    setError(null);
    try {
      const updated = await api.endRoom(roomId);
      setRooms((prev) => prev.map((r) => (r.room_id === roomId ? updated : r)));
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not end room');
    }
  }

  return (
    <main id="main-content" className="container">
      <div
        style={{
          display: 'flex',
          flexWrap: 'wrap',
          justifyContent: 'space-between',
          alignItems: 'center',
          gap: '1rem',
          marginBlockEnd: '1.25rem',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: '0.75rem' }}>
          <h1 tabIndex={-1} style={{ margin: 0 }}>
            {t.rooms}
          </h1>
          {orgs.length > 0 && (
            <div>
              <label htmlFor={orgSelectId} className="visually-hidden">
                {t.organizations}
              </label>
              <select
                id={orgSelectId}
                value={selectedOrgId}
                onChange={(e) => setSelectedOrgId(e.target.value)}
                style={{
                  minHeight: 44,
                  paddingInline: '0.75rem',
                  borderRadius: 10,
                  background: 'var(--surface)',
                  color: 'var(--text)',
                  border: '1px solid var(--border)',
                }}
              >
                {orgs.map((o) => (
                  <option key={o.org_id} value={o.org_id}>
                    {o.name}
                  </option>
                ))}
              </select>
            </div>
          )}
        </div>

        <button
          type="button"
          className="btn btn-primary"
          onClick={() => dialogRef.current?.showModal()}
        >
          + {t.newRoom}
        </button>
      </div>

      {error && (
        <div role="alert" className="error-banner">
          {error}
        </div>
      )}

      {rooms.length === 0 ? (
        <div className="card" style={{ color: 'var(--text-muted)' }}>
          {t.noRoomsYet}
        </div>
      ) : (
        <div className="grid-cards">
          {rooms.map((room) => (
            <article key={room.room_id} className="card">
              <div
                style={{
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'flex-start',
                  gap: '0.5rem',
                  marginBlockEnd: '0.75rem',
                }}
              >
                <h2 style={{ margin: 0, fontSize: '1.1rem' }}>{room.title}</h2>
                <span
                  className={`badge ${
                    room.status === 'live'
                      ? 'badge-live'
                      : room.status === 'scheduled'
                        ? 'badge-scheduled'
                        : 'badge-ended'
                  }`}
                >
                  {room.status === 'live'
                    ? t.liveBadge
                    : room.status === 'scheduled'
                      ? t.scheduledBadge
                      : t.endedBadge}
                </span>
              </div>
              <p style={{ marginBlock: '0 1rem', color: 'var(--text-muted)', fontSize: '0.9rem' }}>
                {room.mode === 'interactive_meeting'
                  ? t.modeInteractive
                  : room.mode === 'large_classroom'
                    ? t.modeClassroom
                    : t.modeWebinar}
                {room.assigned_node_id ? ` • ${room.assigned_node_id}` : ''}
              </p>

              <div style={{ display: 'flex', gap: '0.5rem', flexWrap: 'wrap' }}>
                {room.status === 'scheduled' && room.host_user_id === currentUserId && (
                  <button
                    type="button"
                    className="btn btn-primary"
                    onClick={() => handleStartRoom(room.room_id)}
                  >
                    {t.startRoom}
                  </button>
                )}
                {room.status === 'live' && (
                  <>
                    <button
                      type="button"
                      className="btn btn-primary"
                      onClick={() => onSelectRoomForPreJoin(room)}
                    >
                      {t.joinRoom}
                    </button>
                    {room.host_user_id === currentUserId && (
                      <button
                        type="button"
                        className="btn btn-danger"
                        onClick={() => handleEndRoom(room.room_id)}
                      >
                        {t.endRoom}
                      </button>
                    )}
                  </>
                )}
              </div>
            </article>
          ))}
        </div>
      )}

      {nodes.length > 0 && (
        <section style={{ marginBlockStart: '2rem' }}>
          <h2 style={{ fontSize: '1.1rem', marginBlockEnd: '0.75rem' }}>{t.mediaNodes}</h2>
          <div className="grid-cards">
            {nodes.map((node) => (
              <div key={node.node_id} className="card">
                <strong>{node.node_id}</strong> ({node.region}) — {node.health_status}
                <div style={{ color: 'var(--text-muted)', fontSize: '0.9rem', marginTop: '0.25rem' }}>
                  CPU: {node.cpu_utilization_pct.toFixed(1)}% • Rooms: {node.active_rooms} •
                  Participants: {node.active_participants}
                </div>
              </div>
            ))}
          </div>
        </section>
      )}

      <dialog ref={dialogRef} aria-labelledby={dialogTitleId}>
        <h1 id={dialogTitleId} style={{ marginTop: 0, fontSize: '1.25rem' }}>
          {t.newRoom}
        </h1>
        <form onSubmit={handleCreateRoom}>
          <div className="field">
            <label htmlFor={roomTitleInputId}>{t.roomTitle}</label>
            <input
              id={roomTitleInputId}
              name="title"
              type="text"
              required
              minLength={2}
              maxLength={140}
              autoFocus
              value={newTitle}
              onChange={(e) => setNewTitle(e.target.value)}
            />
          </div>
          <div className="field">
            <label htmlFor={roomModeInputId}>{t.roomMode}</label>
            <select
              id={roomModeInputId}
              name="mode"
              value={newMode}
              onChange={(e) => setNewMode(e.target.value as RoomMode)}
            >
              <option value="interactive_meeting">{t.modeInteractive}</option>
              <option value="large_classroom">{t.modeClassroom}</option>
              <option value="webinar">{t.modeWebinar}</option>
            </select>
          </div>
          <div style={{ display: 'flex', justifyContent: 'flex-end', gap: '0.5rem' }}>
            <button
              type="button"
              className="btn"
              onClick={() => dialogRef.current?.close()}
            >
              {t.cancel}
            </button>
            <button type="submit" className="btn btn-primary" disabled={creating}>
              {t.createRoomBtn}
            </button>
          </div>
        </form>
      </dialog>
    </main>
  );
}
