-- Each character of a string literal is a literal of the element type
-- (LRM 9.3.2); both reference tools reject 'c'.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 102..106 "ac" : error
-- CHECK-NEXT: t.vhd:102..106: error[DT0318]: 'c' is not a literal of e, the element type of ea
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type e is ('a', 'b');
  type ea is array (natural range <>) of e;
  constant s : ea := "ac";
end;
