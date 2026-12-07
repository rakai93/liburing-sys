// Defining IOURINGINLINE upfront prevents liburing.h to define it as "static inline"
// and makes all functions visible.
#define IOURINGINLINE

#define _GNU_SOURCE

#include "lib/src/include/liburing.h"
