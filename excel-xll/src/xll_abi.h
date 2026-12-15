#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
/* Original interoperability declarations; only 64-bit Windows is supported.
 * No Excel SDK header or sample implementation is used. */
#include <stddef.h>
#include <stdint.h>
#include <windows.h> // IWYU pragma: export
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t integer;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* The largest ABI union member occupies 24 bytes, aligned to 8. The 4-byte
 * type follows at 24; tail alignment rounds 28 up to 32 bytes. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Windows x64 ABI");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xlbitXLFree = 4096, xlbitDLLFree = 16384,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0, xlSpecial = 0x4000,
       xlFree = xlSpecial, xlCoerce = xlSpecial | 2, xlGetName = xlSpecial | 9,
       xlfRegister = 149, xlfUnregister = 201 };
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
#define XLL_EXPORT __declspec(dllexport)
#define TYPE_weighted "QQBQ$"
#define TYPE_plain "QQB$"
XLL_EXPORT int WINAPI xlAutoOpen(void);
XLL_EXPORT int WINAPI xlAutoClose(void);
XLL_EXPORT void WINAPI xlAutoFree12(XLOPER12 *value);
XLL_EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
#endif
