#ifndef EBBSTREET_H
#define EBBSTREET_H
#include <stdint.h>
#include <stddef.h>
#ifdef __cplusplus
extern "C" {
#endif
// One local city. Input is borrowed, null-terminated UTF-8. Free each non-null output once.
char *ebb_command(const char *input);
void ebb_free(char *output);
// Caller provides writable storage for 960 x 600 opaque RGBA8. Returns 1 on success.
int32_t ebb_rgba(uint8_t *out, size_t capacity);
#ifdef __cplusplus
}
#endif
#endif
