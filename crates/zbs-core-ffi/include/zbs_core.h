#pragma once
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// Input buffers are borrowed just for the call. JSON is UTF-8.
typedef enum ZbsValidation : uint8_t {
    ZBS_VALID, ZBS_FORMAT, ZBS_VERSION, ZBS_MOUSE, ZBS_CONTROL, ZBS_BINDING, ZBS_SHORTCUT
} ZbsValidation;
ZbsValidation zbs_validate(const uint8_t *data, size_t len);

// Resolve a single mouse's effective profile before installing the event tap.
// The returned JSON string must be released with zbs_profile_free.
char *zbs_profile(const uint8_t *mouse, size_t len, const char *app);
void zbs_profile_free(char *json);

typedef struct ZbsStream ZbsStream;
ZbsStream *zbs_stream_new(const ZbsStream *copy_from);
void zbs_stream_free(ZbsStream *stream);
uint64_t zbs_repeat_interval_ns(void);

typedef enum ZbsPhase : uint8_t { ZBS_DOWN, ZBS_UP, ZBS_DRAG, ZBS_SCROLL } ZbsPhase;
typedef enum ZbsDecision : uint8_t { ZBS_PASS, ZBS_CONSUME, ZBS_SEND } ZbsDecision;
typedef enum ZbsLayer : uint8_t { ZBS_NONE, ZBS_CTRL, ZBS_SHIFT, ZBS_ALT, ZBS_CMD } ZbsLayer;
typedef struct {
    uint8_t control;     // 1/2 = tilt left/right, 3..32 = physical buttons
    ZbsPhase phase;
    ZbsLayer layer;
    ZbsDecision action;
    uint32_t shortcut;   // Platform key + modifiers, compared only for repeats
    uint64_t time_ns;
} ZbsEvent;

// Synchronous. No callback or context is retained. A false result leaves
// the whole click available to the application, including drag and release.
ZbsDecision zbs_route(ZbsStream *stream, ZbsEvent event, void *context, bool (*deliver)(void *));
