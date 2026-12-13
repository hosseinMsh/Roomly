import { useEffect, useId, useRef, useState } from 'react';
import type { Room } from '../api/types';
import type { Dictionary } from '../i18n/translations';

export interface PreJoinSelection {
  audioEnabled: boolean;
  videoEnabled: boolean;
  audioDeviceId?: string;
  videoDeviceId?: string;
}

interface PreJoinViewProps {
  room: Room;
  t: Dictionary;
  onCancel: () => void;
  onConfirmJoin: (selection: PreJoinSelection) => void;
}

export function PreJoinView({ room, t, onCancel, onConfirmJoin }: PreJoinViewProps) {
  const [devices, setDevices] = useState<MediaDeviceInfo[]>([]);
  const [audioDeviceId, setAudioDeviceId] = useState('');
  const [videoDeviceId, setVideoDeviceId] = useState('');
  const [audioEnabled, setAudioEnabled] = useState(true);
  const [videoEnabled, setVideoEnabled] = useState(true);
  const [micLevelPct, setMicLevelPct] = useState(0);

  const videoRef = useRef<HTMLVideoElement>(null);
  const camSelectId = useId();
  const micSelectId = useId();

  useEffect(() => {
    let cancelled = false;
    let stream: MediaStream | null = null;
    let rafId = 0;

    async function setupPreview() {
      if (!navigator.mediaDevices?.getUserMedia) return;
      try {
        stream = await navigator.mediaDevices.getUserMedia({
          audio: audioEnabled ? (audioDeviceId ? { deviceId: audioDeviceId } : true) : false,
          video: videoEnabled ? (videoDeviceId ? { deviceId: videoDeviceId } : true) : false,
        });
        if (cancelled) {
          stream.getTracks().forEach((tr) => tr.stop());
          return;
        }
        if (videoRef.current) {
          videoRef.current.srcObject = videoEnabled ? stream : null;
        }
        const list = await navigator.mediaDevices.enumerateDevices();
        if (!cancelled) setDevices(list);

        if (audioEnabled && typeof AudioContext !== 'undefined') {
          const ctx = new AudioContext();
          const source = ctx.createMediaStreamSource(stream);
          const analyser = ctx.createAnalyser();
          analyser.fftSize = 256;
          source.connect(analyser);
          const data = new Uint8Array(analyser.frequencyBinCount);
          const tick = () => {
            if (cancelled) return;
            analyser.getByteFrequencyData(data);
            const avg = data.reduce((a, b) => a + b, 0) / data.length;
            setMicLevelPct(Math.min(100, Math.round((avg / 128) * 100)));
            rafId = requestAnimationFrame(tick);
          };
          tick();
        }
      } catch {
        // Device unavailable or permission denied; allow join anyway as listener/viewer.
      }
    }

    setupPreview();
    return () => {
      cancelled = true;
      cancelAnimationFrame(rafId);
      stream?.getTracks().forEach((tr) => tr.stop());
    };
  }, [audioEnabled, videoEnabled, audioDeviceId, videoDeviceId]);

  const audioInputs = devices.filter((d) => d.kind === 'audioinput');
  const videoInputs = devices.filter((d) => d.kind === 'videoinput');

  return (
    <main id="main-content" className="container" style={{ maxWidth: 720 }}>
      <div className="card">
        <h1 tabIndex={-1} style={{ marginTop: 0 }}>
          {t.preJoinTitle}: {room.title}
        </h1>

        <div className="video-tile" style={{ marginBlockEnd: '1rem' }}>
          <video ref={videoRef} autoPlay muted playsInline />
          {!videoEnabled && <span className="tile-label">{t.toggleCam}: OFF</span>}
        </div>

        <div style={{ display: 'flex', gap: '0.5rem', marginBlockEnd: '1rem', flexWrap: 'wrap' }}>
          <button
            type="button"
            className={`btn ${audioEnabled ? 'btn-primary' : ''}`}
            aria-pressed={audioEnabled}
            onClick={() => setAudioEnabled((v) => !v)}
          >
            {t.toggleMic}: {audioEnabled ? 'ON' : 'OFF'}
          </button>
          <button
            type="button"
            className={`btn ${videoEnabled ? 'btn-primary' : ''}`}
            aria-pressed={videoEnabled}
            onClick={() => setVideoEnabled((v) => !v)}
          >
            {t.toggleCam}: {videoEnabled ? 'ON' : 'OFF'}
          </button>
        </div>

        {videoInputs.length > 0 && (
          <div className="field">
            <label htmlFor={camSelectId}>{t.cameraLabel}</label>
            <select
              id={camSelectId}
              value={videoDeviceId}
              onChange={(e) => setVideoDeviceId(e.target.value)}
            >
              {videoInputs.map((d, i) => (
                <option key={d.deviceId || i} value={d.deviceId}>
                  {d.label || `Camera ${i + 1}`}
                </option>
              ))}
            </select>
          </div>
        )}

        {audioInputs.length > 0 && (
          <div className="field">
            <label htmlFor={micSelectId}>{t.micLabel}</label>
            <select
              id={micSelectId}
              value={audioDeviceId}
              onChange={(e) => setAudioDeviceId(e.target.value)}
            >
              {audioInputs.map((d, i) => (
                <option key={d.deviceId || i} value={d.deviceId}>
                  {d.label || `Microphone ${i + 1}`}
                </option>
              ))}
            </select>
          </div>
        )}

        <div style={{ marginBlockEnd: '1.25rem' }}>
          <div style={{ fontSize: '0.85rem', color: 'var(--text-muted)', marginBottom: '0.25rem' }}>
            {t.micLevel}
          </div>
          <div className="meter-bar" role="progressbar" aria-valuenow={micLevelPct} aria-valuemin={0} aria-valuemax={100}>
            <div className="meter-fill" style={{ width: `${micLevelPct}%` }} />
          </div>
        </div>

        <div style={{ display: 'flex', justifyContent: 'space-between', gap: '0.75rem' }}>
          <button type="button" className="btn" onClick={onCancel}>
            {t.backToDashboard}
          </button>
          <button
            type="button"
            className="btn btn-primary"
            onClick={() =>
              onConfirmJoin({
                audioEnabled,
                videoEnabled,
                audioDeviceId: audioDeviceId || undefined,
                videoDeviceId: videoDeviceId || undefined,
              })
            }
          >
            {t.enterRoom}
          </button>
        </div>
      </div>
    </main>
  );
}
