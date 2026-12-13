import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { App } from '../App';
import { RoomlyApiClient } from '../api/client';

describe('Roomly Web App', () => {
  it('switches between English LTR and Persian RTL layouts', () => {
    render(<App />);
    expect(document.documentElement.dir).toBe('ltr');
    expect(document.documentElement.lang).toBe('en');

    const langBtn = screen.getByRole('button', { name: /فارسی/i });
    fireEvent.click(langBtn);

    expect(document.documentElement.dir).toBe('rtl');
    expect(document.documentElement.lang).toBe('fa');
    expect(screen.getByRole('heading', { name: 'ورود' })).toBeInTheDocument();
  });

  it('signs in, loads dashboard rooms, and enters pre-join flow', async () => {
    const client = new RoomlyApiClient('http://localhost:8080');
    vi.spyOn(client, 'login').mockResolvedValue({
      access_token: 'jwt-123',
      expires_in_secs: 900,
      refresh_token: 'rt-123',
      session_id: 'sid-1',
      user: {
        user_id: 'user-1',
        email: 'teacher@roomly.test',
        display_name: 'Prof. Sara',
        avatar_key: null,
        locale: 'en',
        timezone: 'UTC',
      },
    });
    vi.spyOn(client, 'listOrganizations').mockResolvedValue([
      {
        org_id: 'org-1',
        name: 'Sharif CS',
        slug: 'sharif-cs',
        storage_quota_bytes: 1000000,
        recording_retention_days: 30,
      },
    ]);
    vi.spyOn(client, 'listMediaNodes').mockResolvedValue([]);
    vi.spyOn(client, 'listRooms').mockResolvedValue([
      {
        room_id: 'room-1',
        org_id: 'org-1',
        host_user_id: 'user-1',
        title: 'Distributed Systems 101',
        mode: 'large_classroom',
        status: 'live',
        assigned_node_id: 'media-1',
        max_participants: 200,
        chat_enabled: true,
        recording_enabled: false,
        created_at: new Date().toISOString(),
      },
    ]);

    render(<App initialClient={client} />);

    fireEvent.change(screen.getByLabelText(/email address/i), {
      target: { value: 'teacher@roomly.test' },
    });
    fireEvent.change(screen.getByLabelText(/password/i), {
      target: { value: 'StrongPassword123!' },
    });
    fireEvent.click(screen.getByRole('button', { name: /sign in to roomly/i }));

    await waitFor(() => {
      expect(screen.getByText('Distributed Systems 101')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole('button', { name: /^join$/i }));
    await waitFor(() => {
      expect(screen.getByText(/pre-join device check/i)).toBeInTheDocument();
    });
  });
});
