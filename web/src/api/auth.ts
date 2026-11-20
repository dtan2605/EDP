import { api } from './http'

export interface Me {
  id: string
  email: string
  is_admin: boolean
  must_change_password: boolean
}

export const getMe = () => api<Me>('GET', '/v1/auth/me')
export const login = (email: string, password: string) => api<Me>('POST', '/v1/auth/login', { email, password })
export const logout = () => api<void>('POST', '/v1/auth/logout')
export const changePassword = (current: string, next: string) => api<void>('POST', '/v1/auth/password', { current, new: next })
