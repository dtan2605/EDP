/* Lớp keo giữa Rust và LibRaw: hàm phẳng, cấu trúc kết quả đơn giản (không lộ bố cục bộ nhớ của LibRaw cho Rust). */
#ifndef EDP_LIBRAW_SHIM_H
#define EDP_LIBRAW_SHIM_H

#include <stddef.h>
#include <stdint.h>
#include <wchar.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Kết quả một lần giải mã. Rust có bản sao `#[repr(C)]` cùng thứ tự trường; `edp_out_size()` để Rust kiểm kích thước. */
typedef struct EdpOut {
    int status;          /* 0 = thành công; khác 0 = mã LibRaw (âm) */
    int stage;           /* 0 = khởi tạo, 1 = mở, 2 = unpack, 3 = xử lý, 4 = lấy ảnh */
    char error[160];     /* thông điệp của LibRaw khi lỗi */
    char make[64];       /* điền được ngay cả khi lỗi ở các bước sau mở */
    char model[64];
    char decoder[64];    /* tên hàm unpack của LibRaw */
    float iso;
    float shutter;
    float aperture;
    float focal_len;
    int64_t timestamp;   /* giây Unix; 0 = không rõ */
    int gps_present;
    float gps_latitude[3];   /* độ, phút, giây */
    float gps_longitude[3];
    float gps_altitude;
    int gps_latref;      /* ký tự 'N' hoặc 'S' (0 nếu không có) */
    int gps_longref;     /* 'E' hoặc 'W' */
    int gps_altref;      /* giá trị altref thô của LibRaw */
    int flip;            /* sizes.flip của LibRaw */
    float cam_mul[4];
    unsigned black;
    unsigned data_maximum;
    unsigned maximum;
    float cam_xyz[4][3];
    int width;           /* ảnh đầu ra (sau khi xoay) */
    int height;
    int colors;
    int bits;
    size_t data_size;    /* số byte của `data` */
    const unsigned char *data; /* trỏ vào bộ nhớ do LibRaw giữ; hợp lệ đến khi gọi edp_free */
    void *internal_lr;   /* libraw_data_t* */
    void *internal_img;  /* libraw_processed_image_t* */
} EdpOut;

size_t edp_out_size(void);
const char *edp_libraw_version(void);

/* Giải mã một tệp bằng các tham số cố định của (c) (xem spec GĐ1c mục 3.2), trừ chế độ vùng cháy `highlight`
   (0 = kẹp; 3..9 = rebuild n của LibRaw; spec GĐ1c2 mục 3.1). `path` là đường dẫn rộng kết thúc bằng 0.
   Luôn điền `out` (kể cả khi lỗi); luôn phải gọi edp_free(out) sau đó. */
void edp_decode_file(const wchar_t *path, int highlight, EdpOut *out);
void edp_free(EdpOut *out);

#ifdef __cplusplus
}
#endif
#endif
