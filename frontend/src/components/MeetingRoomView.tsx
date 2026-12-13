import { useEffect, useRef, useState, type ChangeEvent, type FormEvent, type KeyboardEvent } from 'react';
import {
  Room as LiveKitRoom,
  RoomEvent,
  Track,
  type RemoteParticipant,
  type RemoteTrack,
} from 'livekit-client';
import type { RoomlyApiClient } from '../api/client';
import type {
  ChatMessage,
  HandRaiseRequest,
  JoinRoomResponse,
  Room,
  RoomFile,
  RoomParticipant,
} from '../api/types';
import type { Dictionary } from '../i18n/translations';
import type { PreJoinSelection } from './PreJoinView';

interface MeetingRoomViewProps {
  api: RoomlyApiClient;
  room: Room;
  currentUserId: string;
  preJoin: PreJoinSelection;
  t: Dictionary;
  onLeave: () => void;
}

interface AttachedVideo {
  id: string;
  label: string;
  track: Track;
}

function VideoTile({ item }: { item: AttachedVideo }) {
  const videoRef = useRef<HTMLVideoElement>(null);

  useEffect(() => {
    const el = videoRef.current;
    if (!el) return;
    item.track.attach(el);
    return () => {
      item.track.detach(el);
    };
  }, [item.track]);

  return (
    <div className="video-tile">
      <video ref={videoRef} autoPlay playsInline muted={item.id === 'local-cam'} />
      <span className="tile-label">{item.label}</span>
    </div>
  );
}

export function MeetingRoomView({
  api,
  room,
  currentUserId,
  preJoin,
  t,
  onLeave,
}: MeetingRoomViewProps) {
  const [joinData, setJoinData] = useState<JoinRoomResponse | null>(null);
  const [mediaStatus, setMediaStatus] = useState<string>(t.connectingMedia);
  const [micOn, setMicOn] = useState(preJoin.audioEnabled);
  const [camOn, setCamOn] = useState(preJoin.videoEnabled);
  const [screenOn, setScreenOn] = useState(false);
  const [handRaised, setHandRaised] = useState(false);
  const [videos, setVideos] = useState<AttachedVideo[]>([]);

  const [activeTab, setActiveTab] = useState<'chat' | 'people' | 'files'>('chat');
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [chatInput, setChatInput] = useState('');
  const [participants, setParticipants] = useState<RoomParticipant[]>([]);
  const [handRaises, setHandRaises] = useState<HandRaiseRequest[]>([]);
  const [files, setFiles] = useState<RoomFile[]>([]);
  const [error, setError] = useState<string | null>(null);

  const lkRoomRef = useRef<LiveKitRoom | null>(null);
  const wsRef = useRef<WebSocket | null>(null);

  const isModerator =
    joinData?.role === 'host' || joinData?.role === 'co_host' || joinData?.role === 'teacher';

  useEffect(() => {
    let active = true;
    const lkRoom = new LiveKitRoom({
      adaptiveStream: true,
      dynacast: true,
    });
    lkRoomRef.current = lkRoom;

    async function connectAll() {
      try {
        const join = await api.joinRoom(room.room_id);
        if (!active) return;
        setJoinData(join);

        const [hist, people, hrs, roomFiles] = await Promise.all([
          api.getChatHistory(room.room_id, 0),
          api.listParticipants(room.room_id),
          api.listHandRaises(room.room_id),
          api.listFiles(room.room_id),
        ]);
        if (!active) return;
        setMessages(hist);
        setParticipants(people);
        setHandRaises(hrs);
        setFiles(roomFiles);

        // Connect WebSocket chat with replay offset
        const lastSeq = hist.length > 0 ? hist[hist.length - 1].seq : 0;
        if (typeof WebSocket !== 'undefined') {
          const ws = new WebSocket(api.chatWebSocketUrl(room.room_id, lastSeq));
          wsRef.current = ws;
          ws.onmessage = (ev) => {
            try {
              const payload = JSON.parse(ev.data);
              if (payload.type === 'message_posted' && payload.message) {
                setMessages((prev) =>
                  prev.some((m) => m.message_id === payload.message.message_id)
                    ? prev
                    : [...prev, payload.message]
                );
              }
            } catch {
              // Ignore non-JSON frames
            }
          };
        }

        // Connect to LiveKit SFU
        lkRoom.on(
          RoomEvent.TrackSubscribed,
          (track: RemoteTrack, _pub, participant: RemoteParticipant) => {
            if (track.kind === Track.Kind.Video) {
              setVideos((prev) => [
                ...prev.filter((v) => v.id !== `${participant.identity}-${track.sid}`),
                {
                  id: `${participant.identity}-${track.sid}`,
                  label: participant.name || participant.identity,
                  track,
                },
              ]);
            } else if (track.kind === Track.Kind.Audio) {
              track.attach();
            }
          }
        );

        lkRoom.on(RoomEvent.TrackUnsubscribed, (track: RemoteTrack, _pub, participant) => {
          setVideos((prev) => prev.filter((v) => v.id !== `${participant.identity}-${track.sid}`));
          track.detach();
        });

        try {
          await lkRoom.connect(join.media.ws_url, join.media.token);
          if (!active) return;
          setMediaStatus('connected');

          if (join.can_publish) {
            await lkRoom.localParticipant.setMicrophoneEnabled(preJoin.audioEnabled);
            await lkRoom.localParticipant.setCameraEnabled(preJoin.videoEnabled);
            const camTrack = lkRoom.localParticipant.getTrackPublication(
              Track.Source.Camera
            )?.track;
            if (camTrack) {
              setVideos((prev) => [
                { id: 'local-cam', label: 'You', track: camTrack },
                ...prev.filter((v) => v.id !== 'local-cam'),
              ]);
            }
          }
        } catch {
          if (active) setMediaStatus('sfu_unreachable_control_active');
        }
      } catch (err) {
        if (active) setError(err instanceof Error ? err.message : 'Failed to join room');
      }
    }

    connectAll();
    return () => {
      active = false;
      wsRef.current?.close();
      lkRoom.disconnect();
    };
  }, [api, preJoin.audioEnabled, preJoin.videoEnabled, room.room_id]);

  async function handleToggleMic() {
    const next = !micOn;
    setMicOn(next);
    await lkRoomRef.current?.localParticipant.setMicrophoneEnabled(next).catch(() => {});
  }

  async function handleToggleCam() {
    const next = !camOn;
    setCamOn(next);
    await lkRoomRef.current?.localParticipant.setCameraEnabled(next).catch(() => {});
  }

  async function handleToggleScreen() {
    const next = !screenOn;
    setScreenOn(next);
    await lkRoomRef.current?.localParticipant.setScreenShareEnabled(next).catch(() => {
      setScreenOn(false);
    });
  }

  async function handleToggleHand() {
    const next = !handRaised;
    setHandRaised(next);
    try {
      await api.submitHandRaise(room.room_id, next);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to update hand raise');
    }
  }

  async function sendChatMessage() {
    const trimmed = chatInput.trim();
    if (!trimmed) return;
    setChatInput('');

    if (wsRef.current && wsRef.current.readyState === WebSocket.OPEN) {
      wsRef.current.send(
        JSON.stringify({
          type: 'send',
          content: trimmed,
          client_msg_id: crypto.randomUUID?.() ?? String(Date.now()),
        })
      );
      return;
    }

    const saved = await api.sendChatHttp(room.room_id, trimmed);
    setMessages((prev) =>
      prev.some((m) => m.message_id === saved.message_id) ? prev : [...prev, saved]
    );
  }

  function handleChatSubmit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault();
    void sendChatMessage();
  }

  function handleChatKeyDown(e: KeyboardEvent<HTMLInputElement>) {
    if (e.key === 'Enter' && !e.nativeEvent.isComposing) {
      e.preventDefault();
      void sendChatMessage();
    }
  }

  async function handleFileSelect(e: ChangeEvent<HTMLInputElement>) {
    const file = e.target.files?.[0];
    if (!file) return;
    try {
      const presigned = await api.presignUpload(room.room_id, {
        filename: file.name,
        content_type: file.type || 'application/octet-stream',
        size_bytes: file.size,
      });
      await fetch(presigned.upload_url, {
        method: 'PUT',
        body: file,
        headers: { 'Content-Type': file.type || 'application/octet-stream' },
      });
      const completed = await api.completeUpload(room.room_id, presigned.file.file_id);
      setFiles((prev) => [completed, ...prev]);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'File upload failed');
    }
  }

  return (
    <div className="meeting-shell">
      <header className="app-header">
        <div>
          <strong>{room.title}</strong>
          <span style={{ marginInlineStart: '0.75rem', fontSize: '0.85rem', color: 'var(--text-muted)' }}>
            {joinData ? `${joinData.role} • ${mediaStatus}` : mediaStatus}
          </span>
        </div>
        {joinData && !joinData.can_publish && (
          <span style={{ fontSize: '0.85rem', color: '#fde68a' }}>{t.receiveOnlyNotice}</span>
        )}
      </header>

      <div className="meeting-body">
        <main id="main-content" className="video-stage">
          {error && (
            <div role="alert" className="error-banner" style={{ gridColumn: '1 / -1' }}>
              {error}
            </div>
          )}

          {videos.length === 0 ? (
            <div className="video-tile">
              <span style={{ color: 'var(--text-muted)' }}>
                {room.title} ({mediaStatus})
              </span>
            </div>
          ) : (
            videos.map((v) => <VideoTile key={v.id} item={v} />)
          )}
        </main>

        <aside className="sidebar-panel" aria-label="Room Collaboration">
          <div className="tabs-row" role="tablist">
            <button
              type="button"
              role="tab"
              className="tab-btn"
              aria-selected={activeTab === 'chat'}
              onClick={() => setActiveTab('chat')}
            >
              {t.chatTab}
            </button>
            <button
              type="button"
              role="tab"
              className="tab-btn"
              aria-selected={activeTab === 'people'}
              onClick={() => setActiveTab('people')}
            >
              {t.participantsTab} ({participants.length})
            </button>
            <button
              type="button"
              role="tab"
              className="tab-btn"
              aria-selected={activeTab === 'files'}
              onClick={() => setActiveTab('files')}
            >
              {t.filesTab} ({files.length})
            </button>
          </div>

          {activeTab === 'chat' && (
            <>
              <div className="sidebar-scroll" aria-live="polite">
                {messages.map((m) => (
                  <div key={m.message_id} style={{ marginBlockEnd: '0.65rem' }}>
                    <div style={{ fontSize: '0.8rem', color: 'var(--text-muted)' }}>
                      #{m.seq} • {m.sender_name}
                    </div>
                    <div>{m.content}</div>
                  </div>
                ))}
              </div>
              <form className="chat-form" onSubmit={handleChatSubmit}>
                <input
                  type="text"
                  aria-label={t.chatPlaceholder}
                  placeholder={t.chatPlaceholder}
                  value={chatInput}
                  onChange={(e) => setChatInput(e.target.value)}
                  onKeyDown={handleChatKeyDown}
                />
                <button type="submit" className="btn btn-primary">
                  {t.send}
                </button>
              </form>
            </>
          )}

          {activeTab === 'people' && (
            <div className="sidebar-scroll">
              {handRaises.filter((h) => h.status === 'pending').length > 0 && isModerator && (
                <div style={{ marginBlockEnd: '1rem' }}>
                  <h3 style={{ marginTop: 0, fontSize: '0.95rem' }}>Hand Raises</h3>
                  {handRaises
                    .filter((h) => h.status === 'pending')
                    .map((hr) => (
                      <div
                        key={hr.user_id}
                        style={{
                          display: 'flex',
                          justifyContent: 'space-between',
                          alignItems: 'center',
                          marginBlockEnd: '0.5rem',
                        }}
                      >
                        <span>{hr.user_id.slice(0, 8)}</span>
                        <div style={{ display: 'flex', gap: '0.35rem' }}>
                          <button
                            type="button"
                            className="btn btn-primary"
                            onClick={() =>
                              api.resolveHandRaise(room.room_id, hr.user_id, true).then((updated) =>
                                setHandRaises((prev) =>
                                  prev.map((x) => (x.user_id === hr.user_id ? updated : x))
                                )
                              )
                            }
                          >
                            {t.approveSpeak}
                          </button>
                          <button
                            type="button"
                            className="btn"
                            onClick={() =>
                              api.resolveHandRaise(room.room_id, hr.user_id, false).then((updated) =>
                                setHandRaises((prev) =>
                                  prev.map((x) => (x.user_id === hr.user_id ? updated : x))
                                )
                              )
                            }
                          >
                            {t.denySpeak}
                          </button>
                        </div>
                      </div>
                    ))}
                </div>
              )}

              <ul style={{ listStyle: 'none', padding: 0, margin: 0 }}>
                {participants.map((p) => (
                  <li
                    key={p.user_id}
                    style={{
                      display: 'flex',
                      justifyContent: 'space-between',
                      alignItems: 'center',
                      paddingBlock: '0.45rem',
                      borderBlockEnd: '1px solid var(--border)',
                    }}
                  >
                    <span>
                      {p.user_id === currentUserId ? 'You' : p.user_id.slice(0, 8)} ({p.role})
                    </span>
                    {isModerator && p.user_id !== currentUserId && (
                      <button
                        type="button"
                        className="btn btn-danger"
                        onClick={() =>
                          api.kickParticipant(room.room_id, p.user_id).then(() =>
                            setParticipants((prev) => prev.filter((x) => x.user_id !== p.user_id))
                          )
                        }
                      >
                        {t.kickParticipant}
                      </button>
                    )}
                  </li>
                ))}
              </ul>
            </div>
          )}

          {activeTab === 'files' && (
            <div className="sidebar-scroll">
              <label className="btn btn-primary" style={{ marginBlockEnd: '1rem', width: '100%' }}>
                {t.uploadFile}
                <input type="file" className="visually-hidden" onChange={handleFileSelect} />
              </label>
              <ul style={{ listStyle: 'none', padding: 0, margin: 0 }}>
                {files.map((f) => (
                  <li
                    key={f.file_id}
                    style={{
                      display: 'flex',
                      justifyContent: 'space-between',
                      alignItems: 'center',
                      paddingBlock: '0.5rem',
                      borderBlockEnd: '1px solid var(--border)',
                    }}
                  >
                    <span>{f.filename}</span>
                    <button
                      type="button"
                      className="btn"
                      onClick={() =>
                        api.getDownloadUrl(room.room_id, f.file_id).then((res) => {
                          window.open(res.download_url, '_blank', 'noopener,noreferrer');
                        })
                      }
                    >
                      {t.download}
                    </button>
                  </li>
                ))}
              </ul>
            </div>
          )}
        </aside>
      </div>

      <footer className="controls-bar">
        {joinData?.can_publish && (
          <>
            <button
              type="button"
              className={`btn ${micOn ? 'btn-primary' : ''}`}
              aria-pressed={micOn}
              onClick={handleToggleMic}
            >
              {t.toggleMic}
            </button>
            <button
              type="button"
              className={`btn ${camOn ? 'btn-primary' : ''}`}
              aria-pressed={camOn}
              onClick={handleToggleCam}
            >
              {t.toggleCam}
            </button>
            <button
              type="button"
              className={`btn ${screenOn ? 'btn-primary' : ''}`}
              aria-pressed={screenOn}
              onClick={handleToggleScreen}
            >
              {screenOn ? t.stopSharing : t.shareScreen}
            </button>
          </>
        )}

        <button
          type="button"
          className={`btn ${handRaised ? 'btn-primary' : ''}`}
          aria-pressed={handRaised}
          onClick={handleToggleHand}
        >
          {handRaised ? t.lowerHand : t.raiseHand}
        </button>

        <button type="button" className="btn btn-danger" onClick={onLeave}>
          {t.leaveRoom}
        </button>
      </footer>
    </div>
  );
}
