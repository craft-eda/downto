-- Literals of two types may share a name, and the case of a character literal or
-- of an extended identifier counts (LRM 5.2.2.1, 15.4.3, 15.6).
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package p is
  type t is (a, 'a', 'A', \a\, \A\);
  type u is (a, 'a', b);
end package;
