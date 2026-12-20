-- An integer literal converts to INTEGER and to MY_INT alike, so the call
-- is ambiguous (LRM 12.5). Both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 36..44 0 to 100 : universal_integer range
-- CHECK-NEXT: 36..37 0 : universal_integer
-- CHECK-NEXT: 41..44 100 : universal_integer
-- CHECK-NEXT: 157..161 f(1) : error
-- CHECK-NEXT: 159..160 1 : universal_integer
-- CHECK-NEXT: t.vhd:157..161: error[DT0305]: ambiguous function f: 2 interpretations fit: work.p.f[1] [integer return integer]; work.p.f[2] [my_int return integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type my_int is range 0 to 100;
  function f (x : integer) return integer;
  function f (x : my_int) return integer;
  constant c : integer := f(1);
end;
