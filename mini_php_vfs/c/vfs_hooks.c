#include <php_version.h>

_Static_assert(PHP_VERSION_ID >= 80500, "mini-php-vfs requires PHP 8.5+");

int mini_php_version_id(void) { return PHP_VERSION_ID; }
