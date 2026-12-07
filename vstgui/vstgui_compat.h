//
// VSTGUI compatibility prelude
//
// VSTGUI's include directory contains a file named malloc.h which shadows the
// CRT's <malloc.h>. Any CRT header that includes <malloc.h> will therefore parse
// VSTGUI's malloc.h, which uses vstgui_assert - but that macro is only defined
// later by vstguidebug.h. This prelude provides the macro up front so all VSTGUI
// headers parse in any include order.
//

#pragma once

namespace VSTGUI {
void doAssert (const char* filename, const char* line, const char* condition,
               const char* desc) noexcept (false);
}

#define PI_STRINGIFY_IMPL(x) #x
#define PI_STRINGIFY(x) PI_STRINGIFY_IMPL(x)

#ifndef vstgui_assert
// vstguidebug.h redefines this macro later with slightly different text, which
// would raise C4005; the definitions are equivalent so the warning is silenced.
#pragma warning(disable : 4005)
#define vstgui_assert(x, ...)                                                                      \
	if (!(x))                                                                                      \
		VSTGUI::doAssert (__FILE__, PI_STRINGIFY (__LINE__), #x, ##__VA_ARGS__);
#endif
