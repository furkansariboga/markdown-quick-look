// The Rust core. Thread safe, as long as a page is not used after mdq_close.
#pragma once
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

typedef struct MDQPage MDQPage;

// Makes a page from the content of a Markdown file. `file` is its path, to find
// pictures next to it, and `home` the user's home folder; both may be NULL.
// NULL only if there is no memory.
MDQPage *mdq_render(const uint8_t *bytes, size_t length, const char *file, const char *home);
// UTF-8, valid as long as the page.
const uint8_t *mdq_html(const MDQPage *page, size_t *length);
// The picture with the address mdql://page/image/<index>, or a drawing that says
// that it is missing. `kind` gets the MIME type. NULL if there is no such index.
uint8_t *mdq_image(const MDQPage *page, size_t index, size_t *length, char kind[32]);
// The target of mdql://page/link/<index>: a http, https or mailto address.
const uint8_t *mdq_link(const MDQPage *page, size_t index, size_t *length);
void mdq_close(MDQPage *page);

// The start of a document for a thumbnail, one line per block. The first letter
// says what it is: 1-4 heading, p text, l list item, x or o task that is done or
// open, q quote, c code, t table row with cells separated by U+001F.
uint8_t *mdq_outline(const uint8_t *bytes, size_t length, size_t *out_length);
void mdq_free(uint8_t *bytes, size_t length);

#ifdef __cplusplus
}
#endif
