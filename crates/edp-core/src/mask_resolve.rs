//! Dựng mặt nạ cuối của lớp vùng (GĐ1d6c3b, spec mục 4): mặt nạ gốc (AI hoặc rỗng cho vùng tự vẽ), nét cọ, Expand, Feather. Rust thuần, tất định, build được wasm32;
//! dùng chung ở `edp-wasm` (trình duyệt), `edp-api` (xem trước) và `edp-auto` (xuất file) để cùng cho ra một mặt nạ. Engine và shader không đổi: mặt nạ cuối
//! nằm trong `LayerMasks` ở khóa `layer:<id>` (`Layer::mask_key`); `invert` và `opacity` vẫn do engine áp.
//!
//! Thứ tự: (1) mặt nạ gốc lấy mẫu song tuyến tính về lưới; (2) nét theo thứ tự mảng (`add`: `max(m, a)`; `erase`: `m × (1 − a)`); (3) Expand; (4) Feather.
//! Chỉ dùng `+ − × /`, so sánh và `sqrt` (không lượng giác, không `mul_add`) để kết quả giống nhau ở WASM và native.
use crate::effects::{shape_on_grid, Effect};
use crate::image::ImageBuf;
use crate::layers::{Layer, LayerAdjust, LayerMask, LayerMasks, Mask, MaskType, Stroke, StrokeMode};
use crate::recipe::Recipe;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::rc::Rc;

/// Cạnh dài của lưới mặt nạ cuối (cố định để Editor, xem trước máy chủ và xuất file cho cùng một mặt nạ).
pub const GRID_LONG_EDGE: u32 = 1024;
/// Toàn thang Expand (±50) và Feather (100) bằng chừng này của cạnh dài lưới (đề xuất của trợ lý; spec mục 4).
pub const EDGE_FRACTION: f64 = 0.05;

/// Kích thước lưới theo tỷ lệ của ảnh gốc: cạnh dài `GRID_LONG_EDGE`, cạnh ngắn làm tròn (tối thiểu 1), ô vuông.
pub fn grid_size(width: u32, height: u32) -> (u32, u32) {
    let (w, h) = (width.max(1), height.max(1));
    let long = GRID_LONG_EDGE as f64;
    if w >= h {
        (GRID_LONG_EDGE, ((long * h as f64 / w as f64).round() as u32).max(1))
    } else {
        (((long * w as f64 / h as f64).round() as u32).max(1), GRID_LONG_EDGE)
    }
}

fn ai_key(kind: MaskType) -> Option<&'static str> {
    match kind {
        MaskType::Skin => Some("skin"),
        MaskType::Background => Some("background"),
        MaskType::Subject => Some("person"),
        MaskType::Clothes => Some("clothes"),
        MaskType::Brush => None,
        MaskType::Object => None,
    }
}

/// Lấy mẫu song tuyến tính mặt nạ gốc tại tâm các ô của lưới `gw × gh`.
pub(crate) fn resample(m: &Mask, gw: usize, gh: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(gw * gh);
    for j in 0..gh {
        let v = (j as f64 + 0.5) / gh as f64;
        for i in 0..gw {
            let u = (i as f64 + 0.5) / gw as f64;
            out.push(m.sample(u, v).clamp(0.0, 1.0) as f32);
        }
    }
    out
}

/// Độ phủ của một nét trong hộp bao `x0..x0+bw × y0..y0+bh` của lưới: `cov` là `a(d)` (mục dưới), `dist` là khoảng cách (ô) từ tâm ô đến đường gấp khúc
/// (`f32::MAX` ngoài hộp của mọi đoạn), `r` là bán kính (ô).
#[derive(Clone, Debug)]
pub struct StrokeCov {
    x0: usize,
    y0: usize,
    bw: usize,
    bh: usize,
    cov: Vec<f32>,
    dist: Vec<f32>,
    r: f32,
}

/// Độ phủ `a(d)` theo khoảng cách `d` từ tâm ô đến đường gấp khúc: 1 khi `d ≤ R − w`, giảm theo `1 − s²(3 − 2s)` với `s = (d − (R − w)) / w`, 0 khi `d ≥ R`;
/// `w = max(R × (1 − hardness), 1)` ô. Nét là hợp (max) các đoạn của nó.
fn stroke_cov(gw: usize, gh: usize, st: &Stroke, need_dist: bool) -> Option<StrokeCov> {
    let long = gw.max(gh) as f32;
    let r = st.radius as f32 / 10000.0 * long;
    let hard = (st.hardness as f32 / 100.0).clamp(0.0, 1.0);
    let w = (r * (1.0 - hard)).max(1.0);
    let inner = r - w;
    let pts: Vec<(f32, f32)> = st.pts.chunks_exact(2).map(|c| (c[0] as f32 / 10000.0 * gw as f32, c[1] as f32 / 10000.0 * gh as f32)).collect();
    if pts.is_empty() {
        return None;
    }
    let (mut minx, mut miny, mut maxx, mut maxy) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in &pts {
        minx = minx.min(p.0);
        miny = miny.min(p.1);
        maxx = maxx.max(p.0);
        maxy = maxy.max(p.1);
    }
    let x0 = ((minx - r).floor().max(0.0)) as usize;
    let y0 = ((miny - r).floor().max(0.0)) as usize;
    let x1 = ((maxx + r).ceil().min(gw as f32)).max(0.0) as usize;
    let y1 = ((maxy + r).ceil().min(gh as f32)).max(0.0) as usize;
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let bw = x1 - x0;
    let mut cov = vec![0f32; bw * (y1 - y0)];
    // `dist` chỉ cọ thông minh cần (snap_stroke): bỏ khi vẽ nét thường (khoảng 2 lần nhanh hơn)
    let mut dist = if need_dist { vec![f32::MAX; bw * (y1 - y0)] } else { Vec::new() };
    let n_seg = if pts.len() == 1 { 1 } else { pts.len() - 1 };
    for k in 0..n_seg {
        let a = pts[k];
        let b = if pts.len() == 1 { pts[0] } else { pts[k + 1] };
        let sx0 = ((a.0.min(b.0) - r).floor().max(x0 as f32)) as usize;
        let sy0 = ((a.1.min(b.1) - r).floor().max(y0 as f32)) as usize;
        let sx1 = ((a.0.max(b.0) + r).ceil().min(x1 as f32)) as usize;
        let sy1 = ((a.1.max(b.1) + r).ceil().min(y1 as f32)) as usize;
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = dx * dx + dy * dy;
        for j in sy0..sy1 {
            let cy = j as f32 + 0.5;
            for i in sx0..sx1 {
                let cx = i as f32 + 0.5;
                let t = if len2 > 0.0 { (((cx - a.0) * dx + (cy - a.1) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
                let (px, py) = (a.0 + t * dx, a.1 + t * dy);
                let (ex, ey) = (cx - px, cy - py);
                let d = (ex * ex + ey * ey).sqrt();
                let at = (j - y0) * bw + (i - x0);
                if need_dist && d < dist[at] {
                    dist[at] = d;
                }
                if d >= r {
                    continue;
                }
                let v = if d <= inner {
                    1.0
                } else {
                    let s = (d - inner) / w;
                    1.0 - s * s * (3.0 - 2.0 * s)
                };
                let c = &mut cov[at];
                if v > *c {
                    *c = v;
                }
            }
        }
    }
    Some(StrokeCov { x0, y0, bw, bh: y1 - y0, cov, dist, r })
}

/// Cộng độ phủ vào mặt nạ `m` (`gw` ô mỗi hàng): `Add` lấy max, `Erase` nhân `1 − độ phủ`.
fn blend(m: &mut [f32], gw: usize, c: &StrokeCov, mode: StrokeMode) {
    for j in 0..c.bh {
        for i in 0..c.bw {
            let cv = c.cov[j * c.bw + i];
            if cv <= 0.0 {
                continue;
            }
            let v = &mut m[(c.y0 + j) * gw + c.x0 + i];
            match mode {
                StrokeMode::Add => {
                    if cv > *v {
                        *v = cv;
                    }
                }
                StrokeMode::Erase => *v *= 1.0 - cv,
            }
        }
    }
}

/// Áp một nét **thường** lên mặt nạ `m` (`gw × gh`, hàng trước); `snap` bị bỏ qua (nét thông minh đi qua `Guide`, xem `resolve_layer_mask_on_grid`).
pub fn apply_stroke(m: &mut [f32], gw: usize, gh: usize, st: &Stroke) {
    if let Some(c) = stroke_cov(gw, gh, st, false) {
        blend(m, gw, &c, st.mode);
    }
}

#[inline]
fn pick(max: bool, a: f32, b: f32) -> f32 {
    if max {
        if b > a {
            b
        } else {
            a
        }
    } else if b < a {
        b
    } else {
        a
    }
}

/// Cực đại (hoặc cực tiểu) trượt trên mỗi hàng với cửa sổ `[x − hw, x + hw]`, biên nhân đôi ô biên (van Herk và Gil-Werman).
fn sliding_rows(src: &[f32], gw: usize, gh: usize, hw: usize, max: bool) -> Vec<f32> {
    if hw == 0 {
        return src.to_vec();
    }
    let k = 2 * hw + 1;
    let n = gw + 2 * hw;
    let mut out = vec![0f32; gw * gh];
    let mut p = vec![0f32; n];
    let mut g = vec![0f32; n];
    let mut h = vec![0f32; n];
    for j in 0..gh {
        let row = &src[j * gw..(j + 1) * gw];
        for (x, v) in p.iter_mut().enumerate() {
            *v = row[x.saturating_sub(hw).min(gw - 1)];
        }
        for i in 0..n {
            g[i] = if i % k == 0 { p[i] } else { pick(max, g[i - 1], p[i]) };
        }
        for i in (0..n).rev() {
            h[i] = if i == n - 1 || i % k == k - 1 { p[i] } else { pick(max, h[i + 1], p[i]) };
        }
        for x in 0..gw {
            out[j * gw + x] = pick(max, h[x], g[x + k - 1]);
        }
    }
    out
}

/// Expand `e` ∈ [−50, 50]: giãn nở (e > 0, max) hoặc co (e < 0, min) xám với đĩa bán kính `ρ = |e| / 50 × EDGE_FRACTION × cạnh dài lưới` ô; đĩa gồm các ô
/// `dx² + dy² ≤ ρ²`; biên nhân đôi ô biên. `e = 0` hoặc `ρ < 1` thì không đổi.
pub fn expand(m: &[f32], gw: usize, gh: usize, e: f64) -> Vec<f32> {
    let rho = e.abs() / 50.0 * EDGE_FRACTION * gw.max(gh) as f64;
    let ri = rho.floor() as i64;
    if ri < 1 {
        return m.to_vec();
    }
    let max = e > 0.0;
    let mut out = m.to_vec();
    let mut hws: Vec<(usize, Vec<i64>)> = Vec::new();
    for dy in -ri..=ri {
        let rem = rho * rho - (dy * dy) as f64;
        let hw = rem.max(0.0).sqrt().floor() as usize;
        match hws.iter_mut().find(|(w, _)| *w == hw) {
            Some((_, v)) => v.push(dy),
            None => hws.push((hw, vec![dy])),
        }
    }
    for (hw, dys) in hws {
        let s = sliding_rows(m, gw, gh, hw, max);
        for dy in dys {
            for y in 0..gh {
                let yy = (y as i64 + dy).clamp(0, gh as i64 - 1) as usize;
                let (dst, srow) = (&mut out[y * gw..(y + 1) * gw], &s[yy * gw..(yy + 1) * gw]);
                for (d, v) in dst.iter_mut().zip(srow) {
                    *d = pick(max, *d, *v);
                }
            }
        }
    }
    out
}

/// Độ rộng ba hộp xấp xỉ Gaussian `σ` (công thức chuẩn "boxes for gauss", n = 3).
fn boxes_for_gauss(sigma: f64) -> [usize; 3] {
    let n = 3.0;
    let w_ideal = (12.0 * sigma * sigma / n + 1.0).sqrt();
    let mut wl = w_ideal.floor() as i64;
    if wl % 2 == 0 {
        wl -= 1;
    }
    let wl = wl.max(1);
    let wu = wl + 2;
    let wlf = wl as f64;
    let m = ((12.0 * sigma * sigma - n * wlf * wlf - 4.0 * n * wlf - 3.0 * n) / (-4.0 * wlf - 4.0)).round() as i64;
    let mut out = [0usize; 3];
    for (i, o) in out.iter_mut().enumerate() {
        *o = if (i as i64) < m { wl as usize } else { wu as usize };
    }
    out
}

/// Một lượt box blur bán kính `r` theo hàng (biên nhân đôi ô biên), cộng dồn bằng f64.
fn box_rows(src: &[f32], gw: usize, gh: usize, r: usize) -> Vec<f32> {
    if r == 0 {
        return src.to_vec();
    }
    let k = (2 * r + 1) as f64;
    let n = gw + 2 * r;
    let mut out = vec![0f32; gw * gh];
    let mut c = vec![0f64; n + 1];
    for j in 0..gh {
        let row = &src[j * gw..(j + 1) * gw];
        for x in 0..n {
            c[x + 1] = c[x] + row[x.saturating_sub(r).min(gw - 1)] as f64;
        }
        for x in 0..gw {
            out[j * gw + x] = ((c[x + 2 * r + 1] - c[x]) / k) as f32;
        }
    }
    out
}

fn transpose(src: &[f32], w: usize, h: usize) -> Vec<f32> {
    let mut out = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            out[x * h + y] = src[y * w + x];
        }
    }
    out
}

/// Feather `f` ∈ [0, 100]: làm mờ gần Gaussian `σ = f / 100 × EDGE_FRACTION × cạnh dài lưới` ô bằng ba lượt box blur (mỗi lượt theo hàng rồi theo cột),
/// biên nhân đôi ô biên. `f = 0` thì không đổi.
pub fn feather(m: &[f32], gw: usize, gh: usize, f: f64) -> Vec<f32> {
    let sigma = f / 100.0 * EDGE_FRACTION * gw.max(gh) as f64;
    if sigma <= 0.0 {
        return m.to_vec();
    }
    let mut cur = m.to_vec();
    for size in boxes_for_gauss(sigma) {
        let r = (size - 1) / 2;
        cur = box_rows(&cur, gw, gh, r);
        let t = transpose(&cur, gw, gh);
        let t = box_rows(&t, gh, gw, r);
        cur = transpose(&t, gh, gw);
    }
    cur
}

/// Chi phí cộng thêm mỗi bước (đặc trưng phẳng vẫn có khoảng cách) và các hằng của cọ thông minh (spec GĐ1d6c3b2 mục 4; đề xuất của trợ lý, hiệu chuẩn ở spike S-11).
const STEP_COST: f32 = 0.05;
const CORE_FRACTION: f32 = 0.2;
const CORE_MIN: f32 = 1.5;
const DELTA_MIN: f32 = 4.0;
const DELTA_SPAN: f32 = 44.0;

/// Ngưỡng δ theo độ nhạy `snap` (1…100): `4 + 44·(1 − t)²`, `t = (snap − 1)/99` kẹp [0, 1] (độ nhạy cao thì δ nhỏ, cắt mạnh).
pub fn snap_delta(snap: f64) -> f32 {
    let t = (((snap as f32) - 1.0) / 99.0).clamp(0.0, 1.0);
    let u = 1.0 - t;
    DELTA_MIN + DELTA_SPAN * u * u
}

/// Ảnh dẫn đường của cọ thông minh (spec GĐ1d6c3b2 mục 4.1): lưới `width × height` (đúng lưới mặt nạ cuối), mỗi ô 3 đặc trưng `100 × sqrt(clamp(v, 0, 1))` với `v` là kênh tuyến tính
/// trung bình theo diện tích của ảnh nguồn. Giữ bộ đệm các nét đã cắt (khóa = băm nét) nên chỉnh Feather hay Expand không tính lại. Không dùng chung giữa luồng.
pub struct Guide {
    width: u32,
    height: u32,
    feat: Vec<f32>,
    cache: RefCell<HashMap<u64, Option<Rc<StrokeCov>>>>,
}

/// Trọng số trung bình theo diện tích từ `src` ô nguồn về `dst` ô đích (mỗi ô đích: danh sách (ô nguồn, trọng số) tổng bằng 1).
fn axis_weights(src: usize, dst: usize) -> Vec<Vec<(usize, f32)>> {
    let ratio = src as f64 / dst as f64;
    (0..dst)
        .map(|k| {
            let (a, b) = (k as f64 * ratio, (k + 1) as f64 * ratio);
            let first = (a.floor() as usize).min(src - 1);
            let last = (b.ceil() as usize).min(src);
            let mut v = Vec::new();
            for i in first..last {
                let w = (b.min(i as f64 + 1.0) - a.max(i as f64)) / (b - a);
                if w > 0.0 {
                    v.push((i, w as f32));
                }
            }
            if v.is_empty() {
                v.push((first, 1.0));
            }
            v
        })
        .collect()
}

impl Guide {
    /// Dựng từ ảnh linear (Rec.2020) về lưới `gw × gh`.
    pub fn from_image(img: &ImageBuf, gw: u32, gh: u32) -> Guide {
        let (sw, sh, w, h) = (img.width as usize, img.height as usize, gw as usize, gh as usize);
        let xw = axis_weights(sw, w);
        let yw = axis_weights(sh, h);
        let mut tmp = vec![0f32; sh * w * 3];
        for y in 0..sh {
            for (x, ws) in xw.iter().enumerate() {
                let mut acc = [0f32; 3];
                for &(i, wt) in ws {
                    let p = (y * sw + i) * 3;
                    acc[0] += img.data[p] * wt;
                    acc[1] += img.data[p + 1] * wt;
                    acc[2] += img.data[p + 2] * wt;
                }
                tmp[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&acc);
            }
        }
        let mut feat = vec![0f32; w * h * 3];
        for (j, ws) in yw.iter().enumerate() {
            for x in 0..w {
                let mut acc = [0f32; 3];
                for &(i, wt) in ws {
                    let p = (i * w + x) * 3;
                    acc[0] += tmp[p] * wt;
                    acc[1] += tmp[p + 1] * wt;
                    acc[2] += tmp[p + 2] * wt;
                }
                for c in 0..3 {
                    feat[(j * w + x) * 3 + c] = 100.0 * acc[c].clamp(0.0, 1.0).sqrt();
                }
            }
        }
        Guide { width: gw, height: gh, feat, cache: RefCell::new(HashMap::new()) }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Độ phủ đã cắt theo biên của nét thông minh `st` (có bộ đệm); `None` nếu nét không phủ ô nào.
    fn snapped(&self, st: &Stroke) -> Option<Rc<StrokeCov>> {
        let key = stroke_key(st);
        if let Some(v) = self.cache.borrow().get(&key) {
            return v.clone();
        }
        let v = snap_stroke(&self.feat, self.width as usize, self.height as usize, st).map(Rc::new);
        self.cache.borrow_mut().insert(key, v.clone());
        v
    }
}

/// Băm FNV-1a 64 bit của nét (khóa bộ đệm).
fn stroke_key(st: &Stroke) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut put = |bytes: &[u8]| {
        for b in bytes {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
    };
    put(&[st.mode as u8]);
    put(&st.radius.to_le_bytes());
    put(&st.hardness.to_bits().to_le_bytes());
    put(&st.snap.to_bits().to_le_bytes());
    for p in &st.pts {
        put(&p.to_le_bytes());
    }
    h
}

struct Node {
    d: f32,
    i: u32,
}
impl PartialEq for Node {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for Node {}
impl PartialOrd for Node {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Node {
    /// Đảo thứ tự để `BinaryHeap` (max) lấy chi phí nhỏ nhất trước; chi phí bằng nhau thì chỉ số nhỏ trước (tất định).
    fn cmp(&self, o: &Self) -> Ordering {
        o.d.total_cmp(&self.d).then(o.i.cmp(&self.i))
    }
}

/// Khoảng cách trắc địa nhiều nguồn trong miền `dom` (cửa sổ `cw × ch` có gốc `(ox, oy)` trên lưới), láng giềng 4 hướng, chi phí cạnh = ‖Δđặc trưng‖ + `STEP_COST`.
fn geodesic(feat: &[f32], gw: usize, ox: usize, oy: usize, cw: usize, ch: usize, dom: &[bool], seeds: &[usize]) -> Vec<f32> {
    let fat = |k: usize| {
        let (i, j) = (k % cw, k / cw);
        let p = ((oy + j) * gw + ox + i) * 3;
        [feat[p], feat[p + 1], feat[p + 2]]
    };
    let mut dist = vec![f32::INFINITY; cw * ch];
    let mut heap = BinaryHeap::new();
    for &s in seeds {
        dist[s] = 0.0;
        heap.push(Node { d: 0.0, i: s as u32 });
    }
    while let Some(Node { d, i }) = heap.pop() {
        let k = i as usize;
        if d > dist[k] {
            continue;
        }
        let (x, y) = (k % cw, k / cw);
        let fk = fat(k);
        let mut visit = |q: usize| {
            if !dom[q] {
                return;
            }
            let fq = fat(q);
            let (a, b, c) = (fk[0] - fq[0], fk[1] - fq[1], fk[2] - fq[2]);
            let nd = d + ((a * a + b * b + c * c).sqrt() + STEP_COST);
            if nd < dist[q] {
                dist[q] = nd;
                heap.push(Node { d: nd, i: q as u32 });
            }
        };
        if x > 0 {
            visit(k - 1);
        }
        if x + 1 < cw {
            visit(k + 1);
        }
        if y > 0 {
            visit(k - cw);
        }
        if y + 1 < ch {
            visit(k + cw);
        }
    }
    dist
}

/// Bộ lọc nhị thức `[1 2 1]/4` theo hàng rồi theo cột trên `m` (`cw × ch`), chỉ số ngoài biên kẹp vào biên.
fn smooth3(m: &[f32], cw: usize, ch: usize) -> Vec<f32> {
    let mut t = vec![0f32; cw * ch];
    for j in 0..ch {
        for i in 0..cw {
            let (l, r) = (i.saturating_sub(1), (i + 1).min(cw - 1));
            t[j * cw + i] = 0.25 * m[j * cw + l] + 0.5 * m[j * cw + i] + 0.25 * m[j * cw + r];
        }
    }
    let mut o = vec![0f32; cw * ch];
    for j in 0..ch {
        let (u, d) = (j.saturating_sub(1), (j + 1).min(ch - 1));
        for i in 0..cw {
            o[j * cw + i] = 0.25 * t[u * cw + i] + 0.5 * t[j * cw + i] + 0.25 * t[d * cw + i];
        }
    }
    o
}

/// Cắt dấu cọ của nét thông minh theo biên vật thể (spec mục 4.2). Trả độ phủ `cov × m`; không có hạt giống tiền cảnh hay nền thì trả độ phủ thường.
fn snap_stroke(feat: &[f32], gw: usize, gh: usize, st: &Stroke) -> Option<StrokeCov> {
    let sc = stroke_cov(gw, gh, st, true)?;
    let (ox, oy) = (sc.x0.saturating_sub(1), sc.y0.saturating_sub(1));
    let (ex, ey) = ((sc.x0 + sc.bw + 1).min(gw), (sc.y0 + sc.bh + 1).min(gh));
    let (cw, ch) = (ex - ox, ey - oy);
    let mut inf = vec![false; cw * ch];
    for j in 0..sc.bh {
        for i in 0..sc.bw {
            if sc.cov[j * sc.bw + i] > 0.0 {
                inf[(sc.y0 - oy + j) * cw + (sc.x0 - ox + i)] = true;
            }
        }
    }
    let mut dom = inf.clone();
    let mut ring = Vec::new();
    let mut core = Vec::new();
    let core_r = (CORE_FRACTION * sc.r).max(CORE_MIN);
    for k in 0..cw * ch {
        let (x, y) = (k % cw, k / cw);
        if inf[k] {
            if sc.dist[(y + oy - sc.y0) * sc.bw + (x + ox - sc.x0)] <= core_r {
                core.push(k);
            }
        } else {
            let near = (x > 0 && inf[k - 1]) || (x + 1 < cw && inf[k + 1]) || (y > 0 && inf[k - cw]) || (y + 1 < ch && inf[k + cw]);
            if near {
                ring.push(k);
                dom[k] = true;
            }
        }
    }
    if core.is_empty() || ring.is_empty() {
        return Some(sc);
    }
    let dfg = geodesic(feat, gw, ox, oy, cw, ch, &dom, &core);
    let dbg = geodesic(feat, gw, ox, oy, cw, ch, &dom, &ring);
    let delta = snap_delta(st.snap);
    let mut m = vec![0f32; cw * ch];
    for k in 0..cw * ch {
        if inf[k] && dfg[k].is_finite() && dfg[k] <= dbg[k] + delta {
            m[k] = 1.0;
        }
    }
    for &k in &core {
        m[k] = 1.0;
    }
    let m = smooth3(&m, cw, ch);
    let mut out = sc;
    for j in 0..out.bh {
        for i in 0..out.bw {
            let v = m[(out.y0 - oy + j) * cw + (out.x0 - ox + i)];
            out.cov[j * out.bw + i] *= v;
        }
    }
    Some(out)
}

/// Mặt nạ cuối của một lớp trên lưới `gw × gh` (spec mục 4): lỗi `LAYER_MASK_MISSING: <id>` nếu lớp AI thiếu mặt nạ gốc trong `base`.
pub fn resolve_layer_mask_on_grid(layer: &Layer, base: &LayerMasks, guide: Option<&Guide>, gw: u32, gh: u32) -> Result<Mask, String> {
    let (w, h) = (gw as usize, gh as usize);
    let mut data = match ai_key(layer.mask.kind) {
        Some(key) => {
            let b = base.get(key).ok_or_else(|| format!("LAYER_MASK_MISSING: {}", layer.id))?;
            resample(b, w, h)
        }
        None => match layer.mask.kind {
            MaskType::Brush => vec![0f32; w * h],
            MaskType::Object => {
                let key = layer.mask_key();
                let b = base.get(&key).ok_or_else(|| format!("LAYER_MASK_MISSING: {}", layer.id))?;
                resample(b, w, h)
            }
            _ => vec![0f32; w * h],
        },
    };
    for st in &layer.mask.strokes {
        if st.snap > 0.0 {
            let g = guide.filter(|g| g.width == gw && g.height == gh).ok_or_else(|| format!("LAYER_GUIDE_MISSING: {}", layer.id))?;
            if let Some(c) = g.snapped(st) {
                blend(&mut data, w, &c, st.mode);
            }
        } else {
            apply_stroke(&mut data, w, h, st);
        }
    }
    if layer.mask.expand != 0.0 {
        data = expand(&data, w, h, layer.mask.expand);
    }
    if layer.mask.feather != 0.0 {
        data = feather(&data, w, h, layer.mask.feather);
    }
    for v in data.iter_mut() {
        *v = v.clamp(0.0, 1.0);
    }
    Mask::new(gw, gh, data)
}

/// Như `resolve_layer_mask_on_grid` với lưới theo kích thước ảnh gốc (`grid_size`).
pub fn resolve_layer_mask(layer: &Layer, base: &LayerMasks, guide: Option<&Guide>, width: u32, height: u32) -> Result<Mask, String> {
    let (gw, gh) = grid_size(width, height);
    resolve_layer_mask_on_grid(layer, base, guide, gw, gh)
}

/// `base` cộng, cho mỗi lớp **bật** có chỉnh sửa mặt nạ (`Layer::has_mask_edits`), mặt nạ cuối ở khóa `layer:<id>`. `width`, `height` là kích thước ảnh gốc.
/// Không có lớp chỉnh sửa thì trả đúng bản sao của `base` (đường cũ không đổi).
pub fn resolve_layer_masks(recipe: &Recipe, base: &LayerMasks, guide: Option<&Guide>, width: u32, height: u32) -> Result<LayerMasks, String> {
    let mut out = base.clone();
    for l in recipe.layers.iter().filter(|l| l.enabled && l.has_mask_edits()) {
        out.insert(l.mask_key(), resolve_layer_mask(l, base, guide, width, height)?);
    }
    let (gw, gh) = grid_size(width, height);
    for (key, m) in resolve_effect_masks(&recipe.effects, base, guide, gw, gh)? {
        out.insert(key, m);
    }
    Ok(out)
}

/// Mặt nạ cuối của từng hiệu ứng **đang hoạt động** (GĐ1d10a, spec mục 4): hình dạng × mặt nạ vùng giới hạn (đảo nếu `invert`), khóa `layer:fx-<id>`.
/// `grain` và `uniform` có hình dạng bằng 1. Thiếu mặt nạ Người hay AI thì lỗi `LAYER_MASK_MISSING: fx-<id>`.
pub fn resolve_effect_masks(effects: &[Effect], base: &LayerMasks, guide: Option<&Guide>, gw: u32, gh: u32) -> Result<Vec<(String, Mask)>, String> {
    let (w, h) = (gw as usize, gh as usize);
    let mut out = Vec::new();
    for e in effects.iter().filter(|e| e.is_active()) {
        let mut data = shape_on_grid(e, base, w, h)?;
        if let Some(m) = &e.mask {
            // Vùng giới hạn dựng bằng đường của lớp vùng (feather, expand, mặt nạ AI); `invert` áp ở đây vì engine không biết `invert` của hiệu ứng.
            let tmp = Layer {
                id: format!("fx-{}", e.id),
                name: None,
                enabled: true,
                opacity: 100.0,
                mask: LayerMask { kind: m.kind, reference: None, semantic: None, feather: m.feather, expand: m.expand, invert: false, strokes: Vec::new() },
                adjust: LayerAdjust::default(),
            };
            let area = resolve_layer_mask_on_grid(&tmp, base, guide, gw, gh)?;
            for (d, a) in data.iter_mut().zip(&area.data) {
                let a = if m.invert { 1.0 - *a } else { *a };
                *d = (*d * a).clamp(0.0, 1.0);
            }
        }
        out.push((e.mask_key(), Mask::new(gw, gh, data)?));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layers::{LayerAdjust, LayerMask};

    fn layer(id: &str, kind: MaskType) -> Layer {
        Layer { id: id.into(), name: None, enabled: true, opacity: 100.0, mask: LayerMask { kind, reference: None, semantic: None, feather: 0.0, expand: 0.0, invert: false, strokes: Vec::new() }, adjust: LayerAdjust::default() }
    }
    fn stroke(mode: StrokeMode, radius: u32, hardness: f64, pts: &[u32]) -> Stroke {
        Stroke { mode, radius, hardness, snap: 0.0, pts: pts.to_vec() }
    }
    fn at(m: &Mask, x: u32, y: u32) -> f32 {
        m.data[(y * m.width + x) as usize]
    }

    #[test]
    fn grid_follows_aspect_with_long_edge_1024() {
        assert_eq!(grid_size(6000, 4000), (1024, 683));
        assert_eq!(grid_size(4000, 6000), (683, 1024));
        assert_eq!(grid_size(1800, 1800), (1024, 1024));
        assert_eq!(grid_size(5000, 1), (1024, 1));
        assert_eq!(grid_size(0, 0), (1024, 1024));
    }

    #[test]
    fn single_point_stroke_is_a_disc_with_soft_edge_and_stays_inside_the_grid() {
        let mut m = vec![0f32; 40 * 30];
        apply_stroke(&mut m, 40, 30, &stroke(StrokeMode::Add, 1000, 100.0, &[5000, 5000]));
        // R = 0,1 × 40 = 4 ô; tâm (20, 15)
        let mask = Mask::new(40, 30, m).unwrap();
        assert_eq!(at(&mask, 19, 14), 1.0);
        assert_eq!(at(&mask, 20, 15), 1.0);
        assert_eq!(at(&mask, 15, 15), 0.0, "ngoài bán kính");
        assert_eq!(at(&mask, 0, 0), 0.0);
        let sum: f32 = mask.data.iter().sum();
        assert!(sum > 30.0 && sum < 50.0, "diện tích gần π·3,5² = 38: {sum}");
    }

    #[test]
    fn erase_multiplies_and_add_takes_max_and_order_matters() {
        let mut m = vec![0.5f32; 20 * 20];
        apply_stroke(&mut m, 20, 20, &stroke(StrokeMode::Add, 2500, 100.0, &[5000, 5000]));
        assert_eq!(m[10 * 20 + 10], 1.0);
        assert_eq!(m[0], 0.5, "ô xa nét giữ nguyên");
        apply_stroke(&mut m, 20, 20, &stroke(StrokeMode::Erase, 2500, 100.0, &[5000, 5000]));
        assert_eq!(m[10 * 20 + 10], 0.0);
        assert_eq!(m[0], 0.5);
        let mut a = vec![0f32; 20 * 20];
        let mut b = a.clone();
        let (add, er) = (stroke(StrokeMode::Add, 2000, 100.0, &[5000, 5000]), stroke(StrokeMode::Erase, 2000, 100.0, &[6000, 5000]));
        apply_stroke(&mut a, 20, 20, &add);
        apply_stroke(&mut a, 20, 20, &er);
        apply_stroke(&mut b, 20, 20, &er);
        apply_stroke(&mut b, 20, 20, &add);
        assert_ne!(a, b, "thứ tự nét có ý nghĩa");
    }

    #[test]
    fn polyline_covers_segments_and_hardness_makes_soft_edges() {
        let mut hard = vec![0f32; 60 * 20];
        let mut soft = hard.clone();
        apply_stroke(&mut hard, 60, 20, &stroke(StrokeMode::Add, 400, 100.0, &[1000, 5000, 9000, 5000]));
        apply_stroke(&mut soft, 60, 20, &stroke(StrokeMode::Add, 400, 0.0, &[1000, 5000, 9000, 5000]));
        assert_eq!(hard[10 * 60 + 30], 1.0, "giữa đoạn thẳng");
        assert!(soft[10 * 60 + 30] < 1.0 && soft[10 * 60 + 30] > 0.4, "độ cứng 0 thì tâm đã giảm: {}", soft[10 * 60 + 30]);
        assert_eq!(hard[0], 0.0);
        let hsum: f32 = hard.iter().sum();
        let ssum: f32 = soft.iter().sum();
        assert!(ssum < hsum, "nét mềm có tổng độ phủ nhỏ hơn");
        assert!(hard.iter().chain(soft.iter()).all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn expand_grows_and_shrinks_and_zero_is_identity() {
        let (w, h) = (100usize, 100usize);
        let mut m = vec![0f32; w * h];
        for y in 45..55 {
            for x in 45..55 {
                m[y * w + x] = 1.0;
            }
        }
        // ρ = e/50 × 0,05 × 100 = e/10 ô
        assert_eq!(expand(&m, w, h, 0.0), m);
        let grown = expand(&m, w, h, 30.0);
        assert_eq!(grown[50 * w + 44], 1.0, "giãn ra 3 ô");
        assert_eq!(grown[50 * w + 42], 1.0);
        assert_eq!(grown[50 * w + 41], 0.0);
        let shrunk = expand(&m, w, h, -30.0);
        assert_eq!(shrunk[50 * w + 47], 0.0);
        assert_eq!(shrunk[50 * w + 50], 1.0);
        let sum = |v: &Vec<f32>| v.iter().sum::<f32>();
        assert!(sum(&grown) > sum(&m) && sum(&shrunk) < sum(&m));
        assert_eq!(expand(&m, w, h, 5.0), m, "ρ < 1 thì không đổi");
    }

    #[test]
    fn feather_blurs_preserves_mass_and_zero_is_identity() {
        let (w, h) = (80usize, 60usize);
        let mut m = vec![0f32; w * h];
        for y in 20..40 {
            for x in 30..50 {
                m[y * w + x] = 1.0;
            }
        }
        assert_eq!(feather(&m, w, h, 0.0), m);
        let f = feather(&m, w, h, 50.0);
        assert!(f[30 * w + 29] > 0.0 && f[30 * w + 29] < 1.0, "biên mềm ra ngoài");
        assert!(f[30 * w + 40] > 0.9 && f[30 * w + 40] < 1.0 + 1e-6);
        let (a, b): (f64, f64) = (m.iter().map(|v| *v as f64).sum(), f.iter().map(|v| *v as f64).sum());
        assert!((a - b).abs() / a < 1e-3, "box blur giữ tổng (vùng xa biên): {a} {b}");
        assert!(f.iter().all(|v| (-1e-6..=1.0 + 1e-6).contains(v)));
    }

    #[test]
    fn resolve_adds_layer_keys_only_for_edited_layers_and_is_deterministic() {
        let mut base = LayerMasks::new();
        base.insert("skin".into(), Mask::new(4, 4, vec![1.0; 16]).unwrap());
        base.insert("person".into(), Mask::new(4, 4, vec![0.5; 16]).unwrap());
        let plain = Recipe { layers: vec![layer("auto-skin", MaskType::Skin)], ..Default::default() };
        let r = resolve_layer_masks(&plain, &base, None, 400, 300).unwrap();
        assert_eq!(r, base, "không lớp chỉnh sửa: giống từng bit bản gốc");
        let mut edited = layer("s2", MaskType::Skin);
        edited.mask.strokes.push(stroke(StrokeMode::Erase, 2500, 100.0, &[5000, 5000]));
        let mut area = layer("area-1", MaskType::Brush);
        area.mask.strokes.push(stroke(StrokeMode::Add, 1000, 50.0, &[2000, 2000, 3000, 3000]));
        let mut off = layer("off", MaskType::Brush);
        off.enabled = false;
        let rec = Recipe { layers: vec![layer("auto-skin", MaskType::Skin), edited, area, off], ..Default::default() };
        let a = resolve_layer_masks(&rec, &base, None, 400, 300).unwrap();
        let b = resolve_layer_masks(&rec, &base, None, 400, 300).unwrap();
        assert_eq!(a, b, "tất định");
        assert_eq!(a.keys().cloned().collect::<Vec<_>>(), ["layer:area-1", "layer:s2", "person", "skin"], "lớp tắt không có khóa; lớp không chỉnh sửa dùng khóa AI");
        let s2 = &a["layer:s2"];
        assert_eq!((s2.width, s2.height), (1024, 768));
        assert_eq!(at(s2, 512, 384), 0.0, "nét xóa giữa mặt nạ da");
        assert_eq!(at(s2, 2, 2), 1.0, "ngoài nét giữ mặt nạ da");
        let area = &a["layer:area-1"];
        assert!(at(area, 205, 154) > 0.9 && at(area, 900, 700) == 0.0);
    }

    #[test]
    fn resolve_reports_missing_ai_base_and_invert_is_left_to_the_engine() {
        let mut l = layer("a", MaskType::Subject);
        l.mask.feather = 10.0;
        let rec = Recipe { layers: vec![l], ..Default::default() };
        assert_eq!(resolve_layer_masks(&rec, &LayerMasks::new(), None, 100, 100).unwrap_err(), "LAYER_MASK_MISSING: a");
        let mut base = LayerMasks::new();
        base.insert("person".into(), Mask::new(2, 2, vec![0.2; 4]).unwrap());
        let mut inv = layer("a", MaskType::Subject);
        inv.mask.expand = 10.0;
        inv.mask.invert = true;
        let r = resolve_layer_masks(&Recipe { layers: vec![inv], ..Default::default() }, &base, None, 100, 100).unwrap();
        assert!(r["layer:a"].data.iter().all(|v| (*v - 0.2).abs() < 1e-6), "mặt nạ cuối chưa đảo (engine đảo)");
    }

    // ----- cọ thông minh (GĐ1d6c3b2) -----

    /// Ảnh `w × h`: nửa trái (x < `edge`) màu `a`, nửa phải màu `b` (tuyến tính).
    fn two_tone(w: u32, h: u32, edge: u32, a: [f32; 3], b: [f32; 3]) -> ImageBuf {
        let mut d = Vec::new();
        for _y in 0..h {
            for x in 0..w {
                d.extend_from_slice(if x < edge { &a } else { &b });
            }
        }
        ImageBuf::new(w, h, d).unwrap()
    }

    fn smart_layer(mode: StrokeMode, radius: u32, snap: f64, pts: &[u32]) -> Layer {
        let mut l = layer("a", MaskType::Brush);
        let mut s = stroke(mode, radius, 50.0, pts);
        s.snap = snap;
        l.mask.strokes.push(s);
        l
    }

    /// Mặt nạ `gw × gh` của lớp trên ảnh `img` (lưới = kích thước ảnh).
    fn resolve_on(l: &Layer, img: &ImageBuf) -> Mask {
        let g = Guide::from_image(img, img.width, img.height);
        resolve_layer_mask_on_grid(l, &LayerMasks::new(), Some(&g), img.width, img.height).unwrap()
    }

    #[test]
    fn snap_delta_follows_the_documented_curve() {
        assert_eq!(snap_delta(1.0), 48.0);
        assert_eq!(snap_delta(100.0), 4.0);
        assert!((snap_delta(50.0) - 15.2).abs() < 0.1);
        assert_eq!(snap_delta(0.3), 48.0, "dưới 1 kẹp về 1");
        assert!(snap_delta(30.0) > snap_delta(60.0));
    }

    #[test]
    fn guide_averages_area_of_constant_images() {
        let img = ImageBuf::new(10, 7, [0.25f32, 0.04, 1.0].repeat(70)).unwrap();
        let g = Guide::from_image(&img, 4, 3);
        assert_eq!((g.width(), g.height()), (4, 3));
        for c in g.feat.chunks_exact(3) {
            assert!((c[0] - 50.0).abs() < 1e-4 && (c[1] - 20.0).abs() < 1e-4 && (c[2] - 100.0).abs() < 1e-4, "{c:?}");
        }
        let up = Guide::from_image(&ImageBuf::new(2, 2, [0.25f32; 12].to_vec()).unwrap(), 5, 4);
        assert!(up.feat.iter().all(|v| (v - 50.0).abs() < 1e-4), "phóng lên cũng trung bình đúng");
    }

    #[test]
    fn smart_stroke_stops_at_a_strong_edge_while_plain_brush_crosses_it() {
        // biên dọc ở x = 32 (đen | trắng); nét dọc tại x = 28 (tâm nằm bên trái), bán kính 6,4 ô nên tràn sang phải
        let img = two_tone(64, 48, 32, [0.0; 3], [1.0; 3]);
        let pts = [4375, 3000, 4375, 7000];
        let smart = resolve_on(&smart_layer(StrokeMode::Add, 1000, 50.0, &pts), &img);
        let plain = resolve_on(&smart_layer(StrokeMode::Add, 1000, 0.0, &pts), &img);
        let (xr, y) = (32u32, 24u32);
        assert!(at(&plain, xr, y) > 0.5, "cọ thường tràn qua biên: {}", at(&plain, xr, y));
        assert!(at(&smart, xr, y) < 0.3, "cọ thông minh bị cắt ở biên: {}", at(&smart, xr, y));
        assert!(at(&smart, 28, y) > 0.9, "phần vật thể dưới nét giữ nguyên: {}", at(&smart, 28, y));
        let sum = |m: &Mask| m.data.iter().map(|v| *v as f64).sum::<f64>();
        assert!(sum(&smart) < sum(&plain) && sum(&smart) > 0.5 * sum(&plain));
    }

    #[test]
    fn smart_stroke_on_a_flat_image_keeps_almost_the_whole_footprint() {
        let img = two_tone(64, 48, 64, [0.3; 3], [0.3; 3]);
        let pts = [3000, 5000, 7000, 5000];
        let smart = resolve_on(&smart_layer(StrokeMode::Add, 1000, 50.0, &pts), &img);
        let plain = resolve_on(&smart_layer(StrokeMode::Add, 1000, 0.0, &pts), &img);
        let max_diff = smart.data.iter().zip(&plain.data).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert!(max_diff < 0.3, "chỉ mép dấu cọ bị làm mịn nhẹ: {max_diff}");
        assert!(at(&smart, 32, 24) > 0.99);
    }

    #[test]
    fn smart_erase_removes_only_the_object_part() {
        let img = two_tone(64, 48, 32, [0.0; 3], [1.0; 3]);
        let mut l = layer("a", MaskType::Brush);
        let mut fill = stroke(StrokeMode::Add, 2500, 100.0, &[5000, 5000]);
        fill.snap = 0.0;
        let mut er = stroke(StrokeMode::Erase, 1000, 50.0, &[4375, 3000, 4375, 7000]);
        er.snap = 50.0;
        l.mask.strokes = vec![fill, er];
        let m = resolve_on(&l, &img);
        assert!(at(&m, 28, 24) < 0.1, "phần bên trái nét bị xóa");
        assert!(at(&m, 33, 24) > 0.7, "phần bên kia biên được giữ: {}", at(&m, 33, 24));
    }

    #[test]
    fn higher_sensitivity_never_keeps_more() {
        // biên thấp tương phản: nhạy cao cắt, nhạy thấp giữ
        let img = two_tone(64, 48, 32, [0.30; 3], [0.36, 0.30, 0.30]);
        let pts = [4375, 3000, 4375, 7000];
        let sum = |snap: f64| resolve_on(&smart_layer(StrokeMode::Add, 1000, snap, &pts), &img).data.iter().map(|v| *v as f64).sum::<f64>();
        let (lo, mid, hi) = (sum(1.0), sum(50.0), sum(100.0));
        assert!(hi <= mid + 1e-9 && mid <= lo + 1e-9, "{lo} {mid} {hi}");
        assert!(hi < lo, "độ nhạy 100 cắt biên thấp, độ nhạy 1 thì không: {lo} {hi}");
    }

    #[test]
    fn smart_stroke_needs_a_matching_guide_and_snap_zero_ignores_it() {
        let l = smart_layer(StrokeMode::Add, 1000, 50.0, &[5000, 5000]);
        assert_eq!(resolve_layer_mask_on_grid(&l, &LayerMasks::new(), None, 64, 48).unwrap_err(), "LAYER_GUIDE_MISSING: a");
        let g = Guide::from_image(&two_tone(32, 24, 16, [0.0; 3], [1.0; 3]), 32, 24);
        assert_eq!(resolve_layer_mask_on_grid(&l, &LayerMasks::new(), Some(&g), 64, 48).unwrap_err(), "LAYER_GUIDE_MISSING: a", "sai kích thước lưới");
        let plain = smart_layer(StrokeMode::Add, 1000, 0.0, &[5000, 5000]);
        let a = resolve_layer_mask_on_grid(&plain, &LayerMasks::new(), None, 64, 48).unwrap();
        let b = resolve_layer_mask_on_grid(&plain, &LayerMasks::new(), Some(&g), 64, 48).unwrap();
        assert_eq!(a, b, "nét thường không phụ thuộc Guide");
    }

    #[test]
    fn smart_result_is_deterministic_and_cached_across_feather_changes() {
        let img = two_tone(64, 48, 32, [0.0; 3], [1.0; 3]);
        let g = Guide::from_image(&img, 64, 48);
        let mut l = smart_layer(StrokeMode::Add, 1000, 50.0, &[4375, 3000, 4375, 7000]);
        let a = resolve_layer_mask_on_grid(&l, &LayerMasks::new(), Some(&g), 64, 48).unwrap();
        let b = resolve_layer_mask_on_grid(&l, &LayerMasks::new(), Some(&g), 64, 48).unwrap();
        assert_eq!(a, b);
        assert_eq!(g.cache.borrow().len(), 1);
        l.mask.feather = 20.0;
        let _ = resolve_layer_mask_on_grid(&l, &LayerMasks::new(), Some(&g), 64, 48).unwrap();
        assert_eq!(g.cache.borrow().len(), 1, "đổi Feather không tính lại nét");
        l.mask.strokes[0].snap = 70.0;
        let _ = resolve_layer_mask_on_grid(&l, &LayerMasks::new(), Some(&g), 64, 48).unwrap();
        assert_eq!(g.cache.borrow().len(), 2, "đổi độ nhạy là nét khác");
    }
}
