// C++ streams at 32-bit sizes: std::streamsize is int on armv7, so
// basic_streambuf::xsputn(const char*, int) and friends, and the
// virtual-base thunks with 4-byte offsets, must be in libc++'s armv7 stub
// (scripts/libcxx-32bit.py).
#include <chrono>
#include <sstream>
#include <string>
#include <thread>

std::string cerise_streams(const char *s) {
  std::stringstream io;
  io.write(s, 5);
  char buf[8] = {};
  io.read(buf, 3);
  io.ignore(1);
  std::this_thread::sleep_for(std::chrono::nanoseconds(1));
  std::ostringstream out;
  out << buf << io.rdbuf();
  return out.str();
}
