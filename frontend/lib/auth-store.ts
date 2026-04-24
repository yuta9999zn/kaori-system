import { create } from 'zustand';
import { persist } from 'zustand/middleware';

export type Role = 'MANAGER' | 'OPERATOR' | 'ANALYST' | 'VIEWER'
                 | 'SUPER_ADMIN' | 'ADMIN' | 'SUPPORT';

interface User {
  id: string;
  email: string;
  full_name?: string;
  role: Role;
  enterprise_id: string;
  enterprise_name?: string;
}

interface AuthState {
  user: User | null;
  accessToken: string | null;
  refreshToken: string | null;
  setAuth: (u: User, access: string, refresh: string) => void;
  clear: () => void;
  canSee: (allowed: Role[]) => boolean;
}

export const useAuth = create<AuthState>()(
  persist(
    (set, get) => ({
      user: null,
      accessToken: null,
      refreshToken: null,
      setAuth: (user, access, refresh) => {
        if (typeof window !== 'undefined') {
          localStorage.setItem('kaori.access_token', access);
        }
        set({ user, accessToken: access, refreshToken: refresh });
      },
      clear: () => {
        if (typeof window !== 'undefined') {
          localStorage.removeItem('kaori.access_token');
        }
        set({ user: null, accessToken: null, refreshToken: null });
      },
      canSee: (allowed) => {
        const r = get().user?.role;
        return !!r && allowed.includes(r);
      },
    }),
    { name: 'kaori.auth' },
  ),
);
