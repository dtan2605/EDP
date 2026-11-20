/**
 * Bộ từ khóa của lệnh câu chữ (spec GĐ1d6c4 mục 2; tài liệu `docs/specs/text-commands.md`). Là **dữ liệu**: thêm từ đồng nghĩa không cần đổi `interpret.ts`.
 * Mọi cụm từ ở đây đã ở dạng chuẩn hóa: chữ thường, không dấu tiếng Việt (`đ` thành `d`), không dấu câu, các từ cách nhau một khoảng trắng.
 * Tất cả là đề xuất của trợ lý (SRC-004), chưa kiểm với người dùng thật.
 */
import type { HslBand } from '../recipeEdit'

export type CmdRegion = 'skin' | 'background' | 'subject' | 'whole'
export type CmdProp = 'exposure' | 'temp' | 'saturation' | 'vibrance' | 'contrast' | 'highlights' | 'shadows'

export interface RegionEntry {
  phrases: string[]
  region: CmdRegion
  /** Vùng chỉ là gợi ý yếu (như "anh"): chỉ dùng khi mệnh đề không nêu vùng nào khác. */
  weak?: boolean
}

export const REGIONS: RegionEntry[] = [
  { phrases: ['da', 'skin', 'face', 'khuon mat'], region: 'skin' },
  { phrases: ['nen', 'hau canh', 'background', 'backdrop', 'bau troi', 'troi', 'sky'], region: 'background' },
  { phrases: ['nguoi', 'chu the', 'subject', 'person', 'people'], region: 'subject' },
  { phrases: ['ca anh', 'toan anh', 'toan bo anh', 'whole photo', 'whole image', 'whole picture', 'overall', 'the photo', 'the image', 'the picture'], region: 'whole' },
  { phrases: ['anh', 'photo', 'image', 'picture'], region: 'whole', weak: true },
]

export interface PropEntry {
  prop: CmdProp
  /** +1 tăng, −1 giảm (theo thanh tương ứng). */
  sign: 1 | -1
  phrases: string[]
}

/** Cụm "thuộc tính + chiều" đầy đủ, ví dụ "sang hon" (sáng hơn: Exposure +), "sang qua" (sáng quá: Exposure −). */
export const PROPS: PropEntry[] = [
  // phơi sáng
  { prop: 'exposure', sign: 1, phrases: ['sang hon', 'sang len', 'tang sang', 'tang do sang', 'lam sang', 'toi qua', 'brighter', 'brighten', 'lighter', 'lighten', 'increase brightness', 'increase exposure', 'more exposure', 'too dark', 'raise exposure'] },
  { prop: 'exposure', sign: -1, phrases: ['toi hon', 'toi di', 'giam sang', 'giam do sang', 'lam toi', 'bot sang', 'sang qua', 'darker', 'darken', 'decrease brightness', 'reduce brightness', 'decrease exposure', 'reduce exposure', 'less exposure', 'too bright', 'too light', 'lower exposure'] },
  // độ ấm
  { prop: 'temp', sign: 1, phrases: ['am hon', 'am len', 'tang do am', 'lanh qua', 'warmer', 'warm up', 'warm it up', 'more warmth', 'increase warmth', 'too cold', 'too cool'] },
  { prop: 'temp', sign: -1, phrases: ['lanh hon', 'mat hon', 'lanh di', 'giam do am', 'am qua', 'cooler', 'cool down', 'cool it down', 'less warmth', 'decrease warmth', 'reduce warmth', 'too warm'] },
  // bão hòa
  { prop: 'saturation', sign: 1, phrases: ['bao hoa hon', 'tang bao hoa', 'dam hon', 'nhat qua', 'more saturated', 'more saturation', 'saturate', 'increase saturation', 'boost saturation', 'too pale', 'too dull', 'too washed out'] },
  { prop: 'saturation', sign: -1, phrases: ['it bao hoa', 'bot bao hoa', 'giam bao hoa', 'nhat hon', 'bao hoa qua', 'dam qua', 'less saturated', 'less saturation', 'desaturate', 'decrease saturation', 'reduce saturation', 'too saturated'] },
  // vibrance
  { prop: 'vibrance', sign: 1, phrases: ['ruc hon', 'tang do ruc', 'song dong hon', 'more vibrant', 'more vibrance', 'increase vibrance', 'boost vibrance'] },
  { prop: 'vibrance', sign: -1, phrases: ['it ruc', 'bot ruc', 'giam do ruc', 'ruc qua', 'less vibrant', 'less vibrance', 'decrease vibrance', 'reduce vibrance', 'too vibrant'] },
  // tương phản (chỉ toàn ảnh)
  { prop: 'contrast', sign: 1, phrases: ['tuong phan hon', 'tang tuong phan', 'tuong phan manh hon', 'more contrast', 'increase contrast', 'boost contrast', 'punchier', 'too flat'] },
  { prop: 'contrast', sign: -1, phrases: ['it tuong phan', 'bot tuong phan', 'giam tuong phan', 'tuong phan qua', 'less contrast', 'decrease contrast', 'reduce contrast', 'too contrasty', 'too much contrast', 'softer'] },
  // vùng sáng và vùng tối (chỉ toàn ảnh)
  { prop: 'highlights', sign: 1, phrases: ['tang vung sang', 'highlights len', 'raise highlights', 'increase highlights', 'more highlights'] },
  { prop: 'highlights', sign: -1, phrases: ['giam vung sang', 'diu vung sang', 'ha vung sang', 'lower highlights', 'reduce highlights', 'decrease highlights', 'less highlights', 'tame highlights', 'highlights too bright'] },
  { prop: 'shadows', sign: 1, phrases: ['tang vung toi', 'nang vung toi', 'lift shadows', 'raise shadows', 'increase shadows', 'more shadows', 'open shadows', 'brighten shadows'] },
  { prop: 'shadows', sign: -1, phrases: ['giam vung toi', 'ha vung toi', 'lower shadows', 'reduce shadows', 'decrease shadows', 'less shadows', 'deepen shadows', 'darken shadows'] },
]

export interface ColorEntry {
  phrases: string[]
  /** Các dải HSL bị tác động (dải đầu là dải chính). */
  bands: HslBand[]
}

/** Màu → dải HSL tác động ("đỏ quá" giảm bão hòa dải Red và Orange; AC-FR-021-01). */
export const COLORS: ColorEntry[] = [
  { phrases: ['do', 'red', 'reddish'], bands: ['red', 'orange'] },
  { phrases: ['cam', 'orange'], bands: ['orange', 'red'] },
  { phrases: ['vang', 'yellow', 'yellowish'], bands: ['yellow', 'orange'] },
  { phrases: ['xanh la', 'green', 'greenish'], bands: ['green'] },
  { phrases: ['xanh ngoc', 'aqua', 'teal', 'cyan'], bands: ['aqua'] },
  { phrases: ['xanh duong', 'xanh', 'blue', 'bluish'], bands: ['blue'] },
  { phrases: ['tim', 'purple', 'violet'], bands: ['purple', 'magenta'] },
  { phrases: ['hong', 'magenta', 'pink'], bands: ['magenta', 'red'] },
]

/** Từ đứng SAU màu: "đỏ quá" (giảm), "đỏ hơn" (tăng). */
export const COLOR_AFTER: Record<string, 1 | -1> = { qua: -1, hon: 1, 'too much': -1, 'hon nua': 1 }
/** Từ hoặc cụm đứng TRƯỚC màu: "bớt đỏ", "less red", "too red", "more red". */
export const COLOR_BEFORE: Record<string, 1 | -1> = {
  bot: -1,
  it: -1,
  giam: -1,
  'giam bot': -1,
  less: -1,
  reduce: -1,
  decrease: -1,
  'too much': -1,
  too: -1,
  tang: 1,
  them: 1,
  more: 1,
  increase: 1,
  boost: 1,
}

export const SMALL = ['hoi', 'mot chut', 'chut', 'chut it', 'slightly', 'a bit', 'a little', 'a touch', 'somewhat', 'little']
export const LARGE = ['rat', 'nhieu', 'kha nhieu', 'manh', 'much', 'very', 'a lot', 'way', 'significantly']

/** Từ nối mệnh đề (đã chuẩn hóa). */
export const CONJ = ['va', 'and', 'roi', 'then', 'nhung', 'but', 'dong thoi', 'also', 'plus']

/** Bước cơ bản theo thanh (đề xuất của trợ lý, hiệu chuẩn bằng duyệt bằng mắt); nhân với mức độ ×0,5, ×1, ×2. */
export const STEP = { exposure: 0.3, temp: 15, kelvin: 400, saturation: 20, vibrance: 20, contrast: 15, highlights: 20, shadows: 20, hslSat: 25 } as const
export const LEVEL_FACTOR = { small: 0.5, normal: 1, large: 2 } as const

/** Câu mẫu hiện khi không hiểu (mỗi ngôn ngữ giao diện một bộ; cả hai ngôn ngữ vẫn được nhận). */
export const EXAMPLES: Record<'en' | 'vi', string[]> = {
  en: ['skin looks too red', 'make the background brighter', 'less saturated', 'warmer', 'more contrast and a bit cooler'],
  vi: ['da đỏ quá', 'nền sáng hơn', 'bớt bão hòa', 'ấm hơn', 'tăng tương phản và lạnh hơn một chút'],
}
