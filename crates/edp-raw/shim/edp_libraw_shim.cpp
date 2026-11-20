#include "edp_libraw_shim.h"

#include <libraw/libraw.h>

#include <cstring>

namespace {

void copy_str(char *dst, size_t cap, const char *src) {
    if (!src) {
        dst[0] = 0;
        return;
    }
    std::strncpy(dst, src, cap - 1);
    dst[cap - 1] = 0;
}

void fail(EdpOut *out, int stage, int code) {
    out->status = code;
    out->stage = stage;
    copy_str(out->error, sizeof(out->error), libraw_strerror(code));
}

// Chỉ đọc các trường cần cho FR-006/007/008 và DR-001. Không đọc số seri, tên chủ máy, mô tả (CLAUDE.md quy tắc 9).
void fill_ident(EdpOut *out, libraw_data_t *lr) {
    copy_str(out->make, sizeof(out->make), lr->idata.make);
    copy_str(out->model, sizeof(out->model), lr->idata.model);
}

void fill_meta(EdpOut *out, libraw_data_t *lr) {
    copy_str(out->decoder, sizeof(out->decoder), libraw_unpack_function_name(lr));
    out->iso = lr->other.iso_speed;
    out->shutter = lr->other.shutter;
    out->aperture = lr->other.aperture;
    out->focal_len = lr->other.focal_len;
    out->timestamp = (int64_t)lr->other.timestamp;
    const libraw_gps_info_t &g = lr->other.parsed_gps;
    out->gps_present = g.gpsparsed ? 1 : 0;
    if (g.gpsparsed) {
        for (int i = 0; i < 3; i++) {
            out->gps_latitude[i] = g.latitude[i];
            out->gps_longitude[i] = g.longitude[i];
        }
        out->gps_altitude = g.altitude;
        out->gps_latref = (unsigned char)g.latref;
        out->gps_longref = (unsigned char)g.longref;
        out->gps_altref = (unsigned char)g.altref;
    }
    out->flip = lr->sizes.flip;
    for (int i = 0; i < 4; i++) out->cam_mul[i] = lr->color.cam_mul[i];
    out->black = lr->color.black;
    out->data_maximum = lr->color.data_maximum;
    out->maximum = lr->color.maximum;
    for (int i = 0; i < 4; i++)
        for (int j = 0; j < 3; j++) out->cam_xyz[i][j] = lr->color.cam_xyz[i][j];
}

}  // namespace

extern "C" {

size_t edp_out_size(void) { return sizeof(EdpOut); }
const char *edp_libraw_version(void) { return libraw_version(); }

void edp_decode_file(const wchar_t *path, int highlight, EdpOut *out) {
    std::memset(out, 0, sizeof(*out));
    libraw_data_t *lr = libraw_init(0);
    if (!lr) {
        fail(out, 0, LIBRAW_UNSUFFICIENT_MEMORY);
        return;
    }
    out->internal_lr = lr;

    // Tham số (c), giống S-1 và tools/raw-bridge/raw_to_f32.py: cân bằng trắng của máy, không tự sáng, 16-bit,
    // Rec.2020 (chỉ số 8 của dcraw/LibRaw, cùng giá trị rawpy dùng), gamma tuyến tính (1, 1), demosaic AHD (3),
    // hướng ảnh theo tệp (user_flip mặc định -1). Chế độ vùng cháy do người gọi chọn (0 = kẹp, 3..9 = rebuild n).
    lr->params.use_camera_wb = 1;
    lr->params.no_auto_bright = 1;
    lr->params.output_bps = 16;
    lr->params.output_color = 8;
    lr->params.gamm[0] = 1.0;
    lr->params.gamm[1] = 1.0;
    lr->params.user_qual = 3;
    lr->params.highlight = highlight;

    int rc = libraw_open_wfile(lr, path);
    fill_ident(out, lr);
    if (rc != LIBRAW_SUCCESS) {
        fail(out, 1, rc);
        return;
    }
    rc = libraw_unpack(lr);
    if (rc != LIBRAW_SUCCESS) {
        fail(out, 2, rc);
        return;
    }
    rc = libraw_dcraw_process(lr);
    if (rc != LIBRAW_SUCCESS) {
        fail(out, 3, rc);
        return;
    }
    int errc = 0;
    libraw_processed_image_t *img = libraw_dcraw_make_mem_image(lr, &errc);
    if (!img) {
        fail(out, 4, errc ? errc : LIBRAW_UNSUFFICIENT_MEMORY);
        return;
    }
    out->internal_img = img;
    fill_meta(out, lr);
    out->width = img->width;
    out->height = img->height;
    out->colors = img->colors;
    out->bits = img->bits;
    out->data_size = img->data_size;
    out->data = img->data;
}

void edp_free(EdpOut *out) {
    if (out->internal_img) libraw_dcraw_clear_mem((libraw_processed_image_t *)out->internal_img);
    if (out->internal_lr) libraw_close((libraw_data_t *)out->internal_lr);
    out->internal_img = nullptr;
    out->internal_lr = nullptr;
    out->data = nullptr;
}

}  // extern "C"
