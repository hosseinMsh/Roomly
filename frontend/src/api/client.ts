import type {
  AuthTokens,
  ChatMessage,
  HandRaiseRequest,
  JoinRoomResponse,
  MediaNode,
  Organization,
  Room,
  RoomFile,
  RoomMode,
  RoomParticipant,
} from './types';

export class ApiError extends Error {
  readonly code: string;
  constructor(code: string, message: string) {
    super(message);
    this.code = code;
  }
}

export class RoomlyApiClient {
  private accessToken: string | null = null;
  private readonly baseUrl: string;

  constructor(baseUrl = '') {
    this.baseUrl = baseUrl;
  }

  setToken(token: string | null): void {
    this.accessToken = token;
  }

  private async request<T>(path: string, init: RequestInit = {}): Promise<T> {
    const headers = new Headers(init.headers);
    if (!headers.has('Content-Type') && init.body) {
      headers.set('Content-Type', 'application/json');
    }
    if (this.accessToken) {
      headers.set('Authorization', `Bearer ${this.accessToken}`);
    }

    const res = await fetch(`${this.baseUrl}${path}`, { ...init, headers });
    if (res.status === 204) {
      return undefined as T;
    }

    const data = await res.json().catch(() => ({}));
    if (!res.ok) {
      const code = data?.error?.code ?? 'HTTP_ERROR';
      const msg = data?.error?.message ?? `Request failed (${res.status})`;
      throw new ApiError(code, msg);
    }
    return data as T;
  }

  register(payload: {
    email: string;
    password: string;
    display_name: string;
    locale: 'en' | 'fa';
  }): Promise<AuthTokens> {
    return this.request<AuthTokens>('/api/v1/auth/register', {
      method: 'POST',
      body: JSON.stringify(payload),
    });
  }

  login(payload: { email: string; password: string }): Promise<AuthTokens> {
    return this.request<AuthTokens>('/api/v1/auth/login', {
      method: 'POST',
      body: JSON.stringify(payload),
    });
  }

  listOrganizations(): Promise<Organization[]> {
    return this.request<Organization[]>('/api/v1/organizations');
  }

  listRooms(orgId: string): Promise<Room[]> {
    return this.request<Room[]>(`/api/v1/organizations/${orgId}/rooms`);
  }

  createRoom(orgId: string, payload: { title: string; mode: RoomMode }): Promise<Room> {
    return this.request<Room>(`/api/v1/organizations/${orgId}/rooms`, {
      method: 'POST',
      body: JSON.stringify(payload),
    });
  }

  startRoom(roomId: string): Promise<Room> {
    return this.request<Room>(`/api/v1/rooms/${roomId}/start`, { method: 'POST' });
  }

  endRoom(roomId: string): Promise<Room> {
    return this.request<Room>(`/api/v1/rooms/${roomId}/end`, { method: 'POST' });
  }

  joinRoom(roomId: string): Promise<JoinRoomResponse> {
    return this.request<JoinRoomResponse>(`/api/v1/rooms/${roomId}/join`, { method: 'POST' });
  }

  listParticipants(roomId: string): Promise<RoomParticipant[]> {
    return this.request<RoomParticipant[]>(`/api/v1/rooms/${roomId}/participants`);
  }

  listHandRaises(roomId: string): Promise<HandRaiseRequest[]> {
    return this.request<HandRaiseRequest[]>(`/api/v1/rooms/${roomId}/hand-raise`);
  }

  submitHandRaise(roomId: string, raise: boolean): Promise<HandRaiseRequest> {
    return this.request<HandRaiseRequest>(`/api/v1/rooms/${roomId}/hand-raise`, {
      method: 'POST',
      body: JSON.stringify({ raise }),
    });
  }

  resolveHandRaise(roomId: string, userId: string, approve: boolean): Promise<HandRaiseRequest> {
    return this.request<HandRaiseRequest>(
      `/api/v1/rooms/${roomId}/hand-raise/${userId}/resolve`,
      {
        method: 'POST',
        body: JSON.stringify({ approve }),
      }
    );
  }

  kickParticipant(roomId: string, userId: string): Promise<void> {
    return this.request<void>(`/api/v1/rooms/${roomId}/participants/${userId}/kick`, {
      method: 'POST',
    });
  }

  getChatHistory(roomId: string, afterSeq = 0): Promise<ChatMessage[]> {
    return this.request<ChatMessage[]>(
      `/api/v1/rooms/${roomId}/messages?after_seq=${afterSeq}&limit=100`
    );
  }

  sendChatHttp(roomId: string, content: string): Promise<ChatMessage> {
    return this.request<ChatMessage>(`/api/v1/rooms/${roomId}/messages`, {
      method: 'POST',
      body: JSON.stringify({ content }),
    });
  }

  listFiles(roomId: string): Promise<RoomFile[]> {
    return this.request<RoomFile[]>(`/api/v1/rooms/${roomId}/files`);
  }

  presignUpload(
    roomId: string,
    payload: { filename: string; content_type: string; size_bytes: number }
  ): Promise<{ file: RoomFile; upload_url: string }> {
    return this.request(`/api/v1/rooms/${roomId}/files/presign-upload`, {
      method: 'POST',
      body: JSON.stringify(payload),
    });
  }

  completeUpload(roomId: string, fileId: string): Promise<RoomFile> {
    return this.request(`/api/v1/rooms/${roomId}/files/${fileId}/complete`, {
      method: 'POST',
    });
  }

  getDownloadUrl(roomId: string, fileId: string): Promise<{ download_url: string }> {
    return this.request(`/api/v1/rooms/${roomId}/files/${fileId}/download`);
  }

  listMediaNodes(): Promise<MediaNode[]> {
    return this.request<MediaNode[]>('/api/v1/admin/scheduler/nodes');
  }

  chatWebSocketUrl(roomId: string, afterSeq = 0): string {
    const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
    const host = window.location.host;
    return `${proto}//${host}/ws/v1/rooms/${roomId}/chat?token=${encodeURIComponent(
      this.accessToken ?? ''
    )}&after_seq=${afterSeq}`;
  }
}
