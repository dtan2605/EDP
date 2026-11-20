import { api } from './http'

/** Chủ đề có sẵn (`GET /v1/themes`): mã, version và tên hai ngôn ngữ. */
export interface Theme {
  id: string
  version: number
  name: { en: string; vi: string }
}

export const listThemes = () => api<Theme[]>('GET', '/v1/themes')

export const themeName = (t: Theme, lang: 'en' | 'vi') => t.name[lang] || t.name.en || t.id
