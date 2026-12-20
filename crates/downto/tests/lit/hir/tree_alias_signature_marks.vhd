-- An alias or subprogram instantiation with a signature records the type
-- marks of its parameters and result; a mark that is not a simple or
-- selected name has no path.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 alias plus is "+" [work.p.vec, work.p.vec return integer] [signature work.p.vec, work.p.vec return integer]
-- CHECK-NEXT: 1 alias put is write [line, t'base] [signature line, ?]
-- CHECK-NEXT: 2 alias s is sig
-- CHECK-NEXT: 3 procedure sw instance of swap [bit, bit] [signature bit, bit]
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  alias plus is "+" [work.p.vec, work.p.vec return integer];
  alias put is write [line, t'base];
  alias s is sig;
  procedure sw is new swap [bit, bit];
end package;
